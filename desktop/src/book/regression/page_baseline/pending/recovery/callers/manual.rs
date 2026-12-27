//! Once Add has changed the publication, typing retry must never repeat it.
use super::*;
use crate::editing::interruption::{Point, failure};

#[test]
fn g2_interrupted_manual_add_is_not_pending_typing() -> R<()> {
    interrupted_add(Point::ManualPublish, "page command")
}

#[test]
fn g2_failed_visit_reports_one_completed_add() -> R<()> {
    interrupted_add(Point::BeforeVisit, "page was added")
}

fn interrupted_add(point: Point, message: &str) -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &file.path())?;
    paragraph(&mut a)?;
    let prior = view(&a);
    let stamp = a.editor.draft_stamp();
    let reason = failure(point, || a.page_action(Add));
    assert!(
        reason.contains(message) && reason.contains(&format!("{point:?}")),
        "{reason}"
    );
    assert_eq!(prior, view(&a));
    assert!(a.editor.matches_draft(&stamp));
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        b.work.doc.stories[b.active].paragraphs[0].text,
        "A paragraph before Add."
    );
    assert_eq!(
        b.work.total(),
        if point == Point::ManualPublish { 8 } else { 9 }
    );
    assert!(!b.retry_available() && !b.recovery_active());
    let order = orders(b);
    let steps = history(b)?;
    if point == Point::BeforeVisit {
        assert_eq!(steps, [1, 0]);
    } else {
        assert_eq!(steps, [0, 0]);
        assert!(!reason.contains("was added") && !reason.contains("trying again"));
    }
    let label = "Unsaved changes";
    assert_eq!(status(&a), label);
    assert!(b.pending_message().is_none());
    assert!(a.execute(Do::RetryEdit).is_err());
    let (result, trace) = observe(None, || a.retry_key_input(true, false));
    assert_eq!(result.unwrap_err(), "No pending edit to retry");
    assert!(trace.is_empty());
    a.retry_key_input(false, false)?;
    a.retry_key_input(true, true)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(status(&a), label);
    assert_eq!(orders(b), order);
    assert_eq!(history(b)?, steps);
    assert_eq!(prior, view(&a));
    Ok(())
}
