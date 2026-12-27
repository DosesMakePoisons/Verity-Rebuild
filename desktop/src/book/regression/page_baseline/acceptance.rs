//! E06 observes the live caller, including work deliberately skipped.
//! The recorder is scoped to one test thread and inactive outside observe.
use super::*;
use std::cell::RefCell;
pub(in crate::book) mod trial;
use Step::*;
mod completion;
mod interrupted;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::book) enum Step {
    Flow,
    First,
    Record,
    Recorded,
    Clear,
    History,
    Positions,
    Shared,
    Previews,
    Capture,
    Artwork,
    Destinations,
    Paginate,
    Final,
    Fields,
    Dirty,
    Review,
    Enter,
    Grown,
    Published,
    Grouped,
}
thread_local! {
    static TRACE: RefCell<Option<Vec<Step>>> = const {RefCell::new(None)};
    static STOP: Cell<Option<Step>> = const { Cell::new(None) };
}

pub(in crate::book) fn hit(step: Step) {
    TRACE.with_borrow_mut(|trace| {
        if let Some(list) = trace {
            list.push(step);
        }
    });
}

pub(in crate::book) fn boundary(step: Step) -> R<()> {
    hit(step);
    if STOP.get() == Some(step) {
        STOP.set(None);
        return Err(format!("E06/E07 interrupted at {step:?}"));
    }
    Ok(())
}

pub(in crate::book) fn observe<T>(
    stop: Option<Step>,
    run: impl FnOnce() -> R<T>,
) -> (R<T>, Vec<Step>) {
    assert!(TRACE.replace(Some(vec![])).is_none());
    STOP.set(stop);
    let result = run();
    let trace = TRACE.take().unwrap();
    assert_eq!(STOP.take(), None, "missed interruption in {trace:?}");
    (result, trace)
}

const QUIET: &[Step] = &[Flow, First, Clear, History, Previews, Capture, Dirty];
pub(in crate::book) const TEXT: &[Step] = &[
    Flow,
    First,
    Clear,
    History,
    Positions,
    Shared,
    Previews,
    Capture,
    Destinations,
    Paginate,
    Final,
    Fields,
    Dirty,
];

pub(in crate::book) fn unchanged(b: &mut Book, e: &Editor) -> R<()> {
    let before = b.work.live.document.clone();
    let pages = b.work.doc.pages.clone();
    let saved = b.changes.saved_pages.clone();
    let flags = (b.changes.dirty, b.changes.history_dirty);
    let parts = trial::parts(b, e)?;
    let (result, trace) = observe(None, || b.publish_reviewed(e));
    assert!(result?.is_empty());
    assert_eq!(trace, QUIET);
    let (result, trace) = observe(None, || b.publish(e));
    result?;
    assert_eq!(trace, QUIET);
    assert_eq!(before, b.work.live.document);
    assert!(pages == b.work.doc.pages && saved == b.changes.saved_pages);
    assert_eq!(flags, (b.changes.dirty, b.changes.history_dirty));
    assert!(parts == trial::parts(b, e)?);
    Ok(())
}

#[test]
fn e06_clean_active_parked_and_redo_only() -> R<()> {
    let cap = capture()?;
    for mode in ["active", "parked", "redo"] {
        let mut a = issue(&cap)?;
        let file = Trial::new()?;
        save(&mut a, &file.path())?;
        unchanged(a.book.as_mut().unwrap(), &a.editor)?;
        paragraph(&mut a)?;
        let draft = bytes(&mut a)?;
        let b = a.book.as_mut().unwrap();
        let story = b.active;
        let original = b.work.live.document.clone();
        let saved = b.changes.saved_pages.clone();
        let art = history(b)?;
        match mode {
            "parked" => b.focus(&mut a.editor, 1, 10)?,
            "redo" => a.editor.history(false)?,
            _ => {}
        }
        let (result, trace) = observe(None, || b.publish_reviewed(&a.editor));
        assert!(result?.is_empty());
        assert_eq!(trace, TEXT, "{mode}");
        assert_eq!(original == b.work.live.document, mode == "redo");
        assert!(b.changes.history_dirty && b.changes.dirty && b.changes.saved_pages == saved);
        assert_eq!(history(b)?, art);
        assert_eq!(b.work.paging.positions, b.heading_positions(&a.editor)?);
        unchanged(b, &a.editor)?;
        if mode == "redo" {
            a.editor.history(true)?;
            b.publish(&a.editor)?;
        }
        assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[story]))?, draft);
    }
    Ok(())
}

