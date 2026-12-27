//! R1.16–18 and R1.25. Exercise the ordinary Select history, including after reopen.
use super::*;
use crate::editing::interruption::{
    Point::{self, *},
    failure,
};
#[cfg(feature = "journal-tests")]
mod storage;

fn order(b: &Book, expected: &[usize], added: bool) -> R<()> {
    let o = orders(b);
    assert_eq!(o.display, expected);
    assert_eq!(o.manual, expected);
    assert_eq!(o.native, expected);
    assert_eq!(history(b)?, if added { [1, 0] } else { [0, 1] });
    Ok(())
}

#[test]
fn replay16_rank_and_text_undo() -> R<()> {
    let cap = capture()?;
    for (source, text) in [(2, false), (7, false), (2, true)] {
        let mut a = issue(&cap)?;
        a.visit(source)?;
        a.page_action(Add)?;
        let b = a.book.as_ref().unwrap();
        let prior = orders(b);
        let slots = b.work.live.slots.clone();
        let pages = b.work.doc.pages.clone();
        assert_eq!(b.visible_page(), 8);
        if text {
            a.set_mode(Mode::Text);
            a.editor.edit(Command::Text("Proof"))?;
            a.book.as_mut().unwrap().publish(&a.editor)?;
            assert_eq!(current(&mut a)?.paragraphs[0].text, "Proof");
            shortcut(&mut a, "z")?;
            a.book.as_mut().unwrap().publish(&a.editor)?;
            assert_eq!(current(&mut a)?.paragraphs[0].text, "");
            assert_eq!(orders(a.book.as_ref().unwrap()), prior);
            a.enter_select();
        }
        shortcut(&mut a, "z")?;
        let b = a.book.as_ref().unwrap();
        order(b, &[0, 1, 2, 3, 4, 5, 6, 7], false)?;
        assert_eq!(b.visible_page(), (source + 1).min(7));
        shortcut(&mut a, "y")?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(orders(b), prior);
        assert_eq!(b.work.live.slots, slots);
        assert!(b.work.doc.pages == pages);
    }
    Ok(())
}

#[test]
fn replay16_missing_survivor_frame() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(Add)?;
    let b = a.book.as_mut().unwrap();
    let i = b
        .work
        .doc
        .stories
        .iter()
        .position(|t| t.frames.iter().any(|r| r.page == 3))
        .unwrap();
    let frames = b.work.doc.stories[i].frames.clone();
    let mut missing = frames[0].clone();
    for f in &mut b.work.doc.stories[i].frames {
        f.page = 0;
    }
    missing.page = 3;
    b.work.doc.stories[i].frames.push(missing);
    b.publish(&a.editor)?;
    let before = Before::read(b, &a.editor)?;
    assert!(b.object_history(&mut a.editor, false).is_err());
    before.check(b, &a.editor)?;
    b.work.doc.stories[i].frames = frames;
    shortcut(&mut a, "z")?;
    order(a.book.as_ref().unwrap(), &[0, 1, 2, 3, 4, 5, 6, 7], false)
}

fn interrupted(redo: bool, point: Point) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    a.page_action(Add)?;
    save(&mut a, &path)?;
    if redo {
        shortcut(&mut a, "z")?;
        save(&mut a, &path)?;
    }
    let disk = ok(fs::read(&path))?;
    let b = a.book.as_mut().unwrap();
    let before = Before::read(b, &a.editor)?;
    let live = b.work.live.clone();
    let reason =
        pending::without_storage(|| failure(point, || b.object_history(&mut a.editor, redo)));
    assert!(reason.contains(&format!("{point:?}")));
    assert!(
        live == b.work.live,
        "native state moved on refused {point:?} redo={redo}"
    );
    before.check(b, &a.editor)?;
    assert!(a.transforming() && ok(fs::read(&path))? == disk);
    shortcut(&mut a, if redo { "y" } else { "z" })?;
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    let plain = [0, 1, 2, 3, 4, 5, 6, 7];
    let added = [0, 1, 2, 8, 3, 4, 5, 6, 7];
    order(
        a.book.as_ref().unwrap(),
        if redo { &added } else { &plain },
        redo,
    )?;
    a.enter_select();
    shortcut(&mut a, if redo { "z" } else { "y" })?;
    order(
        a.book.as_ref().unwrap(),
        if redo { &plain } else { &added },
        !redo,
    )
}
#[test]
fn replay16_undo_order() -> R<()> {
    interrupted(false, ReplayOrder)
}
#[test]
fn replay16_undo_frame() -> R<()> {
    interrupted(false, ReplayFrame)
}
#[test]
fn replay16_undo_sync() -> R<()> {
    interrupted(false, ReplaySync)
}
#[test]
fn replay16_redo_order() -> R<()> {
    interrupted(true, ReplayOrder)
}
#[test]
fn replay16_redo_frame() -> R<()> {
    interrupted(true, ReplayFrame)
}
#[test]
fn replay16_redo_sync() -> R<()> {
    interrupted(true, ReplaySync)
}

