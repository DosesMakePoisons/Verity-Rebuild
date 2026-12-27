//! The breaker: the part of the text engine that chooses where the lines of a paragraph break
//! (build guide, section 2; the brief, sections 3 to 6).
//!
//! It sees boxes, glue, break points and tabs, never a letter or a font, and works in whole
//! numbers only (F1). It uses Numbers and nothing else (H8, H14). Its one way in is
//! `break_paragraph`: a request and a scheme go in, and an answer or a refusal comes out.
//!
//! Used by: the desktop host's comparison of lines, `desktop/src/font/pieces.rs`.

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

pub mod answer;
pub mod exact;
mod limits;
pub mod piece;
pub mod refusal;
pub mod scheme;
mod search;
mod set;

use answer::{Answer, FallbackReason, Method};
use piece::{Glue, Piece, Request, WayOfSearching};
use refusal::Refusal;
use scheme::{Declaration, FallbackRun, InfiniteStretch, Scheme};
use search::first_fit;
use search::walk::Walked;
use search::whole_paragraph::{self, NotFound};

/// The most a declared cost may be in size: (2^127 - 1) / 200,000 rounded down, so that no
/// total of 100,000 lines of two costs each passes 128 bits (reading 22). A line that pays to
/// split a word has three; a total past 128 bits is refused when it is added up.
const MOST_COST: i128 = 850_705_917_302_346_158_658_436_518_579_420;

/// Breaks a paragraph into lines: checks the scheme and the request, before any work, then
/// chooses the breaks by the way of searching asked for and places each piece along its line.
///
/// A whole-paragraph search that cannot finish, or finds no legal answer, falls back to the
/// scheme's fallback. When first fit sets the whole paragraph, the answer has the method
/// `first_fit`, the reason, and first fit's own work. When only some lines split a word too
/// wide for its line, or overrun, the method stays `whole_paragraph`, the reason is
/// `fell_back_no_legal_answer`, and each such line has a finding.
///
/// # Errors
///
/// Checked in this order (reading 3). `scheme_range` for a declaration whose step is not
/// above nought, whose memory bound is below nought, whose largest shortfall or give is
/// below nought, one of whose ranges has its least above its most, or whose costs pass the
/// bound of reading 22. `step_differs` for a request counted in another step than the
/// scheme's. `piece_range` for a break point's charge outside the declared charges, or a
/// stretch of infinite order above nought when the scheme refuses it. `width_range` for a
/// standing give with such a stretch. Then the refusals of the walk: a refusal the scheme
/// gives, passed on; `scheme_range` for a number it gives back outside its declaration;
/// `length_range`, from Numbers, for an overrun or a place too wide to state, or a line whose
/// glue adds up to more stretch or shrink than a length holds, even when it fits exactly.
///
/// Used by: the desktop host's comparison of lines; the builder's checks in
/// `tests/cases/build_cases.rs`.
pub fn break_paragraph(request: &Request, scheme: &dyn Scheme) -> Result<Answer, Refusal> {
    let declaration = scheme.declaration();
    check_declaration(&declaration)?;
    if request.step() != declaration.step {
        return Err(Refusal::StepDiffers);
    }
    let refuses_infinite = declaration.infinite_stretch == InfiniteStretch::Refused;
    for piece in request.pieces() {
        let allowed = match piece {
            Piece::BreakPoint(point) => {
                declaration.charges.least <= point.charge
                    && point.charge <= declaration.charges.most
            }
            Piece::Glue(glue) => !(refuses_infinite && is_infinite(glue)),
            Piece::Box { .. } | Piece::Tab => true,
        };
        if !allowed {
            return Err(Refusal::PieceRange);
        }
    }
    let infinite_standing = request
        .widths()
        .iter()
        .any(|width| is_infinite(&width.standing_give));
    if refuses_infinite && infinite_standing {
        return Err(Refusal::WidthRange);
    }
    let (walked, method, fallback_reason) = choose_lines(request, scheme, &declaration)?;
    let lines = walked
        .lines
        .iter()
        .map(|chosen| set::set_line(request, scheme, chosen));
    Ok(Answer {
        lines: lines.collect::<Result<_, _>>()?,
        method,
        fallback_reason,
        total: walked.total,
        work: walked.work,
        rest: walked.rest,
    })
}

/// Chooses the lines by the way of searching the request asks for, and says by which method
/// they were reached and, when the fallback set them, why.
fn choose_lines(
    request: &Request,
    scheme: &dyn Scheme,
    declaration: &Declaration,
) -> Result<(Walked, Method, Option<FallbackReason>), Refusal> {
    let reason = match request.way_of_searching() {
        WayOfSearching::FirstFit => None,
        WayOfSearching::WholeParagraph => {
            match whole_paragraph::run(request, scheme, declaration) {
                Ok(walked) => {
                    // Only a line that splits a word too wide for it, or overruns, has a finding.
                    let is_legal = walked.lines.iter().all(|line| line.finding.is_none());
                    let reason = (!is_legal).then_some(FallbackReason::NoLegalAnswer);
                    return Ok((walked, Method::WholeParagraph, reason));
                }
                Err(NotFound::Refused(refusal)) => return Err(refusal),
                Err(NotFound::FellBack(reason)) => match scheme.fallback() {
                    FallbackRun::FirstFitFromStart | FallbackRun::FirstFitWhereStuck => {
                        Some(reason)
                    }
                },
            }
        }
    };
    let walked = first_fit::run(request, scheme, declaration)?;
    Ok((walked, Method::FirstFit, reason))
}

/// Checks a scheme's declaration against the breaker's published ranges, and for nothing
/// else (reading 21).
fn check_declaration(declaration: &Declaration) -> Result<(), Refusal> {
    let charges = declaration.charges.least <= declaration.charges.most;
    let scores = declaration.scores.least <= declaration.scores.most;
    let costs = declaration.costs.least <= declaration.costs.most;
    let costs_bounded =
        -MOST_COST <= declaration.costs.least.0 && declaration.costs.most.0 <= MOST_COST;
    let bound = declaration
        .most_memory_difference
        .is_none_or(|most| most.0 >= 0);
    let step = declaration.step.top() > 0;
    let most = declaration.most_shortfall_or_give.count() >= 0;
    if charges && scores && costs && costs_bounded && bound && step && most {
        Ok(())
    } else {
        Err(Refusal::SchemeRange)
    }
}

/// Whether a glue has a stretch of infinite order above nought.
fn is_infinite(glue: &Glue) -> bool {
    let stretch = glue.stretch;
    [stretch.fil, stretch.fill, stretch.filll]
        .iter()
        .any(|order| order.count() > 0)
}
