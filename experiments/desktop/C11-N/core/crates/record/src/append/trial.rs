//! Shared opening checks for trials and independently requested appends.
//! Used by: trusted hosts checking proposed changes.
use super::{Judgment, Request, admit, split};
use crate::{CheckedState, NotYetBuilt, RecordError, Report, TitleEdit, open_file};
use std::path::Path;
use verity_document::{Identity, Write};

/// Evidence the author reviewed, in addition to the command's expected seal.
/// Used by: callers retaining an exact opening across a proposal.
#[derive(Clone, Copy, Debug)]
pub struct EditBasis<'a> {
    /// Project containing the reviewed revision.
    pub project: [u8; 32],
    /// Opening conditions, including recovery and outstanding findings.
    pub report: &'a Report,
}

/// A fresh opening with its non-writing decision. Holds no file or reservation.
/// Used by: hosts explaining what was checked.
#[derive(Debug)]
pub struct EditTrial {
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

impl EditBasis<'_> {
    /// Reopen read-only, verify this basis and run the writer's actual checks.
    /// The result cannot be submitted as a write or used to bypass a future check.
    ///
    /// # Errors
    /// Returns the original opening or admission refusal with its evidence.
    /// Used by: preview hosts.
    pub fn trial(self, path: &Path, edit: TitleEdit) -> Result<EditTrial, RecordError> {
        self.inspect(path, Request::Title(edit), |_, _| {})
    }

    /// Run the same admission checks as a grouped append on a read-only opening.
    ///
    /// # Errors
    /// Reports stale openings and original command or metadata refusals.
    /// Used by: trusted native group builders.
    pub fn trial_group(
        self,
        path: &Path,
        edit: crate::GroupEdit,
    ) -> Result<EditTrial, RecordError> {
        self.trial_group_with(path, edit, |_, _| {})
    }

    /// Visit each successful command's raw writes and reads in order, including
    /// empty slices for an unchanged command. A later refusal can still discard
    /// the group. An unsupported opening can stop before the first command.
    /// This read-only observer never runs under the append lock.
    ///
    /// # Errors
    /// Returns the same opening and admission refusals as `trial_group`.
    /// Used by: Door when comparing a selected preview with Record.
    pub fn trial_group_with(
        self,
        path: &Path,
        edit: crate::GroupEdit,
        observe: impl FnMut(&[Write], &[Identity]),
    ) -> Result<EditTrial, RecordError> {
        self.inspect(path, Request::Group(edit), observe)
    }

    /// Submit a whole group for one locked append. Recheck all commands under lock.
    ///
    /// # Errors
    /// Preserves the failing member, admission or disk failure and available evidence.
    /// Used by: trusted authors requesting a save.
    pub fn append_group(
        self,
        path: &Path,
        edit: crate::GroupEdit,
    ) -> Result<crate::AppendOutcome, RecordError> {
        super::append_checked(
            &mut crate::disk::LocalDisk,
            path,
            Request::Group(edit),
            Some(self),
        )
    }

    /// Recompute a group under the writer lock and require the exact ordered
    /// writes shown at review. None means the reviewed effects did not match
    /// a fresh append decision. Nothing has been written in that case.
    /// The trusted caller must bind the commands, actor, time and sources.
    ///
    /// # Errors
    /// Preserves opening, admission and storage failures including uncertainty.
    /// Used by: Door when confirming a ready group.
    pub fn append_matching_group(
        self,
        path: &Path,
        edit: crate::GroupEdit,
        expected: &[Write],
    ) -> Result<Option<crate::AppendOutcome>, RecordError> {
        let mut disk = crate::disk::LocalDisk;
        let current = super::locked(&mut disk, path, Request::Group(edit), Some(self))?;
        if matches!(&current.judgment,Judgment::Append{writes,..} if writes==expected) {
            return current.finish(&mut disk).map(Some);
        }
        Ok(None)
    }

    /// Open a fresh read handle without taking a writer lock.
    /// Used by: both trial forms.
    fn inspect(
        self,
        path: &Path,
        edit: Request,
        observe: impl FnMut(&[Write], &[Identity]),
    ) -> Result<EditTrial, RecordError> {
        let view = open_file(path)?;
        let remaining = view.remaining;
        let (_, state) = split(view);
        let outcome = match admit((&state, remaining), edit, Some(self), observe) {
            Ok(Judgment::Nothing) => TrialOutcome::NothingToAdd,
            Ok(Judgment::Inspect(reason)) => TrialOutcome::InspectionOnly(reason),
            Ok(Judgment::Append { writes, .. }) => TrialOutcome::Ready(writes),
            Err((name, cause)) => return Err(RecordError::checked(name, cause, state)),
        };
        Ok(EditTrial { state, outcome })
    }

    /// Submit an actual title command against the reviewed opening. Lock and
    /// inspect again before judging it. No prior trial result is trusted.
    ///
    /// # Errors
    /// Reports a changed basis, ordinary writer refusal or unresolved storage error.
    /// Used by: trusted hosts explicitly requesting a title append.
    pub fn append(self, path: &Path, edit: TitleEdit) -> Result<crate::AppendOutcome, RecordError> {
        super::append_checked(
            &mut crate::disk::LocalDisk,
            path,
            Request::Title(edit),
            Some(self),
        )
    }
}