#[test]
fn replay16_special_matches_shortcut() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    a.visit(2)?;
    failure(BeforeVisit, || a.page_action(Add));
    let undo = workspace::button_action(&a, "Undo page addition")?;
    save(&mut a, &path)?;
    a.execute(undo)?;
    let b = a.book.as_ref().unwrap();
    order(b, &[0, 1, 2, 3, 4, 5, 6, 7], false)?;
    let special = parts(b, &a.editor)?;
    let expected = (
        orders(b),
        fields(b),
        b.work.paging.overflow_error.clone(),
        b.work.live.document.clone(),
    );
    reopen(&mut a, &path)?;
    a.visit(2)?;
    a.enter_select();
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        expected,
        (
            orders(b),
            fields(b),
            b.work.paging.overflow_error.clone(),
            b.work.live.document.clone()
        )
    );
    let ordinary = parts(b, &a.editor)?;
    assert!(
        special == ordinary,
        "different parts {:?}",
        special
            .keys()
            .chain(ordinary.keys())
            .filter(|k| special.get(*k) != ordinary.get(*k))
            .collect::<Vec<_>>()
    );
    Ok(())
}

fn later_growth(keep: bool, conflict: bool) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    let i = linked_ready(&mut a, &path, 1)?;
    a.visit(2)?;
    a.page_action(Add)?;
    let b = a.book.as_mut().unwrap();
    order(b, &[0, 1, 2, 8, 3, 4, 5, 6, 7], true)?;
    b.focus(&mut a.editor, 1, i)?;
    a.set_mode(Mode::Text);
    let b = a.book.as_mut().unwrap();
    b.prepare_flow(&mut a.editor)?;
    a.editor.place_test_caret(0, 11)?;
    a.editor.edit(Command::Text(" Hello"))?;
    b.publish(&a.editor)?;
    order(b, &[0, 1, 9, 2, 8, 3, 4, 5, 6, 7], true)?;
    assert_eq!(
        b.work.doc.stories[i]
            .frames
            .iter()
            .map(|f| f.page)
            .collect::<Vec<_>>(),
        [1, 1, 9]
    );
    if !keep {
        shortcut(&mut a, "z")?;
        let b = a.book.as_mut().unwrap();
        b.publish(&a.editor)?;
        order(b, &[0, 1, 2, 8, 3, 4, 5, 6, 7], true)?;
    }
    a.enter_select();
    save(&mut a, &path)?;
    let b = a.book.as_mut().unwrap();
    if conflict {
        b.work.doc.pages[0]
            .sequence
            .as_mut()
            .unwrap()
            .pages
            .swap(6, 7);
        b.work.art.observed.clone_from(&b.work.doc.pages);
        b.reset_order()?;
        b.publish(&a.editor)?;
        let before = Before::read(b, &a.editor)?;
        let reason = b.object_history(&mut a.editor, false).unwrap_err();
        assert!(reason.contains("history changed"), "{reason}");
        return before.check(b, &a.editor);
    }
    let expected = orders(b).native;
    let slots = b.work.live.slots.clone();
    let story = ok(serde_json::to_vec(&b.work.doc.stories[i]))?;
    let mut undone = expected.clone();
    undone.retain(|&p| p != 8);
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    order(b, &undone, false)?;
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[i]))? == story);
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    a.enter_select();
    shortcut(&mut a, "y")?;
    let b = a.book.as_ref().unwrap();
    order(b, &expected, true)?;
    assert_eq!(slots, b.work.live.slots);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[i]))? == story);
    Ok(())
}
#[test]
fn replay16_keep_later_growth() -> R<()> {
    later_growth(true, false)
}
#[test]
fn replay16_undo_later_growth() -> R<()> {
    later_growth(false, false)
}
#[test]
fn replay16_unexplained_order() -> R<()> {
    later_growth(true, true)
}
