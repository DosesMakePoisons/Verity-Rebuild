//! The seeded scan of the whole-paragraph search under Exact (task T16: "on small paragraphs, the
//! winning breaks and cost equal T11's cheapest set; a paragraph that falls back equals T12's
//! breaks, at T11's cost for them"; decisions 9, 29, 53, 54, 56, 58 and 61; X12). For each draw
//! the build's lines, costs, total, method and fallback reason must be what
//! `whole_paragraph.rs` works out from the checker, so the tie order is held too. Every fourth
//! draw is asked again as if the room ended after its last width.
//!
//! The wide, ragged and strict draws of `wide_draws.rs` hold the same comparison to the readings of
//! addendum 4: words too wide for their lines, lines with no give, and the later tries. Few of them
//! reach the third try, which `split_scan.rs` holds on draws of its own.
//!
//! **What is counted.** `KINDS` names each kind of draw the orders ask for. The first eight kinds
//! count only draws with a set whose every line can be set and none of whose lines has a finding.
//! An exact tie is counted only when listing every set of a coarse or even draw shows two or more
//! at the lowest total. The kinds of addendum 4 are read from the checker's set, and from the set
//! it gives the same draw with no extra give. The scan states each count in a file in the build
//! folder, and fails if a count is not the one `KINDS` states, none of which is nought. The counts
//! depend on the draws and the checker alone, never on the build.

use std::path::PathBuf;

use verity_breaker::piece::AfterWidths;
use verity_numbers::length::Length;

use super::checker::{CheckerFinding, CheckerLine, CheckerRefusal, CheckerSet, worst_allowed};
use super::checker_ways::{cheapest_set, meets_a_refused_fit};
use super::draws::{Drawn, corners};
use super::finish;
use super::request_text::{Written, fields, parts};
use super::search_draws::{coarse, even, spread};
use super::seeded::Seeded;
use super::seen::{checked_cost, checked_of};
use super::whole_paragraph::{
    Wanted, answer_to, cut_to_room, differences, wanted_from, whole_parts,
};
use super::wide_draws::{ragged, strict, wide};

/// The seed of the scan.
const SEED: u64 = 20_261_226;

/// The sorts of draw, in the order they are made, with how many of each and whether ties are
/// looked for, which lists every set again.
const SORTS: [Sort; 7] = [
    ("spread", spread, 600, false),
    ("coarse", coarse, 100, true),
    ("even", even, 240, true),
    ("corners", corners, 60, false),
    ("wide", wide, 1_800, false),
    ("ragged", ragged, 600, false),
    ("strict", strict, 600, false),
];

