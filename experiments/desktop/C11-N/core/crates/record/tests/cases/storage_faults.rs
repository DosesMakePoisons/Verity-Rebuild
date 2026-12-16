//! Injected public-operation checks for read, publication and rollback evidence.
use super::read_disk::ReadDisk;
use super::{
    ATLAS, ActorKind, Folder, InTheWay, create_new, fs, open_file, project, start, write_atlas,
};
use crate::cases::table::Table;
use crate::disk::{Disk, LocalDisk};
use crate::inspect::open_on;
use crate::write::{
    NewProject, create_on,
    staging::{Cleanup, Temporary},
};
use std::{io, path::Path};

const FAULT: Option<&str> = Some("builder disk fault");

/// Each save has its own failures. All other calls reach the real filesystem.
#[derive(Default)]
pub(super) struct SaveDisk {
    pub(super) write: Option<&'static str>,
    pub(super) finish: Option<&'static str>,
    pub(super) link: Option<&'static str>,
    pub(super) lookup: Option<&'static str>,
    pub(super) close: Option<&'static str>,
    pub(super) confirm: Option<&'static str>,
}

fn check(error: Option<&'static str>) -> io::Result<()> {
    error.map_or(Ok(()), |message| Err(io::Error::other(message)))
}

impl Disk for SaveDisk {
    fn write(&mut self, file: &mut fs::File, bytes: &[u8]) -> io::Result<usize> {
        check(self.write)?;
        LocalDisk.write(file, bytes)
    }
    fn finish(&mut self, file: &fs::File) -> io::Result<()> {
        check(self.finish)?;
        LocalDisk.finish(file)
    }
    fn link(&mut self, temp: &Temporary, path: &Path) -> io::Result<()> {
        check(self.link)?;
        LocalDisk.link(temp, path)
    }
    fn lookup(&mut self, path: &Path) -> io::Result<fs::Metadata> {
        check(self.lookup)?;
        LocalDisk.lookup(path)
    }
    fn close(&mut self, file: fs::File) -> io::Result<()> {
        LocalDisk.close(file)?;
        check(self.close)
    }
    fn confirm(&mut self, cleanup: Cleanup) -> io::Result<Option<std::path::PathBuf>> {
        check(self.confirm)?;
        LocalDisk.confirm(cleanup)
    }
}

