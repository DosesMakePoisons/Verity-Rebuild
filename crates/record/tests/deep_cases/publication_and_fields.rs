use super::{Folder, inspect, start};
use crate::cases::read_disk::ReadDisk;
use crate::cases::storage_faults::SaveDisk;
use crate::cases::table::Table;
use crate::write::{NewProject, create_on};
use std::fs;
use verity_record::{
    ActorKind, FieldGroup, FieldValue, InTheWay, create_new, document_fields, open_document,
};

#[test] // Wri 6
fn uncertain_publication_preserves_an_existing_different_revision() {
    let dir = Folder::new("other-target");
    let path = dir.path();
    let project = [0; 32];
    create_new(&path, project, ActorKind::Person, "A", None, start()).expect("existing project");
    let original = fs::read(&path).expect("published file");
    let mut disk = SaveDisk {
        write: Some("failed"),
        confirm: Some("failed"),
        ..SaveDisk::default()
    };
    let input = NewProject {
        project,
        actor_kind: ActorKind::Person,
        actor_name: "B",
        time: None,
        start: start(),
    };
    let failure = create_on(&mut disk, &path, input).expect_err("rollback could not be confirmed");
    assert_eq!(failure.refusal.name, "write_outcome_unknown");
    let warning = failure
        .report
        .expect("observed target")
        .warning
        .expect("uncertain");
    assert!(warning.contains("The target does not verify as the intended save."));
    assert_eq!(fs::read(&path).expect("existing target"), original);
}
fn check_barred_name(name: &str) {
    let dir = Folder::new("inputs");
    let path = dir.0.join("new");
    let err = create_new(&path, [0; 32], ActorKind::Person, name, None, start())
        .expect_err("invalid name");
    assert_eq!(
        err.refusal.sentence,
        "That name is empty, too long or holds a barred character."
    );
    assert!(!path.exists());
}

#[test] // Rol 3, Snp 3, Wri 3
fn name_time_and_exclusive_create_publish_the_right_refusals() -> Result<(), String> {
    let mut table = Table::default();
    table.numbered(
        "actor name",
        [
            "",
            " leading",
            "trailing ",
            "a\u{2028}b",
            "a\u{2029}b",
            "a\u{0007}b",
            &"é".repeat(201),
        ],
        check_barred_name,
    );
    table.check("negative time", || {
        let dir = Folder::new("inputs");
        let path = dir.0.join("new");
        let err = create_new(&path, [0; 32], ActorKind::Person, "A", Some(-1), start())
            .expect_err("negative time");
        assert_eq!(err.refusal.sentence, "A record cannot hold that time.");
        assert!(!path.exists());
    });
    table.check("existing file", || {
        let dir = Folder::new("inputs");
        let path = dir.0.join("new");
        fs::write(&path, b"intact").expect("existing path");
        let err = create_new(&path, [0; 32], ActorKind::Person, "A", None, start())
            .expect_err("collision");
        assert_eq!(
            err.refusal.sentence,
            "There is already a file of that name."
        );
        assert_eq!(fs::read(path).expect("existing bytes"), b"intact");
    });
    table.check("absent parent", || {
        let dir = Folder::new("inputs");
        let err = create_new(
            &dir.0.join("no-parent/new"),
            [0; 32],
            ActorKind::Person,
            "A",
            None,
            start(),
        )
        .expect_err("absent parent");
        assert_eq!(err.refusal.sentence, "The disk could not be written.");
    });
    table.finish()
}
#[test] // Sea 2, Sea 3
fn full_row_arity_and_deferred_slots_have_distinct_errors() {
    let mut shape = document_fields(&inspect("atlas").document);
    let FieldValue::Group(row) = &mut shape.rows[0] else {
        unreachable!("project row")
    };
    let FieldValue::Group(own) = &mut row[2] else {
        unreachable!("own group")
    };
    own.push(FieldValue::Nothing);
    assert!(matches!(
        open_document(shape).map_err(|error| error.refusal.cause),
        Err(InTheWay::MalformedField { row: 0 })
    ));
    let mut style = document_fields(&inspect("atlas").document);
    let FieldValue::Group(row) = &mut style.rows[2] else {
        unreachable!("style row")
    };
    let FieldValue::Group(own) = &mut row[2] else {
        unreachable!("own group")
    };
    own[1] = FieldValue::Whole(2);
    assert!(matches!(
        open_document(style).map_err(|error| error.refusal.cause),
        Err(InTheWay::Field {
            row: 2,
            kind: 3,
            group: FieldGroup::Own,
            slot: 2
        })
    ));
    let mut page = document_fields(&inspect("copy-retained").document);
    let FieldValue::Group(row) = &mut page.rows[3] else {
        unreachable!("page row")
    };
    row[3] = FieldValue::List(vec![FieldValue::List(vec![FieldValue::Whole(7)])]);
    assert!(matches!(
        open_document(page).map_err(|error| error.refusal.cause),
        Err(InTheWay::Field {
            row: 3,
            kind: 4,
            group: FieldGroup::Lists,
            slot: 1
        })
    ));
}

/// Opn 1 and Wri 6. A read failure on another disk must leave the save warning intact.
#[test]
fn independent_disks_preserve_the_read_error_and_the_save_warning() {
    let dir = Folder::new("recovery");
    let path = dir.0.join("new");
    let start = start();
    let mut outer = SaveDisk {
        confirm: Some("outer"),
        ..SaveDisk::default()
    };
    let err = crate::inspect::open_on(&mut ReadDisk::At(875, "inner"), &super::fixture("atlas"))
        .expect_err("inner read");
    assert_eq!(err.refusal.cause, InTheWay::System("inner".into()));
    let input = NewProject {
        project: [0; 32],
        actor_kind: ActorKind::Person,
        actor_name: "A",
        time: None,
        start,
    };
    let err = create_on(&mut outer, &path, input).expect_err("directory interrupted");
    assert_eq!(err.refusal.cause, InTheWay::System("outer".into()));
    assert_eq!(err.refusal.sentence, "The write may have reached the file.");
    let warning = err
        .report
        .expect("verification report")
        .warning
        .expect("warning");
    assert!(warning.contains("The complete intended save was verified."));
}
