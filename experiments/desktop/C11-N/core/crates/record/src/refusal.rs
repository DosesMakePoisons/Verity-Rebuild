//! Fixed names and sentences for Record refusals and findings.
//! Used by: file creation, inspection and append.

/// A refusal or finding that Record reports by a fixed name.
/// Used by: callers interpreting `FileRefusal` and `FileFinding`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RecordRefusal {
    /// Add 2. Document rejected the proposed command.
    /// Used by: `append::judge`.
    ChangeRefused,
    /// Dmg 1. Damage requires the author's acknowledgement before the edit.
    /// Used by: `append::judge`.
    WordNeeded,
    /// Add 4, Rol 2, Rol 4. The maker is absent from the checked roll.
    /// Used by: `append::judge`.
    UnknownActor,
    /// Add 5. An explicit source identifies no such row or list.
    /// Used by: `append::collect_source_names`.
    NameNotFound,
    /// Add 4. A supplied item exceeds a limit or has an invalid or repeated label.
    /// Used by: `append::check_given`.
    GivenNotAllowed,
    /// Rec 7. Reserved for an exhausted record number range. This writer never raises it.
    /// Used by: `RecordRefusal::name`, `RecordRefusal::sentence`.
    JournalFull,
    /// Rec 8. The change exceeds the limit with undo space reserved, or its size or the
    /// resulting file length cannot be represented.
    /// Used by: `append::change_size`, `append_io::commit`.
    RecordTooLarge,
    /// Rec 8. A reachable state cannot fit in a snapshot.
    /// Used by: `append::check_snapshot`.
    StateTooLarge,
    /// Wri 7. The checked revision differs from the expected one, or the locked file grew or shrank.
    /// Used by: `append::append_on`, `append_io::commit`.
    ChangedElsewhere,
    /// Rol 3. The supplied actor name fails the roll's spelling rules.
    /// Used by: `write::create_on`.
    NameNotAllowed,
    /// Add 4, Sea 9. The supplied time is outside the saved range.
    /// Used by: `append::judge`, `write::create_on`.
    TimeNotAllowed,
    /// Add 6, Wri 6. Storage failed without leaving an unresolved write.
    /// Used by: `append_io::disk_error`, `write::disk_error`.
    DiskRefused,
    /// Wri 6. The operation could not confirm which bytes will survive.
    /// Used by: `append_io::report_uncertain_append`, `write::recovery`.
    WriteOutcomeUnknown,
    /// Opn 1, Rop 2. The file could not be opened or read as required.
    /// Used by: `RecordError::read`.
    FileNotRead,
    /// The alpha reader cannot verify the file within its metadata or work limits.
    /// Used by: `RecordError::reader_limit`.
    ReaderLimit,
    /// Wri 3. Another file already holds the requested name.
    /// Used by: `Publication::collision`.
    FileExists,
    /// Opn 1, Wri 3. Another handle prevented the writer from claiming the file.
    /// Used by: `append_io::open_locked`.
    OpenElsewhere,
    /// Opn 3. The captured bytes establish no project with an in-turn record.
    /// Used by: `inspect::finish`.
    NotASave,
    /// Opn 7. The project is known but no checked document can be recovered.
    /// Used by: `inspect::finish`.
    NoSnapshotReadable,
    /// Opn 4. A verified record prefix identifies a later form for this project.
    /// Used by: `Source::check_form`.
    NewerForm,
    /// Opn 4. A verified header prefix identifies a later file layout.
    /// Used by: `Source::accept_header`.
    NewerLayout,
    /// Opn 2. A run of bytes or a field in a saved row is malformed.
    /// Used by: `Evidence::run`, `project::malformed_field`.
    UnsoundRun,
    /// Opn 2. The header is damaged or absent at byte zero.
    /// Used by: `Evidence::part`, `Evidence::run`.
    HeaderUnsound,
    /// Opn 5. The record number did not advance beyond the preceding one in turn.
    /// Used by: `Evidence::out_of_turn`.
    RecordOutOfTurn,
    /// Opn 5. The next record in turn skipped at least one number.
    /// Used by: `chain::link`.
    RecordMissing,
    /// Opn 5. The record names a different predecessor seal.
    /// Used by: `chain::link`.
    DoesNotJoin,
    /// Und 2, Rol 2, Opn 6. The saved write cannot apply to the checked revision.
    /// Used by: `journal::replay_issue`.
    DoesNotFit,
    /// Opn 7. Replaying the writes would leave a broken document.
    /// Used by: `journal::replay_issue`.
    StateBroken,
    /// Opn 7. A snapshot fails its context or document checks.
    /// Used by: `snapshot::restore_document`, `project::project`.
    SnapshotUnreadable,
    /// Ast 2. No copy of the requested asset is available and verified.
    /// Used by: `Inspection::missing`, `Report::word_needed`.
    AssetBytesMissing,
    /// A reserved field contains data that this version cannot represent in Document.
    /// The Document brief's non-text foundation (item 6) requires `field_not_supported`.
    /// The Record brief's tables in section 4.16 omit this name.
    /// Used by: `Populated::error`.
    FieldNotSupported,
    /// Opn 11. The record fails a rule that must hold before it can be applied.
    /// Used by: `journal::RULES`.
    NotByTheRules,
    /// Gen 8. Record could not establish a required internal invariant.
    /// Used by: `journal::WORKING`, `inspect::finish`.
    WorkingFault,
    /// Gen 3. A malformed field in an in-memory row prevents `open_document` from
    /// passing the row to Document.
    /// Used by: `project::open_document`.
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
            Self::ReaderLimit => "reader_limit",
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
            Self::ReaderLimit => "This file exceeds the reading limits of this version.",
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

/// Saved value limits and provisional limits on the work of opening a file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum LimitMet {
    MetadataBytes,
    DecodedItems,
    SearchBytes,
    RecordBytes,
    GivenItems,
    GivenBytes,
    Time,
    Label,
}

impl LimitMet {
    /// The limit spelling carried by `InTheWay::Limit`.
    /// Used by: `append::judge`, `append::check_given`, `write::create_on`.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::MetadataBytes => "metadata_bytes",
            Self::DecodedItems => "decoded_items",
            Self::SearchBytes => "search_bytes",
            Self::RecordBytes => "record_bytes",
            Self::GivenItems => "given_items",
            Self::GivenBytes => "given_bytes",
            Self::Time => "time",
            Self::Label => "label",
        }
    }
}

impl crate::RecordError {
    /// A resource refusal leaves the bytes untouched and makes no claim of damage.
    /// Used by: `inspect::parts::Budget::charge`, `wire::decode`.
    pub(crate) fn reader_limit(limit: LimitMet) -> Self {
        Self::record(
            RecordRefusal::ReaderLimit,
            crate::InTheWay::Limit(limit.name()),
        )
    }
}
