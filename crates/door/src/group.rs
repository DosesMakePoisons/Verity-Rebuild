//! Optional recording of private edits. Only Record can judge a save.
//! Used by: trusted builders retaining commands and evidence for review.

use super::evidence::{Evidence, ProjectText};
use super::{Capture, Decision, Draft, DraftChange, FailedMember, Input, ReadError, WorkingState};
use verity_document::{Change, Identity, ProjectStart, Refusal, Write};
use verity_record::Report;

/// Origin of an identity Document read to compute a value. A row present at
/// opening may also have been modified by an earlier member.
/// Used by: callers separating opening rows from local creations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadSource {
    /// Existed in the saved document or new project defaults.
    Opening(Identity),
    /// Made by an earlier member, with no identity in the opening.
    Created(Identity),
}

/// One checked command and its unmodified, ordered Document evidence.
/// Used by: proposal reviewers and future Record comparison.
#[derive(Debug, PartialEq, Eq)]
pub struct Member {
    command: Change,
    writes: Evidence,
    reads: Vec<ReadSource>,
}

impl Member {
    /// All numeric targets belong to this one execution.
    /// Used by: callers displaying the resolved request.
    pub fn command(&self) -> &Change {
        &self.command
    }

    /// Empty on a no-op. Includes every creation and removal in write order.
    /// Borrowing project writes retains their expanded text for this member.
    /// Used by: callers inspecting effects.
    pub fn writes(&self) -> &[Write] {
        self.writes.slice()
    }

    /// Compare raw effects without retaining the expanded project strings.
    /// Used by: title and group trials.
    pub(super) fn matches_writes(&self, writes: &[Write]) -> bool {
        self.writes.matches(writes)
    }

    /// Newly allocated identities in result order.
    /// Used by: proposal selection.
    pub(super) fn creations(&self) -> impl Iterator<Item = Identity> + '_ {
        self.writes.creations()
    }

    #[cfg(test)]
    pub(super) fn has_expanded_write(&self) -> bool {
        self.writes.has_expanded_write()
    }

    /// Examine this command's effects without retaining expanded project text.
    /// Used by: reviewers walking one member at a time.
    pub fn visit_writes(&self, visit: impl FnMut(&Write)) {
        self.writes.visit(visit);
    }

    /// Document's explicit non-written source rows, in reported order.
    /// Used by: callers distinguishing these from user decision inputs.
    pub fn reads(&self) -> &[ReadSource] {
        &self.reads
    }
}

/// A new project or the complete evidence behind a saved starting point.
/// Used by: private groups retaining the exact basis for reconstruction.
pub(super) enum Opening {
    New(Box<ProjectStart>, Vec<Input>),
    Saved(Decision, Box<Report>),
}

/// Opt in to retaining the commands and results of an entire private draft.
/// Used by: hosts preparing a reviewable group.
#[must_use]
pub struct Group {
    opening: Opening,
    draft: Draft,
    project: ProjectText,
    members: Vec<Member>,
}

/// A finished sequence of private changes. No write authority or disk prediction.
/// Used by: hosts inspecting the whole sequence after the draft ends.
#[must_use]
pub struct Preview {
    pub(super) opening: Opening,
    members: Vec<Member>,
    state: WorkingState,
}

impl Capture {
    /// Start recording from a decision at this complete revision. A decision names
    /// the project and seal. The report is pinned here, from this capture, even
    /// when the decision came from another opening with the same revision.
    ///
    /// # Errors
    /// Rejects a stale decision or incomplete replay.
    /// Used by: saved-project builders.
    pub fn group(&self, decision: Decision) -> Result<Group, ReadError> {
        let draft = self.draft(decision.base())?;
        Ok(Group {
            opening: Opening::Saved(decision, Box::new(self.report().clone())),
            draft,
            members: Vec::new(),
            project: ProjectText::default(),
        })
    }
}

impl Group {
    /// Start recording from new project defaults.
    ///
    /// # Errors
    /// Preserves Document's creation refusal.
    /// Used by: headless construction.
    pub fn new(start: ProjectStart) -> Result<Self, Refusal> {
        let draft = Draft::new(start.clone())?;
        Ok(Self {
            opening: Opening::New(Box::new(start), Vec::new()),
            draft,
            members: Vec::new(),
            project: ProjectText::default(),
        })
    }

