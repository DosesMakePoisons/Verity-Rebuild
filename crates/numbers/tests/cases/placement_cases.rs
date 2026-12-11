//! The 13,000 check, as far as Numbers alone can take it (brief section 6; guide N7, N6, L20,
//! L35, X12). A child of 5,689,600,000 by 2,641,600,000 child steps (112 by 52 points) holds
//! 65 fixed-seed positions; it is placed 200 times, each with a fixed-seed origin within
//! 1,000,000,000,000 units, the kinds taking turns. Every place and every loss is checked
//! against the case writer's own whole-number division, with no use of the part's rounding.
//! Task list group K-13000.

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::length::Length;
use verity_numbers::quarter_turn::QuarterTurns;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::ParentGrid;
use verity_numbers::rounding::Direction::Nearest;
use verity_numbers::rounding::Rounding;
use verity_numbers::unrounded::UnroundedChildSteps;

use super::exact::divide;
use super::seeded::Seeded;
use super::support::{Lost, lost_of, rounding};
use super::{expect, finish};

/// The child's width and height in child steps: 112 by 52 points.
const WIDE: i64 = 5_689_600_000;
const TALL: i64 = 2_641_600_000;
/// How far an origin may lie from zero: in units at the top, in child steps in the middle.
const REACH: i64 = 1_000_000_000_000;
/// The one-level kinds, taking turns: natural size, widened, and one quarter turn.
const ONE_LEVEL: [((i64, i64), bool); 3] = [((1, 1), false), ((5, 4), false), ((1, 1), true)];
/// The two-level top ratios, taking turns, with no turn.
const TOP_RATIOS: [(i64, i64); 3] = [(125, 1), (5, 4), (1, 1)];
/// How many coordinates each control differs in, kind by kind, worked by the case writer
/// apart from the part with the same seeds (`docs/plans/NUMBERS_CASES_NOTES.md`). The brief
/// asks for the two-level count to be logged; the tests may not print, so it is written here.
const ONE_LEVEL_CONTROL: [usize; 3] = [0, 2_613, 0];
const TWO_LEVEL_CONTROL: [usize; 3] = [368, 2, 5];

/// One placement: its origin on the top grid, in units, and the middle origin of the
/// two-level run, in child steps, for each coordinate.
struct Placement {
    origin: (i64, i64),
    middle: (i64, i64),
}

/// A place in units and its loss, from the part or from the case writer's own working.
type Place = Option<(i64, Lost)>;

/// One position placed once: for each coordinate the part's place, the case writer's and the
/// control's; then the two places turned after the rounding.
type Placed = ([(Place, Place, i64); 2], (i64, i64));

/// The 65 positions and the 200 placements, from fixed seeds (X12).
fn fixture() -> (Vec<(i64, i64)>, Vec<Placement>) {
    let mut points = Seeded::new(0x0031_3330_3030);
    let positions = (0..65)
        .map(|_| (points.within(0, WIDE), points.within(0, TALL)))
        .collect();
    let mut origins = Seeded::new(0x004F_7269_6769_6E73);
    let mut middles = Seeded::new(0x004D_6964_646C_6573);
    let placements = (0..200)
        .map(|_| {
            let origin = (origins.within(-REACH, REACH), origins.within(-REACH, REACH));
            let middle = (middles.within(-REACH, REACH), middles.within(-REACH, REACH));
            Placement { origin, middle }
        })
        .collect();
    (positions, placements)
}

/// The rounding every place in the check uses.
fn near() -> Rounding {
    rounding(Nearest, ParentGrid)
}

/// The case writer's own place: `top`/`bottom` units rounded nearest, plus `origin`.
fn worked(top: i128, bottom: i128, origin: i64) -> Place {
    let (whole, lost) = divide(top, bottom, Nearest)?;
    Some((
        i64::try_from(whole.checked_add(i128::from(origin))?).ok()?,
        lost,
    ))
}

/// One coordinate, one level: to units by Chi 6 and its origin added by Len 3; and the
/// control, rounded to units first, then scaled, then the origin added.
fn one_level(count: ChildSteps, ratio: Ratio, origin: i64) -> Result<((i64, Lost), i64), Refusal> {
    let local = count.scale_to_length(ratio, near())?;
    let place = (
        local.result().plus(Length::new(origin)?)?.count(),
        lost_of(local.lost()),
    );
    let first = count
        .to_length(near())?
        .result()
        .scale(ratio, near())?
        .result();
    Ok((place, first.plus(Length::new(origin)?)?.count()))
}

