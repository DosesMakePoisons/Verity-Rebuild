//! Public spellings from the Record brief's refusal and finding tables.
use crate::cases::table::Table;
use verity_record::RecordRefusal;

const ROWS: &[(RecordRefusal, &str, &str)] = &[
    (
        RecordRefusal::ChangeRefused,
        "change_refused",
        "One of the changes cannot be made, so none was.",
    ),
    (
        RecordRefusal::WordNeeded,
        "word_needed",
        "This file is damaged, and your word is needed to go on.",
    ),
    (
        RecordRefusal::UnknownActor,
        "unknown_actor",
        "Nobody of that number is on this project's roll.",
    ),
    (
        RecordRefusal::NameNotFound,
        "name_not_found",
        "This change names a source that is not in the document.",
    ),
    (
        RecordRefusal::GivenNotAllowed,
        "given_not_allowed",
        "Something given with this change is too large or misnamed.",
    ),
    (
        RecordRefusal::JournalFull,
        "journal_full",
        "This project can hold no more records.",
    ),
    (
        RecordRefusal::RecordTooLarge,
        "record_too_large",
        "This is too large to save as one step.",
    ),
    (
        RecordRefusal::StateTooLarge,
        "state_too_large",
        "This would make the document too large.",
    ),
    (
        RecordRefusal::ChangedElsewhere,
        "changed_elsewhere",
        "Another program has changed this open file.",
    ),
    (
        RecordRefusal::NameNotAllowed,
        "name_not_allowed",
        "That name is empty, too long or holds a barred character.",
    ),
    (
        RecordRefusal::TimeNotAllowed,
        "time_not_allowed",
        "A record cannot hold that time.",
    ),
    (
        RecordRefusal::DiskRefused,
        "disk_refused",
        "The disk could not be written.",
    ),
    (
        RecordRefusal::WriteOutcomeUnknown,
        "write_outcome_unknown",
        "The write may have reached the file.",
    ),
    (
        RecordRefusal::FileNotRead,
        "file_not_read",
        "That file could not be read.",
    ),
    (
        RecordRefusal::FileExists,
        "file_exists",
        "There is already a file of that name.",
    ),
    (
        RecordRefusal::OpenElsewhere,
        "open_elsewhere",
        "This file is open in another program.",
    ),
    (
        RecordRefusal::NotASave,
        "not_a_save",
        "No Verity project can be found in this file.",
    ),
    (
        RecordRefusal::NoSnapshotReadable,
        "no_snapshot_readable",
        "The document in this file cannot be built.",
    ),
    (
        RecordRefusal::NewerForm,
        "newer_form",
        "This project was saved by a newer Verity.",
    ),
    (
        RecordRefusal::NewerLayout,
        "newer_layout",
        "This file is laid out by a newer Verity.",
    ),
    (
        RecordRefusal::UnsoundRun,
        "unsound_run",
        "Part of this file is unfinished or damaged and was not used.",
    ),
    (
        RecordRefusal::HeaderUnsound,
        "header_unsound",
        "The start of this file is damaged.",
    ),
    (
        RecordRefusal::RecordOutOfTurn,
        "record_out_of_turn",
        "A change in this file is out of its order and was not used.",
    ),
    (
        RecordRefusal::RecordMissing,
        "record_missing",
        "One or more changes are missing from this file.",
    ),
    (
        RecordRefusal::DoesNotJoin,
        "does_not_join",
        "A change in this file does not follow from the one before it.",
    ),
    (
        RecordRefusal::DoesNotFit,
        "does_not_fit",
        "A change here does not fit the document.",
    ),
    (
        RecordRefusal::StateBroken,
        "state_broken",
        "A change in this file would have left the document broken.",
    ),
    (
        RecordRefusal::SnapshotUnreadable,
        "snapshot_unreadable",
        "A whole state saved in this file is broken and was passed over.",
    ),
    (
        RecordRefusal::AssetBytesMissing,
        "asset_bytes_missing",
        "The bytes of a picture or font are lost or wrong.",
    ),
    // Existing diagnostic without a row in the brief.
    (
        RecordRefusal::FieldNotSupported,
        "field_not_supported",
        "A saved field is not supported by this version.",
    ),
    (
        RecordRefusal::NotByTheRules,
        "not_by_the_rules",
        "A change in this file breaks Verity's rules and was not used.",
    ),
    (
        RecordRefusal::WorkingFault,
        "working_fault",
        "Verity reached a point in its records it should never reach.",
    ),
    // Gen 3. Owner ruling 2026-12-13 for raw in-memory rows.
    (
        RecordRefusal::MalformedField,
        "malformed_field",
        "A field in the document is malformed.",
    ),
    (
        RecordRefusal::ReaderLimit,
        "reader_limit",
        "This file exceeds the reading limits of this version.",
    ),
];