fn interrupted_create(path: &Path, mut disk: impl Disk) -> verity_record::RecordError {
    let input = NewProject {
        project: project(),
        actor_kind: ActorKind::Person,
        actor_name: "Ada",
        time: Some(1_796_904_000),
        start: start(),
    };
    create_on(&mut disk, path, input).expect_err("interrupted save")
}
#[test] // Wri 4, Wri 6
fn a_failed_file_finish_is_rolled_back_before_publication() -> Result<(), String> {
    let mut table = Table::default();
    table.numbered(
        "file failure",
        [
            SaveDisk {
                write: FAULT,
                ..SaveDisk::default()
            },
            SaveDisk {
                finish: FAULT,
                ..SaveDisk::default()
            },
        ],
        |disk| {
            let folder = Folder::new("rollback");
            let path = folder.path();
            let failure = interrupted_create(&path, disk);
            assert_eq!(failure.refusal.name, "disk_refused");
            assert_eq!(
                failure.refusal.cause,
                InTheWay::System("builder disk fault".into())
            );
            assert!(!path.exists());
            assert_eq!(fs::read_dir(&folder.0).expect("directory").count(), 0);
        },
    );
    table.finish()
}
#[test] // Wri 6
fn a_failed_directory_finish_retains_verified_state_and_uncertainty() {
    let folder = Folder::new("directory");
    let path = folder.path();
    let failure = interrupted_create(
        &path,
        SaveDisk {
            confirm: FAULT,
            ..SaveDisk::default()
        },
    );
    assert_eq!(failure.refusal.name, "write_outcome_unknown");
    let report = failure.report.expect("reopened target");
    assert_eq!(report.state_at.expect("recovered snapshot").number, 2);
    assert_eq!(report.verified_end, 1337);
    let warning = report.warning.expect("uncertainty retained");
    assert!(warning.contains("builder disk fault") && warning.contains("uncertain"));
    assert_eq!(fs::read(&path).expect("complete bytes"), ATLAS);
    assert!(
        open_file(&path)
            .expect("routine open")
            .report
            .warning
            .is_none()
    );
}
#[test] // Wri 3, Wri 6
fn a_target_collision_preserves_the_winner_and_reports_unconfirmed_cleanup() {
    let folder = Folder::new("collision-cleanup");
    let path = folder.path();
    fs::write(&path, b"first publisher").expect("create the winning target");

    let failure = interrupted_create(
        &path,
        SaveDisk {
            confirm: FAULT,
            ..SaveDisk::default()
        },
    );
    assert_eq!(failure.refusal.name, "file_exists");
    assert_eq!(failure.refusal.cause, InTheWay::None);
    let report = failure.report.expect("leftover evidence");
    let warning = report.warning.expect("cleanup warning");
    assert!(warning.contains("Temporary file cleanup could not be confirmed."));
    assert!(warning.contains("builder disk fault"));
    assert_eq!(fs::read(&path).expect("winner"), b"first publisher");
    let leftovers: Vec<_> = fs::read_dir(&folder.0)
        .expect("names after collision")
        .map(|entry| entry.expect("entry").path())
        .filter(|name| *name != path)
        .collect();
    assert!(leftovers.is_empty(), "the handle still closes on a fault");
}
#[test] // Wri 4
fn interruption_leaves_only_the_complete_published_file() {
    let folder = Folder::new("link");
    let path = folder.path();
    let failure = interrupted_create(
        &path,
        SaveDisk {
            close: FAULT,
            ..SaveDisk::default()
        },
    );
    assert_eq!(failure.refusal.name, "write_outcome_unknown");
    assert_eq!(fs::read_dir(&folder.0).expect("published names").count(), 1);
    assert_eq!(fs::read(&path).expect("complete save"), ATLAS);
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
#[test] // Opn 8
fn a_read_error_inside_the_snapshot_reports_the_prior_chain() {
    let folder = Folder::new("read");
    let path = folder.path();
    write_atlas(&path);
    let failed =
        open_on(&mut ReadDisk::At(875, "builder disk fault"), &path).expect_err("failed read");
    assert_eq!(failed.refusal.name, "file_not_read");
    assert_eq!(
        failed.refusal.cause,
        InTheWay::System("builder disk fault".into())
    );
    let report = failed.report.expect("captured evidence");
    assert_eq!((report.captured_len, report.verified_end), (1337, 379));
    assert_eq!(report.last_joined.expect("verified roll").number, 1);
    assert!(report.state_at.is_none());
    assert_eq!(fs::read(path).expect("read unchanged bytes"), ATLAS);
}

#[test] // Wri 6
fn a_failed_link_with_confirmed_absence_finishes_cleanup() {
    let folder = Folder::new("failed-link");
    let failure = interrupted_create(
        &folder.path(),
        SaveDisk {
            link: FAULT,
            ..SaveDisk::default()
        },
    );
    assert_eq!(failure.refusal.name, "disk_refused");
    assert_eq!(
        failure.refusal.cause,
        InTheWay::System("builder disk fault".into())
    );
    assert_eq!(
        fs::read_dir(&folder.0).expect("finished rollback").count(),
        0
    );
}

#[test] // Wri 6
fn an_unreadable_target_cannot_prove_rollback() -> Result<(), String> {
    let mut table = Table::default();
    table.each(
        [true, false],
        |present| format!("target present {present}"),
        |present| {
            let folder = Folder::new("unknown-link");
            let path = folder.path();
            if present {
                write_atlas(&path);
            }
            let failure = interrupted_create(
                &path,
                SaveDisk {
                    link: FAULT,
                    lookup: Some("metadata unavailable"),
                    ..SaveDisk::default()
                },
            );
            assert_eq!(failure.refusal.name, "write_outcome_unknown");
            let InTheWay::System(detail) = &failure.refusal.cause else {
                unreachable!("link cause")
            };
            assert!(
                detail.contains("builder disk fault") && detail.contains("metadata unavailable")
            );
            let Some(crate::Recovery::Publication { intended, observed }) =
                failure.recovery.as_deref()
            else {
                unreachable!("intended save")
            };
            assert_eq!(intended.byte_len, 1337);
            if present {
                assert!(matches!(observed, crate::PublicationCheck::Verified));
                let report = failure.report.expect("fresh evidence");
                assert_eq!(report.state_at, Some(intended.head));
                assert!(
                    report
                        .warning
                        .expect("warning")
                        .contains("The complete intended save was verified.")
                );
            } else {
                assert!(matches!(observed, crate::PublicationCheck::Unreadable(_)));
                assert!(failure.report.is_none());
            }
            let names = fs::read_dir(&folder.0)
                .expect("after ambiguous link")
                .count();
            assert_eq!(names, usize::from(present), "staging name survived");
            if present {
                assert_eq!(fs::read(&path).expect("published bytes"), ATLAS);
            }
        },
    );
    table.finish()
}

#[test] // Wri 6
fn uncertain_publication_never_certifies_a_reconstructed_header() -> Result<(), String> {
    let mut table = Table::default();
    table.numbered(
        "uncertain save",
        [
            SaveDisk {
                link: FAULT,
                ..SaveDisk::default()
            },
            SaveDisk {
                write: FAULT,
                confirm: FAULT,
                ..SaveDisk::default()
            },
        ],
        |disk| {
            let folder = Folder::new("damaged-target");
            let path = folder.path();
            let mut bytes = ATLAS.to_vec();
            bytes[0] ^= 1;
            fs::write(&path, &bytes).expect("same project and length");
            let before_link = disk.write.is_some();
            let failure = interrupted_create(&path, disk);
            if before_link {
                assert_eq!(failure.refusal.name, "disk_refused");
                assert!(failure.recovery.is_none() && failure.report.is_none());
                assert_eq!(fs::read(&path).expect("never linked"), bytes);
                return;
            }
            assert_eq!(failure.refusal.name, "write_outcome_unknown");
            assert!(matches!(
                failure.recovery.as_deref(),
                Some(crate::Recovery::Publication {
                    observed: crate::PublicationCheck::Different,
                    ..
                })
            ));
            let report = failure.report.expect("inspection");
            assert_eq!(report.verified_end, 0);
            assert_eq!(report.state_at.expect("recovered").number, 2);
            let warning = report.warning.expect("uncertain");
            assert!(warning.contains("The target does not verify as the intended save."));
            assert!(warning.contains("The start of this file is damaged."));
            assert!(warning.contains("Showing record 2."));
            assert!(!warning.contains("The complete intended save was verified."));
            assert_eq!(fs::read(&path).expect("unchanged"), bytes);
        },
    );
    table.finish()
}

/// Fil 1 and Opn 1. Atlas has only metadata parts, so every byte is read exactly once.
#[test]
fn read_budget_includes_the_last_permitted_byte() {
    let folder = Folder::new("exact-budget");
    let path = folder.path();
    write_atlas(&path);
    let inspect = |limit| open_on(&mut ReadDisk::Budget(limit, "builder disk fault"), &path);
    let complete = inspect(1_337).expect("the final byte fits");
    assert_eq!(complete.report.verified_end, 1_337);
    let failure = inspect(1_336).expect_err("one byte short");
    assert_eq!(failure.refusal.name, "file_not_read");
    assert_eq!(
        failure.refusal.cause,
        InTheWay::System("builder disk fault".into())
    );
}

/// Wri 3. Even a lower-level link must fail when the destination is already owned.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn a_link_cannot_claim_an_existing_target() {
    let folder = Folder::new("existing");
    let path = folder.path();
    fs::write(&path, b"winner").expect("original target");
    let staged = LocalDisk.stage(&path).expect("stage");
    LocalDisk.link(&staged, &path).expect_err("occupied target");
    drop(staged);
    assert_eq!(fs::read(path).expect("preserved target"), b"winner");
    assert_eq!(fs::read_dir(&folder.0).expect("remaining names").count(), 1);
}

/// Wri 6. Preserve both the name collision and the failure to confirm cleanup.
#[test]
fn a_collision_preserves_cleanup_evidence() {
    struct Collision;
    impl Disk for Collision {
        fn link(&mut self, _: &Temporary, _: &Path) -> io::Result<()> {
            Err(io::ErrorKind::AlreadyExists.into())
        }

        fn confirm(&mut self, _: Cleanup) -> io::Result<Option<std::path::PathBuf>> {
            Err(io::Error::other("cleanup interrupted"))
        }
    }
    let folder = Folder::new("collision");
    let path = folder.path();
    fs::write(&path, b"winner").expect("original target");
    let failure = interrupted_create(&path, Collision);
    assert_eq!(failure.refusal.name, "file_exists");
    let report = failure.report.expect("cleanup evidence");
    assert_eq!(
        report.warning.as_deref(),
        Some("Temporary file cleanup could not be confirmed. cleanup interrupted")
    );
    assert_eq!(fs::read(path).expect("winner"), b"winner");
}
