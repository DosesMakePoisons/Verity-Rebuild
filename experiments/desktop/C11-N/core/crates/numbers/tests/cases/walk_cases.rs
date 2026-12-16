//! Named cases for the walks of Chi 13 that never fall back (brief 3.7; guide N7, decisions
//! 9 and 21), each followed by hand by the rule of Chi 12 with the public operations, and the
//! level-by-level answers the brief gives as controls. Each walk is checked whole: every
//! refusal by its name, and every rounding's result, loss and cause, in order. The walks that
//! fall back are in `fallback_cases.rs`. Task list group K-Chi13.

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::{self, ParentGrid};
use verity_numbers::rounding::Direction::Nearest;
use verity_numbers::rounding::Rounded;
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::support::{Lost, lost_of, published_name, rounding};
use super::{expect, finish};

/// One thing a walk met: a refusal with its name, a step that was meant to be refused and
/// fitted, or a rounding's result, loss and cause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Event {
    Refused(Refusal, &'static str),
    Fitted,
    Rounded(i64, Lost, Cause),
}

/// What a walk expects of a refusal: the refusal, with the name the brief gives it.
pub(crate) fn refusal(refusal: Refusal) -> Event {
    Event::Refused(refusal, published_name(refusal))
}

/// What a walk expects of a rounding.
pub(crate) fn rounded(count: i64, (top, bottom): (i128, i128), cause: Cause) -> Event {
    Event::Rounded(count, Lost::Exact(top, bottom), cause)
}

/// Everything a walk met, in order.
#[derive(Debug, Default)]
pub(crate) struct Trace {
    pub(crate) events: Vec<Event>,
}

impl Trace {
    /// A step that must fit: its value, or the refusal noted and the walk stopped.
    pub(crate) fn fits<T>(&mut self, got: Result<T, Refusal>) -> Option<T> {
        got.map_err(|refused| self.events.push(Event::Refused(refused, refused.name())))
            .ok()
    }

    /// A step that must be refused: the refusal noted, or `Fitted` if it was not.
    pub(crate) fn fails<T>(&mut self, got: Result<T, Refusal>) {
        let event = match got.err() {
            None => Event::Fitted,
            Some(refused) => Event::Refused(refused, refused.name()),
        };
        self.events.push(event);
    }

    /// A rounding: its result, loss and cause noted, and its result handed on.
    pub(crate) fn rounded<T: Copy>(
        &mut self,
        got: Result<Rounded<T>, Refusal>,
        count: fn(T) -> i64,
    ) -> Option<T> {
        let done = self.fits(got)?;
        let result = done.result();
        self.events.push(Event::Rounded(
            count(result),
            lost_of(done.lost()),
            done.cause(),
        ));
        Some(result)
    }
}

/// A walk followed by hand: `None` where a step it needed was refused.
pub(crate) type Walk = fn(&mut Trace) -> Option<()>;

/// Runs every walk and checks what it met, whole and in order, and that it finished.
pub(crate) fn check_walks(cases: &[(&str, Walk, Vec<Event>)]) {
    let mut failures = Vec::new();
    for (case, walk, want) in cases {
        let mut trace = Trace::default();
        let finished = walk(&mut trace).is_some();
        expect(
            &mut failures,
            case,
            &(trace.events, finished),
            &(want.clone(), true),
        );
    }
    finish(&failures);
}

/// `count` child steps, made unrounded.
fn start(trace: &mut Trace, count: i64) -> Option<UnroundedChildSteps> {
    Some(UnroundedChildSteps::new(
        trace.fits(ChildSteps::new(count))?,
    ))
}

/// A ratio a walk needs.
pub(crate) fn ratio(trace: &mut Trace, top: i64, bottom: i64) -> Option<Ratio> {
    trace.fits(Ratio::new(top, bottom))
}

/// Two levels: `count` child steps times `first` onto a child grid, that level's origin
/// `middle` added, then times `top` to units, rounded nearest with the top origin `origin`.
fn two_to_units(
    trace: &mut Trace,
    count: i64,
    (first, top): ((i64, i64), (i64, i64)),
    (middle, origin): (i64, i64),
) -> Option<()> {
    let first = ratio(trace, first.0, first.1)?;
    let top = ratio(trace, top.0, top.1)?;
    let local = start(trace, count)?;
    let local = trace.fits(local.scale(first))?;
    let middle = trace.fits(ChildSteps::new(middle))?;
    let added = trace.fits(local.plus(middle))?;
    let local = trace.fits(added.scale_to_length(top))?;
    let origin = trace.fits(Length::new(origin))?;
    trace.rounded(
        local.round(origin, rounding(Nearest, ParentGrid)),
        Length::count,
    )?;
    Some(())
}

/// Two levels on the child grid, rounded nearest with the top origin `origin`.
fn two_on_child(
    trace: &mut Trace,
    count: i64,
    (first, top): ((i64, i64), (i64, i64)),
    (middle, origin): (i64, i64),
) -> Option<()> {
    let first = ratio(trace, first.0, first.1)?;
    let top = ratio(trace, top.0, top.1)?;
    let local = start(trace, count)?;
    let local = trace.fits(local.scale(first))?;
    let middle = trace.fits(ChildSteps::new(middle))?;
    let added = trace.fits(local.plus(middle))?;
    let local = trace.fits(added.scale(top))?;
    let origin = trace.fits(ChildSteps::new(origin))?;
    trace.rounded(
        local.round(origin, rounding(Nearest, ParentGrid)),
        ChildSteps::count,
    )?;
    Some(())
}

