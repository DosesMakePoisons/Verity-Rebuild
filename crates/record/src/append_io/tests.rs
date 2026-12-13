//! Check storage failures and the item depth that valid record shapes cannot reach.
//! Used by: the Record library's test target.
#![allow(
    clippy::expect_used,
    reason = "Each expected storage outcome is an assertion in this test module."
)]
use super::{CheckedState, Path, io, open_locked, rebuild, rollback, verify_file_identity};
use crate::disk::{Disk, LocalDisk, write_bytes};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

#[test]
fn reopened_file_must_match_both_device_and_inode() {
    let original = (17, 43);
    verify_file_identity(original, original).expect("same device and inode");
    for named in [(18, 43), (17, 44)] {
        let (operation, error) = verify_file_identity(original, named).expect_err("different file");
        assert_eq!(operation, "recovery_identity");
        assert_eq!(error.to_string(), "The path now names another file.");
    }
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

#[test]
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

#[test]
fn zero_write_does_not_claim_any_more_bytes() {
    let mut count = 2;
    let error = write_bytes(b"part", &mut count, |_| Ok(0)).expect_err("no progress");
    assert_eq!(error.kind(), io::ErrorKind::WriteZero);
    assert_eq!(count, 2);
}

#[test]
fn an_impossible_write_count_cannot_claim_foreign_bytes() {
    let mut count = 2;
    let error = write_bytes(b"part", &mut count, |_| Ok(3)).expect_err("two bytes left");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(count, 2);
}

struct Temp(PathBuf);

impl Temp {
    /// Makes a file no other case or earlier run holds: a leftover from a killed run under
    /// the same process number is passed over, never reused (guide X5).
    fn new(name: &str, bytes: &[u8]) -> Self {
        let process = std::process::id();
        let (path, mut file) = (0..1024)
            .map(|attempt| {
                std::env::temp_dir().join(format!("verity-append-{process}-{name}-{attempt}"))
            })
            .find_map(|path| match fs::File::create_new(&path) {
                Ok(file) => Some((path, file)),
                Err(error) => {
                    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists, "{error}");
                    None
                }
            })
            .expect("unique path");
        file.write_all(bytes).expect("initial bytes");
        Self(path)
    }
}

#[test]
fn occupied_append_fixture_survives_a_second_claim() {
    let first = Temp::new("occupied", b"first");
    let second = Temp::new("occupied", b"second");
    assert_ne!(first.0, second.0);
    assert_eq!(fs::read(&first.0).expect("original"), b"first");
    assert_eq!(fs::read(&second.0).expect("new"), b"second");
}

impl Drop for Temp {
    fn drop(&mut self) {
        if std::thread::panicking() {
            drop(fs::remove_file(&self.0));
        } else {
            fs::remove_file(&self.0).expect("test fixture released");
        }
    }
}

fn checked(path: &Path) -> Box<CheckedState> {
    crate::append::split(crate::open_file(path).expect("checked ordinary file")).1
}

#[test]
fn fresh_recovery_rejects_a_different_project_or_starting_snapshot() {
    let fixture = Temp::new(
        "identity",
        include_bytes!("../../tests/journal_fixtures/complete-append.verity"),
    );
    let file = open_locked(&fixture.0).expect("exclusive claim");
    let mut state = checked(&fixture.0);
    rebuild(&mut LocalDisk, &fixture.0, &file, &state).expect("same identity");
    let original_project = state.project;
    state.project = [32; 32];
    assert_eq!(
        rebuild(&mut LocalDisk, &fixture.0, &file, &state)
            .expect_err("different original project")
            .0,
        "recovery_identity"
    );
    state.project = original_project;
    state.starting_snapshot.seal = [17; 32];
    assert_eq!(
        rebuild(&mut LocalDisk, &fixture.0, &file, &state)
            .expect_err("different sealed base")
            .0,
        "recovery_identity"
    );
}

#[test]
fn rollback_preserves_an_unowned_tail_even_when_its_length_matches() {
    let fixture = Temp::new("tail", b"baseother");
    let mut file = open_locked(&fixture.0).expect("claim");
    for intended in [b"shorter!".as_slice(), b"tried".as_slice()] {
        assert_eq!(
            rollback(&mut LocalDisk, &mut file, 4, intended)
                .expect_err("unowned bytes")
                .0,
            "rollback_verify"
        );
        assert_eq!(fs::read(&fixture.0).expect("original bytes"), b"baseother");
    }
}

#[test]
fn windows_lock_violation_is_a_conflict() {
    assert!(super::is_lock_conflict(&io::Error::from_raw_os_error(33)));
    assert!(!super::is_lock_conflict(&io::Error::from_raw_os_error(34)));
}

/// Sea 2 and decision 23i count the outermost list or group as the first level.
#[test]
fn sea_2_accepts_sixteen_nested_lists_and_rejects_seventeen() {
    for (depth, accepted) in [(16, true), (17, false)] {
        let mut bytes = [5, 0, 0, 0, 0, 0, 0, 0, 1].repeat(depth);
        bytes.push(0);
        assert_eq!(
            crate::wire::decode(&bytes).is_some(),
            accepted,
            "depth {depth}"
        );
    }
}

#[cfg(any(windows, unix))]
#[test]
fn disk_reports_a_failed_finish() {
    #[cfg(windows)]
    let fixture = Temp::new("finish", b"read only");
    #[cfg(windows)]
    let file = fs::File::open(&fixture.0).expect("read-only handle");
    #[cfg(unix)]
    let file = fs::File::open("/dev/null").expect("non-syncable device");
    LocalDisk
        .finish(&file)
        .expect_err("cannot flush this handle");
}
