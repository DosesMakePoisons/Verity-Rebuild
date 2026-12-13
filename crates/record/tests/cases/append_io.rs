//! Check storage failures and the item depth that valid record shapes cannot reach.
//! Used by: the Record library's test target.
#![allow(
    clippy::expect_used,
    reason = "Each expected storage outcome is an assertion in this test module."
)]
use super::{CheckedState, Path, io, open_locked, rebuild, rollback, verify_file_identity};
use crate::cases::Folder;
use crate::cases::table::Table;
use crate::disk::{Disk, LocalDisk, write_bytes};
use std::fs;
use std::io::Write;

#[test] // Wri 6
fn reopened_file_must_match_both_device_and_inode() -> Result<(), String> {
    let mut rows = Table::default();
    let original = (17, 43);
    verify_file_identity(original, original).expect("same device and inode");
    for named in [(18, 43), (17, 44)] {
        rows.check(format!("device and inode {named:?}"), || {
            let (operation, error) =
                verify_file_identity(original, named).expect_err("different file");
            assert_eq!(operation.name(), "recovery_identity");
            assert_eq!(error.to_string(), "The path now names another file.");
        });
    }
    rows.finish()
}

struct InterruptOnce {
    attempted: bool,
    result: Vec<u8>,
}

impl Write for InterruptOnce {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !self.attempted {
            self.attempted = true;
            return Err(io::ErrorKind::Interrupted.into());
        }
        self.result.write(bytes.get(..3).unwrap_or(bytes))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test] // Wri 1
fn interrupted_write_retries_the_unwritten_bytes() {
    let mut output = InterruptOnce {
        attempted: false,
        result: vec![],
    };
    let mut count = 0;
    let bytes = b"preserve the original sealed record";
    write_bytes(bytes, &mut count, |part| output.write(part)).expect("retry");
    assert_eq!(count, bytes.len());
    assert_eq!(output.result, bytes);
}

#[test] // Wri 1
fn zero_write_does_not_claim_any_more_bytes() {
    let mut count = 2;
    let error = write_bytes(b"part", &mut count, |_| Ok(0)).expect_err("no progress");
    assert_eq!(error.kind(), io::ErrorKind::WriteZero);
    assert_eq!(count, 2);
}

/// Wri 6. An invalid count must not extend the range eligible for rollback.
#[test]
fn an_impossible_write_count_cannot_claim_foreign_bytes() {
    let mut count = 2;
    let error = write_bytes(b"part", &mut count, |_| Ok(3)).expect_err("two bytes left");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(count, 2);
}

fn fixture_folder(name: &str, bytes: &[u8]) -> Folder {
    let folder = Folder::new(name);
    let mut file = fs::File::create_new(folder.path()).expect("exclusive fixture");
    file.write_all(bytes).expect("initial bytes");
    folder
}

/// X5. Two writers using the same label must own distinct files.
#[test]
fn occupied_append_fixture_survives_a_second_claim() {
    let first = fixture_folder("occupied", b"first");
    let second = fixture_folder("occupied", b"second");
    assert_ne!(first.path(), second.path());
    assert_eq!(fs::read(first.path()).expect("original"), b"first");
    assert_eq!(fs::read(second.path()).expect("new"), b"second");
}

fn checked(path: &Path) -> Box<CheckedState> {
    crate::append::split(crate::open_file(path).expect("checked ordinary file")).1
}

#[test] // Wri 6
fn fresh_recovery_rejects_a_different_project_or_starting_snapshot() {
    let fixture = fixture_folder(
        "identity",
        include_bytes!("../fixtures/complete-append.verity"),
    );
    let file = open_locked(&fixture.path()).expect("exclusive claim");
    let mut state = checked(&fixture.path());
    rebuild(&mut LocalDisk, &fixture.path(), &file, &state).expect("same identity");
    let original_project = state.project;
    state.project = [32; 32];
    assert!(
        matches!(
            rebuild(&mut LocalDisk, &fixture.path(), &file, &state),
            Err(super::RecoveryFailure::Disk((
                crate::StorageOperation::RecoveryIdentity,
                _
            )))
        ),
        "different original project"
    );
    state.project = original_project;
    state.starting_snapshot.seal = [17; 32];
    assert!(
        matches!(
            rebuild(&mut LocalDisk, &fixture.path(), &file, &state),
            Err(super::RecoveryFailure::Disk((
                crate::StorageOperation::RecoveryIdentity,
                _
            )))
        ),
        "different sealed base"
    );
}

