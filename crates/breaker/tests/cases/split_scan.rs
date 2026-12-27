//! The seeded scan of Exact's third try (addendum 4, reading 38; X12): on the opening draws of
//! `wide_draws.rs`, the build's lines, costs, total, method and reason must be what
//! `whole_paragraph.rs` works out from the checker. Every draw that needs more lines than it has
//! widths is asked again as if the room ended after its last width.
//!
//! **What is counted.** `KINDS` names what the third try can do and where, each with the least
//! number of draws the scan must hold, about two thirds of what it holds, so that a change to the
//! draws cannot leave a part of the rule untried. The counts depend on the draws and the checker
//! alone, never on the build. A line "pays" when it ends inside a word too wide for only some
//! slots.

use verity_breaker::piece::AfterWidths;

use super::checker::{CheckerFinding, CheckerSet, worst_allowed};
use super::checker_ways::{PaidSplit, ThirdTry, Tried, tries_of};
use super::draws::Drawn;
use super::finish;
use super::request_text::{fields, parts};
use super::seeded::Seeded;
use super::seen::checked_of;
use super::whole_paragraph::{answer_to, cut_to_room, differences, wanted_from, whole_parts};
use super::wide_draws::{opening, strict_opening};

/// The seed of the scan.
const SEED: u64 = 20_261_227;

/// One sort of draw: how it is made, and how many.
type Sort = (fn(&mut Seeded) -> Drawn, usize);

/// The sorts of draw, in the order they are made.
const SORTS: [Sort; 2] = [(opening, 6_000), (strict_opening, 4_000)];

/// Failing draws named in full; the rest are counted.
const NAMED: usize = 5;

/// A draw as the kinds look at it.
struct Case<'a> {
    drawn: &'a Drawn,
    tried: &'a Tried,
    /// The lines that pay, of the set that stands.
    paid: &'a [PaidSplit],
    /// The count of widths listed.
    widths: usize,
    /// Half a ruined line's cost is rounded down.
    has_odd_charge: bool,
}

/// One kind of draw: its name, the least the scan must hold, and whether a draw is of it.
type Kind = (&'static str, usize, fn(&Case<'_>) -> bool);

const KINDS: [Kind; 26] = [
    ("no third try asked for", 4_000, |case| {
        matches!(case.tried.third, ThirdTry::NotAsked)
    }),
    ("a third try asked for and not made", 650, |case| {
        matches!(case.tried.third, ThirdTry::Skipped)
    }),
    (
        "a third try with no way, the second's set standing",
        15,
        |case| added_when_no_way(case).is_some_and(|added| added > 0),
    ),
    (
        "a third try with no way, the first's set standing",
        250,
        |case| added_when_no_way(case) == Some(0),
    ),
    (
        "a third try with no way, and no set standing",
        1_000,
        |case| matches!(case.tried.third, ThirdTry::NoSet) && case.tried.set.is_none(),
    ),
    ("a third try no better than the second", 250, |case| {
        matches!(case.tried.third, ThirdTry::NoGain)
    }),
    (
        "a third try that stands after a second with no way",
        100,
        |case| matches!(case.tried.third, ThirdTry::Stands { second: None, .. }),
    ),
    ("a line that pays", 300, |case| !case.paid.is_empty()),
    (
        "a line that pays, and fewer lines than the second try",
        50,
        |case| match both_sets(case) {
            Some((second, third)) => {
                third.lines.len() < second.lines.len() && !case.paid.is_empty()
            }
            None => false,
        },
    ),
    (
        "a line that pays, at the breaks of the second try",
        75,
        |case| !case.paid.is_empty() && both_sets(case).is_some() && !has_other_breaks(case),
    ),
    ("two or more lines that pay", 60, |case| case.paid.len() > 1),
    ("a line that pays for its own slot alone", 100, |case| {
        case.paid
            .iter()
            .any(|line| line.in_its_own && !line.in_the_next)
    }),
    (
        "a line that pays for the slot after it alone",
        120,
        |case| {
            case.paid
                .iter()
                .any(|line| !line.in_its_own && line.in_the_next)
        },
    ),
    (
        "a line that pays, its word too wide for both slots",
        90,
        |case| {
            case.paid
                .iter()
                .any(|line| line.in_its_own && line.in_the_next)
        },
    ),
    ("a line that pays in the last width listed", 18, |case| {
        case.paid
            .iter()
            .any(|line| line.slot.saturating_add(1) == case.widths)
    }),
    ("a line that pays past the last width listed", 40, |case| {
        case.paid.iter().any(|line| line.slot >= case.widths)
    }),
    (
        "a line that pays beside a word split at no charge",
        40,
        |case| !case.paid.is_empty() && splits(case) > case.paid.len(),
    ),
    ("a line that pays beside a line kept", 120, |case| {
        let lines = case.tried.set.iter().flat_map(|set| &set.lines);
        !case.paid.is_empty() && lines.into_iter().any(|line| line.is_kept)
    }),
    ("a line that pays, with a standing give", 200, |case| {
        !case.paid.is_empty() && case.drawn.widths.contains('+')
    }),
    ("a line that pays, with a tab", 150, |case| {
        !case.paid.is_empty() && case.drawn.pieces.split(' ').any(|piece| piece == "t")
    }),
    (
        "a line that pays, under a strict loosest strain",
        60,
        |case| {
            let strict = ["loosest=1/3", "loosest=1/2", "loosest=2/3", "loosest=3/4"];
            !case.paid.is_empty() && strict.iter().any(|part| case.drawn.settings.contains(part))
        },
    ),
    ("a line that pays, its charge rounded down", 30, |case| {
        !case.paid.is_empty() && case.has_odd_charge
    }),
    (
        "a line that pays, in a wide, a narrow and a wide width",
        100,
        |case| {
            !case.paid.is_empty()
                && turns(case)
                    .is_some_and(|[first, second, third]| first > second && second < third)
        },
    ),
    (
        "a line that pays, in a narrow, a wide and a narrow width",
        70,
        |case| {
            !case.paid.is_empty()
                && turns(case)
                    .is_some_and(|[first, second, third]| first < second && second > third)
        },
    ),
    (
        "a line that pays, given back when the room ends",
        180,
        |case| is_cut(case) && case.paid.iter().any(|line| line.slot < case.widths),
    ),
    (
        "a line that pays, left out when the room ends",
        10,
        |case| {
            is_cut(case)
                && !case.paid.is_empty()
                && case.paid.iter().all(|line| line.slot >= case.widths)
        },
    ),
];

