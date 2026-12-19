//! Owned inputs, capability limits and evidence for a one-shot append.
//! Used by: `append_title`, `append_io::commit` and `tests/cases/title_append.rs`.
use crate::types::ProjectId;
use crate::{Actor, Position, Report, SealedRecord, UnsupportedRecord};
use std::num::NonZeroU8;
use verity_document::{Document, Identity, Write};

/// A non-typing title command with Record's author metadata.
/// Used by: `append::append_on`, `append::judge`.
#[derive(Clone, Debug)]
pub struct TitleEdit {
    /// Sealed revision the author saw when composing this edit, from the opening report.
    /// Used by: `append::append_on`.
    pub expected: SealedRecord,
    /// Existing actor on the roll.
    /// Used by: `append::judge`.
    pub actor: u64,
    /// Exact optional time.
    /// Used by: `append::judge`.
    pub time: Option<i64>,
    /// Exact proposed UTF-8 title.
    /// Used by: `append::judge`.
    pub title: String,
    /// Explicit input names, in caller order. This alpha can append only when the
    /// normalized names identify just the project. Empty input may leave the reader
    /// unable to replay the recorded metadata and yield `NotYetBuilt::MetadataOutsideReader`.
    /// Used by: `append::judge`.
    pub worked_from: Vec<SourceName>,
    /// Optional labelled byte strings, in caller order.
    /// Used by: `append::judge`.
    pub given: Vec<(String, Vec<u8>)>,
}
/// Trusted commands resolved in execution order, on one reviewed revision.
/// Used by: native callers preparing a grouped trial or append.
#[derive(Clone, Debug)]
pub struct GroupEdit {
    /// Exact sealed revision the author reviewed.
    pub expected: SealedRecord,
    /// Existing actor on the roll.
    pub actor: u64,
    /// Optional timestamp for this one change.
    pub time: Option<i64>,
    /// Commands in author order. A later command can name earlier creations.
    pub commands: Vec<verity_document::Change>,
    /// Explicit source names. Record merges Document's reads and drops local creations.
    pub worked_from: Vec<SourceName>,
}
/// A thing, a positive numbered list on a thing, or the whole-document sentinel.
/// Used by: `append::is_valid_source`, `append_wire::encode_source`.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum SourceName {
    /// The thing itself.
    /// Used by: `append::is_valid_source`, `append_wire::encode_source`.
    Thing(Identity),
    /// A list belonging to the thing.
    /// Carries the owning identity followed by the positive list number.
    /// Used by: `append::is_valid_source`, `append_wire::encode_source`.
    List(Identity, NonZeroU8),
    /// Dependency on the whole document.
    /// Used by: `append::is_valid_source`, `append_wire::encode_source`.
    WholeDocument,
}
/// Why the writer returned the checked state without appending a change.
/// Used by: `AppendOutcome::InspectionOnly`, `append::judge`.
#[derive(Debug, PartialEq, Eq)]
pub enum NotYetBuilt {
    /// Registering assets requires separate verified payload handling.
    AssetRegistration,
    /// The writer could not prove an ordinary start and supported history.
    /// Used by: `append::find_unsupported_start`.
    StartingFileRequired,
    /// Replay stopped at a physically joined operation.
    /// Used by: `append::find_unsupported_start`.
    UnprovedHistory {
        /// First unapplied position.
        /// Used by: `append::find_unsupported_start`.
        first: Position,
    },
    /// The new part would reach the size that requires a checkpoint.
    /// Used by: `append::judge`.
    CheckpointOutsidePilot,
    /// Valid metadata that the title reader cannot yet replay.
    /// Used by: `append::judge`.
    MetadataOutsideReader,
}
/// Owned evidence from a checked opening.
/// Used by: `append::ordinary_snapshot_bytes`, `RecordError::checked`.
#[derive(Clone, Debug)]
pub struct CheckedState {
    /// Verified project identifier.
    /// Used by: `append::ordinary_snapshot_bytes`.
    pub project: ProjectId,
    /// Checked roll.
    /// Used by: `append::ordinary_snapshot_bytes`.
    pub roll: Vec<Actor>,
    /// Last checked document and ceiling.
    /// Used by: `append::ordinary_snapshot_bytes`.
    pub document: Document,
    /// Starting snapshot head.
    /// Used by: `append::ordinary_snapshot_bytes`.
    pub starting_snapshot: SealedRecord,
    /// Time of the starting snapshot.
    /// Used by: `append::ordinary_snapshot_bytes`.
    pub snapshot_time: Option<i64>,
    /// Physical and application evidence.
    /// Used by: `append::ordinary_snapshot_bytes`, `RecordError::checked`.
    pub report: Report,
    /// First joined operation beyond this reader, if reached.
    /// Used by: `append::find_unsupported_start`.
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
    /// Used by: `append::append_on`.
    NothingToAdd {
        /// Unchanged head.
        /// Used by: `append::append_on`.
        head: SealedRecord,
        /// The complete opening evidence, including any outstanding damage.
        /// Used by: `append::append_on`.
        state: Box<CheckedState>,
    },
    /// Inspected and left the file intact.
    /// Used by: `append::append_on`.
    InspectionOnly {
        /// Missing prerequisite.
        /// Used by: `append::append_on`.
        reason: NotYetBuilt,
        /// Last checked state.
        /// Used by: `append::append_on`.
        state: Box<CheckedState>,
    },
}
/// Candidate identity and full intended extent in an unresolved attempt.
/// Used by: `append_io::commit`, `append_io::report_uncertain_append`.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct AttemptedAppend {
    /// Intended record head.
    /// Used by: `append_io::report_uncertain_append`.
    pub head: SealedRecord,
    /// First byte of the attempted part.
    /// Used by: `append_io::report_uncertain_append`.
    pub start: u64,
    /// Exclusive intended file length.
    /// Used by: `append_io::commit`.
    pub end: u64,
}
/// A storage error with its stage in execution order.
/// Used by: `append_io::store_error`, `RecordError::errors`.
#[derive(Debug, PartialEq, Eq)]
pub struct StorageError {
    /// Failed operation.
    /// Used by: `append_io::report_uncertain_append`.
    pub operation: StorageOperation,
    /// Operating-system words or injected equivalent.
    /// Used by: `append_io::report_uncertain_append`.
    pub words: String,
}