/// One placement of one position, one level, turned first when the kind turns (Ang 6).
fn place_once(
    position: (i64, i64),
    (ratio, turn): ((i64, i64), bool),
    origin: (i64, i64),
) -> Result<Placed, Refusal> {
    let (first, second) = (ChildSteps::new(position.0)?, ChildSteps::new(position.1)?);
    let turned = QuarterTurns::One.turn_child_steps(first, second);
    let (first, second) = if turn { turned } else { (first, second) };
    let by_hand = if turn {
        (position.1.checked_neg().unwrap_or(0), position.0)
    } else {
        position
    };
    let scale = Ratio::new(ratio.0, ratio.1)?;
    let bottom = i128::from(ratio.1).saturating_mul(1_000);
    let mut rows = [(None, None, 0); 2];
    let inputs = [(first, by_hand.0, origin.0), (second, by_hand.1, origin.1)];
    for (row, (count, by_hand, origin)) in rows.iter_mut().zip(inputs) {
        let (place, control) = one_level(count, scale, origin)?;
        let top = i128::from(by_hand).saturating_mul(i128::from(ratio.0));
        *row = (Some(place), worked(top, bottom, origin), control);
    }
    let first = ChildSteps::new(position.0)?.to_length(near())?.result();
    let second = ChildSteps::new(position.1)?.to_length(near())?.result();
    let (first, second) = QuarterTurns::One.turn_lengths(first, second);
    let first = first.plus(Length::new(origin.0)?)?.count();
    Ok((rows, (first, second.plus(Length::new(origin.1)?)?.count())))
}

/// One coordinate, two levels by Chi 12: times 1/3 onto a second child grid, the middle
/// origin added, then to units by the top ratio, rounded once with the top origin.
fn two_levels(
    count: i64,
    (middle, origin): (i64, i64),
    top: Ratio,
) -> Result<(i64, Lost), Refusal> {
    let local = UnroundedChildSteps::new(ChildSteps::new(count)?).scale(Ratio::new(1, 3)?)?;
    let local = local.plus(ChildSteps::new(middle)?)?.scale_to_length(top)?;
    let place = local.round(Length::new(origin)?, near())?;
    Ok((place.result().count(), lost_of(place.lost())))
}

/// The same coordinate level by level, by Chi 6 twice: the control.
fn two_levels_one_by_one(
    count: i64,
    (middle, origin): (i64, i64),
    top: Ratio,
) -> Result<i64, Refusal> {
    let steps = ChildSteps::new(count)?
        .scale(Ratio::new(1, 3)?, near())?
        .result();
    let units = steps
        .plus(ChildSteps::new(middle)?)?
        .scale_to_length(top, near())?
        .result();
    Ok(units.plus(Length::new(origin)?)?.count())
}

/// The case writer's own two-level place: (count + 3 x middle) x top, over 3 x bottom x 1,000.
fn two_levels_worked(count: i64, (middle, origin): (i64, i64), (top, bottom): (i64, i64)) -> Place {
    let local = i128::from(middle)
        .checked_mul(3)?
        .checked_add(i128::from(count))?;
    worked(
        local.checked_mul(i128::from(top))?,
        i128::from(bottom).checked_mul(3_000)?,
        origin,
    )
}

/// What the check found: places that differ from the case writer's, how many coordinates
/// each kind's control differs in, and how many places turned after the rounding differ.
#[derive(Default)]
struct Tally {
    differ: Vec<String>,
    control: [usize; 3],
    turned: usize,
}

impl Tally {
    /// Adds one to the control's count for `kind`.
    fn control_differs(&mut self, kind: usize) {
        if let Some(count) = self.control.get_mut(kind) {
            *count = count.saturating_add(1);
        }
    }

