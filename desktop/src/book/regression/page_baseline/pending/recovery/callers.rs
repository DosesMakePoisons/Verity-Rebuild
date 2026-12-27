//! A05 and G2. Each caller must refuse before the first effect on the old editor.
use super::*;
use crate::book::acceptance::isolated::start;
use crate::book::regression::page_baseline::acceptance::{observe, trial::parts};

#[test]
fn a05_direct_history_cannot_change_a_stopped_story() -> R<()> {
    let cap = capture()?;
    for (scope, redo) in SCOPES
        .into_iter()
        .flat_map(|scope| [(scope, false), (scope, true)])
    {
        let mut a = issue(&cap)?;
        paragraph(&mut a)?;
        if redo {
            a.editor.history(false)?;
        }
        during(&mut a, scope, |a| {
            let b = a.book.as_mut().unwrap();
            let stamp = a.editor.draft_stamp();
            let before = parts(b, &a.editor)?;
            let record = b.work.live.clone();
            let result = b.story_history(&mut a.editor, redo);
            assert!(
                a.editor.matches_draft(&stamp),
                "Direct history changed the stopped story"
            );
            assert!(record == b.work.live && before == parts(b, &a.editor)?);
            refused(result, &b.pending_error());
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn a05_growth_history_refuses_before_detach_or_restore() -> R<()> {
    let cap = capture()?;
    for redo in [false, true] {
        let mut a = issue(&cap)?;
        let file = Trial::new()?;
        linked(&mut a, &file.path())?;
        let b = a.book.as_mut().unwrap();
        b.publish(&a.editor)?;
        if redo {
            b.story_history(&mut a.editor, false)?;
            b.publish(&a.editor)?;
        }
        assert!(!a.editor.page_step(redo).is_empty());
        during(&mut a, Scope::Partial, |a| {
            let b = a.book.as_mut().unwrap();
            let before = b.work.live.clone();
            let order = orders(b);
            let stamp = a.editor.draft_stamp();
            let result = b.story_history(&mut a.editor, redo);
            assert!(
                before == b.work.live
                    && stamp.owner() == a.editor.draft_stamp().owner()
                    && a.editor.matches_draft(&stamp),
                "Late focus refusal after page mutation"
            );
            assert_eq!(order, orders(b));
            refused(result, &b.pending_error());
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn g2_visit_keeps_original_editor_until_its_input_is_accepted() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let stamp = a.editor.draft_stamp();
    let prior = view(&a);
    interrupt(&mut a, |a| a.visit(1));
    assert_eq!(view(&a), prior);
    assert!(a.editor.matches_draft(&stamp));
    retry(&mut a)?;
    assert_eq!(view(&a), prior);
    a.visit(1)?;
    assert_eq!(a.book.as_ref().unwrap().page, 1);
    Ok(())
}

fn view(a: &App) -> (usize, usize, Option<usize>, (i64, i64)) {
    let b = a.book.as_ref().unwrap();
    (b.active, b.page, b.viewing.browse, a.view.offset)
}

#[test]
fn g2_visit_publishes_linked_growth_on_its_original_editor() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &file.path())?;
    let stamp = a.editor.draft_stamp();
    a.visit(3)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.page, 3);
    assert!(b.editors[i].as_ref().unwrap().matches_draft(&stamp));
    assert_eq!(b.work.total(), 9);
    assert_eq!(b.work.doc.stories[i].frames.len(), 3);
    assert_eq!(
        b.work.doc.stories[i].paragraphs[0].text,
        "Hello Hello Hello"
    );
    Ok(())
}

#[test]
fn g2_finished_story_can_be_revisited_without_adoption_or_replay() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &file.path())?;
    let b = a.book.as_mut().unwrap();
    start(b, &a.editor)?.finish(b, &a.editor)?;
    let stamp = a.editor.draft_stamp();
    let before = b.work.live.clone();
    let previous = a.editor.entire_history(&b.work.doc.stories[i])?;
    a.visit(3)?;
    a.visit(8)?;
    let b = a.book.as_mut().unwrap();
    assert!(a.editor.matches_draft(&stamp) && i == b.active);
    for _ in 0..2 {
        let (result, trace) = observe(None, || start(b, &a.editor)?.finish(b, &a.editor));
        assert!(result?.is_empty());
        assert!(
            before == b.work.live && previous == a.editor.entire_history(&b.work.doc.stories[i])?
        );
        assert_eq!(
            trace
                .iter()
                .filter(|&&s| s == super::super::super::acceptance::Step::First)
                .count(),
            1
        );
    }
    Ok(())
}

mod manual;
mod navigation;
mod review;