#[test] // Wri 6
fn rollback_preserves_an_unowned_tail_even_when_its_length_matches() -> Result<(), String> {
    let mut rows = Table::default();
    for intended in [b"shorter!".as_slice(), b"tried".as_slice()] {
        rows.check(format!("{} attempted bytes", intended.len()), || {
            let fixture = fixture_folder("tail", b"baseother");
            let mut file = open_locked(&fixture.path()).expect("claim");
            assert_eq!(
                rollback(&mut LocalDisk, &mut file, 4, intended)
                    .expect_err("unowned bytes")
                    .0
                    .name(),
                "rollback_verify"
            );
            assert_eq!(
                fs::read(fixture.path()).expect("original bytes"),
                b"baseother"
            );
        });
    }
    rows.finish()
}

#[test] // Opn 1
fn windows_lock_violation_is_a_conflict() {
    assert!(super::is_lock_conflict(&io::Error::from_raw_os_error(33)));
    assert!(!super::is_lock_conflict(&io::Error::from_raw_os_error(34)));
}

/// Sea 2 and decision 23i count the outermost list or group as the first level.
#[test]
fn sea_2_accepts_sixteen_nested_lists_and_rejects_seventeen() -> Result<(), String> {
    let mut rows = Table::default();
    for (depth, accepted) in [(16, true), (17, false)] {
        rows.check(format!("depth {depth}"), || {
            let mut bytes = [5, 0, 0, 0, 0, 0, 0, 0, 1].repeat(depth);
            bytes.push(0);
            assert_eq!(
                crate::wire::decode(&bytes)
                    .expect("within item limit")
                    .is_some(),
                accepted,
                "depth {depth}"
            );
        });
    }
    rows.finish()
}

#[cfg(any(windows, unix))]
#[test] // Wri 1
fn disk_reports_a_failed_finish() {
    #[cfg(windows)]
    let fixture = fixture_folder("finish", b"read only");
    #[cfg(windows)]
    let file = fs::File::open(fixture.path()).expect("read-only handle");
    #[cfg(unix)]
    let file = fs::File::open("/dev/null").expect("non-syncable device");
    LocalDisk
        .finish(&file)
        .expect_err("cannot flush this handle");
}

#[test] // Wri 6
fn rollback_never_truncates_when_the_tail_cannot_be_read() {
    let fixture = fixture_folder("write-only", b"basetail");
    let mut file = fs::OpenOptions::new()
        .write(true)
        .open(fixture.path())
        .expect("write only");
    let (operation, error) =
        rollback(&mut LocalDisk, &mut file, 4, b"tail").expect_err("cannot verify the tail");
    assert_eq!(operation.name(), "rollback_verify");
    assert!(error.raw_os_error().is_some());
    assert_eq!(fs::read(fixture.path()).expect("unchanged"), b"basetail");
}

/// Wri 6. A failed rollback can leave an empty file. The older report cannot stand in for it.
#[test]
fn empty_file_after_failed_truncate_keeps_the_new_refusal() {
    use crate::{RecordRefusal, Recovery, RefusalKind};
    struct Cut;
    impl Disk for Cut {
        fn finish(&mut self, _: &fs::File) -> io::Result<()> {
            Err(io::Error::other("cannot finish"))
        }
        fn truncate(&mut self, file: &fs::File, _: u64) -> io::Result<()> {
            file.set_len(0)?;
            Err(io::Error::other("lost extent"))
        }
    }
    let folder = fixture_folder("lost-extent", include_bytes!("../fixtures/atlas.bin"));
    let expected = checked(&folder.path()).starting_snapshot;
    let edit = crate::TitleEdit {
        expected,
        title: "New".into(),
        time: None,
        actor: 1,
        given: vec![],
        worked_from: vec![crate::SourceName::Thing(verity_document::Identity::PROJECT)],
    };
    let failure = crate::append::append_on(&mut Cut, &folder.path(), edit).expect_err("uncertain");
    let Some(Recovery::InspectionFailed { refusal, report }) = failure.recovery.as_deref() else {
        unreachable!("fresh refusal required")
    };
    assert_eq!(refusal.kind(), RefusalKind::Record(RecordRefusal::NotASave));
    assert_eq!(report.as_ref().expect("fresh report").captured_len, 0);
    assert_eq!(failure.state.expect("previous").report.captured_len, 1337);
    assert!(fs::read(folder.path()).expect("actual extent").is_empty());
}
