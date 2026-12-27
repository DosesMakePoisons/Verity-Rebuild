//! R2.01, .03 and .07â€“11 through the real command loop and direct submission.
use super::*;
use Reply::*;
use insert::{Kind, Model, controls::*};
mod membership;

fn apply(a: &mut App, kind: Kind) -> R<()> {
    a.execute(Do::Insert(kind))
}
fn edit(a: &mut App) -> R<()> {
    a.execute(Do::Object(ObjectAction::EditInsert))
}

#[test]
fn insert18_six_commands_on_added_blank() -> R<()> {
    let cap = capture()?;
    for kind in [
        Kind::Table,
        Kind::Graph,
        Kind::Plot,
        Kind::Equation,
        Kind::Code,
        Kind::Callout,
    ] {
        let mut a = issue(&cap)?;
        a.execute(Do::Page(Add))?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.page, 8);
        let previous = b.work.doc.pages.clone();
        let order = orders(b);
        let steps = history(b)?[0];
        script([Native]);
        apply(&mut a, kind)?;
        let calls = seen();
        assert_eq!(calls.len(), 1);
        assert_eq!(composed(), 1);
        assert!(a.transforming());
        let b = a.book.as_mut().unwrap();
        assert_eq!(orders(b), order);
        assert_eq!(b.page, 8);
        assert_eq!(history(b)?, [steps + 1, 0]);
        let object = &b.work.doc.pages[8].objects[b.single_art().unwrap()];
        assert!(matches(object, &Model::new(kind.name())));
        assert_eq!(
            object.kind,
            if kind == Kind::Plot {
                "Graph"
            } else {
                kind.name()
            }
        );
        assert!(
            b.pictures
                .images
                .contains_key(object.asset.as_ref().unwrap())
        );
        let installed = b.work.doc.pages.clone();
        assert_eq!(installed[8].objects.len(), 1);
        b.object_history(&mut a.editor, false)?;
        assert!(previous == b.work.doc.pages);
        b.object_history(&mut a.editor, true)?;
        assert!(installed == b.work.doc.pages);
    }
    Ok(())
}

fn invalid() -> Model {
    let mut m = Model::new("Table");
    m.rows[1][0] = "Press estimate".into();
    m.rows[1][3] = "=1/0".into();
    m
}
fn rejected(m: Model, fault: Option<Output>) -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_ref().unwrap();
    let before = Before::read(b, &a.editor)?;
    if let Some(stop) = fault {
        interrupt(stop);
    }
    script([Apply(m.clone()), Cancel]);
    let (result, trace) = observe(None, || apply(&mut a, Kind::Table));
    result?;
    let calls = seen();
    assert_eq!(calls.len(), 2);
    assert!(calls[1].0 == m && !calls[1].1.is_empty());
    println!("Refused before publication: {}", calls[1].1);
    assert!(trace.is_empty(), "{trace:?}");
    before.check(a.book.as_ref().unwrap(), &a.editor)
}

