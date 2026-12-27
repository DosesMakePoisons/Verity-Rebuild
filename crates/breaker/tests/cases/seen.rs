//! What a case sees of a build's result, read into plain values so that whole results can be
//! compared with one `expect`, without leaning on what a build derives. An answer is read
//! through its public readers alone (the task list, section 4.1; addendum 2 for the places). A
//! refusal is seen as two names: the published name the case writer writes for its variant,
//! copied from the ruled list, and the name the build gives it.

use verity_breaker::answer::{Answer, FallbackReason, Finding, Line, LineEnd, Place};
use verity_breaker::break_paragraph;
use verity_breaker::exact::Exact;
use verity_breaker::piece::{Request, RequestParts};
use verity_breaker::refusal::Refusal;
use verity_breaker::scheme::Scheme;
use verity_numbers::rounding::{Cause, Loss};

use super::checker::{CheckerEnd, CheckerFinding, CheckerRefusal, CheckerSet, cost_of_set};
use super::checker_ways::cheapest_set;
use super::first_fit_reckoning::{EndOfLine, FindingSeen, Reckoned};
use super::request_text::{Written, fields, parts};

/// What a rounding lost, as a case compares it: an exact fraction's top and bottom, or that the
/// loss was a mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lost {
    Exact(i128, i128),
    Mark,
}

/// One place of a line: the natural length before the piece, and the shared place with its loss
/// and cause, if any is shared (reading 16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlaceSeen {
    pub(crate) natural: i64,
    pub(crate) shared: Option<(i64, Lost, Cause)>,
}

/// One line of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LineSeen {
    pub(crate) first: usize,
    pub(crate) end: EndOfLine,
    pub(crate) cost: i128,
    pub(crate) findings: Vec<FindingSeen>,
    pub(crate) places: Vec<PlaceSeen>,
}

/// An answer, read whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AnswerSeen {
    pub(crate) lines: Vec<LineSeen>,
    pub(crate) method: &'static str,
    pub(crate) fallback: Option<&'static str>,
    pub(crate) total: i128,
    pub(crate) work: u64,
    pub(crate) rest: Option<usize>,
}

/// A refusal: the published name of its variant, and the name the build gave it.
pub(crate) type RefusalSeen = (&'static str, &'static str);

/// A request's outcome: an answer or a refusal.
pub(crate) type Outcome = Result<AnswerSeen, RefusalSeen>;

/// The published name of each of the breaker's refusals, copied from the order's list (ruled
/// 2026-12-20). A Numbers refusal is passed on under its own name. The match lists every
/// variant, so a new refusal does not build until this list is visited.
pub(crate) fn published(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::WidthRange => "width_range",
        Refusal::PieceRange => "piece_range",
        Refusal::NoWidths => "no_widths",
        Refusal::SettingRange => "setting_range",
        Refusal::SchemeRange => "scheme_range",
        Refusal::StepDiffers => "step_differs",
        Refusal::Number(inner) => inner.name(),
    }
}

/// A refusal as a case sees it.
pub(crate) fn refusal_seen(refusal: Refusal) -> RefusalSeen {
    (published(refusal), refusal.name())
}

/// What a case expects of a refusal whose published name is `name`.
#[allow(
    clippy::unnecessary_wraps,
    reason = "it is compared with a whole outcome, so it is one"
)]
pub(crate) fn refused<T>(name: &'static str) -> Result<T, RefusalSeen> {
    Err((name, name))
}

/// A loss as a case compares it.
pub(crate) fn lost_of(loss: Loss) -> Lost {
    match loss {
        Loss::Exact(exact) => Lost::Exact(exact.top(), exact.bottom()),
        Loss::Mark(_) => Lost::Mark,
    }
}

/// One place as a case sees it.
fn place_seen(place: &Place) -> PlaceSeen {
    PlaceSeen {
        natural: place.natural.count(),
        shared: place.shared.as_ref().map(|rounded| {
            (
                rounded.result().count(),
                lost_of(rounded.lost()),
                rounded.cause(),
            )
        }),
    }
}

/// One finding as a case sees it.
fn finding_seen(finding: &Finding) -> FindingSeen {
    match finding {
        Finding::LastResortBreak => FindingSeen::LastResortBreak,
        Finding::Overrun { excess } => FindingSeen::Overrun(excess.count()),
    }
}

