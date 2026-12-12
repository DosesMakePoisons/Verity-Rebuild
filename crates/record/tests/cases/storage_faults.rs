//! Injected public-operation checks for read, publication and rollback evidence.
use super::{
    ATLAS, ActorKind, Cause, Folder, create_new, fs, inspect_first_file, project, start,
    write_atlas,
};
use verity_record::test_support::{IoFault, IoPoint, with_io_faults};

fn fault(point: IoPoint) -> IoFault {
    IoFault {
        point,
        message: "builder disk fault".into(),
    }
}
fn interrupted_create(path: &std::path::Path, point: IoPoint) -> verity_record::FileFailure {
    with_io_faults(vec![fault(point)], || {
        create_new(
            path,
            project(),
            ActorKind::Person,
            "Ada",
            Some(1_796_904_000),
            start(),
        )
    })
    .expect_err("interrupted save")
}
#[test]
fn a_failed_file_finish_is_rolled_back_before_publication() {
    let folder = Folder::new("rollback");
    let path = folder.path();
    for point in [IoPoint::BeforeWrite, IoPoint::FileFinish] {
        let failure = interrupted_create(&path, point);
        assert_eq!(failure.refusal.name, "disk_refused");
        assert_eq!(
            failure.refusal.cause,
            Cause::System("builder disk fault".into())
        );
        assert!(!path.exists());
        assert_eq!(fs::read_dir(&folder.0).expect("directory").count(), 0);
    }
}
#[test]
fn a_failed_directory_finish_retains_verified_state_and_uncertainty() {
    let folder = Folder::new("directory");
    let path = folder.path();
    let failure = interrupted_create(&path, IoPoint::DirectoryFinish);
    assert_eq!(failure.refusal.name, "write_outcome_unknown");
    let report = failure.report.expect("reopened target");
    assert_eq!(report.state_at.expect("recovered snapshot").number, 2);
    assert_eq!(report.verified_end, 1337);
    let warning = report.warning.expect("uncertainty retained");
    assert!(warning.contains("builder disk fault") && warning.contains("uncertain"));
    assert_eq!(fs::read(&path).expect("complete bytes"), ATLAS);
    assert!(
        inspect_first_file(&path)
            .expect("routine open")
            .report
            .warning
            .is_none()
    );
}
#[test]
fn a_target_collision_preserves_the_winner_and_reports_failed_temporary_removal() {
    let folder = Folder::new("collision-cleanup");
    let path = folder.path();
    fs::write(&path, b"first publisher").expect("create the winning target");

    let failure = interrupted_create(&path, IoPoint::CollisionCleanup);
    assert_eq!(failure.refusal.name, "file_exists");
    assert_eq!(failure.refusal.cause, Cause::None);
    let report = failure.report.expect("leftover evidence");
    let warning = report.warning.expect("cleanup warning");
    assert!(warning.contains("A file from a save that did not finish lies beside this one."));
    assert!(warning.contains("builder disk fault"));
    assert_eq!(fs::read(&path).expect("winner"), b"first publisher");
    let leftovers: Vec<_> = fs::read_dir(&folder.0)
        .expect("names after collision")
        .map(|entry| entry.expect("entry").path())
        .filter(|name| *name != path)
        .collect();
    assert_eq!(leftovers.len(), 1);
    let temporary = leftovers.first().expect("one remaining temporary");
    assert_eq!(fs::read(temporary).expect("owned temporary"), ATLAS);
}
#[test]
fn interruption_leaves_complete_published_aliases() {
    let folder = Folder::new("link");
    let path = folder.path();
    let failure = interrupted_create(&path, IoPoint::AfterLink);
    assert_eq!(failure.refusal.name, "write_outcome_unknown");
    assert_eq!(fs::read_dir(&folder.0).expect("two names").count(), 2);
    let retry = create_new(&path, project(), ActorKind::Person, "Bee", None, start())
        .expect_err("taken name");
    assert_eq!(retry.refusal.name, "file_exists");
    for entry in fs::read_dir(&folder.0).expect("list names") {
        assert_eq!(
            fs::read(entry.expect("entry").path()).expect("original bytes"),
            ATLAS
        );
    }
}
#[test]
fn a_read_error_inside_the_snapshot_reports_the_prior_chain() {
    let folder = Folder::new("read");
    let path = folder.path();
    write_atlas(&path);
    let failed = with_io_faults(vec![fault(IoPoint::ReadAt(875))], || {
        inspect_first_file(&path)
    })
    .expect_err("failed read");
    assert_eq!(failed.refusal.name, "file_not_read");
    assert_eq!(
        failed.refusal.cause,
        Cause::System("builder disk fault".into())
    );
    let report = failed.report.expect("captured evidence");
    assert_eq!((report.captured_len, report.verified_end), (1337, 379));
    assert_eq!(report.last_joined.expect("verified roll").number, 1);
    assert!(report.state_at.is_none());
    assert_eq!(fs::read(path).expect("read unchanged bytes"), ATLAS);
}
