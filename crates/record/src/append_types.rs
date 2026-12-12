//! Owned inputs, capability limits and evidence for a one-shot append.
//! Used by: `append_title`, `append_io::commit` and `tests/cases/title_append.rs`.
use crate::RecordRefusal;
use crate::types::ProjectId;
use crate::{
    Actor, FileFailure, FileRefusal, InTheWay, Position, Report, SealedRecord, UnsupportedRecord,
};
use std::num::NonZeroU8;
use verity_document::{Document, Identity, Write};

/// A non-typing title command with Record's author metadata.
/// Used by: `append_title`, `append::judge`.
#[derive(Clone, Debug)]
pub struct TitleEdit {
    /// Existing actor on the roll.
    /// Used by: `append::judge`.
    pub actor: u64,
    /// Exact optional time.
    /// Used by: `append::judge`.
    pub time: Option<i64>,
    /// Exact proposed UTF-8 title.
    /// Used by: `append::judge`.
    pub title: String,
    /// Explicit input names, in caller order.
    /// Used by: `append::judge`.
    pub worked_from: Vec<SourceName>,
    /// Optional labelled byte strings, in caller order.
    /// Used by: `append::judge`.
    pub given: Vec<(String, Vec<u8>)>,
}
/// A thing, a positive numbered list on a thing, or the whole-document sentinel.
/// Used by: `append::valid_source`, `append_wire::source`.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum SourceName {
    /// The thing itself.
    /// Used by: `append::valid_source`, `append_wire::source`.
    Thing(Identity),
    /// A list belonging to the thing.
    /// Carries the owning identity followed by the positive list number.
    /// Used by: `append::valid_source`, `append_wire::source`.
    List(Identity, NonZeroU8),
    /// Dependency on the whole document.
    /// Used by: `append::valid_source`, `append_wire::source`.
    WholeDocument,
}
/// The prerequisite outside this proof's admitted domain.
/// Used by: `AppendOutcome::InspectionOnly`, `append::judge`.
#[derive(Debug, PartialEq, Eq)]
pub enum NotYetBuilt {
    /// Only the unmodified initial save is writable.
    /// Used by: `append::boundary`.
    StartingFileRequired,
    /// Replay stopped at a physically joined operation.
    /// Used by: `append::boundary`.
    UnprovedHistory {
        /// First unapplied position.
        /// Used by: `append::boundary`.
        first: Position,
    },
    /// Change would reach the pilot's fixed cadence ceiling.
    /// Used by: `append::judge`.
    CheckpointOutsidePilot,
    /// Valid metadata that the title reader cannot yet replay.
    /// Used by: `append::judge`.
    MetadataOutsideReader,
}
/// Owned evidence from a checked opening.
/// Used by: `append::ordinary`, `AppendFailure::checked`.
#[derive(Debug)]
pub struct CheckedState {
    /// Verified project identifier.
    /// Used by: `append::ordinary`.
    pub project: ProjectId,
    /// Checked roll.
    /// Used by: `append::ordinary`.
    pub roll: Vec<Actor>,
    /// Last checked document and ceiling.
    /// Used by: `append::ordinary`.
    pub document: Document,
    /// Starting snapshot head.
    /// Used by: `append::ordinary`.
    pub starting_snapshot: SealedRecord,
    /// Time of the starting snapshot.
    /// Used by: `append::ordinary`.
    pub snapshot_time: Option<i64>,
    /// Physical and application evidence.
    /// Used by: `append::ordinary`, `AppendFailure::checked`.
    pub report: Report,
    /// First joined operation beyond this reader, if reached.
    /// Used by: `append::boundary`.
    pub unsupported: Option<UnsupportedRecord>,
}
/// Successful or capability-limited disposition.
/// Used by: `append_title`, `title_append::process_entry`.
#[derive(Debug)]
pub enum AppendOutcome {
    /// A whole, finished append.
    /// Used by: `append_io::commit`, `title_append::process_entry`.
    Accepted {
        /// Project identifier.
        /// Used by: `append_io::commit`, `title_append::process_entry`.
        project: ProjectId,
        /// Accepted change head.
        /// Used by: `append_io::commit`, `title_append::process_entry`.
        change: SealedRecord,
        /// Finished extent.
        /// Used by: `append_io::commit`, `title_append::process_entry`.
        byte_len: u64,
        /// Normalized writes saved.
        /// Used by: `append_io::commit`, `title_append::process_entry`.
        writes: Vec<Write>,
    },
    /// A judged command changed no stored value.
    /// Used by: `append_title`.
    NothingToAdd {
        /// Unchanged head.
        /// Used by: `append_title`.
        head: SealedRecord,
    },
    /// Inspected and left the file intact.
    /// Used by: `append_title`.
    InspectionOnly {
        /// Missing prerequisite.
        /// Used by: `append_title`.
        reason: NotYetBuilt,
        /// Last checked state.
        /// Used by: `append_title`.
        state: Box<CheckedState>,
    },
}
/// Candidate identity and full intended extent in an unresolved attempt.
/// Used by: `append_io::commit`, `append_io::uncertain`.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct AttemptedAppend {
    /// Intended record head.
    /// Used by: `append_io::uncertain`.
    pub head: SealedRecord,
    /// First byte of the attempted part.
    /// Used by: `append_io::uncertain`.
    pub start: u64,
    /// Exclusive intended file length.
    /// Used by: `append_io::commit`.
    pub end: u64,
}
/// A storage error with its stage in execution order.
/// Used by: `append_io::store_error`, `AppendFailure::errors`.
#[derive(Debug, PartialEq, Eq)]
pub struct StorageError {
    /// Failed operation.
    /// Used by: `append_io::uncertain`.
    pub operation: &'static str,
    /// Operating-system words or injected equivalent.
    /// Used by: `append_io::uncertain`.
    pub words: String,
}
/// Refusal and any checked evidence retained after closing.
/// Used by: `append_title`, `append_io::commit`.
#[derive(Debug)]
pub struct AppendFailure {
    /// Fixed name, part, typed cause and sentence.
    /// Used by: `title_append::process_entry`.
    pub refusal: FileRefusal,
    /// Available inspection evidence.
    /// Used by: `AppendFailure::from`.
    pub report: Option<Box<Report>>,
    /// Available checked state.
    /// Used by: `AppendFailure::checked`, `tests/cases/title_append.rs`.
    pub state: Option<Box<CheckedState>>,
    /// Separately identified attempted change when its outcome is uncertain.
    /// Used by: `append_io::uncertain`.
    pub attempted: Option<AttemptedAppend>,
    /// Storage failures in operation order.
    /// Used by: `append_io::uncertain`.
    pub errors: Vec<StorageError>,
}
impl From<FileFailure> for AppendFailure {
    /// Transfers the file refusal and report without attaching checked state or an attempted change.
    /// Used by: `append_title` and `AppendFailure::checked`.
    fn from(failure: FileFailure) -> Self {
        Self {
            refusal: failure.refusal,
            report: failure.report,
            state: None,
            attempted: None,
            errors: vec![],
        }
    }
}
impl AppendFailure {
    pub(crate) fn checked(name: RecordRefusal, cause: InTheWay, state: Box<CheckedState>) -> Self {
        let failure = FileFailure::record(name, cause).reported(&state.report);
        Self {
            state: Some(state),
            ..failure.into()
        }
    }
}
