//! A host reviews one immutable selection for a particular destination.
//! Used by: the trusted native host at explicit confirmation.
use super::{GroupTrialError, Preview};
use std::path::{Path, PathBuf};
use verity_document::Write;
use verity_record::{NotYetBuilt, TrialOutcome};

/// Only a ready trial can present an edit for confirmation.
/// Used by: hosts deciding what to display after a grouped trial.
#[must_use]
pub enum GroupReview<'a> {
    /// All effects cancel. No action is required.
    NothingToAdd,
    /// The opening or change exceeds the current writer's scope.
    InspectionOnly(NotYetBuilt),
    /// These exact effects can be presented to the person deciding.
    Ready(ReviewedGroup<'a>),
}

/// Borrow the selected commands and sources. No open file, grant or
/// reservation survives the trial. Dropping the review cancels it.
/// Used by: trusted native hosts retaining the person's proposed edit.
#[must_use]
pub struct ReviewedGroup<'a> {
    preview: &'a Preview,
    destination: PathBuf,
    actor: u64,
    time: Option<i64>,
    writes: Vec<Write>,
}

impl Preview {
    /// Bind a trusted host's destination before the read-only trial. This
    /// fixes the path spelling across working-directory changes. The host
    /// remains responsible for path access and permission to edit.
    ///
    /// # Errors
    /// Returns a path error or the exact group trial failure.
    /// Used by: trusted hosts reviewing a selected group.
    pub fn review_group(
        &self,
        path: &Path,
        actor: u64,
        time: Option<i64>,
    ) -> Result<GroupReview<'_>, GroupTrialError> {
        let destination = std::path::absolute(path).map_err(GroupTrialError::Destination)?;
        let trial = self.trial_group(&destination, actor, time)?;
        Ok(match trial.outcome {
            TrialOutcome::NothingToAdd => GroupReview::NothingToAdd,
            TrialOutcome::InspectionOnly(limit) => GroupReview::InspectionOnly(limit),
            TrialOutcome::Ready(writes) => GroupReview::Ready(ReviewedGroup {
                preview: self,
                destination,
                actor,
                time,
                writes,
            }),
        })
    }
}

impl ReviewedGroup<'_> {
    /// Consume this review for one save attempt after explicit approval.
    /// The trusted host checks permission and consent. Record checks the
    /// opening and the ordered effects again under its writer lock.
    ///
    /// # Errors
    /// Preserve Record's evidence, including uncertain publication. Inspect
    /// that evidence before considering a fresh review or another attempt.
    /// Used by: trusted native hosts after approval.
    pub fn confirm(self) -> Result<verity_record::AppendOutcome, GroupTrialError> {
        let (basis, edit) = self.preview.group_request(self.actor, self.time)?;
        basis
            .append_matching_group(&self.destination, edit, &self.writes)
            .map_err(|error| GroupTrialError::Record(Box::new(error)))?
            .ok_or(GroupTrialError::DifferentEffects)
    }

    /// Exact selected members, opening report and decision inputs.
    /// Used by: confirmation displays.
    pub fn preview(&self) -> &Preview {
        self.preview
    }
    /// Absolute destination checked by the trial.
    /// Used by: confirmation displays.
    pub fn destination(&self) -> &Path {
        &self.destination
    }
    /// Actor from the reviewed roll and optional time supplied by the host.
    /// Used by: confirmation displays.
    pub fn attribution(&self) -> (u64, Option<i64>) {
        (self.actor, self.time)
    }
    /// Normalized effects of the whole group, in saved order.
    /// Used by: confirmation displays.
    pub fn writes(&self) -> &[Write] {
        &self.writes
    }
}
