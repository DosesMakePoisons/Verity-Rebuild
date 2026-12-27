//! What the whole-paragraph cases share (task T16): asking for the whole paragraph under Exact,
//! and what the answer must be, worked without the breaker.
//!
//! **What the answer must be** (the brief, sections 4 and 6; decisions 9, 29, 30, 58 and 61;
//! readings 30 to 38):
//!
//! - where the checker finds a set, its lines, costs and findings, by the method
//!   `whole_paragraph`, with the reason `fell_back_no_legal_answer` when a line carries a finding
//!   and no reason when none does (reading 36);
//! - where the checker finds none, T12's first fit from the paragraph's start, by the
//!   method `first_fit`, with the reason `fell_back_no_legal_answer`, at the checker's cost of
//!   the same breaks;
//! - when the room ends, the same lines cut to the widths given, and the first piece not placed.
//!   Reading 36 speaks of a line given back, so a finding on a line left out gives no reason.
//!   The brief does not say what the total of a cut answer counts, so it is not compared.
//!
//! The findings of a line of first fit's that both overruns and ends at a last-resort point are
//! left out, as in `first_fit_scan.rs`, since the brief does not settle them. Reading 34 settles
//! them for a line the search keeps: an overrun alone.

use verity_breaker::exact::Exact;
use verity_breaker::piece::{AfterWidths, RequestParts, WayOfSearching};

use super::expect;
use super::first_fit_reckoning::{EXACT_TRY, EndOfLine, FindingSeen, Reckoned, ends_of, first_fit};
use super::request_text::{Written, fields, parts};
use super::seen::{
    AnswerSeen, Checked, CheckedLine, checked_cheapest, checked_cost, published, run,
};

/// The work limit at its ceiling (ruling A3).
pub(crate) const MOST_WORK: u64 = 2_000_000;

/// What an answer must be. A part that is nothing is not compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Wanted {
    pub(crate) lines: Vec<Reckoned>,
    pub(crate) costs: Option<Vec<i128>>,
    pub(crate) total: Option<i128>,
    pub(crate) method: &'static str,
    pub(crate) fallback: Option<&'static str>,
    pub(crate) rest: Option<usize>,
}

/// The parts of a written request that asks for the whole paragraph.
pub(crate) fn whole_parts(
    written: &Written<'_>,
    after: AfterWidths,
) -> Result<RequestParts, String> {
    Ok(RequestParts {
        way_of_searching: WayOfSearching::WholeParagraph,
        after,
        ..parts(written)?
    })
}

/// The answer to `asked` under Exact with the written fields, or why there is none.
pub(crate) fn answer_to(written: &Written<'_>, asked: RequestParts) -> Result<AnswerSeen, String> {
    let exact = Exact::new(fields(written)?)
        .map_err(|refusal| format!("Exact is refused as {}", published(refusal)))?;
    run(asked, &exact).map_err(|refusal| format!("refused as {refusal:?}"))
}

/// The whole-paragraph answer to a written request whose last width repeats.
pub(crate) fn whole_answer(written: &Written<'_>) -> Result<AnswerSeen, String> {
    answer_to(written, whole_parts(written, AfterWidths::LastRepeats)?)
}

/// The lines that end at `ends`, each starting after the break before it, with no finding.
pub(crate) fn lines_ending(ends: &[EndOfLine]) -> Vec<Reckoned> {
    let mut first = 0_usize;
    let mut lines = Vec::new();
    for end in ends {
        lines.push(Reckoned {
            first,
            end: *end,
            findings: Vec::new(),
        });
        if let EndOfLine::Break(at) = end {
            first = at.saturating_add(1);
        }
    }
    lines
}

/// The reason of an answer the search gives with these lines (reading 36).
fn reason_of(lines: &[Reckoned]) -> Option<&'static str> {
    let has_finding = lines.iter().any(|line| !line.findings.is_empty());
    has_finding.then_some("fell_back_no_legal_answer")
}

/// The lines, costs, findings and total of the checker's set.
fn found(checked: &[CheckedLine], total: i128) -> Wanted {
    let ends: Vec<EndOfLine> = checked.iter().map(|line| line.end).collect();
    let mut lines = lines_ending(&ends);
    for (line, checked) in lines.iter_mut().zip(checked) {
        line.findings = checked.finding.into_iter().collect();
    }
    Wanted {
        fallback: reason_of(&lines),
        lines,
        costs: Some(checked.iter().map(|line| line.cost).collect()),
        total: Some(total),
        method: "whole_paragraph",
        rest: None,
    }
}

