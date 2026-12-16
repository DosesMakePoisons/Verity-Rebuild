//! A read-only caller. Ties follow the caller's order, pages follow the author's.
//! Used by: the local program and its direct tests.

use verity_document::Identity;
use verity_door::{Capture, Facts, Question, ReadError, Replay, Revision};

/// A refused question and an inconsistent answer have different meanings.
/// Used by: the example's process boundary.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Failure {
    Refused(ReadError),
    Inconsistent,
}

/// Count every candidate, then ask for pages of the winner alone.
/// Used by: the caller that returns just the format, count and first page.
pub(super) fn choose(
    capture: &Capture,
    base: Revision,
    candidates: &[Identity],
) -> Result<Option<(Identity, usize, Identity)>, Failure> {
    let ask = |question| {
        capture
            .ask(base, Replay::Complete, question)
            .map_err(Failure::Refused)
    };
    let mut winner = None;
    let mut best = 0;
    for candidate in candidates {
        let ids = std::slice::from_ref(candidate);
        let answer = ask(Question::CountFormatUsers(ids))?;
        let Facts::UserCount(count) = answer.facts() else {
            return Err(Failure::Inconsistent);
        };
        if *count > best {
            best = *count;
            winner = Some(candidate);
        }
    }
    let Some(format) = winner else {
        // An empty selection must still check the caller's base and replay coverage.
        if candidates.is_empty() {
            ask(Question::CountFormatUsers(&[]))?;
        }
        return Ok(None);
    };
    let answer = ask(Question::FormatUsers(std::slice::from_ref(format)))?;
    let Facts::Users(rows) = answer.facts() else {
        return Err(Failure::Inconsistent);
    };
    match rows.first() {
        Some(&(page, used)) if used == *format && rows.len() == best => {
            Ok(Some((used, best, page)))
        }
        _ => Err(Failure::Inconsistent),
    }
}
