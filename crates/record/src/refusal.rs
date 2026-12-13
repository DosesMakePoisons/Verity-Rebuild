//! Fixed names and sentences for Record refusals and findings.
//! Used by: file creation, inspection and append.

/// A refusal or finding in the Record brief's tables of names.
/// Used by: callers interpreting `FileRefusal` and `FileFinding`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RecordRefusal {
    /// Add 2.
    ChangeRefused,
    /// Dmg 1.
    WordNeeded,
    /// Add 4, Rol 2, Rol 4.
    UnknownActor,
    /// Add 5.
    NameNotFound,
    /// Add 4.
    GivenNotAllowed,
    /// Rec 7.
    JournalFull,
    /// Rec 8.
    RecordTooLarge,
    /// Rec 8.
    StateTooLarge,
    /// Wri 7.
    ChangedElsewhere,
    /// Rol 3.
    NameNotAllowed,
    /// Add 4, Sea 9.
    TimeNotAllowed,
    /// Add 6, Wri 6.
    DiskRefused,
    /// Wri 6.
    WriteOutcomeUnknown,
    /// Opn 1, Rop 2.
    FileNotRead,
    /// Wri 3.
    FileExists,
    /// Opn 1, Wri 3.
    OpenElsewhere,
    /// Opn 3.
    NotASave,
    /// Opn 7.
    NoSnapshotReadable,
    /// Opn 4.
    NewerForm,
    /// Opn 4.
    NewerLayout,
    /// Opn 2.
    UnsoundRun,
    /// Opn 2.
    HeaderUnsound,
    /// Opn 5.
    RecordOutOfTurn,
    /// Opn 5.
    RecordMissing,
    /// Opn 5.
    DoesNotJoin,
    /// Und 2, Rol 2, Opn 6.
    DoesNotFit,
    /// Opn 7.
    StateBroken,
    /// Opn 7.
    SnapshotUnreadable,
    /// Ast 2.
    AssetBytesMissing,
    /// `InTheWay::Field` (absent from the brief table).
    FieldNotSupported,
    /// Opn 11.
    NotByTheRules,
    /// Gen 8.
    WorkingFault,
    /// Gen 3. A malformed in-memory row supplied to `open_document`.
    MalformedField,
}

impl RecordRefusal {
    /// The fixed name carried by a refusal or finding.
    /// Used by: `FileRefusal::record`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ChangeRefused => "change_refused",
            Self::WordNeeded => "word_needed",
            Self::UnknownActor => "unknown_actor",
            Self::NameNotFound => "name_not_found",
            Self::GivenNotAllowed => "given_not_allowed",
            Self::JournalFull => "journal_full",
            Self::RecordTooLarge => "record_too_large",
            Self::StateTooLarge => "state_too_large",
            Self::ChangedElsewhere => "changed_elsewhere",
            Self::NameNotAllowed => "name_not_allowed",
            Self::TimeNotAllowed => "time_not_allowed",
            Self::DiskRefused => "disk_refused",
            Self::WriteOutcomeUnknown => "write_outcome_unknown",
            Self::FileNotRead => "file_not_read",
            Self::FileExists => "file_exists",
            Self::OpenElsewhere => "open_elsewhere",
            Self::NotASave => "not_a_save",
            Self::NoSnapshotReadable => "no_snapshot_readable",
            Self::NewerForm => "newer_form",
            Self::NewerLayout => "newer_layout",
            Self::UnsoundRun => "unsound_run",
            Self::HeaderUnsound => "header_unsound",
            Self::RecordOutOfTurn => "record_out_of_turn",
            Self::RecordMissing => "record_missing",
            Self::DoesNotJoin => "does_not_join",
            Self::DoesNotFit => "does_not_fit",
            Self::StateBroken => "state_broken",
            Self::SnapshotUnreadable => "snapshot_unreadable",
            Self::AssetBytesMissing => "asset_bytes_missing",
            Self::FieldNotSupported => "field_not_supported",
            Self::NotByTheRules => "not_by_the_rules",
            Self::WorkingFault => "working_fault",
            Self::MalformedField => "malformed_field",
        }
    }

    /// The sentence paired with this name in the file report.
    /// Used by: `FileRefusal::record`.
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::ChangeRefused => "One of the changes cannot be made, so none was.",
            Self::WordNeeded => "This file is damaged, and your word is needed to go on.",
            Self::UnknownActor => "Nobody of that number is on this project's roll.",
            Self::NameNotFound => "This change names a source that is not in the document.",
            Self::GivenNotAllowed => "Something given with this change is too large or misnamed.",
            Self::JournalFull => "This project can hold no more records.",
            Self::RecordTooLarge => "This is too large to save as one step.",
            Self::StateTooLarge => "This would make the document too large.",
            Self::ChangedElsewhere => "Another program has changed this open file.",
            Self::NameNotAllowed => "That name is empty, too long or holds a barred character.",
            Self::TimeNotAllowed => "A record cannot hold that time.",
            Self::DiskRefused => "The disk could not be written.",
            Self::WriteOutcomeUnknown => "The write may have reached the file.",
            Self::FileNotRead => "That file could not be read.",
            Self::FileExists => "There is already a file of that name.",
            Self::OpenElsewhere => "This file is open in another program.",
            Self::NotASave => "No Verity project can be found in this file.",
            Self::NoSnapshotReadable => "The document in this file cannot be built.",
            Self::NewerForm => "This project was saved by a newer Verity.",
            Self::NewerLayout => "This file is laid out by a newer Verity.",
            Self::UnsoundRun => "Part of this file is unfinished or damaged and was not used.",
            Self::HeaderUnsound => "The start of this file is damaged.",
            Self::RecordOutOfTurn => "A change in this file is out of its order and was not used.",
            Self::RecordMissing => "One or more changes are missing from this file.",
            Self::DoesNotJoin => "A change in this file does not follow from the one before it.",
            Self::DoesNotFit => "A change here does not fit the document.",
            Self::StateBroken => "A change in this file would have left the document broken.",
            Self::SnapshotUnreadable => {
                "A whole state saved in this file is broken and was passed over."
            }
            Self::AssetBytesMissing => "The bytes of a picture or font are lost or wrong.",
            Self::FieldNotSupported => "A saved field is not supported by this version.",
            Self::NotByTheRules => "A change in this file breaks Verity's rules and was not used.",
            Self::WorkingFault => "Verity reached a point in its records it should never reach.",
            Self::MalformedField => "A field in the document is malformed.",
        }
    }
}

/// Limits named in decision 23 that Record currently reports.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum LimitMet {
    RecordBytes,
    GivenItems,
    GivenBytes,
    Time,
    Label,
}

impl LimitMet {
    /// The last column of decision 23, as carried by `InTheWay::Limit`.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::RecordBytes => "record_bytes",
            Self::GivenItems => "given_items",
            Self::GivenBytes => "given_bytes",
            Self::Time => "time",
            Self::Label => "label",
        }
    }
}