/// One line as a case sees it.
fn line_seen(line: &Line) -> LineSeen {
    let end = match line.end() {
        LineEnd::Break(at) => EndOfLine::Break(at),
        LineEnd::ParagraphEnd => EndOfLine::ParagraphEnd,
    };
    LineSeen {
        first: line.first(),
        end,
        cost: line.cost().0,
        findings: line.findings().iter().map(finding_seen).collect(),
        places: line.places().iter().map(place_seen).collect(),
    }
}

/// An answer as a case sees it.
pub(crate) fn answer_seen(answer: &Answer) -> AnswerSeen {
    AnswerSeen {
        lines: answer.lines().iter().map(line_seen).collect(),
        method: answer.method().name(),
        fallback: answer.fallback_reason().map(FallbackReason::name),
        total: answer.total().0,
        work: answer.work(),
        rest: answer.rest(),
    }
}

/// The outcome of asking `scheme` to break the request made from `parts`.
pub(crate) fn run(parts: RequestParts, scheme: &dyn Scheme) -> Outcome {
    let request = Request::new(parts).map_err(refusal_seen)?;
    match break_paragraph(&request, scheme) {
        Ok(answer) => Ok(answer_seen(&answer)),
        Err(refusal) => Err(refusal_seen(refusal)),
    }
}

/// The outcome of the written request under Exact with the written fields: Exact is made first,
/// then the request, then the paragraph is broken. A row that cannot be read is an `Err` of its
/// own.
pub(crate) fn run_exact(written: &Written<'_>) -> Result<Outcome, String> {
    let exact = match Exact::new(fields(written)?) {
        Ok(exact) => exact,
        Err(refusal) => return Ok(Err(refusal_seen(refusal))),
    };
    Ok(run(parts(written)?, &exact))
}

/// One line as the checker gives it: its end, its cost, whether Exact's try could set it, and what
/// is reported about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CheckedLine {
    pub(crate) end: EndOfLine,
    pub(crate) cost: i128,
    pub(crate) settable: bool,
    pub(crate) finding: Option<FindingSeen>,
}

/// A set of breaks as the checker gives it: its lines and its total, or why it gives none.
pub(crate) type Checked = Result<(Vec<CheckedLine>, i128), &'static str>;

/// Why the checker gives no set, by a label of the case writer's.
fn checker_refusal(refusal: CheckerRefusal) -> &'static str {
    match refusal {
        CheckerRefusal::TooManyBreakPoints => "too many break points",
        CheckerRefusal::NotASet => "not a set",
        CheckerRefusal::NoLegalSet => "no legal set",
        CheckerRefusal::NoWidths => "no widths",
        CheckerRefusal::OutsideItsReading => "outside its reading",
    }
}

/// What the checker reports about a line, as a case compares it. No case overruns by more than a
/// length holds.
fn checked_finding(finding: CheckerFinding) -> FindingSeen {
    match finding {
        CheckerFinding::LastResortBreak => FindingSeen::LastResortBreak,
        CheckerFinding::Overrun(excess) => {
            FindingSeen::Overrun(i64::try_from(excess).unwrap_or(i64::MAX))
        }
    }
}

/// A set the checker gave, read whole.
pub(crate) fn checked_of(set: Result<CheckerSet, CheckerRefusal>) -> Checked {
    let set = set.map_err(checker_refusal)?;
    let lines = set
        .lines
        .iter()
        .map(|line| CheckedLine {
            end: match line.end {
                CheckerEnd::Break(at) => EndOfLine::Break(at),
                CheckerEnd::ParagraphEnd => EndOfLine::ParagraphEnd,
            },
            cost: line.cost,
            settable: line.settable,
            finding: line.finding.map(checked_finding),
        })
        .collect();
    Ok((lines, set.total))
}

/// The checker's cost of the set of breaks `ends` for the written request.
pub(crate) fn checked_cost(written: &Written<'_>, ends: &[usize]) -> Result<Checked, String> {
    let set = cost_of_set(&parts(written)?, &fields(written)?, ends);
    Ok(checked_of(set))
}

/// The checker's cheapest set for the written request.
pub(crate) fn checked_cheapest(written: &Written<'_>) -> Result<Checked, String> {
    let set = cheapest_set(&parts(written)?, &fields(written)?);
    Ok(checked_of(set))
}

/// The lines of an answer as the reckoning writes them: their first pieces, ends and findings.
pub(crate) fn as_reckoned(answer: &AnswerSeen) -> Vec<Reckoned> {
    answer
        .lines
        .iter()
        .map(|line| Reckoned {
            first: line.first,
            end: line.end,
            findings: line.findings.clone(),
        })
        .collect()
}