    /// Notes one coordinate: whether the part's place and loss differ from the case writer's,
    /// and whether the control's place differs from the part's.
    fn note(
        &mut self,
        label: &str,
        kind: usize,
        (part, worked, control): (Place, Place, Option<i64>),
    ) {
        if part != worked {
            self.differ
                .push(format!("{label}: {part:?} against {worked:?}"));
        }
        if part.map(|(place, _)| place) != control {
            self.control_differs(kind);
        }
    }

    /// Places `position` once by the one-level kind of placement `index`.
    fn one_level(&mut self, index: usize, origin: (i64, i64), position: (i64, i64)) {
        let kind = index.checked_rem(3).unwrap_or(0);
        let shape = ONE_LEVEL.get(kind).copied().unwrap_or(((1, 1), false));
        let Ok((rows, after)) = place_once(position, shape, origin) else {
            return self
                .differ
                .push(format!("placement {index} at {position:?}: refused"));
        };
        for (part, worked, units_first) in rows {
            let label = format!("placement {index} at {position:?}");
            self.note(&label, kind, (part, worked, Some(units_first)));
        }
        let places = rows.map(|(part, _, _)| part.map(|(place, _)| place));
        if shape.1 && places != [Some(after.0), Some(after.1)] {
            self.turned = self.turned.saturating_add(1);
        }
    }

    /// Places `position` once by the two-level kind of placement `index`.
    fn two_levels(&mut self, index: usize, placement: &Placement, position: (i64, i64)) {
        let kind = index.checked_rem(3).unwrap_or(0);
        let ratio = TOP_RATIOS.get(kind).copied().unwrap_or((1, 1));
        let Ok(top) = Ratio::new(ratio.0, ratio.1) else {
            return self
                .differ
                .push(format!("placement {index}: the ratio {ratio:?} refused"));
        };
        let first = (position.0, (placement.middle.0, placement.origin.0));
        let second = (position.1, (placement.middle.1, placement.origin.1));
        for (count, origins) in [first, second] {
            let part = two_levels(count, origins, top).ok();
            let worked = two_levels_worked(count, origins, ratio);
            let control = two_levels_one_by_one(count, origins, top).ok();
            let label = format!("placement {index}, {count} with {origins:?}");
            self.note(&label, kind, (part, worked, control));
        }
    }
}

#[test]
fn one_level_check_cases() {
    let (positions, placements) = fixture();
    let mut tally = Tally::default();
    for (index, placement) in placements.iter().enumerate() {
        for position in &positions {
            tally.one_level(index, placement.origin, *position);
        }
    }
    let mut failures = Vec::new();
    let first: Vec<&String> = tally.differ.iter().take(3).collect();
    expect(
        &mut failures,
        &format!(
            "N7 L35 13,000 one level: each place and loss equals the case writer's own division; the first differing {first:?}"
        ),
        &tally.differ.len(),
        &0,
    );
    expect(
        &mut failures,
        "N7 L20 13,000 control: rounding to units first differs somewhere",
        &(tally.control.iter().sum::<usize>() > 0),
        &true,
    );
    expect(
        &mut failures,
        "N7 L20 13,000 control: only the widened kind differs, in the case writer's own count",
        &tally.control,
        &ONE_LEVEL_CONTROL,
    );
    expect(
        &mut failures,
        "N6 13,000 turning after the rounding gives the same places",
        &tally.turned,
        &0,
    );
    finish(&failures);
}

#[test]
fn two_level_check_cases() {
    let (positions, placements) = fixture();
    let mut tally = Tally::default();
    for (index, placement) in placements.iter().enumerate() {
        for position in &positions {
            tally.two_levels(index, placement, *position);
        }
    }
    let mut failures = Vec::new();
    let first: Vec<&String> = tally.differ.iter().take(3).collect();
    expect(
        &mut failures,
        &format!(
            "N7 L35 13,000 two levels by Chi 12: no step refused, each place and loss equals the case writer's own single rounding; the first differing {first:?}"
        ),
        &tally.differ.len(),
        &0,
    );
    expect(
        &mut failures,
        "N7 L35 13,000 two-level control: level by level differs somewhere",
        &(tally.control.iter().sum::<usize>() > 0),
        &true,
    );
    expect(
        &mut failures,
        "N7 L35 13,000 two-level control: the count, kind by kind, is the case writer's own",
        &tally.control,
        &TWO_LEVEL_CONTROL,
    );
    finish(&failures);
}