/// The give that the try whose set stands added, when the third try has no way and one before had.
fn added_when_no_way(case: &Case<'_>) -> Option<i128> {
    let set = case.tried.set.as_ref()?;
    matches!(case.tried.third, ThirdTry::NoSet).then_some(set.added)
}

/// The sets of the second try and the third, when the third stands and the second had one.
fn both_sets<'a>(case: &Case<'a>) -> Option<(&'a CheckerSet, &'a CheckerSet)> {
    let ThirdTry::Stands { second, .. } = &case.tried.third else {
        return None;
    };
    Some((second.as_ref()?, case.tried.set.as_ref()?))
}

/// Whether the third try stands with other breaks than the second gave.
fn has_other_breaks(case: &Case<'_>) -> bool {
    let ends = |set: &CheckerSet| set.lines.iter().map(|line| line.end).collect::<Vec<_>>();
    both_sets(case).is_some_and(|(second, third)| ends(second) != ends(third))
}

/// How many lines of the set that stands split a word, for a charge or for none.
fn splits(case: &Case<'_>) -> usize {
    let lines = case.tried.set.iter().flat_map(|set| &set.lines);
    let split =
        lines.filter(|line| !line.is_kept && line.finding == Some(CheckerFinding::LastResortBreak));
    split.count()
}

/// The three widths of a draw that lists three.
fn turns(case: &Case<'_>) -> Option<[i64; 3]> {
    let widths = case.drawn.widths.split(',');
    let widths = widths.map(|width| width.split('+').next()?.parse().ok());
    widths.collect::<Option<Vec<i64>>>()?.try_into().ok()
}

/// Whether the set that stands needs more lines than there are widths.
fn is_cut(case: &Case<'_>) -> bool {
    let lines = case.tried.set.as_ref().map_or(0, |set| set.lines.len());
    lines > case.widths
}

/// Runs one draw, counts its kinds, and gives its failures.
fn walk_draw(drawn: &Drawn, counts: &mut [usize]) -> Result<Vec<String>, String> {
    let written = drawn.written();
    let exact = fields(&written)?;
    let tried = tries_of(&parts(&written)?, &exact)
        .map_err(|refusal| format!("the checker refuses it as {refusal:?}"))?;
    let case = Case {
        drawn,
        tried: &tried,
        paid: match &tried.third {
            ThirdTry::Stands { paid, .. } => paid,
            ThirdTry::NotAsked | ThirdTry::Skipped | ThirdTry::NoSet | ThirdTry::NoGain => &[],
        },
        widths: drawn.widths.split(',').count(),
        has_odd_charge: worst_allowed(&exact).is_some_and(|worst| worst % 2 == 1),
    };
    for (count, (_, _, is_of)) in counts.iter_mut().zip(KINDS) {
        *count = count.saturating_add(usize::from(is_of(&case)));
    }
    let widths = case.widths;
    let set = tried.set.ok_or(super::checker::CheckerRefusal::NoLegalSet);
    let want = wanted_from(&written, checked_of(set))?;
    let mut failures = differences(
        "the last width repeats",
        &answer_to(&written, whole_parts(&written, AfterWidths::LastRepeats)?)?,
        &want,
    );
    if want.lines.len() > widths {
        failures.extend(differences(
            "decision 61 no more room",
            &answer_to(&written, whole_parts(&written, AfterWidths::NoMoreRoom)?)?,
            &cut_to_room(want, widths),
        ));
    }
    Ok(failures)
}

#[test]
fn third_try_scan() {
    let mut seeded = Seeded::new(SEED);
    let mut counts = [0_usize; KINDS.len()];
    let mut failures = Vec::new();
    for (draw, draws) in SORTS {
        for index in 0..draws {
            let drawn = draw(&mut seeded);
            let found = walk_draw(&drawn, &mut counts).unwrap_or_else(|why| vec![why]);
            let name = |found| format!("reading 38 draw {index} ({drawn:?}): {found}");
            failures.extend((!found.is_empty()).then(|| name(found.join("; "))));
        }
    }
    let failing = failures.len();
    if failing > NAMED {
        failures.truncate(NAMED);
        failures.push(format!("{failing} draws fail"));
    }
    for ((kind, least, _), count) in KINDS.iter().zip(counts) {
        if count < *least {
            failures.push(format!(
                "the scan held {count} draws of {kind}, want {least}"
            ));
        }
    }
    finish(&failures);
}
