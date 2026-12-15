//! Let Record judge supported proposals without granting a write path.
//! Used by: trusted native hosts after reviewing a private group.
use super::{Input, Preview, ReadSource, group::Opening};
use std::path::Path;
use verity_document::{Change, Identity, Write};
use verity_record::{
    EditBasis, EditTrial, GroupEdit, RecordError, SourceName, TitleBasis, TitleEdit, TitleTrial,
    TrialOutcome,
};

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
            worked_from: project_sources(self.inputs())
                .map_err(TitleTrialError::UnsupportedInput)?,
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
/// Used by: title and group trials.
fn project_sources(inputs: &[Input]) -> Result<Vec<SourceName>, usize> {
    if let Some(index) = inputs
        .iter()
        .position(|input| !matches!(input, Input::Title))
    {
        return Err(index.saturating_add(1));
    }
    if inputs.is_empty() {
        return Ok(Vec::new());
    }
    Ok(vec![SourceName::Thing(Identity::PROJECT)])
}

/// Why a selected sequence could not be checked as one saved change.
/// Used by: trusted proposal review hosts.
#[derive(Debug)]
pub enum GroupTrialError {
    /// The private draft has no saved opening.
    Unsaved,
    /// One-based decision input with no faithful representation yet.
    UnsupportedInput(usize),
    /// Original refusal including current opening evidence when available.
    Record(Box<RecordError>),
    /// First one-based difference in raw member writes or reads.
    DifferentMember(usize),
}

impl Preview {
    /// Try the complete selected group against the reviewed file without writing.
    /// Check raw effects before Record joins or cancels writes. Keep the returned
    /// opening inside the trusted host. A trial grants no authority to save.
    ///
    /// # Errors
    /// Reports unsupported inputs, changed openings, Record refusals and
    /// the first disagreement with the member evidence.
    /// Used by: native hosts after selecting and reviewing the proposed edits.
    pub fn trial_group(
        &self,
        path: &Path,
        actor: u64,
        time: Option<i64>,
    ) -> Result<EditTrial, GroupTrialError> {
        use GroupTrialError as Error;
        let Opening::Saved(decision, report) = &self.opening else {
            return Err(Error::Unsaved);
        };
        let base = decision.base();
        let basis = EditBasis {
            project: base.project,
            report,
        };
        let edit = GroupEdit {
            expected: base.applied,
            actor,
            time,
            worked_from: project_sources(self.inputs()).map_err(Error::UnsupportedInput)?,
            commands: self.members().iter().map(|m| m.command().clone()).collect(),
        };
        let mut check = Comparison::default();
        let trial = basis
            .trial_group_with(path, edit, |writes, reads| {
                check.observe(self.members(), writes, reads);
            })
            .map_err(|error| Error::Record(Box::new(error)))?;
        check.finish(self.members(), &trial.outcome)?;
        Ok(trial)
    }
}

/// Compare borrowed evidence before Record joins neighbouring writes.
/// Used by: the grouped trial.
#[derive(Default)]
struct Comparison {
    seen: usize,
    different: Option<usize>,
}

impl Comparison {
    /// Used by: Record's read-only observer.
    fn observe(&mut self, members: &[super::Member], writes: &[Write], reads: &[Identity]) {
        let agrees = members.get(self.seen).is_some_and(|member| {
            let ids = member.reads().iter().map(|source| match source {
                ReadSource::Opening(id) | ReadSource::Created(id) => id,
            });
            member.writes() == writes && ids.eq(reads)
        });
        self.seen = self.seen.saturating_add(1);
        if !agrees {
            self.different.get_or_insert(self.seen);
        }
    }

    /// An unsupported opening can stop before the first member.
    /// Used by: the grouped trial.
    fn finish(
        self,
        members: &[super::Member],
        outcome: &TrialOutcome,
    ) -> Result<(), GroupTrialError> {
        if let Some(index) = self.different {
            return Err(GroupTrialError::DifferentMember(index));
        }
        if self.seen < members.len() && !matches!(outcome, TrialOutcome::InspectionOnly(_)) {
            return Err(GroupTrialError::DifferentMember(
                self.seen.saturating_add(1),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Identity, Input, SourceName, project_sources};

    #[test]
    fn grouped_sources_keep_only_consumed_answers_and_refuse_unknowns() {
        assert_eq!(project_sources(&[]), Ok(vec![]));
        assert_eq!(
            project_sources(&[Input::Title, Input::Title]),
            Ok(vec![SourceName::Thing(Identity::PROJECT)])
        );
        assert_eq!(
            project_sources(&[Input::Title, Input::Outside([0; 32]), Input::Title]),
            Err(2)
        );
    }

    #[test]
    fn grouped_comparison_names_first_missing_extra_or_changed_member() -> Result<(), String> {
        use super::{Comparison, GroupTrialError::DifferentMember, TrialOutcome};
        use crate::{Capture, DraftChange};
        let book = Capture::open(std::path::Path::new("../record/tests/fixtures/atlas.bin"))
            .map_err(|e| format!("{e:?}"))?;
        let decision = book
            .decision(book.revision().ok_or("revision")?)
            .map_err(|e| format!("{e:?}"))?;
        let group = book.group(decision).map_err(|e| format!("{e:?}"))?;
        let group = group
            .apply(DraftChange::SetTitle("Atlas".into()))
            .map_err(|e| format!("{e:?}"))?;
        let group = group
            .apply(DraftChange::SetTitle("Menu".into()))
            .map_err(|e| format!("{e:?}"))?;
        let members = group.members();
        let writes = members.last().ok_or("member")?.writes();
        let ready = TrialOutcome::Ready(writes.to_vec());
        let start = || {
            let mut check = Comparison::default();
            check.observe(members, &[], &[]);
            check
        };
        let missing = start();
        assert!(matches!(
            missing.finish(members, &ready),
            Err(DifferentMember(2))
        ));
        let mut wrong_write = start();
        wrong_write.observe(members, &[], &[]);
        wrong_write.observe(members, &[], &[]);
        assert!(matches!(
            wrong_write.finish(members, &ready),
            Err(DifferentMember(2))
        ));
        let mut wrong_read = start();
        wrong_read.observe(members, writes, &[Identity::PROJECT]);
        assert!(matches!(
            wrong_read.finish(members, &ready),
            Err(DifferentMember(2))
        ));
        let mut extra = start();
        extra.observe(members, writes, &[]);
        extra.observe(members, &[], &[]);
        assert!(matches!(
            extra.finish(members, &ready),
            Err(DifferentMember(3))
        ));
        Ok(())
    }
}
