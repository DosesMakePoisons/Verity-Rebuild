//! One shot between whole operations in the original acceptance sequence.
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Point {
    BeforeAccept,
    BeforeHosts,
    BeforeHistory,
    Remeasure,
    RestoreDraft,
    InstalledDraft,
    Release,
    AfterFlow,
    AfterFirst,
    BeforeSplit,
    ConfirmBatch,
    Positions,
    Shared,
    Drain,
    Capture,
    Destinations,
    Paginate,
    Fields,
    Dirty,
    Review,
    BeforeVisit,
    VisitLookup,
    VisitFrames,
    VisitSync,
    VisitPresented,
    ManualPublish,
    ReplayOrder,
    ReplayFrame,
    ReplaySync,
}
thread_local! {
    static STOP: Cell<Option<Point>> = const { Cell::new(None) };
}
pub(crate) fn at(point: Point) -> Result<(), String> {
    if STOP.get() == Some(point) {
        STOP.set(None);
        return Err(format!("Test stop at {point:?}"));
    }
    Ok(())
}
pub(crate) fn stop<T>(point: Point, run: impl FnOnce() -> Result<T, String>) {
    assert_eq!(failure(point, run), format!("Test stop at {point:?}"));
}
pub(crate) fn failure<T>(point: Point, run: impl FnOnce() -> Result<T, String>) -> String {
    assert!(STOP.replace(Some(point)).is_none());
    let result = run();
    assert_eq!(STOP.take(), None, "missed {point:?}");
    result.err().expect("Expected an interruption")
}

pub(crate) fn refuse_release<T>(run: impl FnOnce() -> Result<T, String>) {
    assert!(STOP.replace(Some(Point::Release)).is_none());
    let result = run();
    assert_eq!(STOP.take(), None, "missed linked release");
    assert_eq!(result.err().as_deref(), Some("This frame is still in use"));
}
