//! CL15 controls. A drag is measured from the frame it started on and ends in one decision.
use super::*;

const GRIP: (i64, i64) = (384, 437);
const HOME: [i64; 4] = [48, 162, 384, 437];
const MOVED: [i64; 4] = [48, 162, 340, 460];

fn body(e: &Editor) -> [i64; 4] {
    bounds(&e.plan.frames()[1])
}

fn grab(e: &mut Editor) -> Result<View, String> {
    let v = View::fit((816, 560));
    assert_eq!(body(e), HOME);
    assert!(e.start_resize(v, GRIP)?);
    assert_eq!(e.active_frame(), Some(1));
    Ok(v)
}

#[test]
fn cl15_drag_measures_every_move_from_the_original() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    let v = grab(&mut e)?;
    e.preview_resize(v, (370, 440))?;
    assert_ne!(body(&e), HOME);
    assert_ne!(body(&e), MOVED);
    e.preview_resize(v, (340, 460))?;
    assert_eq!(body(&e), MOVED, "a second move must not add to the first");
    e.finish_resize(false)?;
    assert_eq!(body(&e), HOME);
    let v = grab(&mut e)?;
    e.preview_resize(v, (340, 460))?;
    assert_eq!(body(&e), MOVED, "one direct move reaches the same frame");
    e.finish_resize(false)?;
    assert_eq!(body(&e), HOME);
    assert!(e.undo.is_empty() && e.active_frame().is_none());
    Ok(())
}

#[test]
fn cl15_overlap_refusal_keeps_the_preview_and_commit_is_one_step() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    let (original, n) = (e.image()?, e.undo.len());
    let v = grab(&mut e)?;
    e.preview_resize(v, (340, 460))?;
    let refusal = e.preview_resize(v, (450, 460)).unwrap_err();
    assert!(refusal.contains("overlap"), "{refusal}");
    assert_eq!(body(&e), MOVED);
    assert!(e.resize_changed() && e.active_frame() == Some(1));
    assert_eq!(e.undo.len(), n);
    e.finish_resize(true)?;
    assert!(e.active_frame().is_none());
    assert_eq!((body(&e), e.undo.len()), (MOVED, n + 1));
    let resized = e.image()?;
    assert_ne!(resized, original);
    e.history(false)?;
    assert_eq!((body(&e), e.undo.len()), (HOME, n));
    assert_eq!(e.image()?, original);
    e.history(true)?;
    assert_eq!((body(&e), e.undo.len()), (MOVED, n + 1));
    assert_eq!(e.image()?, resized);
    Ok(())
}

#[test]
fn cl15_cancel_keeps_an_outstanding_redo() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.point((55, 175), false)?;
    e.edit(Command::Text("A"))?;
    let typed = e.image()?;
    e.history(false)?;
    let (undone, selection, n) = (e.image()?, e.range(), e.undo.len());
    assert_ne!(undone, typed);
    let v = grab(&mut e)?;
    e.preview_resize(v, (340, 460))?;
    assert_eq!(body(&e), MOVED);
    e.finish_resize(false)?;
    assert!(e.active_frame().is_none());
    assert_eq!((body(&e), e.undo.len()), (HOME, n));
    assert_eq!(e.range(), selection);
    assert_eq!(e.image()?, undone);
    e.history(true)?;
    assert_eq!(body(&e), HOME);
    assert_eq!(
        e.image()?,
        typed,
        "Cancel must leave the typed letter to Redo"
    );
    Ok(())
}

#[test]
fn cl15_commit_at_the_origin_records_nothing() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    let (original, selection, n) = (e.image()?, e.range(), e.undo.len());
    let v = grab(&mut e)?;
    e.preview_resize(v, (340, 460))?;
    assert!(e.resize_changed());
    e.preview_resize(v, GRIP)?;
    assert_eq!(body(&e), HOME);
    assert!(
        !e.resize_changed(),
        "a drag back on its origin has changed nothing"
    );
    e.finish_resize(true)?;
    assert!(e.active_frame().is_none());
    assert_eq!((body(&e), e.undo.len()), (HOME, n));
    assert_eq!(e.range(), selection);
    assert_eq!(e.image()?, original);
    let v = grab(&mut e)?;
    e.preview_resize(v, (340, 460))?;
    e.finish_resize(true)?;
    assert_eq!((body(&e), e.undo.len()), (MOVED, n + 1));
    Ok(())
}