/// A failed disk operation, in execution order.
/// Used by: `StorageError::operation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageOperation {
    /// Read the locked extent. Used by: `StorageOperation::name`.
    Length,
    /// Position the writer. Used by: `StorageOperation::name`.
    Seek,
    /// Append the requested bytes. Used by: `StorageOperation::name`.
    Write,
    /// Flush the change. Used by: `StorageOperation::name`.
    Finish,
    /// Verify ownership of the tail. Used by: `StorageOperation::name`.
    RollbackVerify,
    /// Cut the verified tail. Used by: `StorageOperation::name`.
    RollbackTruncate,
    /// Flush the restored extent. Used by: `StorageOperation::name`.
    RollbackFinish,
    /// Reopen under the original lock. Used by: `StorageOperation::name`.
    RecoveryOpen,
    /// Check the reopened identity. Used by: `StorageOperation::name`.
    RecoveryIdentity,
    /// Inspect the reopened bytes. Used by: `StorageOperation::name`.
    RecoveryRead,
}
impl StorageOperation {
    /// Stable operation spelling for diagnostic logs.
    /// Used by: `append_io::report_uncertain_append`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Seek => "seek",
            Self::Write => "write",
            Self::Finish => "finish",
            Self::RollbackVerify => "rollback_verify",
            Self::RollbackTruncate => "rollback_truncate",
            Self::RollbackFinish => "rollback_finish",
            Self::RecoveryOpen => "recovery_open",
            Self::RecoveryIdentity => "recovery_identity",
            Self::RecoveryRead => "recovery_read",
        }
    }
}

/// What a fresh inspection proved after a write whose durability remains unknown.
/// Used by: `RecordError::recovery`.
#[derive(Debug)]
pub enum Recovery {
    /// The intended first save and a fresh check of the destination.
    /// Used by: `write::recovery`.
    Publication {
        /// Intended first save, even if no file could be observed.
        /// Used by: `write::recovery`.
        intended: crate::Created,
        /// Fresh result, independent of durability.
        /// Used by: `write::recovery`.
        observed: PublicationCheck,
    },
    /// A fresh read reached the attempted append.
    /// Used by: `append_io::report_uncertain_append`.
    AttemptVisible,
    /// A fresh read found just the previous revision, without a new tail.
    /// Used by: `append_io::report_uncertain_append`.
    PriorVisible,
    /// The file reopened, but the attempted change could not be verified.
    /// Used by: `append_io::report_uncertain_append`.
    UnverifiedTail,
    /// No fresh observation. The checked state predates the write. See the failed disk step.
    /// Used by: `append_io::report_uncertain_append`.
    NotObserved,
    /// The new inspection refused the file. The outer checked state predates the write.
    /// Used by: `append_io::report_uncertain_append`.
    InspectionFailed {
        /// Actual typed refusal during recovery.
        /// Used by: `append_io::rebuild`.
        refusal: Box<crate::FileRefusal>,
        /// Evidence from the failed new inspection, when available.
        /// Used by: `append_io::rebuild`.
        report: Option<Box<Report>>,
    },
}

/// Result of reopening the intended destination after a publication problem.
/// Used by: `Recovery::Publication`.
#[derive(Debug)]
pub enum PublicationCheck {
    /// Entire project, seal and extent agree, with no findings. Used by: `write::recovery`.
    Verified,
    /// The destination opened but did not match. Used by: `write::recovery`.
    Different,
    /// The destination could not be inspected. Used by: `write::recovery`.
    Unreadable(Box<crate::FileRefusal>),
}