    /// Record bytes used for the group as a whole. The host keeps the original.
    /// Used by: recognition tools and importers.
    pub fn use_outside(&mut self, bytes: &[u8]) {
        match &mut self.opening {
            Opening::New(_, inputs) => {
                inputs.push(Input::Outside(verity_record::fingerprint(bytes)));
            }
            Opening::Saved(decision, _) => decision.use_outside(bytes),
        }
    }

    /// Read the current working state and bind references without escaping the group.
    /// Used by: callers choosing subsequent members.
    pub fn draft(&self) -> &Draft {
        &self.draft
    }

    /// Retained outcomes so far, including no-ops.
    /// Used by: callers inspecting effects before continuing.
    pub fn members(&self) -> &[Member] {
        &self.members
    }

    /// Append one command. A refusal consumes the group with no partial result.
    ///
    /// # Errors
    /// Returns the one-based position and first cause.
    /// Used by: trusted native builders.
    pub fn apply(self, change: DraftChange<'_>) -> Result<Self, FailedMember> {
        let command = self.draft.command(change)?;
        self.record(command)
    }

    /// Keep the request and evidence together, without reapplying the member.
    /// Used by: bound commands in a private group.
    pub(super) fn record(mut self, command: Change) -> Result<Self, FailedMember> {
        let (writes, reads) = self.draft.advance(command.clone())?;
        let reads = reads.into_iter().map(|id| self.source(id)).collect();
        self.members.push(Member {
            command,
            writes: self.project.capture(writes),
            reads,
        });
        Ok(self)
    }

    /// Classify each explicit Document read against the immutable opening.
    /// Used by: member recording.
    fn source(&self, id: Identity) -> ReadSource {
        if self.draft.at_opening(id) {
            ReadSource::Opening(id)
        } else {
            ReadSource::Created(id)
        }
    }

    /// Stop accepting members. Preserve intermediate writes even when they cancel.
    /// Used by: callers reviewing a complete group before any save judgment.
    pub fn finish(self) -> Preview {
        Preview {
            opening: self.opening,
            members: self.members,
            state: self.draft.state(),
        }
    }
}

impl Preview {
    /// Last private revision and number of members that changed it.
    /// Used by: callers identifying the reviewed state.
    pub fn state(&self) -> &WorkingState {
        &self.state
    }

    /// Starting project definition when there was no saved base. See `inputs` for group inputs.
    /// Used by: new project hosts.
    pub fn start(&self) -> Option<&ProjectStart> {
        match &self.opening {
            Opening::New(start, _) => Some(start),
            Opening::Saved(..) => None,
        }
    }

    /// Saved opening evidence, including recovery and asset findings.
    /// Used by: callers checking a saved preview.
    pub fn report(&self) -> Option<&Report> {
        match &self.opening {
            Opening::New(..) => None,
            Opening::Saved(_, report) => Some(report),
        }
    }

    /// Explicit inputs for this group, including retained fingerprints.
    /// Used by: callers explaining why the sequence was requested.
    pub fn inputs(&self) -> &[Input] {
        match &self.opening {
            Opening::New(_, inputs) => inputs,
            Opening::Saved(decision, _) => decision.inputs(),
        }
    }

    /// Complete sequence including no-ops, in caller order.
    /// Used by: hosts reviewing or replaying a group.
    pub fn members(&self) -> &[Member] {
        &self.members
    }

    /// Visit every effect in execution order, including those that later cancel.
    /// Only the current project write needs to be expanded for the visitor.
    /// Used by: hosts inspecting large previews without keeping each borrow.
    pub fn visit_writes(&self, mut visit: impl FnMut(&Write)) {
        for member in &self.members {
            member.visit_writes(&mut visit);
        }
    }

    /// Joined effects in execution order, before any Record normalization.
    /// Each project write borrowed here remains expanded for this preview.
    /// For one pass over a large group use the visitor.
    /// Used by: hosts displaying creations, removals and modifications.
    pub fn writes(&self) -> impl Iterator<Item = &Write> {
        self.members.iter().flat_map(Member::writes)
    }
}
