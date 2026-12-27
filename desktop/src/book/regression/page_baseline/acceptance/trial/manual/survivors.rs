//! Boundaries from the independent review of Add replay.
#[test]
fn manual17_legacy_first_command() -> R<()> {
    let cap = capture()?;
    for cmd in [Duplicate, Move(4, 2, false), Delete] {
        let dir = Trial::new()?;
        let path = dir.path();
        let body = include_bytes!("../../../../../../../tideline.json");
        let original = [OLD_MAGIC, &fingerprint(body), body].concat();
        ok(fs::write(&path, &original))?;
        let mut a = issue(&cap)?;
        reopen(&mut a, &path)?;
        a.visit(2)?;
        let b = a.book.as_ref().unwrap();
        assert!(b.work.doc.pages[0].sequence.is_none());
        let old = orders(b);
        a.page_action(cmd)?;
        round_trip(&mut a, &old)?;
        assert!(ok(fs::read(&path))? == original);
    }
    Ok(())
}

#[test]
fn manual17_shared_and_native_refusal() -> R<()> {
    use crate::editing::interruption::Point::ReplayFrame;
    let cap = capture()?;
    for cmd in [Duplicate, Move(4, 2, false), Move(2, 6, true), Delete] {
        let mut a = issue(&cap)?;
        if matches!(cmd, Duplicate) {
            share(&mut a)?;
        }
        if matches!(cmd, Move(2, ..)) {
            ownership::prepare(a.book.as_mut().unwrap())?;
        }
        a.page_action(cmd)?;
        for (redo, key) in [(false, "z"), (true, "y")] {
            let b = a.book.as_mut().unwrap();
            let prior = Before::read(b, &a.editor)?;
            let live = b.work.live.clone();
            failure(ReplayFrame, || b.object_history(&mut a.editor, redo));
            prior.check(b, &a.editor)?;
            assert!(live == b.work.live);
            shortcut(&mut a, key)?;
        }
    }
    Ok(())
}
use super::*;

#[test]
fn manual17_new_predecessor_refuses() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked_ready(&mut a, &dir.path(), 3)?;
    a.page_action(Add)?;
    let b = a.book.as_mut().unwrap();
    b.focus(&mut a.editor, 3, i)?;
    a.set_mode(Mode::Text);
    let b = a.book.as_mut().unwrap();
    b.prepare_flow(&mut a.editor)?;
    a.editor.place_test_caret(0, 11)?;
    a.editor.edit(Command::Text(" Hello"))?;
    b.publish(&a.editor)?;
    assert_eq!(orders(b).native, [0, 1, 2, 3, 9, 8, 4, 5, 6, 7]);
    let prior = Before::read(b, &a.editor)?;
    assert!(
        b.object_history(&mut a.editor, false)
            .unwrap_err()
            .contains("order changed")
    );
    prior.check(b, &a.editor)?;
    shortcut(&mut a, "z")?;
    a.enter_select();
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 8);
    Ok(())
}

#[test]
fn manual17_unavailable_redo_frame() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(Add)?;
    shortcut(&mut a, "z")?;
    let b = a.book.as_mut().unwrap();
    let t = b
        .work
        .doc
        .stories
        .iter_mut()
        .find(|t| t.frames[0].page == 8)
        .unwrap();
    let id = t.id.clone();
    t.frames.push(t.frames[0].clone());
    t.frames[0].page = 0;
    b.publish(&a.editor)?;
    let prior = Before::read(b, &a.editor)?;
    assert!(b.object_history(&mut a.editor, true).is_err());
    prior.check(b, &a.editor)?;
    let t = b.work.doc.stories.iter_mut().find(|t| t.id == id).unwrap();
    t.frames.remove(0);
    shortcut(&mut a, "y")?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 8);
    Ok(())
}

#[test]
fn manual17_browse_rank_and_survivor() -> R<()> {
    let cap = capture()?;
    for browse in [true, false] {
        let mut a = issue(&cap)?;
        a.page_action(Add)?;
        let b = a.book.as_mut().unwrap();
        for f in b
            .work
            .doc
            .stories
            .iter_mut()
            .flat_map(|t| &mut t.frames)
            .filter(|f| f.page == 3)
        {
            f.page = 7;
        }
        if browse {
            a.visit(3)?;
            a.enter_select();
        }
        shortcut(&mut a, "z")?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.visible_page(), if browse { 4 } else { 3 });
        assert!(b.work.paging.order.contains(&b.page));
        assert_eq!(b.viewing.browse.is_some(), !browse);
    }
    Ok(())
}

#[test]
fn manual17_no_surviving_editor() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let mut seq = b.work.sequence();
    seq.pages = vec![2, 3];
    b.work.doc.pages[0].sequence = Some(seq);
    for f in b
        .work
        .doc
        .stories
        .iter_mut()
        .flat_map(|t| &mut t.frames)
        .filter(|f| f.page == 3)
    {
        f.page = 7;
    }
    b.reset_order()?;
    b.publish(&a.editor)?;
    let prior = Before::read(b, &a.editor)?;
    assert!(
        a.page_action(Delete)
            .unwrap_err()
            .contains("No surviving page")
    );
    prior.check(a.book.as_ref().unwrap(), &a.editor)
}

#[test]
fn manual17_last_manual_with_visible_sibling() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.visit(1)?;
    let b = a.book.as_mut().unwrap();
    b.work.doc.pages[8].paper ^= 1;
    let mut seq = b.work.sequence();
    seq.pages = vec![1];
    seq.removed = vec![0, 2, 3, 4, 5, 6, 7];
    b.work.doc.pages[0].sequence = Some(seq);
    b.reset_order()?;
    b.publish(&a.editor)?;
    assert_eq!(b.work.paging.order, [1, 8]);
    let prior = Before::read(b, &a.editor)?;
    assert_eq!(a.page_action(Delete).unwrap_err(), "Keep at least one page");
    prior.check(a.book.as_ref().unwrap(), &a.editor)
}