/// One sort of draw: its name, how it is made, how many, and whether ties are looked for.
type Sort = (&'static str, fn(&mut Seeded) -> Drawn, usize, bool);

/// Failing draws named in full; the rest are counted.
const NAMED: usize = 5;

/// How many draws of each kind the scan runs from `SEED`.
const KINDS: [(&str, usize); 20] = [
    ("widths that differ by line", 884),
    ("a tab", 416),
    ("a standing give", 850),
    ("a charged break point", 706),
    ("a typed hyphen", 776),
    ("a loosest strain, field 4", 761),
    ("a judged last line", 739),
    ("an exact tie for the lowest total", 74),
    ("no set whose every line can be set", 1_958),
    ("the room ends before the paragraph", 738),
    ("a line that splits a word too wide for its line", 1_154),
    ("a line kept at a last-resort break", 82),
    ("a line kept as an overrun", 1_086),
    ("two or more lines kept", 488),
    ("the whole paragraph set by first fit", 322),
    ("a later try's winner standing", 1_003),
    ("a later try moving a break", 199),
    ("the first winner standing, no later try with a way", 62),
    ("an extra give and no second try, no line being ruined", 391),
    ("a first end too wide and a later one that fits refused", 55),
];

/// The number a break point's token writes as its charge, nought if it writes none.
fn charge_of(token: &str) -> Option<i64> {
    let mut numbers = token.split('/');
    let kind = numbers.next()?;
    if kind != "s" && kind != "h" {
        return None;
    }
    numbers.next().map_or(Some(0), |charge| charge.parse().ok())
}

/// Whether `drawn` holds each of the first seven kinds, in `KINDS`' order.
fn holds(drawn: &Drawn) -> [bool; 7] {
    let tokens: Vec<&str> = drawn.pieces.split(' ').collect();
    let mut widths = drawn.widths.split(',');
    let first = widths.next();
    [
        widths.any(|width| Some(width) != first),
        tokens.contains(&"t"),
        drawn.widths.contains('+'),
        tokens
            .iter()
            .any(|token| charge_of(token).is_some_and(|charge| charge > 0)),
        tokens.iter().any(|token| token.starts_with('h')),
        drawn.settings.contains("loosest="),
        drawn.settings.contains("last=judged"),
    ]
}

/// The sets of `points` in turn, each as the points it holds.
fn sets_of(points: &[usize]) -> Vec<Vec<usize>> {
    let mut sets = vec![Vec::new()];
    for point in points {
        let with: Vec<Vec<usize>> = sets
            .iter()
            .map(|set| set.iter().copied().chain([*point]).collect())
            .collect();
        sets.extend(with);
    }
    sets
}

/// Whether two or more sets of the draw's breaks share the lowest total, every line settable.
fn has_tie(written: &Written<'_>) -> Result<bool, String> {
    let points: Vec<usize> = written
        .pieces
        .split(' ')
        .enumerate()
        .filter(|(_, token)| charge_of(token).is_some())
        .map(|(at, _)| at)
        .collect();
    let mut totals = Vec::new();
    for set in sets_of(&points) {
        if let Ok((lines, total)) = checked_cost(written, &set)?
            && lines.iter().all(|line| line.settable)
        {
            totals.push(total);
        }
    }
    let lowest = totals.iter().min();
    let sharing = totals.iter().filter(|total| Some(*total) == lowest).count();
    Ok(sharing > 1)
}

/// The counts so far and the failing draws named so far.
#[derive(Default)]
struct Seen {
    counts: [usize; KINDS.len()],
    named: Vec<String>,
    failing: usize,
}

impl Seen {
    /// Counts one more draw of each kind `kinds` holds.
    fn count(&mut self, kinds: impl IntoIterator<Item = bool>) {
        for (count, holds) in self.counts.iter_mut().zip(kinds) {
            *count = count.saturating_add(usize::from(holds));
        }
    }

    /// Notes the failures of draw `index`.
    fn note(&mut self, index: usize, drawn: &Drawn, failures: &[String]) {
        if failures.is_empty() {
            return;
        }
        self.failing = self.failing.saturating_add(1);
        if self.named.len() < NAMED {
            self.named.push(format!(
                "decisions 29 53 54 T16 draw {index} ({drawn:?}): {}",
                failures.join("; ")
            ));
        }
    }
}

/// The nine kinds of addendum 4 a draw holds, in `KINDS`' order, from what the checker gives it.
fn addendum_kinds(
    written: &Written<'_>,
    set: &Result<CheckerSet, CheckerRefusal>,
) -> Result<[bool; 9], String> {
    let Ok(set) = set else {
        let is_first_fit = *set == Err(CheckerRefusal::NoLegalSet);
        return Ok([
            false,
            false,
            false,
            false,
            is_first_fit,
            false,
            false,
            false,
            false,
        ]);
    };
    let mut exact = fields(written)?;
    let worst = worst_allowed(&exact).ok_or("no worst score")?;
    let has_extra = exact.extra_give.count() > 0;
    let is_second = set.added > 0;
    exact.extra_give = Length::ZERO;
    let once = cheapest_set(&parts(written)?, &exact);
    let ends = |set: &CheckerSet| set.lines.iter().map(|line| line.end).collect::<Vec<_>>();
    let is_moved = is_second && once.is_ok_and(|once| ends(&once) != ends(set));
    let kept = || set.lines.iter().filter(|line| line.is_kept);
    let at_last_resort = Some(CheckerFinding::LastResortBreak);
    let is_split = |line: &CheckerLine| !line.is_kept && line.finding == at_last_resort;
    Ok([
        set.lines.iter().any(is_split),
        kept().any(|line| line.finding == at_last_resort),
        kept().any(|line| line.finding != at_last_resort),
        kept().count() > 1,
        false,
        is_second,
        is_moved,
        has_extra && !is_second && set.worst >= worst,
        has_extra && !is_second && set.worst < worst,
    ])
}

/// Runs one draw, counts its kinds, and gives its failures.
fn walk_draw(
    (index, looks_for_ties): (usize, bool),
    drawn: &Drawn,
    seen: &mut Seen,
) -> Result<Vec<String>, String> {
    let written = drawn.written();
    let set = cheapest_set(&parts(&written)?, &fields(&written)?);
    let addendum = addendum_kinds(&written, &set)?;
    let want: Wanted = wanted_from(&written, checked_of(set))?;
    let is_found = want.fallback.is_none();
    let has_tie = looks_for_ties && is_found && has_tie(&written)?;
    let mut failures = differences(
        "the last width repeats",
        &answer_to(&written, whole_parts(&written, AfterWidths::LastRepeats)?)?,
        &want,
    );
    let widths = drawn.widths.split(',').count();
    let is_cut = index % 4 == 0 && want.lines.len() > widths;
    if index % 4 == 0 {
        failures.extend(differences(
            "decision 61 no more room",
            &answer_to(&written, whole_parts(&written, AfterWidths::NoMoreRoom)?)?,
            &cut_to_room(want, widths),
        ));
    }
    let held = holds(drawn).map(|holds| holds && is_found);
    let is_refused = meets_a_refused_fit(&parts(&written)?, &fields(&written)?)
        .ok_or("the checker cannot measure a line")?;
    let others = [has_tie, !is_found, is_cut];
    let kinds = held.into_iter().chain(others).chain(addendum);
    seen.count(kinds.chain([is_refused]));
    Ok(failures)
}

/// Writes the counts to a file of this run's own in the build folder (X5).
fn write_counts(seen: &Seen) -> Result<(), String> {
    let mut text = format!("The whole-paragraph scan (task T16)\nseed {SEED}\n");
    for (sort, _, draws, _) in SORTS {
        text = format!("{text}{draws} draws made as {sort}\n");
    }
    for ((kind, _), count) in KINDS.iter().zip(seen.counts) {
        text = format!("{text}{count} draws of {kind}\n");
    }
    let name = format!("breaker_search_scan_{}.txt", std::process::id());
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, text)
        .map_err(|why| format!("the counts cannot be written to {}: {why}", path.display()))
}

#[test]
fn whole_paragraph_scan() {
    let mut seeded = Seeded::new(SEED);
    let mut seen = Seen::default();
    let mut index = 0_usize;
    for (_, draw, draws, looks_for_ties) in SORTS {
        for _ in 0..draws {
            let drawn = draw(&mut seeded);
            let failures = walk_draw((index, looks_for_ties), &drawn, &mut seen)
                .unwrap_or_else(|why| vec![why]);
            seen.note(index, &drawn, &failures);
            index = index.saturating_add(1);
        }
    }
    let written = write_counts(&seen);
    let mut failures = seen.named;
    if seen.failing > 0 {
        failures.push(format!("{} of {index} draws fail", seen.failing));
    }
    failures.extend(written.err());
    for ((kind, want), got) in KINDS.iter().zip(seen.counts) {
        if got != *want || got == 0 {
            failures.push(format!(
                "T16 the scan ran {got} draws of {kind}, want {want} and never nought"
            ));
        }
    }
    finish(&failures);
}
