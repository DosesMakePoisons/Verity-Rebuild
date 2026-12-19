//! A trusted host opens a capture. Hand a restricted caller only a docket view.
//! File access and process isolation remain the host's responsibility.
//! A captured revision says nothing about later changes to a path or permission to edit.
//!
//! Used by: the Door integration cases.
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

/// Explicit, revision-bound caption exchange for magazines.
/// Used by: trusted reader view hosts.
pub mod caption;
mod confirmation;
mod decision;
mod discovery;
mod draft;
mod evidence;
/// Required object data shared by native hosts and exchange readers.
/// Used by: the package host and measurement changes.
pub mod extensions;
mod group;
mod lines;
/// Named measurements and revision-bound changes.
/// Used by: native fields and command-line callers.
pub mod measure;
mod proposal;
mod query;
mod recovery;
mod scope;
/// Revision-bound story trials for trusted hosts and read-only consumers.
/// Used by: text callers without a window.
pub mod story;
mod trial;
mod written;

use query::Pages;
use std::path::Path;
use verity_document::{PageLinks, Refusal};
use verity_record::{Coverage, RecordError, Report, SealedRecord, UnsupportedRecord, open_file};

/// Review and explicit confirmation of a selected group at one destination.
/// Used by: trusted native hosts.
pub use confirmation::{GroupReview, ReviewedGroup};
/// Explicit evidence kept by a trusted caller considering an edit.
/// Used by: native proposal hosts.
pub use decision::{Decision, Input};
/// Versioned metadata for discovery through a specific handle.
/// Used by: adapters inspecting available reads.
pub use discovery::{DISCOVERY_VERSION, Operation, Projection};
/// Private working revisions for trusted builders.
/// Used by: native creation and preview callers.
pub use draft::{Draft, DraftChange, DraftError, DraftItem, FailedMember, WorkingState};
/// Ordered evidence from an explicitly recorded private group.
/// Used by: trusted construction and review hosts.
pub use group::{Group, Member, Preview, ReadSource};
/// A checked batch of format-user answers.
/// Used by: native and written adapters.
pub use lines::FormatBatch;
/// Whole suggestions chosen for private reconstruction.
/// Used by: trusted proposal hosts.
pub use proposal::{Choice, Proposal, ReviewError};
/// The three relationship reads and title inspection.
/// Used by: native read callers.
pub use query::{Facts, Question};
/// Docket-scoped format reads for restricted callers.
/// Used by: hosts granting metadata access.
pub use scope::{DocketAnswer, DocketCount, DocketGrant, DocketUsers, DocketView, Scope};

/// Limits on translating a private proposal into a Record trial.
/// Used by: trusted proposal hosts.
pub use trial::{GroupTrialError, TitleTrialError};

/// The first written read and its pre-dispatch diagnostics.
/// Used by: native adapters sharing Door's request spelling.
pub use written::{FormatUsers, NotAsked};

/// Project and applied seal. The same revision can have different recovery evidence.
/// Used by: callers retaining an exact base across reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revision {
    /// Project from the checked header or record.
    /// Used by: project selection.
    pub project: [u8; 32],
    /// Last record applied to the returned state.
    /// Used by: revision comparisons.
    pub applied: SealedRecord,
}

/// Which captured states can answer this question.
/// Used by: callers choosing whether to inspect an earlier state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Replay {
    /// Require replay through the captured end. Asset findings can still exist.
    /// Used by: readers requiring complete journal application.
    Complete,
    /// Accept the checked state even when later records could not be applied.
    /// Used by: recovery inspection.
    AllowPrefix,
}

/// Reason a read could not be answered at the requested revision.
/// Used by: callers distinguishing stale requests, partial replay and domain errors.
#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The project or applied record differs from the requested base.
    /// Used by: callers refreshing stale selections.
    DifferentRevision,
    /// Only a prefix could be applied. The capture carries the reason.
    /// Used by: complete replay callers.
    IncompleteReplay,
    /// The request exceeds the host's grant. No subject details are disclosed.
    /// Used by: restricted readers.
    OutsideGrant,
    /// Document rejected a subject or found a broken invariant.
    /// Used by: native diagnostics.
    Document(Refusal),
}

impl ReadError {
    /// Origin of the refusal, including delegated subject checks.
    /// Used by: callers presenting diagnostics.
    pub const fn part(&self) -> &'static str {
        match self {
            Self::DifferentRevision | Self::IncompleteReplay | Self::OutsideGrant => "door",
            Self::Document(reason) => reason.part(),
        }
    }

    /// Fixed name independent of wording.
    /// Used by: callers distinguishing refusal causes.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::DifferentRevision => "out_of_date",
            Self::IncompleteReplay => "incomplete_replay",
            Self::OutsideGrant => "outside_grant",
            Self::Document(reason) => reason.name(),
        }
    }
}

/// Immutable metadata from one open. No file handle or asset bytes are retained.
/// Used by: whole-project inspection.
pub struct Capture {
    pages: Pages,
    project: [u8; 32],
    report: Report,
    coverage: Coverage,
    unsupported: Option<UnsupportedRecord>,
}