#[test]
fn e06_first_refusal_then_late_error_keeps_the_existing_partial_effect() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let file = Trial::new()?;
    save(&mut a, &file.path())?;
    let disk = ok(fs::read(file.path()))?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let doc = b.work.live.document.clone();
    let saved = b.changes.saved_pages.clone();
    let stamp = a.editor.draft_stamp();
    let selection = a.editor.locations();
    let slots = std::mem::take(&mut b.work.live.slots);
    let (result, trace) = observe(None, || b.publish(&a.editor));
    b.work.live.slots = slots;
    assert_eq!(result.unwrap_err(), "Page");
    assert_eq!(trace, [Flow, First, Record, Recorded]);
    assert!(b.retry_available() && !b.changes.dirty && !b.changes.history_dirty);
    assert_eq!(doc, b.work.live.document);
    let (result, trace) = observe(None, || b.publish(&a.editor));
    assert!(result.is_err() && trace.is_empty());
    let (result, trace) = observe(Some(Final), || b.retry_text(&a.editor));
    assert_eq!(result.unwrap_err(), "E06/E07 interrupted at Final");
    assert_eq!(trace, &TEXT[..TEXT.len() - 2]);
    assert_ne!(doc, b.work.live.document);
    assert!(b.retry_available() && b.changes.history_dirty && b.changes.dirty);
    assert_eq!(b.save_status(&a.editor).label(), "Edit pending");
    let (result, steps) = observe(None, || b.retry_edit(&mut a.editor));
    result?;
    assert_eq!(steps, [Final, Fields, Dirty]);
    assert!(saved == b.changes.saved_pages);
    assert!(a.editor.matches_draft(&stamp));
    assert_eq!(selection, a.editor.locations());
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[b.active]))?, text);
    assert!(disk == ok(fs::read(file.path()))?);
    Ok(())
}

#[test]
fn e06_gesture_defers_art_capture_until_release() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let pos = a.view.screen(230, 300);
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    b.select_art(Some(1));
    let old = b.work.doc.pages.clone();
    let before = history(b)?;
    assert!(b.on_page(&mut a.editor, a.view, (pos, (230, 300)))?);
    move_pointer(&mut a, (pos.0 + 13, pos.1))?;
    let b = a.book.as_mut().unwrap();
    assert!(b.gesture.is_some() && b.work.doc.pages != old);
    let (result, trace) = observe(None, || b.publish(&a.editor));
    result?;
    assert_eq!(trace, [Flow, First, Clear, History, Previews, Dirty]);
    assert_eq!(history(b)?, before);
    let (result, trace) = observe(None, || hold(&mut a, false));
    result?;
    // install_transform owns this history step. Neither publication
    // on release may capture the photograph a second time.
    assert_eq!(trace, [TEXT, QUIET].concat());
    let b = a.book.as_mut().unwrap();
    assert_eq!(history(b)?, [before[0] + 1, 0]);
    assert!(b.changes.history_dirty && b.changes.dirty && b.gesture.is_none());
    unchanged(b, &a.editor)
}

#[test]
fn e06_only_artwork_paginates_without_refreshing_text() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    let before = history(b)?;
    b.work.doc.pages[b.page].objects[1].rect[0] += 7;
    let (result, trace) = observe(None, || b.publish(&a.editor));
    result?;
    assert_eq!(
        trace,
        [
            Flow,
            First,
            Clear,
            History,
            Previews,
            Capture,
            Artwork,
            Destinations,
            Paginate,
            Final,
            Fields,
            Dirty
        ]
    );
    assert_eq!(history(b)?, [before[0] + 1, 0]);
    unchanged(b, &a.editor)
}
