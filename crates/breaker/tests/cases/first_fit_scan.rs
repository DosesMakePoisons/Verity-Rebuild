//! Seeded scans of first fit under Exact (task T13: "first fit's breaks equal T12's, and each
//! line's cost and the total equal the checker's `cost_of_set` for the same breaks"; decisions 9
//! and 30; X12). Each draw is made from a fixed seed by `draws.rs`, whose opening comment says
//! what the draws hold and what they do not. For each draw the build's lines must equal T12's
//! (save the findings of a line that both overruns and ends at a last-resort point, which the
//! brief does not settle), its method must be `first_fit` with no fallback reason, and its total
//! must be the sum of its
//! lines' costs; its costs must equal the checker's for the same breaks. On the corner draws the
//! costs are held to the checker only where the checker gives a set, since it covers only what
//! its reading of Exact covers. A draw of one line has its costs held to nothing, since whether
//! a paragraph's only line pays the lone-last-word charge is held for the owner (addendum 3).
//! Each scan names its first few failing draws, with the request, and counts the rest.

use super::draws::{Drawn, corners, plain_words};
use super::first_fit_reckoning::{EXACT_TRY, EndOfLine, Reckoned, ends_of, first_fit};
use super::request_text::parts;
use super::seeded::Seeded;
use super::seen::{as_reckoned, checked_cost, run_exact};
use super::{expect, finish};

/// The seed of the plain-word scan.
const PLAIN_SEED: u64 = 20_261_220;

/// The seed of the corner scan.
const CORNER_SEED: u64 = 20_261_221;

/// Draws in each scan: small requests of at most 68 pieces (plain words) or 88 (corners), so
/// each scan stays near the Full gate's share of a second.
const DRAWS: usize = 1_500;

/// Failing draws named in full; the rest are counted.
const NAMED: usize = 5;

/// Each line's end and cost, and the total.
type Costs = (Vec<(EndOfLine, i128)>, i128);

/// Whether the checker must give a set for every draw of a scan.
///
/// Used by: `walk_draw`, `scan`; `letter_scan.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Checker {
    Always,
    WhereItCovers,
}

/// `lines` with the findings left out of each line T12 gives two findings, an overrun that ends
/// at a last-resort point, since the brief does not settle which findings such a line reports.
fn settled(mut lines: Vec<Reckoned>, reckoned: &[Reckoned]) -> Vec<Reckoned> {
    for (line, by_rule) in lines.iter_mut().zip(reckoned) {
        if by_rule.findings.len() > 1 {
            line.findings.clear();
        }
    }
    lines
}

/// The failures of one draw.
///
/// Used by: `scan`; `letter_scan.rs`.
pub(crate) fn walk_draw(drawn: &Drawn, checker: Checker) -> Result<Vec<String>, String> {
    let written = drawn.written();
    let mut failures = Vec::new();
    let reckoned = first_fit(&parts(&written)?, EXACT_TRY)?;
    let answer = match run_exact(&written)? {
        Ok(answer) => answer,
        Err(refusal) => return Ok(vec![format!("refused as {refusal:?}, want an answer")]),
    };
    expect(
        &mut failures,
        "the lines equal T12's",
        &settled(as_reckoned(&answer), &reckoned),
        &settled(reckoned.clone(), &reckoned),
    );
    expect(
        &mut failures,
        "the method is first_fit",
        &answer.method,
        &"first_fit",
    );
    expect(&mut failures, "no fallback reason", &answer.fallback, &None);
    let sum = answer
        .lines
        .iter()
        .try_fold(0_i128, |sum, line| sum.checked_add(line.cost));
    expect(
        &mut failures,
        "the total is the sum of the lines' costs",
        &sum,
        &Some(answer.total),
    );
    if reckoned.len() == 1 {
        return Ok(failures);
    }
    let got: Costs = (
        answer
            .lines
            .iter()
            .map(|line| (line.end, line.cost))
            .collect(),
        answer.total,
    );
    match (checked_cost(&written, &ends_of(&reckoned))?, checker) {
        (Ok((lines, total)), _) => {
            let want: Costs = (
                lines.iter().map(|line| (line.end, line.cost)).collect(),
                total,
            );
            expect(&mut failures, "the costs equal the checker's", &got, &want);
        }
        (Err(why), Checker::Always) => failures.push(format!("the checker gives no set: {why}")),
        (Err(_), Checker::WhereItCovers) => {}
    }
    Ok(failures)
}

/// Runs one scan of `DRAWS` draws from `seed`, naming the first failing draws.
fn scan(name: &str, seed: u64, draw: fn(&mut Seeded) -> Drawn, checker: Checker) -> Vec<String> {
    let mut seeded = Seeded::new(seed);
    let mut named = Vec::new();
    let mut failing = 0_usize;
    for index in 0..DRAWS {
        let drawn = draw(&mut seeded);
        let failures = walk_draw(&drawn, checker).unwrap_or_else(|why| vec![why]);
        if failures.is_empty() {
            continue;
        }
        failing = failing.saturating_add(1);
        if named.len() < NAMED {
            named.push(format!(
                "{name} draw {index} ({drawn:?}): {}",
                failures.join("; ")
            ));
        }
    }
    if failing > 0 {
        named.push(format!("{name}: {failing} of {DRAWS} draws fail"));
    }
    named
}

#[test]
fn first_fit_plain_scan() {
    let failures = scan(
        "decisions 9 30 T12 plain words, seed 20,261,220",
        PLAIN_SEED,
        plain_words,
        Checker::Always,
    );
    finish(&failures);
}

#[test]
fn first_fit_corner_scan() {
    let failures = scan(
        "decisions 9 30 brief 6 A5 T12 corners, seed 20,261,221",
        CORNER_SEED,
        corners,
        Checker::WhereItCovers,
    );
    finish(&failures);
}