/// A new variant requires an explicit row number, checked against ROWS below.
fn row(member: RecordRefusal) -> usize {
    match member {
        RecordRefusal::ChangeRefused => 0,
        RecordRefusal::WordNeeded => 1,
        RecordRefusal::UnknownActor => 2,
        RecordRefusal::NameNotFound => 3,
        RecordRefusal::GivenNotAllowed => 4,
        RecordRefusal::JournalFull => 5,
        RecordRefusal::RecordTooLarge => 6,
        RecordRefusal::StateTooLarge => 7,
        RecordRefusal::ChangedElsewhere => 8,
        RecordRefusal::NameNotAllowed => 9,
        RecordRefusal::TimeNotAllowed => 10,
        RecordRefusal::DiskRefused => 11,
        RecordRefusal::WriteOutcomeUnknown => 12,
        RecordRefusal::FileNotRead => 13,
        RecordRefusal::FileExists => 14,
        RecordRefusal::OpenElsewhere => 15,
        RecordRefusal::NotASave => 16,
        RecordRefusal::NoSnapshotReadable => 17,
        RecordRefusal::NewerForm => 18,
        RecordRefusal::NewerLayout => 19,
        RecordRefusal::UnsoundRun => 20,
        RecordRefusal::HeaderUnsound => 21,
        RecordRefusal::RecordOutOfTurn => 22,
        RecordRefusal::RecordMissing => 23,
        RecordRefusal::DoesNotJoin => 24,
        RecordRefusal::DoesNotFit => 25,
        RecordRefusal::StateBroken => 26,
        RecordRefusal::SnapshotUnreadable => 27,
        RecordRefusal::AssetBytesMissing => 28,
        RecordRefusal::FieldNotSupported => 29,
        RecordRefusal::NotByTheRules => 30,
        RecordRefusal::WorkingFault => 31,
        RecordRefusal::MalformedField => 32,
        RecordRefusal::ReaderLimit => 33,
    }
}

#[test] // Gen 3
fn fixed_names_and_sentences() -> Result<(), String> {
    let mut rows = Table::default();
    for (index, &(member, name, sentence)) in ROWS.iter().enumerate() {
        rows.check(name, || {
            assert_eq!(row(member), index, "{member:?}");
            assert_eq!(member.name(), name, "{member:?}");
            assert_eq!(member.sentence(), sentence, "{member:?}");
        });
    }
    rows.finish()
}

// Rol 3 and Sea 9 are checked before publication, even for a new file.
#[test]
fn creation_reports_the_bad_actor_name_and_time() {
    use super::{ActorKind, Folder, create_new, project, start};
    use verity_record::InTheWay;
    let folder = Folder::new("creation-refusals");
    let path = folder.path();
    let create = |name, time| create_new(&path, project(), ActorKind::Person, name, time, start());
    let bad_name = create("", None).expect_err("empty actor name");
    assert_eq!(
        bad_name.refusal.kind(),
        verity_record::RefusalKind::Record(RecordRefusal::NameNotAllowed)
    );
    assert_eq!(bad_name.refusal.name, "name_not_allowed");
    let bad_time = create("Ada", Some(-1)).expect_err("negative time");
    assert_eq!(bad_time.refusal.name, "time_not_allowed");
    assert_eq!(bad_time.refusal.cause, InTheWay::Limit("time"));
}

// Add 4 names both the rejected input and the particular limit.
#[test]
fn an_empty_label_refuses_the_given_item() {
    use super::{Folder, write_atlas};
    use verity_record::{InTheWay, TitleEdit, append_title};
    let folder = Folder::new("given-refusal");
    let path = folder.path();
    write_atlas(&path);
    let request = TitleEdit {
        expected: crate::open_file(&path)
            .expect("author revision")
            .report
            .state_at
            .expect("applied"),
        title: "New Atlas".into(),
        time: None,
        actor: 1,
        worked_from: vec![],
        given: vec![(String::new(), vec![])],
    };
    let failure = append_title(&path, request).expect_err("empty label");
    assert_eq!(failure.refusal.name, "given_not_allowed");
    assert_eq!(failure.refusal.cause, InTheWay::Limit("label"));
}

// Opn 11 rejects a Change in the first Roll's place even when it joins the header.
#[test]
fn the_first_record_must_be_a_roll() {
    use super::{
        ATLAS, Bytes, Folder, Group, List, Nothing, Whole, field, fingerprint, fs, open_file, part,
        project,
    };
    let folder = Folder::new("wrong-first-kind");
    let body = field(&Group(vec![
        Whole(1),
        Bytes(project().into()),
        Whole(1),
        Bytes(ATLAS[100..132].into()),
        Whole(3),
        Whole(1),
        Nothing,
        List(vec![]),
        List(vec![]),
        Group(vec![List(vec![])]),
    ]));
    let record = part(2, &body, fingerprint(&body));
    fs::write(folder.path(), [&ATLAS[..132], &record].concat()).expect("write joined change");
    let failure = open_file(&folder.path()).expect_err("no first roll");
    let report = failure.report.expect("opening evidence");
    assert_eq!(report.findings[0].refusal.name, "not_by_the_rules");
}

// Opn 2 and 8 require the next record number even across an opaque part.
#[test] // Opn 8
fn the_missing_header_names_the_roll_after_an_opaque_part() {
    use super::{ATLAS, Folder, fingerprint, fs, open_file, part};
    let folder = Folder::new("opaque-before-roll");
    let opaque = part(39, b"xyz", fingerprint(b"xyz"));
    fs::write(folder.path(), [&opaque[..], &ATLAS[132..]].concat()).expect("write header gap");
    let view = open_file(&folder.path()).expect("roll and snapshot");
    let gap = &view.report.findings[0];
    assert_eq!((gap.refusal.name, gap.after), ("header_unsound", Some(1)));
}
