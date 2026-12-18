//! Append refusals and recovery after failed writes, including successful and failed rollback.
use super::{ATLAS, Folder, PRESENT, append_title, edit};
use crate::append::append_on;
use crate::cases::read_disk::ReadDisk;
use crate::cases::table::Table;
use crate::disk::{Disk, LocalDisk};
use std::fs;
use std::io::{self, Seek, SeekFrom, Write};
use verity_record::InTheWay;

struct ForeignTail(&'static [u8]);

impl Disk for ForeignTail {
    fn length(&mut self, file: &mut fs::File) -> io::Result<u64> {
        file.seek(SeekFrom::End(0))?;
        file.write_all(self.0)?;
        file.sync_all()?;
        LocalDisk.length(file)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rollback {
    Complete,
    Truncate,
    Finish,
}

struct ShortWrites {
    rollback: Rollback,
    chunk: usize,
    left: usize,
}

impl Disk for ShortWrites {
    fn write(&mut self, file: &mut fs::File, bytes: &[u8]) -> io::Result<usize> {
        if self.left == 0 {
            return Err(io::Error::other("Injected append write failure."));
        }
        let room = self.left.min(self.chunk);
        let n = file.write(bytes.get(..room).unwrap_or(bytes))?;
        self.left = self.left.checked_sub(n).expect("write fits offered bytes");
        Ok(n)
    }

    fn truncate(&mut self, file: &fs::File, start: u64) -> io::Result<()> {
        if self.rollback == Rollback::Truncate {
            return Err(io::Error::other("rollback interrupted"));
        }
        LocalDisk.truncate(file, start)
    }

    fn finish(&mut self, file: &fs::File) -> io::Result<()> {
        if self.rollback == Rollback::Finish {
            return Err(io::Error::other("rollback interrupted"));
        }
        LocalDisk.finish(file)
    }
}

#[test] // Opn 1
fn missing_path_preserves_system_error_before_judgment() {
    let folder = Folder::new("missing-writer-target");
    let path = folder.path();
    let system = fs::File::open(&path).expect_err("missing").to_string();
    let failure = append_title(&path, edit(PRESENT.0, PRESENT.1)).expect_err("missing");
    assert_eq!(failure.refusal.name, "file_not_read");
    assert_eq!(failure.refusal.cause, InTheWay::System(system));
    assert!(failure.state.is_none());
}

#[test] // Wri 7
fn changed_tail_is_preserved_before_commit() {
    let folder = Folder::new("writer-new-tail");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let extra = b"added by another writer";
    let failure = append_on(&mut ForeignTail(extra), &path, edit(PRESENT.0, PRESENT.1))
        .expect_err("extent changed");
    assert_eq!(failure.refusal.name, "changed_elsewhere");
    assert_eq!(
        failure.refusal.sentence,
        "Another program has changed this open file."
    );
    assert_eq!(
        fs::read(path).expect("retained bytes"),
        [ATLAS, extra].concat()
    );
}

#[test] // Add 2
fn rejected_title_identifies_the_failed_command_and_preserves_the_file() {
    let folder = Folder::new("invalid-title");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let failure =
        append_title(&path, edit("An invalid\0title", None)).expect_err("barred character");
    assert_eq!(failure.refusal.name, "change_refused");
    assert_eq!(
        failure.refusal.sentence,
        "One of the changes cannot be made, so none was."
    );
    assert!(matches!(
        failure.refusal.cause,
        InTheWay::Change { command: 1, .. }
    ));
    assert_eq!(fs::read(path).expect("retained project"), ATLAS);
}

#[test] // Wri 6
fn successful_rollback_after_a_short_write_preserves_the_original() {
    let folder = Folder::new("owned-tail");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let failure = append_on(
        &mut ShortWrites {
            rollback: Rollback::Complete,
            chunk: 6,
            left: 17,
        },
        &path,
        edit(PRESENT.0, PRESENT.1),
    )
    .expect_err("short write with successful rollback");
    assert!(failure.attempted.is_none());
    assert_eq!(failure.refusal.name, "disk_refused");
    assert_eq!(failure.errors.len(), 1);
    assert_eq!(failure.errors[0].operation.name(), "write");
    assert!(
        failure.errors[0]
            .words
            .contains("Injected append write failure")
    );
    assert_eq!(fs::read(path).expect("base restored"), ATLAS);
}

#[test] // Wri 6
fn uncertain_warning_distinguishes_a_torn_tail_from_the_clean_prior_state() -> Result<(), String> {
    let mut rows = Table::default();
    for (rollback, extent, wording) in [
        (
            Rollback::Truncate,
            ATLAS.len() + 17,
            "The attempted change could not be verified in the reopened file.",
        ),
        (
            Rollback::Finish,
            ATLAS.len(),
            "The prior state is visible and no attempted tail was found.",
        ),
    ] {
        rows.check(format!("visible extent {extent}"), || {
            let folder = Folder::new("uncertain-tail");
            let path = folder.path();
            fs::write(&path, ATLAS).expect("base");
            let mut disk = ShortWrites {
                rollback,
                chunk: 17,
                left: 17,
            };
            let failure =
                append_on(&mut disk, &path, edit(PRESENT.0, PRESENT.1)).expect_err("uncertain");
            assert_eq!(failure.refusal.name, "write_outcome_unknown");
            assert_attempted(&failure);
            assert_eq!(failure.errors.len(), 2);
            assert!(matches!(
                (rollback, failure.recovery.as_deref()),
                (Rollback::Truncate, Some(crate::Recovery::UnverifiedTail))
                    | (Rollback::Finish, Some(crate::Recovery::PriorVisible))
            ));
            let report = failure.state.expect("fresh state").report;
            assert_eq!(report.state_at.map(|head| head.number), Some(2));
            assert_eq!(report.captured_len, u64::try_from(extent).expect("extent"));
            assert!(report.warning.expect("uncertainty").contains(wording));
            assert_eq!(fs::read(path).expect("visible bytes"), &PRESENT.2[..extent]);
        });
    }
    rows.finish()
}

#[test] // Wri 6
fn failed_recovery_keeps_all_three_errors_and_the_prior_state() {
    check_recovery(true, ("recovery_open", "reopen failed"));
}

/// Wri 6. Fail the first read after the recovery open, regardless of the locked scan size.
#[test]
fn recovery_read_failure_preserves_the_prior_state() {
    check_recovery(false, ("recovery_read", "recovery read failed"));
}

/// Opn 1. A read failure on the locked file must stop the write.
#[test]
fn locked_inspection_failure_leaves_the_file_unchanged() {
    let folder = Folder::new("locked-read");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let mut disk = ReadDisk::At(875, "locked read failed");
    let error = append_on(&mut disk, &path, edit(PRESENT.0, PRESENT.1)).expect_err("locked read");
    assert_eq!(error.refusal.name, "file_not_read");
    assert_eq!(
        error.refusal.cause,
        InTheWay::System("locked read failed".into())
    );
    assert_eq!(fs::read(path).expect("original"), ATLAS);
}

struct BrokenDisk {
    fail_open: bool,
    reads: ReadDisk,
}
impl Disk for BrokenDisk {
    fn reader<'a>(&'a mut self, file: &'a mut fs::File) -> impl io::Read + Seek + 'a {
        self.reads.reader(file)
    }
    fn write(&mut self, _: &mut fs::File, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("write failed"))
    }
    fn truncate(&mut self, _: &fs::File, _: u64) -> io::Result<()> {
        Err(io::Error::other("truncate failed"))
    }
    fn open_read(&mut self, path: &std::path::Path) -> io::Result<fs::File> {
        if self.fail_open {
            return Err(io::Error::other("reopen failed"));
        }
        let file = LocalDisk.open_read(path)?;
        self.reads = ReadDisk::Budget(0, "recovery read failed");
        Ok(file)
    }
}

fn check_recovery(fail_open: bool, third: (&str, &str)) {
    let folder = Folder::new("failed-recovery");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let mut disk = BrokenDisk {
        fail_open,
        reads: ReadDisk::Budget(1_337, "locked read failed"),
    };
    let failure = append_on(&mut disk, &path, edit(PRESENT.0, PRESENT.1)).expect_err("uncertain");
    assert_eq!(failure.refusal.name, "write_outcome_unknown");
    assert_attempted(&failure);
    let steps: Vec<_> = failure
        .errors
        .iter()
        .map(|e| (e.operation.name(), e.words.as_str()))
        .collect();
    assert_eq!(
        steps,
        [
            ("write", "write failed"),
            ("rollback_truncate", "truncate failed"),
            third,
        ]
    );
    match failure.recovery.as_deref() {
        Some(crate::Recovery::NotObserved) if fail_open => (),
        Some(crate::Recovery::InspectionFailed { refusal, .. }) if !fail_open => {
            assert_eq!(
                refusal.kind(),
                crate::RefusalKind::Record(crate::RecordRefusal::FileNotRead)
            );
        }
        other => unreachable!("expected the precise recovery failure: {other:?}"),
    }
    let prior = failure.state.expect("prior state").report;
    assert_eq!(prior.state_at.map(|head| head.number), Some(2));
    assert!(
        prior
            .warning
            .expect("uncertainty")
            .contains("Fresh recovery failed")
    );
    assert_eq!(fs::read(path).expect("original bytes"), ATLAS);
}

/// Wri 6. The attempted head and extent describe the complete candidate even after a short write.
pub(super) fn assert_attempted(failure: &verity_record::RecordError) {
    let attempt = failure.attempted.expect("uncertain append evidence");
    assert_eq!((attempt.start, attempt.end), (1337, 1726));
    assert_eq!(attempt.head.number, 3);
    assert_eq!(
        &attempt.head.seal,
        PRESENT.2.last_chunk::<32>().expect("frozen append seal")
    );
}

#[derive(Default)]
struct FailFirstFinish {
    images: Vec<Vec<u8>>,
}
impl Disk for FailFirstFinish {
    fn finish(&mut self, file: &fs::File) -> io::Result<()> {
        let mut reader = file.try_clone()?;
        reader.rewind()?;
        let mut bytes = Vec::new();
        io::Read::read_to_end(&mut reader, &mut bytes)?;
        self.images.push(bytes);
        if self.images.len() == 1 {
            return Err(io::Error::other("first finish failed"));
        }
        LocalDisk.finish(file)
    }
}

#[test] // Wri 6
fn failed_first_finish_rolls_back_the_complete_candidate() {
    let folder = Folder::new("first-finish");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let mut disk = FailFirstFinish::default();
    let failure = append_on(&mut disk, &path, edit(PRESENT.0, PRESENT.1))
        .expect_err("finish failed after all bytes were written");
    assert_eq!(disk.images, [PRESENT.2, ATLAS]);
    assert_eq!(failure.refusal.name, "disk_refused");
    assert_eq!(
        failure.refusal.cause,
        InTheWay::System("first finish failed".into())
    );
    assert!(failure.attempted.is_none());
    assert_eq!(failure.errors.len(), 1);
    assert_eq!(failure.errors[0].operation.name(), "finish");
    assert_eq!(failure.errors[0].words, "first finish failed");
    let state = failure.state.expect("original checked state");
    assert_eq!(state.report.state_at.map(|head| head.number), Some(2));
    assert_eq!(state.report.captured_len, 1337);
    assert_eq!(fs::read(path).expect("original after rollback"), ATLAS);
}

/// Wri 7. Preserve a replacement with the same project, extent and record number.
/// The stale command would be a no-op on the replacement and must still be refused.
#[test]
fn same_size_replacement_is_rejected_before_judgment() {
    let folder = Folder::new("stale");
    let path = folder.path();
    let mut replacement = ATLAS.to_vec();
    let at = replacement
        .windows(5)
        .position(|w| w == b"Atlas")
        .expect("title");
    replacement[at..at + 5].copy_from_slice(b"Amber");
    let body_end = replacement.len() - 32;
    let seal = crate::fingerprint(&replacement[400..body_end]);
    replacement[body_end..].copy_from_slice(&seal);
    fs::write(&path, &replacement).expect("replacement");
    let live = crate::open_file(&path).expect("new revision");
    assert_eq!(live.project, super::project());
    assert!(live.report.findings.is_empty());
    let new_head = live.report.state_at.expect("revision");
    assert_eq!(new_head.number, 2);
    for title in ["Amber", "Older"] {
        let failure = append_title(&path, edit(title, None)).expect_err("wrong seal");
        assert_eq!(
            failure.refusal.kind(),
            crate::RefusalKind::Record(crate::RecordRefusal::ChangedElsewhere)
        );
        assert_eq!(
            failure.state.expect("current file").report.state_at,
            Some(new_head)
        );
        assert_eq!(fs::read(&path).expect("unchanged"), replacement);
    }
    let mut request = edit("Older", None);
    request.expected = new_head;
    request.expected.number = 3;
    assert_eq!(
        append_title(&path, request.clone())
            .expect_err("wrong number")
            .refusal
            .name,
        "changed_elsewhere"
    );
    assert_eq!(fs::read(&path).expect("unchanged"), replacement);
    request.expected = new_head;
    assert!(matches!(
        append_title(&path, request),
        Ok(crate::AppendOutcome::Accepted { .. })
    ));
}

/// Dmg 1. An unchanged title leaves the outstanding warning visible.
#[test]
fn no_change_returns_the_checked_damaged_state() {
    let folder = Folder::new("nothing");
    let path = folder.path();
    let input = [ATLAS, &[0x89]].concat();
    fs::write(&path, &input).expect("damaged tail");
    let result = append_title(&path, edit("Atlas", None)).expect("unchanged");
    let crate::AppendOutcome::NothingToAdd { head, state } = result else {
        unreachable!("no change")
    };
    assert_eq!(state.report.state_at, Some(head));
    assert!(state.report.warning.is_some() && state.report.word_needed());
    assert_eq!(fs::read(path).expect("unchanged"), input);
}
