//! Input across the same synthetic page used by the drawing cases.
//! Used by: regression tests and processor proofs.
use super::{
    Capture, Check, Error, NonZeroU32, P, Path, Span, StandIn, camera, frames, id, len, ok,
    prepared,
};
use verity_window::{Command, InputError, Interaction, Key, Overflow};
fn capture() -> Result<Capture, String> {
    ok(Capture::open(Path::new(
        "../door/tests/fixtures/shared.bin",
    )))
}
#[test]
fn camera_edges_and_exact_anchor() -> Check {
    let base = camera();
    assert_eq!(base.locate((12, 0)), Err(Error::Size));
    assert_eq!(base.locate((0, 18)), Err(Error::Size));
    assert_eq!(base.locate((13, 19)), Err(Error::Size));
    let moved = ok(base.pan((-30, 40)))?;
    let pin = (11, 17);
    let at = ok(moved.locate(pin))?;
    assert_eq!((at.x, at.y), (len(-19)?, len(57)?));
    let zoom = ok(moved.zoom(pin, NonZeroU32::new(3).ok_or("scale")?))?;
    assert_eq!(ok(zoom.locate(pin))?, at);
    assert_eq!(ok(zoom.zoom(pin, base.step))?.origin, moved.origin);
    assert_eq!(zoom.pan((i64::MAX, 0)).err(), Some(Error::Range));
    assert_eq!(zoom.pan((0, i64::MIN)).err(), Some(Error::Range));
    Ok(())
}

#[test]
fn long_proof_f8_pointer_drag_and_keyboard_select_the_same_pixels() -> Check {
    let cap = capture()?;
    let story = prepared(&cap, "abcd")?;
    let plan = frames(18)?;
    let mut ui = ok(Interaction::new(&story, &plan, &StandIn))?;
    let page = id(4)?;
    let view = camera();
    for (y, expected) in [(0, 0), (8, 0), (9, 1), (10, 1), (17, 1)] {
        let hit = ok(ui.targets(&view, page, (6, y)))?
            .first()
            .and_then(|t| t.caret)
            .ok_or("strip")?;
        assert_eq!(hit.line, expected);
    }
    let target = ok(ui.targets(&view, page, (6, 17)))?
        .first()
        .and_then(|t| t.caret)
        .ok_or("hit")?;
    assert_eq!(target.source, P(0, 3));
    assert!(ok(ui.targets(&view, id(9)?, (6, 17)))?.is_empty());
    assert_eq!(
        ui.targets(&view, page, (12, 0)),
        Err(InputError::View(Error::Size))
    );
    let start = ui.focus();
    ok(ui.point(target, false))?;
    ok(ui.point(start, true))?;
    assert_eq!(ui.span(), Span(P(0, 3), P(0, 0)));
    assert_eq!(ok(ui.fragments())?, [["abc"]]);
    let drag = ok(ui.draw(&view, page))?;
    ok(ui.point(target, false))?;
    for _ in 0..4 {
        assert!(ok(ui.press(Key::Previous, true))?);
    }
    assert_eq!(ok(ui.draw(&view, page))?, drag);
    assert!(!ok(ui.press(Key::Previous, false))?);
    let mut bad = start;
    bad.page = id(9)?;
    assert_eq!(ui.point(bad, false), Err(InputError::View(Error::Cursor)));
    assert_eq!(ui.span(), Span(P(0, 3), P(0, 0)));
    Ok(())
}

#[test]
fn vertical_goal_survives_short_lines() -> Check {
    let cap = capture()?;
    let story = prepared(&cap, "abcd|e")?;
    let plan = frames(27)?;
    let mut ui = ok(Interaction::new(&story, &plan, &StandIn))?;
    assert!(ok(ui.press(Key::End, false))?);
    assert!(ok(ui.press(Key::Down, false))?);
    let last = ui.focus();
    assert_eq!(last.source, P(0, 4));
    assert!(ok(ui.press(Key::Down, true))?);
    assert_eq!(ui.focus().source, P(1, 1));
    assert_eq!(ok(ui.fragments())?, [["", "e"]]);
    assert!(!ok(ui.press(Key::Down, false))?);
    assert!(ok(ui.press(Key::Up, true))?);
    assert_eq!(ui.focus(), last);
    assert!(ok(ui.press(Key::Home, false))?);
    assert_eq!(ui.span(), Span(P(0, 2), P(0, 2)));
    assert!(ok(ui.press(Key::Up, false))?);
    assert_eq!(ui.focus().source, P(0, 0));
    Ok(())
}

