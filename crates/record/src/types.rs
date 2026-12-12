//! Typed outcomes, saved actors and the evidence retained after a read or failed publication.
//! Used by: `create_new`, `inspect_first_file` and `Inspection::asset_bytes`.
use crate::FieldGroup;
use crate::digest::Fingerprint;
use verity_document::{Finding, Refusal};

/// Sea 9 gives the project identity the same width as a seal.
pub(crate) type ProjectId = [u8; crate::digest::FINGERPRINT_BYTES];

/// Actor kind carried on the saved roll.
/// Used by: `create_new`, `snapshot::actor`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ActorKind {
    /// Human author.
    /// Used by: `ActorKind::parse`, `ActorKind::number`.
    Person = 1,
    /// Script.
    /// Used by: `ActorKind::parse`, `ActorKind::number`.
    Script = 2,
    /// Plugin.
    /// Used by: `ActorKind::parse`, `ActorKind::number`.
    Plugin = 3,
    /// AI.
    /// Used by: `ActorKind::parse`, `ActorKind::number`.
    Ai = 4,
    /// Other program.
    /// Used by: `ActorKind::parse`, `ActorKind::number`.
    OtherProgram = 5,
    /// Importer.
    /// Used by: `ActorKind::parse`, `ActorKind::number`.
    Importer = 6,
}
impl ActorKind {
    pub(crate) fn parse(n: i64) -> Option<Self> {
        Some(match n {
            1 => Self::Person,
            2 => Self::Script,
            3 => Self::Plugin,
            4 => Self::Ai,
            5 => Self::OtherProgram,
            6 => Self::Importer,
            _ => return None,
        })
    }
    pub(crate) fn number(self) -> i64 {
        match self {
            Self::Person => 1,
            Self::Script => 2,
            Self::Plugin => 3,
            Self::Ai => 4,
            Self::OtherProgram => 5,
            Self::Importer => 6,
        }
    }
}
/// One actor on the roll.
/// Used by: `snapshot::first_actor`, `Inspection::roll`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    /// Stable actor number.
    /// Used by: `snapshot::first_actor`.
    pub identity: u64,
    /// Declared kind.
    /// Used by: `write::initial_evidence`, `tests/native_file/publication.rs`.
    pub kind: ActorKind,
    /// Exact saved name.
    /// Used by: `tests/native_file/publication.rs`.
    pub name: String,
}
/// Record number and its verified seal.
/// Used by: `Report::last_joined`, `Report::state_at`, `Created::head`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SealedRecord {
    /// One-based record number.
    /// Used by: `Walk::apply`.
    pub number: u64,
    /// Fingerprint of its seal form.
    /// Used by: `Walk::apply`.
    pub seal: Fingerprint,
}
/// Published initial save.
/// Used by: `create_new`, `write::recovery`.
#[derive(Debug)]
pub struct Created {
    /// Project identity.
    /// Used by: `write::recovery`.
    pub project: ProjectId,
    /// Total published size.
    /// Used by: `write::recovery`.
    pub byte_len: u64,
    /// Initial snapshot's revision.
    /// Used by: `write::recovery`.
    pub head: SealedRecord,
}
/// Extent of the recovered state.
/// Used by: `Inspection::coverage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// Reaches the last record in the captured extent.
    /// Used by: `Walk::finish`.
    Current,
    /// Earlier checked Document available for inspection.
    /// Used by: `Walk::finish`.
    Prefix,
}
/// First unapplied position.
/// Used by: `Report::first_unapplied`, `Walk::stop`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Position {
    /// Start of unapplied bytes.
    /// Used by: `tests/native_file/reports.rs`.
    pub offset: u64,
    /// Number if established.
    /// Used by: `tests/native_file/reports.rs`.
    pub number: Option<u64>,
}
/// Structured evidence accompanying the fixed diagnostic name.
/// Used by: `FileFinding::cause`, `FileRefusal::cause`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InTheWay {
    /// No further information.
    /// Used by: `create_new`, `Walk::apply`.
    None,
    /// Document refused the indicated one-based author command.
    /// Used by: `append::judge`.
    Change {
        /// One-based index in the change.
        /// Used by: `append::judge`.
        command: usize,
        /// Original Document refusal, including its identity or limit.
        /// Used by: `append::judge`.
        refusal: Refusal,
    },
    /// Actor number as supplied by the caller.
    /// Used by: `append::judge`.
    Actor(u64),
    /// First offending explicit source.
    /// Used by: `append::names`.
    Source(crate::SourceName),
    /// Verified newer file version.
    /// Used by: `Walk::version`, `native_file::diagnostic::detail`.
    Version {
        /// Version in its verified prefix.
        /// Used by: `Walk::version`, `native_file::diagnostic::detail`.
        found: i64,
        /// Largest supported version.
        /// Used by: `Walk::version`, `native_file::diagnostic::detail`.
        supported: i64,
    },
    /// Operating system's words.
    /// Used by: `FileFailure::read`, `native_file::diagnostic::detail`.
    System(String),
    /// Originating Document refusal.
    /// Used by: `create_new`, `native_file::diagnostic::detail`.
    Document(Refusal),
    /// Complete ordered findings from a rejected Document.
    /// Used by: `snapshot::issue`, `native_file::diagnostic::detail`.
    Findings(Vec<Finding>),
    /// Location of a populated foundation slot.
    /// Used by: `snapshot::issue`.
    Field {
        /// Input occurrence.
        /// Used by: `snapshot::issue`.
        row: usize,
        /// Kind of thing.
        /// Used by: `snapshot::issue`.
        kind: u8,
        /// Area of the row.
        /// Used by: `snapshot::issue`.
        group: FieldGroup,
        /// One-based slot.
        /// Used by: `snapshot::issue`.
        slot: usize,
    },
    /// Fingerprint of unavailable bytes.
    /// Used by: `Inspection::asset_bytes`, `native_file::diagnostic::detail`.
    Fingerprint(Fingerprint),
    /// Name of a limit.
    /// Used by: `create_new`.
    Limit(&'static str),
}
/// One finding with its exact on-disk extent.
/// Used by: `Report::findings`, `native_file::diagnostic::evidence`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFinding {
    /// Originating part.
    /// Used by: `native_file::diagnostic::evidence`.
    pub part: &'static str,
    /// Stable diagnostic.
    /// Used by: `native_file::diagnostic::evidence`.
    pub name: &'static str,
    /// User-facing description.
    /// Used by: `native_file::diagnostic::evidence`.
    pub sentence: &'static str,
    /// Start byte.
    /// Used by: `native_file::reports::finding`.
    pub offset: u64,
    /// Number of bytes covered, zero at a break.
    /// Used by: `native_file::diagnostic::evidence`.
    pub byte_count: u64,
    /// Preceding record if known.
    /// Used by: `tests/cases/physical.rs`.
    pub before: Option<u64>,
    /// Following record if known.
    /// Used by: `tests/cases/physical.rs`.
    pub after: Option<u64>,
    /// Typed details.
    /// Used by: `native_file::diagnostic::evidence`.
    pub cause: InTheWay,
}
/// Evidence accumulated during inspection.
/// Used by: `Inspection::report`, `FileFailure::reported`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Size obtained from the read handle.
    /// Used by: `Walk::scan`, `write::recovery`.
    pub captured_len: u64,
    /// Exclusive end of the contiguous verified prefix.
    /// Used by: `write::recovery`.
    pub verified_end: u64,
    /// Last joined record, including joins against a reconstructed header (Opn 5).
    /// Used by: `Walk::apply`, `tests/native_file/reports.rs`.
    pub last_joined: Option<SealedRecord>,
    /// Record supplying the checked Document.
    /// Used by: `write::recovery`.
    pub state_at: Option<SealedRecord>,
    /// Start of the first unapplied bytes.
    /// Used by: `Walk::stop`, `Walk::finish`.
    pub first_unapplied: Option<Position>,
    /// Ordered findings.
    /// Used by: `native_file::reports::finding`.
    pub findings: Vec<FileFinding>,
    /// Human-readable recovery warning.
    /// Used by: `write::recovery`.
    pub warning: Option<String>,
}
/// Refusal returned at a file boundary.
/// Used by: `FileFailure::record`, `native_file::diagnostic::refusal`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRefusal {
    /// Originating part.
    /// Used by: `native_file::diagnostic::refusal`.
    pub part: &'static str,
    /// Stable diagnostic.
    /// Used by: `native_file::diagnostic::refusal`.
    pub name: &'static str,
    /// User-facing explanation.
    /// Used by: `native_file::diagnostic::refusal`.
    pub sentence: &'static str,
    /// Typed details.
    /// Used by: `native_file::diagnostic::refusal`.
    pub cause: InTheWay,
}
/// Failure with any available inspection evidence.
/// Used by: `create_new`, `inspect_first_file`, `Inspection::asset_bytes`.
#[derive(Debug)]
pub struct FileFailure {
    /// Originating refusal.
    /// Used by: `write::recovery`.
    pub refusal: FileRefusal,
    /// Evidence available when the operation stopped.
    /// Used by: `write::recovery`.
    pub report: Option<Box<Report>>,
}
impl FileFailure {
    pub(crate) fn record(name: &'static str, cause: InTheWay) -> Self {
        Self {
            refusal: FileRefusal {
                part: "record",
                name,
                sentence: sentence(name),
                cause,
            },
            report: None,
        }
    }
    pub(crate) fn reported(mut self, report: &Report) -> Self {
        self.report = Some(Box::new(report.clone()));
        self
    }
    #[allow(
        clippy::needless_pass_by_value,
        reason = "Result::map_err transfers the operating system error to this adapter."
    )]
    pub(crate) fn read(error: std::io::Error) -> Self {
        Self::record("file_not_read", InTheWay::System(error.to_string()))
    }
}
pub(crate) fn sentence(name: &str) -> &'static str {
    match name {
        "change_refused" => "One of the changes cannot be made, so none was.",
        "word_needed" => "This file is damaged, and your word is needed to go on.",
        "unknown_actor" => "Nobody of that number is on this project's roll.",
        "name_not_found" => "This change names a source that is not in the document.",
        "given_not_allowed" => "Something given with this change is too large or misnamed.",
        "journal_full" => "This project can hold no more records.",
        "record_too_large" => "This is too large to save as one step.",
        "state_too_large" => "This would make the document too large.",
        "changed_elsewhere" => "Another program has changed this open file.",
        "name_not_allowed" => "That name is empty, too long or holds a barred character.",
        "time_not_allowed" => "A record cannot hold that time.",
        "disk_refused" => "The disk could not be written.",
        "write_outcome_unknown" => "The write may have reached the file.",
        "file_not_read" => "That file could not be read.",
        "file_exists" => "There is already a file of that name.",
        "open_elsewhere" => "This file is open in another program.",
        "not_a_save" => "No Verity project can be found in this file.",
        "no_snapshot_readable" => "The document in this file cannot be built.",
        "newer_form" => "This project was saved by a newer Verity.",
        "newer_layout" => "This file is laid out by a newer Verity.",
        "unsound_run" => "Part of this file is unfinished or damaged and was not used.",
        "header_unsound" => "The start of this file is damaged.",
        "record_out_of_turn" => "A change in this file is out of its order and was not used.",
        "record_missing" => "One or more changes are missing from this file.",
        "does_not_join" => "A change in this file does not follow from the one before it.",
        "does_not_fit" => "A change here does not fit the document.",
        "state_broken" => "A change in this file would have left the document broken.",
        "snapshot_unreadable" => "A whole state saved in this file is broken and was passed over.",
        "asset_bytes_missing" => "The bytes of a picture or font are lost or wrong.",
        "field_not_supported" => "A saved field is not supported by this version.",
        "not_by_the_rules" => "A change in this file breaks Verity's rules and was not used.",
        "leftover_beside" => "A file from a save that did not finish lies beside this one.",
        _ => "Verity reached a point in its records it should never reach.",
    }
}
/// The Record brief ("Top numbers" and decision 23) sets the limit at 2^53 - 1
/// so tools that read numbers as doubles can represent every permitted whole exactly.
pub(crate) const MAX_NUMBER: i64 = 9_007_199_254_740_991;
pub(crate) fn valid_name(name: &str) -> bool {
    (1..=200).contains(&name.chars().count())
        && !name.starts_with(char::is_whitespace)
        && !name.ends_with(char::is_whitespace)
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
}

pub(crate) fn finding(
    name: &'static str,
    extent: (u64, u64),
    neighbors: (Option<u64>, Option<u64>),
    cause: InTheWay,
) -> FileFinding {
    FileFinding {
        part: "record",
        name,
        sentence: sentence(name),
        offset: extent.0,
        byte_count: extent.1,
        before: neighbors.0,
        after: neighbors.1,
        cause,
    }
}