#[test]
fn insert18_formula_and_malformed_grid() -> R<()> {
    rejected(invalid(), None)?;
    let mut m = invalid();
    m.rows[0].pop();
    rejected(m, None)
}
#[test]
fn insert18_compile_failure() -> R<()> {
    rejected(invalid_math(), None)
}
#[test]
fn insert18_zero_parts() -> R<()> {
    rejected(table(), Some(Output::Empty))
}
#[test]
fn insert18_final_decode() -> R<()> {
    rejected(table(), Some(Output::FinalDecode))
}
#[test]
fn insert18_excess_parts() -> R<()> {
    rejected(table(), Some(Output::Pages(25)))
}
#[test]
fn insert18_limit_owns_twenty_three_pages() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let order = orders(b);
    let steps = history(b)?;
    let group = uid();
    interrupt(Output::Pages(24));
    b.install(&a.editor, table(), group.clone())?;
    let members = b.work.insert_parts(&group);
    assert_eq!(members.len(), 24);
    assert_eq!(members[0], (0, 2));
    for (index, slot) in members.iter().skip(1) {
        assert_eq!(*slot, index + 7);
    }
    assert_eq!(history(b)?, [steps[0] + 1, 0]);
    assert_eq!(b.work.paging.order.len(), 31);
    b.object_history(&mut a.editor, false)?;
    assert_eq!(orders(b), order);
    b.object_history(&mut a.editor, true)?;
    assert_eq!(members, b.work.insert_parts(&group));
    Ok(())
}
#[test]
fn insert18_cancel_then_correct_one_cell() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let before = Before::read(a.book.as_ref().unwrap(), &a.editor)?;
    for replies in [vec![Cancel], vec![Apply(invalid()), Cancel]] {
        script(replies);
        apply(&mut a, Kind::Table)?;
        seen();
        before.check(a.book.as_ref().unwrap(), &a.editor)?;
    }
    correct(&mut a, None)
}
fn correct(a: &mut App, failure: Option<Reply>) -> R<()> {
    let m = invalid();
    let mut fixed = m.clone();
    fixed.rows[1][3] = "=B2*C2".into();
    let mut responses = vec![Apply(m.clone())];
    responses.extend(failure);
    responses.push(Apply(fixed.clone()));
    let count = responses.len();
    script(responses);
    apply(a, Kind::Table)?;
    let calls = seen();
    assert_eq!(calls.len(), count);
    for (received, reason) in &calls[1..] {
        assert!(received == &m && !reason.is_empty());
    }
    assert_eq!(composed(), 2);
    let b = a.book.as_ref().unwrap();
    assert_eq!(history(b)?, [1, 0]);
    assert!(matches(
        &b.work.doc.pages[b.page].objects[b.single_art().unwrap()],
        &fixed
    ));
    Ok(())
}
#[test]
fn insert18_adapter_failure_preserves_received_values() -> R<()> {
    let cap = capture()?;
    for failure in [Launch, Malformed] {
        correct(&mut issue(&cap)?, Some(failure))?;
    }
    Ok(())
}
#[test]
fn insert18_initial_adapter_errors_never_apply() -> R<()> {
    let cap = capture()?;
    for failure in [Launch, Malformed] {
        let mut a = issue(&cap)?;
        let before = Before::read(a.book.as_ref().unwrap(), &a.editor)?;
        script([failure]);
        assert!(!apply(&mut a, Kind::Table).unwrap_err().is_empty());
        assert_eq!(seen().len(), 1);
        assert_eq!(composed(), 0);
        before.check(a.book.as_ref().unwrap(), &a.editor)?;
    }
    Ok(())
}
#[test]
fn insert18_real_linked_growth_precedes_table() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    let story = linked(&mut a, &file.path())?;
    script([Apply(table())]);
    apply(&mut a, Kind::Table)?;
    seen();
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 9, 10, 8, 2, 3, 4, 5, 6, 7]);
    b.object_history(&mut a.editor, false)?;
    assert_eq!(b.work.paging.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(
        b.work.doc.stories[story].paragraphs[0].text,
        "Hello Hello Hello"
    );
    Ok(())
}
#[test]
fn insert18_frameless_browse_refuses_before_dialog() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    for room in b.work.doc.stories.iter_mut().flat_map(|s| &mut s.frames) {
        if room.page == 0 {
            room.page = 1;
        }
    }
    b.viewing.browse = Some(0);
    let old = b.work.doc.pages.clone();
    let active = b.active;
    script([]);
    assert!(
        apply(&mut a, Kind::Table)
            .unwrap_err()
            .contains("text frame")
    );
    assert!(seen().is_empty());
    let b = a.book.as_ref().unwrap();
    assert_eq!((b.page, b.active, b.viewing.browse), (2, active, Some(0)));
    assert!(b.work.doc.pages == old);
    Ok(())
}
#[test]
fn insert18_failed_activation_keeps_old_editor() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let slot = b
        .work
        .doc
        .stories
        .iter()
        .position(|s| s.frames.iter().any(|r| r.page == 1))
        .unwrap();
    let missing = b.editors[slot].take().unwrap();
    b.viewing.browse = Some(1);
    let active = b.active;
    let draft = Draft::read(&a.editor)?;
    script([]);
    assert!(apply(&mut a, Kind::Table).is_err());
    assert!(seen().is_empty());
    let b = a.book.as_mut().unwrap();
    assert_eq!((b.page, b.active, b.viewing.browse), (2, active, Some(1)));
    draft.check(&a.editor)?;
    b.editors[slot] = Some(missing);
    script([Cancel]);
    apply(&mut a, Kind::Table)?;
    assert_eq!(seen().len(), 1);
    let b = a.book.as_ref().unwrap();
    assert_eq!((b.page, b.viewing.browse), (1, None));
    assert_eq!(history(b)?, [0, 0]);
    Ok(())
}

#[test]
fn insert18_invalid_apply_does_not_settle_current_typing() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let before = Before::read(a.book.as_ref().unwrap(), &a.editor)?;
    script([Apply(invalid()), Cancel]);
    let (result, trace) = observe(None, || apply(&mut a, Kind::Table));
    result?;
    assert_eq!(seen().len(), 2);
    assert!(trace.is_empty(), "{trace:?}");
    before.check(a.book.as_ref().unwrap(), &a.editor)
}

#[test]
fn insert18_interrupted_typing_remains_recoverable() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let draft = bytes(&mut a)?;
    let b = a.book.as_ref().unwrap();
    let previous = (history(b)?, b.work.doc.assets.clone(), b.active);
    script([Apply(table()), Cancel]);
    let (result, trace) = observe(Some(Final), || apply(&mut a, Kind::Table));
    result?;
    let calls = seen();
    assert!(calls[1].0 == table() && !calls[1].1.is_empty());
    assert!(!trace.contains(&Enter));
    let b = a.book.as_mut().unwrap();
    assert!(b.retry_available() && b.work.doc.assets == previous.1);
    assert_eq!(history(b)?, previous.0);
    b.retry_edit(&mut a.editor)?;
    assert_eq!(
        ok(serde_json::to_vec(&b.work.doc.stories[previous.2]))?,
        draft
    );
    script([Apply(table())]);
    apply(&mut a, Kind::Table)?;
    assert_eq!(seen().len(), 1);
    let b = a.book.as_mut().unwrap();
    b.object_history(&mut a.editor, false)?;
    assert_eq!(history(b)?, [previous.0[0], 1]);
    assert_eq!(
        ok(serde_json::to_vec(&b.work.doc.stories[previous.2]))?,
        draft
    );
    Ok(())
}

#[test]
fn insert18_recoverable_trial_resubmits_once() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    script([Apply(table()), Apply(table())]);
    STOP.set(Some(Grown));
    let result = apply(&mut a, Kind::Table);
    result?;
    assert_eq!(STOP.take(), None);
    let calls = seen();
    assert!(calls[1].0 == table() && !calls[1].1.is_empty());
    assert_eq!(composed(), 2);
    assert_eq!(history(a.book.as_ref().unwrap())?, [1, 0]);
    Ok(())
}