/// T12's lines for a paragraph that falls back for `reason`, at the checker's cost of the same
/// breaks where the checker covers them.
pub(crate) fn fallen_back(written: &Written<'_>, reason: &'static str) -> Result<Wanted, String> {
    let lines = first_fit(&parts(written)?, EXACT_TRY)?;
    let checked = checked_cost(written, &ends_of(&lines))?.ok();
    Ok(Wanted {
        lines,
        costs: checked
            .as_ref()
            .map(|(lines, _)| lines.iter().map(|line| line.cost).collect()),
        total: checked.map(|(_, total)| total),
        method: "first_fit",
        fallback: Some(reason),
        rest: None,
    })
}

/// What the whole-paragraph answer to a written request must be, when its last width repeats.
pub(crate) fn wanted(written: &Written<'_>) -> Result<Wanted, String> {
    wanted_from(written, checked_cheapest(written)?)
}

/// What the answer must be, from what the checker gives for the same request.
pub(crate) fn wanted_from(written: &Written<'_>, checked: Checked) -> Result<Wanted, String> {
    match checked {
        Ok((lines, total)) => Ok(found(&lines, total)),
        Err("no legal set") => fallen_back(written, "fell_back_no_legal_answer"),
        Err(why) => Err(format!("the checker gives no cheapest set: {why}")),
    }
}

/// `whole` cut to `widths` lines, as when the room ends after them (decision 61).
pub(crate) fn cut_to_room(mut whole: Wanted, widths: usize) -> Wanted {
    if whole.lines.len() <= widths {
        return whole;
    }
    whole.lines.truncate(widths);
    if whole.method == "whole_paragraph" {
        whole.fallback = reason_of(&whole.lines);
    }
    if let Some(costs) = &mut whole.costs {
        costs.truncate(widths);
    }
    whole.total = None;
    whole.rest = match whole.lines.last().map(|line| line.end) {
        Some(EndOfLine::Break(at)) => at.checked_add(1),
        Some(EndOfLine::ParagraphEnd) | None => None,
    };
    whole
}

/// The findings of each line, less those of a line with two in `by_rule`.
fn settled(lines: &[Reckoned], by_rule: &[Reckoned]) -> Vec<Reckoned> {
    let mut lines = lines.to_vec();
    for (line, ruled) in lines.iter_mut().zip(by_rule) {
        if ruled.findings.len() > 1 {
            line.findings.clear();
        }
    }
    lines
}

/// Where `got` is not `want`, each failure named after `case`.
pub(crate) fn differences(case: &str, got: &AnswerSeen, want: &Wanted) -> Vec<String> {
    let mut failures = Vec::new();
    let lines: Vec<Reckoned> = got
        .lines
        .iter()
        .map(|line| Reckoned {
            first: line.first,
            end: line.end,
            findings: line.findings.clone(),
        })
        .collect();
    expect(
        &mut failures,
        &format!("{case}: the lines"),
        &settled(&lines, &want.lines),
        &settled(&want.lines, &want.lines),
    );
    expect(
        &mut failures,
        &format!("{case}: the method and fallback reason"),
        &(got.method, got.fallback),
        &(want.method, want.fallback),
    );
    expect(
        &mut failures,
        &format!("{case}: the first piece not placed"),
        &got.rest,
        &want.rest,
    );
    if let Some(costs) = &want.costs {
        let given: Vec<i128> = got.lines.iter().map(|line| line.cost).collect();
        expect(
            &mut failures,
            &format!("{case}: the lines' costs"),
            &given,
            costs,
        );
    }
    if let Some(total) = &want.total {
        expect(
            &mut failures,
            &format!("{case}: the total"),
            &got.total,
            total,
        );
    }
    failures
}

/// Whether any line of `lines` has the finding of an overrun.
pub(crate) fn has_overrun(lines: &[Reckoned]) -> bool {
    lines
        .iter()
        .flat_map(|line| &line.findings)
        .any(|finding| matches!(finding, FindingSeen::Overrun(_)))
}
