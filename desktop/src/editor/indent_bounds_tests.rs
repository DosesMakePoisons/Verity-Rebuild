//! Indent actions on paragraph values a loaded file can hold but ordinary editing cannot reach.
//! Document refuses a negative start indent but does not bound the first-line indent, and
//! layout needs only start + first >= 0. A file edited by hand can therefore load with a
//! first-line indent below -120, where the Left indent's lower bound passes its upper one.
//! Each case names the rule it proves (X4) and every failing value is named (X2).
use super::*;
mod cl14;
use crate::book::{ParagraphData, Room, Text};
use Format::*;
use std::panic::{AssertUnwindSafe, catch_unwind};
const TEXT: &str = "The harbour lamps came on one by one along the wall.";
// 608 wide leaves 308 for every line after the first at a start of 300; the first line
// starts at start + first = 0 and so has the whole frame.
const WIDE: [i64; 4] = [16, 100, 608, 400];
// Load one paragraph the way a saved file does: `restore` runs the same plan and
// `restore_paragraph` path as opening a publication, then checks the layout for overflow.
fn loaded(cap: &Capture, start: i64, first: i64) -> Result<Editor<'_>, String> {
    let t = Text {
        id: "story".into(),
        frames: vec![Room { id: "body".into(), page: 0, rect: WIDE, anchor: None }],
        paragraphs: vec![ParagraphData {
            rules: None,
            serial: 0,
            origins: vec![],
            text: TEXT.into(),
            // Composition, alignment, size, leading, start, end, first, before, after.
            style: [0, 0, 19, 25, start, 0, first, 0, 0],
            runs: vec![(TEXT.len(), 0, 0, 0, 0, 0)],
            heights: vec![],
            advance: vec![],
        }],
    };
    Editor::restore(cap, &t)
}
// A panic becomes a named failure so one crossing value does not hide the others.
fn run(e: &mut Editor<'_>, change: Format) -> Result<Result<(), String>, String> {
    catch_unwind(AssertUnwindSafe(|| e.format(change))).map_err(|cause| {
        let text = cause.downcast_ref::<&str>().map(|s| (*s).to_string());
        let text = text.or_else(|| cause.downcast_ref::<String>().cloned());
        format!("panicked: {}", text.unwrap_or_default())
    })
}
fn indents(e: &Editor<'_>) -> Result<(i64, i64), String> {
    let (_, f) = e.state()?;
    let count = |v: Option<Length>| v.unwrap_or(Length::ZERO).count();
    Ok((count(f.start), count(f.first)))
}
// 0 and -12 sit under the Left indent's range, 12 and 120 inside it, and 121
// and 300 above it. 300 is also the stored start, so even "no change" must be refused.
const TYPED: [i64; 6] = [0, 12, 120, 121, 300, -12];
/// R10: where the stored first-line indent puts the Left indent's lower bound above its
/// upper bound of 120, typing any value is refused through `format`'s `Err`, the
/// paragraph's style is unchanged and no undo step is recorded. On HEAD each value panics
/// in `i64::clamp` and loses unsaved work.
#[test]
fn left_indent_refused_when_stored_first_line_crosses_its_bound() -> Result<(), String> {
    let cap = crate::capture()?;
    // 300/-300 is the hand-edited file of the report; 121/-121 is the first crossing.
    let states = [(300, -300), (121, -121)];
    let mut failures = vec![];
    for ((start, first), v) in states.into_iter().flat_map(|s| TYPED.map(|v| (s, v))) {
        let label = format!("Left({v}) on start {start}, first {first}");
        let mut e = loaded(&cap, start, first)?;
        let before = e.state()?.1;
        match run(&mut e, Left(v)) {
            Err(panic) => failures.push(format!("{label}: {panic}")),
            Ok(Ok(())) => failures.push(format!("{label}: accepted, not refused")),
            Ok(Err(_)) => {}
        }
        if e.state()?.1 != before {
            failures.push(format!("{label}: style changed to {:?}", e.state()?.1));
        }
        if !e.undo.is_empty() {
            failures.push(format!("{label}: recorded an undo step"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    Ok(())
}
/// R10, neighbour: on the crossing state the other indent and spacing actions keep their
/// HEAD results, so the author can still repair the paragraph with the First indent.
#[test]
fn other_actions_unchanged_on_crossing_state() -> Result<(), String> {
    let cap = crate::capture()?;
    let cases = [
        (First(0), (300, 0)),
        (First(-12), (300, -12)),
        (First(-400), (300, -300)),
        (First(200), (300, 120)),
        (Right(8), (300, -300)),
        (Before(4), (300, -300)),
        (IndentStep(false), (300, -252)),
        (IndentStep(true), (300, -300)),
    ];
    let mut failures = vec![];
    for (change, expected) in cases {
        let mut e = loaded(&cap, 300, -300)?;
        match run(&mut e, change) {
            Err(panic) => failures.push(format!("{change:?}: {panic}")),
            Ok(Err(why)) => failures.push(format!("{change:?}: refused: {why}")),
            Ok(Ok(())) if indents(&e)? != expected => {
                failures.push(format!("{change:?}: gave {:?}, not {expected:?}", indents(&e)?));
            }
            Ok(Ok(())) => {}
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    Ok(())
}
/// R10, neighbour: where the bounds meet but do not cross the Left indent behaves as on
/// HEAD. At start 120 and first -120 both bounds are 120, so every typed value gives 120.
/// Ordinary stored values clamp into [max(-first, 0), 120] as before.
#[test]
fn left_indent_unchanged_where_bounds_do_not_cross() -> Result<(), String> {
    let cap = crate::capture()?;
    let cases = [
        ((120, -120), 0, (120, -120)),
        ((120, -120), 12, (120, -120)),
        ((120, -120), 120, (120, -120)),
        ((120, -120), 121, (120, -120)),
        ((120, -120), -12, (120, -120)),
        ((0, 0), 12, (12, 0)),
        ((0, 0), 121, (120, 0)),
        ((0, 0), -5, (0, 0)),
        ((30, -20), 0, (20, -20)),
        ((30, -20), 64, (64, -20)),
        ((300, 0), 12, (12, 0)),
    ];
    let mut failures = vec![];
    for ((start, first), v, expected) in cases {
        let label = format!("Left({v}) on start {start}, first {first}");
        let mut e = loaded(&cap, start, first)?;
        match run(&mut e, Left(v)) {
            Err(panic) => failures.push(format!("{label}: {panic}")),
            Ok(Err(why)) => failures.push(format!("{label}: refused: {why}")),
            Ok(Ok(())) if indents(&e)? != expected => {
                failures.push(format!("{label}: gave {:?}, not {expected:?}", indents(&e)?));
            }
            Ok(Ok(())) => {}
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    Ok(())
}
