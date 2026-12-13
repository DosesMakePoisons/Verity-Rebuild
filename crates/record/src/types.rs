//! Typed outcomes, saved actors and the evidence retained after a read or failed publication.
//! Used by: `create_new`, `open_file` and `Inspection::asset_bytes`.
use crate::RecordRefusal;
use crate::digest::Fingerprint;
use crate::{AttemptedAppend, CheckedState, FieldGroup, StorageError};
use verity_document::{Finding, Refusal};

/// Sea 9 gives the project identity the same width as a seal.
pub(crate) type ProjectId = [u8; crate::digest::FINGERPRINT_BYTES];

/// Actor kind carried on the saved roll.
/// Used by: `create_new`, `snapshot::parse_actor`.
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
    pub(crate) fn parse(number: i64) -> Option<Self> {
        Some(match number {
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
/// Used by: `snapshot::parse_first_actor`, `Inspection::roll`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    /// Stable actor number.
    /// Used by: `snapshot::parse_first_actor`.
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
/// Used by: `FileRefusal::cause`, `append::judge`.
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
    /// Used by: `append::collect_source_names`.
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
    /// Used by: `RecordError::read`, `native_file::diagnostic::detail`.
    System(String),
    /// Originating Document refusal.
    /// Used by: `create_new`, `native_file::diagnostic::detail`.
    Document(Refusal),
    /// Complete ordered findings from a rejected Document.
    /// Used by: `snapshot::restore_document`, `native_file::diagnostic::detail`.
    Findings(Vec<Finding>),
    /// Zero-based occurrence that could not be projected into a typed row.
    /// Used by: `open_document`, `foundation::expect_malformed`.
    MalformedField {
        /// Input occurrence.
        /// Used by: `foundation::expect_malformed`.
        row: usize,
    },
    /// Location of a populated foundation slot.
    /// Used by: `snapshot::restore_document`.
    Field {
        /// Input occurrence.
        /// Used by: `snapshot::restore_document`.
        row: usize,
        /// Kind of thing.
        /// Used by: `snapshot::restore_document`.
        kind: u8,
        /// Area of the row.
        /// Used by: `snapshot::restore_document`.
        group: FieldGroup,
        /// One-based slot.
        /// Used by: `snapshot::restore_document`.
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
    /// The same diagnostic returned when the operation has to stop.
    /// Used by: `Evidence::recovery_warning`, `native_file::diagnostic::evidence`.
    pub refusal: FileRefusal,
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
}
/// Evidence accumulated during inspection.
/// Used by: `Inspection::report`, `RecordError::reported`.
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
impl Report {
    /// Opn 8, Ast 2 and Dmg 1. Missing assets and warnings alone need no acknowledgement.
    /// Used by: `append::find_unsupported_start`, `append::judge`.
    pub fn word_needed(&self) -> bool {
        self.findings.iter().any(|finding| {
            finding.refusal.kind() != RefusalKind::Record(RecordRefusal::AssetBytesMissing)
        })
    }
}

/// The part that issued a diagnostic, including its own typed refusal.
/// Used by: `FileRefusal::kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalKind {
    /// A Record rule, even when the cause includes a Document refusal.
    /// Used by: `FileRefusal::record`.
    Record(RecordRefusal),
    /// A refusal passed through from Document at creation.
    /// Used by: `FileRefusal::document`.
    Document(Refusal),
}

/// The four fields of Gen 3, shared by a refusal and a finding.
/// Used by: `RecordError::record`, `native_file::diagnostic::refusal`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRefusal {
    pub(crate) kind: RefusalKind,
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
impl FileRefusal {
    /// Match the originating rule without interpreting its printed name or its cause.
    /// Used by: `tests/cases/journal_read.rs`, `tests/native_file/publication.rs`.
    pub const fn kind(&self) -> RefusalKind {
        self.kind
    }

    /// Gen 3 keeps Document's identity, diagnostic and details together at creation.
    pub(crate) fn document(origin: Refusal) -> Self {
        Self {
            kind: RefusalKind::Document(origin),
            part: origin.part(),
            name: origin.name(),
            sentence: origin.sentence(),
            cause: InTheWay::Document(origin),
        }
    }

    /// Pair the fixed name and sentence at the point a diagnostic leaves Record.
    fn record(name: RecordRefusal, cause: InTheWay) -> Self {
        Self {
            kind: RefusalKind::Record(name),
            part: "record",
            name: name.name(),
            sentence: name.sentence(),
            cause,
        }
    }
}
/// A Record operation failed. File operations also retain any available recovery evidence.
/// Used by: `open_document`, `create_new`, `open_file`, `Inspection::asset_bytes`, `append_title`.
#[derive(Debug)]
pub struct RecordError {
    /// Originating refusal.
    /// Used by: `write::recovery`.
    pub refusal: Box<FileRefusal>,
    /// Evidence available when the operation stopped.
    /// Used by: `write::recovery`.
    pub report: Option<Box<Report>>,
    /// Available checked state.
    /// Used by: `RecordError::checked`, `tests/cases/title_append.rs`.
    pub state: Option<Box<CheckedState>>,
    /// Separately identified attempted change when its outcome is uncertain.
    /// Used by: `append_io::report_uncertain_append`.
    pub attempted: Option<AttemptedAppend>,
    /// Storage failures in operation order.
    /// Used by: `append_io::report_uncertain_append`.
    pub errors: Vec<StorageError>,
}
impl RecordError {
    /// Before any inspection or write, only the original diagnostic is available.
    pub(crate) fn new(refusal: FileRefusal) -> Self {
        Self {
            refusal: Box::new(refusal),
            report: None,
            state: None,
            attempted: None,
            errors: Vec::new(),
        }
    }
    /// Keep the report available independently of the checked state returned to the writer.
    pub(crate) fn checked(name: RecordRefusal, cause: InTheWay, state: Box<CheckedState>) -> Self {
        let mut failure = Self::record(name, cause).reported(&state.report);
        failure.state = Some(state);
        failure
    }
    pub(crate) fn record(name: RecordRefusal, cause: InTheWay) -> Self {
        Self::new(FileRefusal::record(name, cause))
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
        Self::record(
            RecordRefusal::FileNotRead,
            InTheWay::System(error.to_string()),
        )
    }
}
/// The Record brief ("Top numbers" and decision 23) sets the limit at 2^53 - 1
/// so tools that read numbers as doubles can represent every permitted whole exactly.
pub(crate) const MAX_NUMBER: i64 = 9_007_199_254_740_991;
pub(crate) fn is_valid_name(name: &str) -> bool {
    (1..=200).contains(&name.chars().count())
        && !name.starts_with(char::is_whitespace)
        && !name.ends_with(char::is_whitespace)
        && !name
            .chars()
            .any(|character| character.is_control() || matches!(character, '\u{2028}' | '\u{2029}'))
}

pub(crate) fn finding(
    name: RecordRefusal,
    extent: (u64, u64),
    neighbors: (Option<u64>, Option<u64>),
    cause: InTheWay,
) -> FileFinding {
    FileFinding {
        refusal: FileRefusal::record(name, cause),
        offset: extent.0,
        byte_count: extent.1,
        before: neighbors.0,
        after: neighbors.1,
    }
}
