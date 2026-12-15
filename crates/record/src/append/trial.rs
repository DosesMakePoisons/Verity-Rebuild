//! Shared opening checks for a title trial and an independently requested append.
//! Used by: trusted hosts checking proposed title changes.
use super::{Judgment, admit, split};
use crate::{CheckedState, NotYetBuilt, RecordError, Report, TitleEdit, open_file};
use std::path::Path;
use verity_document::Write;

/// Evidence the author reviewed, in addition to the command's expected seal.
/// Used by: callers retaining an exact opening across a proposal.
#[derive(Clone, Copy, Debug)]
pub struct TitleBasis<'a> {
    /// Project containing the reviewed title.
    pub project: [u8; 32],
    /// Opening conditions, including recovery and outstanding findings.
    pub report: &'a Report,
}

/// A fresh opening with its non-writing decision. Holds no file or reservation.
/// Used by: hosts explaining what was checked.
#[derive(Debug)]
pub struct TitleTrial {
    /// Exact state before the proposed change.
    pub state: Box<CheckedState>,
    /// Result of admission, before any disk operation to publish the change.
    pub outcome: TrialOutcome,
}

/// A trial cannot establish whether a later write will succeed.
/// Used by: native callers comparing a proposal with the writer's judgment.
#[derive(Debug, PartialEq, Eq)]
pub enum TrialOutcome {
    /// The command changes no stored value.
    NothingToAdd,
    /// The opening or request is outside the current writer.
    InspectionOnly(NotYetBuilt),
    /// Normalized changes admitted at this opening. No new seal has been issued.
    Ready(Vec<Write>),
}

impl TitleBasis<'_> {
    /// Reopen read-only, verify this basis and run the writer's actual checks.
    /// The result cannot be submitted as a write or used to bypass a future check.
    ///
    /// # Errors
    /// Returns the original opening or admission refusal with its evidence.
    /// Used by: preview hosts.
    pub fn trial(self, path: &Path, edit: TitleEdit) -> Result<TitleTrial, RecordError> {
        let (_, state) = split(open_file(path)?);
        let outcome = match admit(&state, edit, Some(self)) {
            Ok(Judgment::Nothing) => TrialOutcome::NothingToAdd,
            Ok(Judgment::Inspect(reason)) => TrialOutcome::InspectionOnly(reason),
            Ok(Judgment::Append { writes, .. }) => TrialOutcome::Ready(writes),
            Err((name, cause)) => return Err(RecordError::checked(name, cause, state)),
        };
        Ok(TitleTrial { state, outcome })
    }

    /// Submit an actual title command against the reviewed opening. Lock and
    /// inspect again before judging it. No prior trial result is trusted.
    ///
    /// # Errors
    /// Reports a changed basis, ordinary writer refusal or unresolved storage error.
    /// Used by: trusted hosts explicitly requesting a title append.
    pub fn append(self, path: &Path, edit: TitleEdit) -> Result<crate::AppendOutcome, RecordError> {
        super::append_checked(&mut crate::disk::LocalDisk, path, edit, Some(self))
    }
}