/// The same two levels to units, level by level by Chi 6: the way decision 9 ruled out.
fn level_by_level(
    trace: &mut Trace,
    count: i64,
    (first, top): ((i64, i64), (i64, i64)),
    middle: i64,
) -> Option<()> {
    let how = rounding(Nearest, ParentGrid);
    let first = ratio(trace, first.0, first.1)?;
    let top = ratio(trace, top.0, top.1)?;
    let steps = trace.fits(ChildSteps::new(count))?;
    let steps = trace.rounded(steps.scale(first, how), ChildSteps::count)?;
    let middle = trace.fits(ChildSteps::new(middle))?;
    let steps = trace.fits(steps.plus(middle))?;
    trace.rounded(steps.scale_to_length(top, how), Length::count)?;
    Some(())
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn walk_cases() {
    let pg = ParentGrid;
    let cases: Vec<(&str, Walk, Vec<Event>)> = vec![
        (
            "N7 Chi 13 the second opinion's case: 1 child step, 1/2, then 4,000/1 to units, is 2, nothing lost",
            |trace| two_to_units(trace, 1, ((1, 2), (4_000, 1)), (0, 0)),
            vec![rounded(2, (0, 1), pg)],
        ),
        (
            "N7 Chi 13 the second opinion's case level by level: 1, lost +1/2, then 4",
            |trace| level_by_level(trace, 1, ((1, 2), (4_000, 1)), 0),
            vec![rounded(1, (1, 2), pg), rounded(4, (0, 1), pg)],
        ),
        (
            "N7 Chi 13 a third: 1,499 child steps, 1/3, then 1/1 to units, is 0, lost -1,499/3,000",
            |trace| two_to_units(trace, 1_499, ((1, 3), (1, 1)), (0, 0)),
            vec![rounded(0, (-1_499, 3_000), pg)],
        ),
        (
            "N7 Chi 13 a third level by level: 500, lost +1/3, then 1, lost +1/2",
            |trace| level_by_level(trace, 1_499, ((1, 3), (1, 1)), 0),
            vec![rounded(500, (1, 3), pg), rounded(1, (1, 2), pg)],
        ),
        (
            "N7 Chi 13 a third's mirror, -1/3: 0, lost +1,499/3,000",
            |trace| two_to_units(trace, 1_499, ((-1, 3), (1, 1)), (0, 0)),
            vec![rounded(0, (1_499, 3_000), pg)],
        ),
        (
            "N7 Chi 13 a third's mirror level by level: -500, then -1",
            |trace| level_by_level(trace, 1_499, ((-1, 3), (1, 1)), 0),
            vec![rounded(-500, (-1, 3), pg), rounded(-1, (-1, 2), pg)],
        ),
        (
            "N7 Chi 13 origins: 7, 1/3, origin 5, then 5/4 to units, top origin -12: -12, lost -11/1,200",
            |trace| two_to_units(trace, 7, ((1, 3), (5, 4)), (5, -12)),
            vec![rounded(-12, (-11, 1_200), pg)],
        ),
        (
            "N7 Chi 13 a half across an origin: -1, 1/2, origin 1, then 1/1 on the child grid: 1, lost +1/2",
            |trace| two_on_child(trace, -1, ((1, 2), (1, 1)), (1, 0)),
            vec![rounded(1, (1, 2), pg)],
        ),
        (
            "N7 Chi 13 a half across an origin level by level: -1, lost -1/2, and the place is 0",
            half_level_by_level,
            vec![rounded(-1, (-1, 2), pg), rounded(0, (0, 1), pg)],
        ),
        (
            "N7 Chi 13 a half at a top level: -500 child steps, 1/1 to units, top origin 1: the place is 0, lost -1/2",
            top_half,
            vec![rounded(0, (-1, 2), pg)],
        ),
        (
            "N7 Chi 13 nothing to do: 123,456, 1/1 and 1/1 on the child grid, is 123,456, nothing lost",
            |trace| two_on_child(trace, 123_456, ((1, 1), (1, 1)), (0, 0)),
            vec![rounded(123_456, (0, 1), pg)],
        ),
    ];
    check_walks(&cases);
}

/// A half across an origin, level by level: -1 times 1/2 rounds to -1, plus the origin 1 is
/// 0, and 0 times 1/1 is 0.
fn half_level_by_level(trace: &mut Trace) -> Option<()> {
    let how = rounding(Nearest, ParentGrid);
    let half = ratio(trace, 1, 2)?;
    let whole = ratio(trace, 1, 1)?;
    let steps = trace.fits(ChildSteps::new(-1))?;
    let steps = trace.rounded(steps.scale(half, how), ChildSteps::count)?;
    let origin = trace.fits(ChildSteps::new(1))?;
    let steps = trace.fits(steps.plus(origin))?;
    trace.rounded(steps.scale(whole, how), ChildSteps::count)?;
    Some(())
}

/// A half at a top level, where the origin comes after: -500 child steps to units is the
/// local distance -1/2, which rounds to -1; with the origin 1 the place is 0.
fn top_half(trace: &mut Trace) -> Option<()> {
    let whole = ratio(trace, 1, 1)?;
    let local = start(trace, -500)?;
    let local = trace.fits(local.scale_to_length(whole))?;
    let origin = trace.fits(Length::new(1))?;
    trace.rounded(
        local.round(origin, rounding(Nearest, ParentGrid)),
        Length::count,
    )?;
    Some(())
}

/// The largest length as an unrounded count, for the case "a local distance past the range".
pub(crate) fn largest(trace: &mut Trace) -> Option<UnroundedLength> {
    Some(UnroundedLength::new(
        trace.fits(Length::new(super::support::LIMIT))?,
    ))
}