impl Capture {
    /// A detached, validated base for a desktop publication.
    pub fn publication_base(&self) -> verity_document::Document {
        self.pages.document().clone()
    }
    /// Inspect the file once, retaining the checked state and evidence together.
    ///
    /// # Errors
    /// Returns Record's original failure if no readable state can be obtained.
    /// Used by: trusted native file callers.
    pub fn open(path: &Path) -> Result<Self, RecordError> {
        let file = open_file(path)?;
        Ok(Self {
            pages: Pages::Walk(file.document),
            project: file.project,
            report: file.report,
            coverage: file.coverage,
            unsupported: file.unsupported,
        })
    }

    /// Build optional lookup tables once for this capture. Retain the capture
    /// across reads to reuse them. Calling this again keeps the existing tables.
    /// Used by: native sessions with repeated relationship queries.
    #[must_use]
    pub fn with_page_links(mut self) -> Self {
        if let Pages::Walk(document) = self.pages {
            self.pages = Pages::Indexed(PageLinks::new(document));
        }
        self
    }

    /// Release lookup storage without reopening the file or changing its evidence.
    /// Used by: native sessions returning to occasional reads.
    #[must_use]
    pub fn without_page_links(mut self) -> Self {
        if let Pages::Indexed(links) = self.pages {
            self.pages = Pages::Walk(links.into_document());
        }
        self
    }

    /// Identify the state that can answer questions, even after a replay stop.
    /// Used by: callers preparing revision-bound queries.
    pub fn revision(&self) -> Option<Revision> {
        Some(Revision {
            project: self.project,
            applied: self.report.state_at?,
        })
    }

    /// Includes the last joined seal, first stop, findings and recovery warning.
    /// Used by: callers reporting the limits of a read.
    pub fn report(&self) -> &Report {
        &self.report
    }

    /// First joined record outside the reader's vocabulary, if any.
    /// Used by: callers explaining a stop without a damage warning.
    pub fn unsupported(&self) -> Option<&UnsupportedRecord> {
        self.unsupported.as_ref()
    }

    /// Extent applied by Record, independent of warnings and missing payloads.
    /// Used by: readers deciding whether to inspect a prefix.
    pub fn coverage(&self) -> Coverage {
        self.coverage
    }

    /// Whether Record applied history through the captured end.
    /// Missing assets and later changes to the path are separate questions.
    /// Used by: callers without a direct Record dependency.
    pub fn replay_complete(&self) -> bool {
        self.coverage == Coverage::Current
    }

    /// Check both read paths against the same captured evidence.
    /// Used by: `Capture::ask` and `Capture::docket_view`.
    fn check_read(&self, expected: Revision, replay: Replay) -> Result<(), ReadError> {
        if self.revision() != Some(expected) {
            return Err(ReadError::DifferentRevision);
        }
        if replay == Replay::Complete && !self.replay_complete() {
            return Err(ReadError::IncompleteReplay);
        }
        Ok(())
    }

    /// Check the base and coverage before looking up any subject.
    ///
    /// # Errors
    /// Refuses a different revision, disallowed prefix or invalid request as a whole.
    /// Used by: native inspection and relationship queries.
    pub fn ask<'a>(
        &'a self,
        expected: Revision,
        replay: Replay,
        question: Question<'a>,
    ) -> Result<Answer<'a>, ReadError> {
        self.check_read(expected, replay)?;
        self.answer(question)
    }

    /// Answer a list against this one immutable capture in request order.
    /// Even an empty list checks the base. Each question chooses its own read path.
    ///
    /// # Errors
    /// Returns the first refusal and no partial answers.
    /// Used by: native callers combining inspection, locations and relationships.
    pub fn ask_batch<'a>(
        &'a self,
        expected: Revision,
        replay: Replay,
        questions: &[Question<'a>],
    ) -> Result<Vec<Answer<'a>>, ReadError> {
        self.check_read(expected, replay)?;
        questions
            .iter()
            .map(|&question| self.answer(question))
            .collect()
    }

    /// Attach one request to the exact evidence checked for this call.
    /// Used by: `Capture::ask` and `Capture::ask_batch`.
    fn answer<'a>(&'a self, question: Question<'a>) -> Result<Answer<'a>, ReadError> {
        let facts = query::resolve(question, &self.pages).map_err(ReadError::Document)?;
        Ok(Answer {
            capture: self,
            question,
            facts,
        })
    }
}

/// The exact request and its evidence stay attached even for an empty result.
/// Used by: readers presenting or comparing an answer.
pub struct Answer<'a> {
    capture: &'a Capture,
    question: Question<'a>,
    facts: Facts<'a>,
}

impl<'a> Answer<'a> {
    /// Original state and evidence for this answer.
    /// Used by: views presenting replay status and findings.
    pub fn capture(&self) -> &'a Capture {
        self.capture
    }

    /// The original subjects, including those with no users.
    /// Used by: callers interpreting absence.
    pub fn question(&self) -> Question<'a> {
        self.question
    }

    /// Borrow the answer in project order.
    /// Used by: native callers displaying facts.
    pub fn facts(&self) -> &Facts<'a> {
        &self.facts
    }
}

#[cfg(test)]
extern crate self as verity_door;

#[cfg(test)]
#[path = "../tests/cases.rs"]
mod cases;
