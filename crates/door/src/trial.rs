//! Let Record judge one supported proposal without granting a write path.
//! Used by: trusted native hosts after reviewing a private group.
use super::{Input, Preview, group::Opening};
use std::path::Path;
use verity_document::{Change, Identity};
use verity_record::{RecordError, SourceName, TitleBasis, TitleEdit, TitleTrial, TrialOutcome};

/// Limits of the current bridge and original evidence from Record.
/// Used by: callers distinguishing preview-only work from a judged title edit.
#[derive(Debug)]
pub enum TitleTrialError {
    /// A new project has no existing file revision.
    Unsaved,
    /// The complete proposed sequence must be one title command.
    NotOneTitle,
    /// The one-based decision input cannot be represented by this writer.
    UnsupportedInput(usize),
    /// Preserve the original cause and available evidence, including stale state.
    Record(Box<RecordError>),
    /// Record and the private member disagree about the actual writes.
    DifferentWrites,
}

impl Preview {
    /// Reopen a saved project read-only and ask Record to try this exact title edit.
    /// A title answer used in the decision names the project. Browsing alone adds no
    /// source. No trial publishes changes, reserves a file or confers edit authority.
    /// Only a trusted host may choose the path. Even a stale request can return
    /// the current file's full state. Keep this evidence inside the host.
    ///
    /// # Errors
    /// Refuses unsupported proposals, unrepresentable inputs, changed openings,
    /// Record refusals and a discrepancy between the preview and the writer.
    /// Used by: trusted title review callers.
    pub fn trial_title(
        &self,
        path: &Path,
        actor: u64,
        time: Option<i64>,
    ) -> Result<TitleTrial, TitleTrialError> {
        let Opening::Saved(decision, report) = &self.opening else {
            return Err(TitleTrialError::Unsaved);
        };
        let [member] = self.members() else {
            return Err(TitleTrialError::NotOneTitle);
        };
        let Change::SetTitle(title) = member.command() else {
            return Err(TitleTrialError::NotOneTitle);
        };
        let base = decision.base();
        let basis = TitleBasis {
            project: base.project,
            report,
        };
        let edit = TitleEdit {
            expected: base.applied,
            actor,
            time,
            title: title.clone(),
            worked_from: title_sources(self.inputs())?,
            given: Vec::new(),
        };
        let trial = basis
            .trial(path, edit)
            .map_err(|error| TitleTrialError::Record(Box::new(error)))?;
        let agrees = match &trial.outcome {
            TrialOutcome::Ready(writes) => writes == member.writes(),
            TrialOutcome::NothingToAdd => member.writes().is_empty(),
            TrialOutcome::InspectionOnly(_) => true,
        };
        if !agrees {
            return Err(TitleTrialError::DifferentWrites);
        }
        Ok(trial)
    }
}

/// Refuse unsupported dependencies instead of widening them to the whole project.
/// Used by: the title trial.
fn title_sources(inputs: &[Input]) -> Result<Vec<SourceName>, TitleTrialError> {
    if let Some(index) = inputs
        .iter()
        .position(|input| !matches!(input, Input::Title))
    {
        return Err(TitleTrialError::UnsupportedInput(index.saturating_add(1)));
    }
    if inputs.is_empty() {
        return Ok(Vec::new());
    }
    Ok(vec![SourceName::Thing(Identity::PROJECT)])
}
