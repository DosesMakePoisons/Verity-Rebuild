//! Observations from a fresh open after failed writes and failed rollback.
use super::{ATLAS, Folder, PRESENT, append_title, edit};
use std::fs;
use std::io::{self, Seek, SeekFrom, Write};
use verity_record::InTheWay;
use verity_record::test_support::{Disk, IoFault, IoPoint, LocalDisk, append_on, with_io_faults};

struct ForeignTail(&'static [u8]);

impl Disk for ForeignTail {
    fn length(&mut self, file: &mut fs::File) -> io::Result<u64> {
        file.seek(SeekFrom::End(0))?;
        file.write_all(self.0)?;
        file.sync_all()?;
        LocalDisk.length(file)
    }
}

struct ShortWrites {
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
}

#[test]
fn missing_path_preserves_system_error_before_judgment() {
    let folder = Folder::new("missing-writer-target");
    let path = folder.path();
    let system = fs::File::open(&path).expect_err("missing").to_string();
    let failure = append_title(&path, edit(PRESENT.0, PRESENT.1)).expect_err("missing");
    assert_eq!(failure.refusal.name, "file_not_read");
    assert_eq!(failure.refusal.cause, InTheWay::System(system));
    assert!(failure.state.is_none());
}

#[test]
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

#[test]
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

#[test]
fn successful_rollback_after_a_short_write_preserves_the_original() {
    let folder = Folder::new("owned-tail");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let failure = append_on(
        &mut ShortWrites { chunk: 6, left: 17 },
        &path,
        edit(PRESENT.0, PRESENT.1),
    )
    .expect_err("short write with successful rollback");
    assert_eq!(failure.refusal.name, "disk_refused");
    assert_eq!(failure.errors.len(), 1);
    assert_eq!(failure.errors[0].operation, "write");
    assert!(
        failure.errors[0]
            .words
            .contains("Injected append write failure")
    );
    assert_eq!(fs::read(path).expect("base restored"), ATLAS);
}

#[test]
fn uncertain_warning_distinguishes_a_torn_tail_from_the_clean_prior_state() {
    for (point, extent, wording) in [
        (
            IoPoint::RollbackTruncate,
            ATLAS.len() + 17,
            "The attempted change could not be verified in the reopened file.",
        ),
        (
            IoPoint::RollbackFinish,
            ATLAS.len(),
            "The prior state is visible and no attempted tail was found.",
        ),
    ] {
        let folder = Folder::new("uncertain-tail");
        let path = folder.path();
        fs::write(&path, ATLAS).expect("base");
        let mut disk = ShortWrites {
            chunk: 17,
            left: 17,
        };
        let failure = with_io_faults(
            vec![IoFault {
                point,
                message: "rollback interrupted".into(),
            }],
            || append_on(&mut disk, &path, edit(PRESENT.0, PRESENT.1)),
        )
        .expect_err("uncertain");
        assert_eq!(failure.refusal.name, "write_outcome_unknown");
        assert_eq!(failure.errors.len(), 2);
        let report = failure.state.expect("fresh state").report;
        assert_eq!(report.state_at.map(|head| head.number), Some(2));
        assert_eq!(report.captured_len, u64::try_from(extent).expect("extent"));
        assert!(report.warning.expect("uncertainty").contains(wording));
        assert_eq!(fs::read(path).expect("visible bytes"), &PRESENT.2[..extent]);
    }
}