#[test]
fn hidden_suffix_requires_a_deliberate_choice() -> Check {
    let cap = capture()?;
    let mut story = prepared(&cap, "abcd")?;
    let plan = frames(18)?;
    let ui = ok(Interaction::new(&story, &plan, &StandIn))?;
    let make = || ok(ui.review(Command::Text("X")))?.ok_or_else(|| "edit".to_string());
    let trial = make()?;
    assert_eq!(trial.insertion(), P(0, 1));
    assert_eq!(trial.remainder(), Some(P(0, 4)));
    assert_eq!(
        trial.finish(Overflow::RequireFit).err(),
        Some(InputError::Overset(P(0, 4)))
    );
    let accept = ok(make()?.finish(Overflow::KeepText))?;
    let stale = ok(make()?.finish(Overflow::KeepText))?;
    assert!(ok(story.accept(accept))?);
    assert_eq!(
        ok(ok(story.read(&story.stamp()))?.paragraph(0))?.text(),
        "Xabcd"
    );
    assert!(ok(story.undo(&story.stamp()))?);
    assert!(story.accept(stale).is_err());
    assert!(ok(story.redo(&story.stamp()))?);
    Ok(())
}

#[test]
fn delete_crosses_wrap_without_splitting_measured_groups() -> Check {
    let cap = capture()?;
    let story = prepared(&cap, "fia\u{301}b")?;
    let plan = frames(18)?;
    let mut ui = ok(Interaction::new(&story, &plan, &StandIn))?;
    assert!(ok(ui.review(Command::Backspace))?.is_none());
    assert!(ok(ui.press(Key::End, false))?);
    assert_eq!(ui.focus().source, P(0, 2));
    let delete = ok(ui.review(Command::Delete))?.ok_or("delete")?;
    assert_eq!(ok(delete.proposed().paragraph(0))?.text(), "fib");
    assert!(ok(ui.press(Key::Next, false))?);
    assert_eq!(ui.focus().source, P(0, 2));
    let back = ok(ui.review(Command::Backspace))?.ok_or("back")?;
    assert_eq!(ok(back.proposed().paragraph(0))?.text(), "a\u{301}b");
    assert_eq!(back.insertion(), P(0, 0));
    assert!(ok(ui.press(Key::End, false))?);
    assert!(ok(ui.review(Command::Delete))?.is_none());
    assert!(ok(ui.press(Key::Home, true))?);
    let range = ok(ui.review(Command::Backspace))?.ok_or("range")?;
    assert_eq!(ok(range.proposed().paragraph(0))?.text(), "fi");
    Ok(())
}

#[test]
fn long_proof_f8_review_accept_undo_and_redo_reproduce_pixels() -> Check {
    let cap = capture()?;
    let mut story = prepared(&cap, "abcd")?;
    let plan = frames(18)?;
    let mut ui = ok(Interaction::new(&story, &plan, &StandIn))?;
    let view = camera();
    let page = id(4)?;
    let render = |layout: &super::Placed<'_>| {
        view.draw(layout, page, super::Marks::default())
            .map_err(InputError::View)
    };
    let original = ok(render(ui.layout()))?;
    assert!(ok(ui.press(Key::End, false))?);
    assert!(ok(ui.press(Key::Home, true))?);
    let (review, pixels) = ok(ui.review_with(Command::Text("XY"), render))?.ok_or("edit")?;
    assert_ne!(original, pixels);
    assert_eq!(review.remainder(), None);
    assert_eq!(ok(review.proposed().paragraph(0))?.text(), "XYcd");
    assert_eq!(ok(render(ui.layout()))?, original);
    let accepted = ok(review.finish(Overflow::RequireFit))?;
    assert!(ok(story.accept(accepted))?);
    let draw = |s: &verity_door::story::Story<'_>| {
        let ui = ok(Interaction::new(s, &plan, &StandIn))?;
        ok(render(ui.layout()))
    };
    assert_eq!(draw(&story)?, pixels);
    assert!(ok(story.undo(&story.stamp()))?);
    assert_eq!(draw(&story)?, original);
    assert!(ok(story.redo(&story.stamp()))?);
    assert_eq!(draw(&story)?, pixels);
    Ok(())
}

#[test]
fn replace_with_break_and_join_are_atomic() -> Check {
    let cap = capture()?;
    let mut story = prepared(&cap, "abcd")?;
    let plan = frames(18)?;
    let mut ui = ok(Interaction::new(&story, &plan, &StandIn))?;
    assert!(ok(ui.press(Key::Next, false))?);
    assert!(ok(ui.press(Key::End, true))?);
    let split = ok(ui.review(Command::Break))?.ok_or("split")?;
    assert_eq!(split.insertion(), P(1, 0));
    assert_eq!(ok(split.proposed().paragraph(0))?.text(), "a");
    assert_eq!(ok(split.proposed().paragraph(1))?.text(), "cd");
    assert!(ok(story.accept(ok(split.finish(Overflow::RequireFit))?))?);
    let mut ui = ok(Interaction::new(&story, &plan, &StandIn))?;
    assert!(ok(ui.press(Key::End, false))?);
    let joined = ok(ui.review(Command::Delete))?.ok_or("join")?;
    assert_eq!(joined.proposed().paragraphs().len(), 1);
    assert_eq!(ok(joined.proposed().paragraph(0))?.text(), "acd");
    assert!(matches!(
        ui.review(Command::Text("\n")),
        Err(InputError::Story(_))
    ));
    assert!(matches!(
        ui.review(Command::Text("\u{2603}")),
        Err(InputError::Place(_))
    ));
    assert_eq!(ui.layout().rows().len(), 2);
    Ok(())
}
