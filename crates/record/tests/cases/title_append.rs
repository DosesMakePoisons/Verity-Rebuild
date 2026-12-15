//! End-to-end checks of ordinary creation, writer locking, irreversible acknowledgement and reopen.
#![allow(
    clippy::result_large_err,
    reason = "The test fault scopes forward the complete public result."
)]
use super::{ATLAS, Folder, project, start};
use crate::cases::table::Table;
use std::{fs, path::Path, process::Command};
use verity_document::{Document, Identity, Own, Write};
use verity_record::{
    ActorKind, AppendOutcome, NotYetBuilt, SourceName, TitleEdit, append_title, create_new,
    open_file,
};

#[path = "title_trial.rs"]
mod title_trial;

#[path = "record_limits.rs"]
mod record_limits;

#[path = "append_limits.rs"]
mod limits;

#[path = "append_recovery.rs"]
mod recovery;

fn edit(title: &str, time: Option<i64>) -> TitleEdit {
    TitleEdit {
        expected: crate::SealedRecord {
            number: 2,
            seal: write_seal(ATLAS),
        },
        title: title.to_owned(),
        time,
        actor: 1,
        worked_from: vec![SourceName::Thing(Identity::PROJECT)],
        given: vec![],
    }
}

const PRESENT: (&str, Option<i64>, &[u8]) = (
    "Atlas revised",
    Some(1_796_904_003),
    include_bytes!("../fixtures/complete-append.verity"),
);
const ABSENT: (&str, Option<i64>, &[u8]) = (
    "Tide\tA\u{030a} 🧭",
    None,
    include_bytes!("../fixtures/writer-absent-time.verity"),
);

fn child(mode: &str, path: &Path, sample: &str) {
    let result = Command::new(std::env::current_exe().expect("test binary"))
        .args(["--exact", "cases::title_append::process_entry"])
        .env("VERITY_APPEND_TEST_MODE", mode)
        .env("VERITY_APPEND_TEST_PATH", path)
        .env("VERITY_APPEND_TEST_SAMPLE", sample)
        .output()
        .expect("run subprocess");
    assert!(
        result.status.success() && String::from_utf8_lossy(&result.stdout).contains("1 passed"),
        "child {mode}: {} {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test] // Opn 1, Wri 1
fn process_entry() {
    let Ok(mode) = std::env::var("VERITY_APPEND_TEST_MODE") else {
        return;
    };
    let path = std::env::var_os("VERITY_APPEND_TEST_PATH").expect("child input");
    let path = Path::new(&path);
    let (title, time, bytes) =
        if std::env::var("VERITY_APPEND_TEST_SAMPLE").as_deref() == Ok("present") {
            PRESENT
        } else {
            ABSENT
        };
    if mode == "read_while_held" {
        check_admitted_read(path);
        return;
    }
    if mode == "locked" {
        let error =
            append_title(path, edit("Atlas", None)).expect_err("exclusive lock before judgment");
        assert_eq!(error.refusal.name, "open_elsewhere");
        assert_eq!(
            error.refusal.sentence,
            "This file is open in another program."
        );
        return;
    }
    let mut expected = start();
    title.clone_into(&mut expected.project.title);
    let own = Write::Own {
        id: Identity::PROJECT,
        earlier: Own::Project(start().project),
        new: Own::Project(expected.project.clone()),
    };
    if mode == "write" {
        let outcome = append_title(path, edit(title, time)).expect("one finished append");
        let AppendOutcome::Accepted {
            project: id,
            change,
            byte_len,
            writes,
        } = outcome
        else {
            unreachable!("accepted")
        };
        assert_eq!(id, project());
        assert_eq!(change.number, 3);
        assert_eq!(write_seal(bytes), change.seal);
        assert_eq!(usize::try_from(byte_len), Ok(bytes.len()));
        assert_eq!(writes, [own]);
    } else {
        check_reopen(path, expected, &own, time, bytes);
    }
    assert_eq!(fs::read(path).expect("closed bytes"), bytes);
}

fn check_admitted_read(path: &Path) {
    let view = open_file(path).expect("independent process can inspect with writer admitted");
    assert_eq!(view.report.state_at, Some(view.starting_snapshot));
    assert_eq!(view.report.captured_len, 1337);
    assert_eq!(view.document, Document::new(start()).expect("baseline"));
    assert_eq!(
        fs::read(path).expect("bytes from independent handle"),
        ATLAS
    );
}

#[allow(
    clippy::too_many_arguments,
    reason = "The closed fixture pins both the semantic state and the actual bytes."
)]
fn check_reopen(
    path: &Path,
    expected: verity_document::ProjectStart,
    own: &Write,
    time: Option<i64>,
    bytes: &[u8],
) {
    let view = open_file(path).expect("recover the closed file through public journal API");
    let last = view.last_change.expect("replayed change");
    assert_eq!(view.starting_snapshot.number, 2);
    assert_eq!(view.starting_snapshot.seal, write_seal(ATLAS));
    assert_eq!(&last.write, own);
    assert_eq!(last.time, time);
    assert_eq!(last.head.seal, write_seal(bytes));
    assert_eq!(view.report.state_at, Some(last.head));
    assert_eq!(
        view.document.snapshot(),
        Document::new(expected)
            .expect("checked Document")
            .snapshot()
    );
    assert_eq!(view.roll.len(), 1);
    assert_eq!(view.roll[0].name, "Ada");
    assert_eq!(view.snapshot_time, Some(1_796_904_000));
    assert_eq!(view.project, project());
}

fn write_seal(bytes: &[u8]) -> [u8; 32] {
    bytes.last_chunk().copied().expect("stored SHA-256")
}

#[test] // Wri 2, Opn 1
fn both_oracles_across_process_exits_and_real_lock() -> Result<(), String> {
    let mut table = Table::default();
    for (name, wanted) in [("present", PRESENT.2), ("absent", ABSENT.2)] {
        table.check(name, || {
            let folder = Folder::new(name);
            let path = folder.path();
            fs::write(&path, ATLAS).expect("base image");
            let holder = fs::OpenOptions::new()
                .write(true)
                .read(true)
                .open(&path)
                .expect("contender");
            holder.try_lock().expect("claim system lock");
            child("locked", &path, name);
            drop(holder);
            child("write", &path, name);
            child("read", &path, name);
            assert!(matches!(
                append_title(
                    &path,
                    TitleEdit {
                        expected: crate::SealedRecord {
                            number: 3,
                            seal: write_seal(wanted)
                        },
                        ..edit("second title", None)
                    }
                ),
                Ok(AppendOutcome::InspectionOnly {
                    reason: NotYetBuilt::StartingFileRequired,
                    ..
                })
            ));
            assert_eq!(fs::read(&path).expect("closed result"), wanted);
        });
    }
    table.finish()
}

#[test] // Snp 3, Wri 1
fn another_ordinary_base_from_public_creation() {
    let folder = Folder::new("distinct");
    let path = folder.path();
    let mut values = start();
    values.project.title = "Copper".into();
    values.project.author = "Maria".into();
    values.docket.name = "Ledger".into();
    let created = create_new(
        &path,
        [85; 32],
        ActorKind::Script,
        "Scriptwriter",
        None,
        values.clone(),
    )
    .expect("create an unrelated base");
    assert!(
        matches!(append_title(&path,TitleEdit {expected:created.head,..edit("Amber",None)}),Ok(AppendOutcome::Accepted {project, ..}) if project == [85;32])
    );
    values.project.title = "Amber".into();
    let read = open_file(&path).expect("reopen");
    assert_eq!(
        read.document.snapshot(),
        Document::new(values).expect("state").snapshot()
    );
    assert_eq!(read.roll[0].name, "Scriptwriter");
}

#[test] // Wri 6
fn failed_finish_preserves_actual_candidate_and_warning_if_truncate_fails() {
    use crate::append::append_on;
    use crate::disk::Disk;
    use std::io;
    struct BrokenDisk;
    impl Disk for BrokenDisk {
        fn finish(&mut self, _: &fs::File) -> io::Result<()> {
            Err(io::Error::other("hardware finish error"))
        }

        fn truncate(&mut self, _: &fs::File, _: u64) -> io::Result<()> {
            Err(io::Error::other("hardware truncate error"))
        }
    }
    let folder = Folder::new("uncertain");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let failure = append_on(&mut BrokenDisk, &path, edit(PRESENT.0, PRESENT.1))
        .expect_err("uncertain commit");
    assert_eq!(failure.refusal.name, "write_outcome_unknown");
    recovery::assert_attempted(&failure);
    assert!(matches!(
        failure.recovery.as_deref(),
        Some(crate::Recovery::AttemptVisible)
    ));
    let state = failure.state.expect("current observed state");
    assert_eq!(
        state.report.state_at.map(|h| h.number),
        Some(3),
        "{:?}",
        failure.errors
    );
    assert!(state.report.warning.as_deref().is_some_and(|warning| {
        warning.contains("hardware finish error") && warning.contains("visible")
    }));
    assert_eq!(state.report.captured_len, 1726);
    assert_eq!(fs::read(&path).expect("surviving bytes"), PRESENT.2);
}

#[test] // Opn 1
fn reader_and_competing_append_while_public_writer_is_admitted() {
    use crate::append::append_on;
    use crate::disk::{Disk, LocalDisk};
    struct CompetingWriter {
        admitted: bool,
    }
    impl Disk for CompetingWriter {
        fn lock(&mut self, path: &Path) -> Result<fs::File, verity_record::RecordError> {
            let file = LocalDisk.lock(path)?;
            child("read_while_held", path, "present");
            child("locked", path, "present");
            self.admitted = true;
            Ok(file)
        }
    }
    let folder = Folder::new("live-writer");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("clean project");
    let already_reading = open_file(&path).expect("existing read handle");
    let mut writer = CompetingWriter { admitted: false };
    let outcome = append_on(&mut writer, &path, edit(PRESENT.0, PRESENT.1));
    assert!(writer.admitted, "the supplied disk must admit this writer");
    assert!(
        matches!(outcome, Ok(AppendOutcome::Accepted { .. })),
        "{outcome:?}"
    );
    assert_eq!(already_reading.report.captured_len, 1337);
    drop(already_reading);
    child("read", &path, "present");
}

#[test] // Dmg 1
fn recovered_header_still_requires_consent_before_a_title_change() {
    let folder = Folder::new("header-consent");
    let path = folder.path();
    let mut damaged = ATLAS.to_vec();
    damaged[0] ^= 1;
    fs::write(&path, &damaged).expect("damaged header");
    let failure = append_title(
        &path,
        TitleEdit {
            expected: open_file(&path)
                .expect("checked revision")
                .report
                .state_at
                .expect("head"),
            ..edit("Revised", None)
        },
    )
    .expect_err("Dmg 1");
    assert_eq!(failure.refusal.name, "word_needed");
    assert_eq!(fs::read(path).expect("unchanged"), damaged);
}

/// Ast 2, Opn 8, Dmg 5 row 2 (owner ruling 2026-12-13). A missing asset is informational.
#[test] // Ast 2, Opn 8
fn missing_picture_alone_keeps_the_starting_file_boundary() -> Result<(), &'static str> {
    let folder = Folder::new("missing-picture");
    let path = folder.path();
    let bytes = include_bytes!("../fixtures/copy-missing.bin");
    fs::write(&path, bytes).expect("missing picture");
    let outcome = append_title(
        &path,
        TitleEdit {
            expected: open_file(&path)
                .expect("checked revision")
                .report
                .state_at
                .expect("head"),
            ..edit("Revised", None)
        },
    )
    .expect("no word owed");
    let AppendOutcome::InspectionOnly { reason, state } = outcome else {
        return Err("a populated project is outside the first-save trial");
    };
    assert_eq!(reason, NotYetBuilt::StartingFileRequired);
    let [missing] = state.report.findings.as_slice() else {
        return Err("expected only the missing picture");
    };
    assert_eq!(missing.refusal.name, "asset_bytes_missing");
    assert!(!state.report.word_needed());
    assert_eq!(fs::read(path).expect("unchanged"), bytes);
    Ok(())
}

/// Opn 8, Dmg 1. A missing picture cannot hide independent damage in the same file.
#[test] // Opn 8, Dmg 1
fn missing_picture_and_a_cut_still_require_the_authors_word() {
    let folder = Folder::new("picture-and-cut");
    let path = folder.path();
    let mut bytes = include_bytes!("../fixtures/copy-missing.bin").to_vec();
    bytes.push(0x89);
    fs::write(&path, &bytes).expect("missing picture and a cut");
    let failure = append_title(
        &path,
        TitleEdit {
            expected: open_file(&path)
                .expect("checked revision")
                .report
                .state_at
                .expect("head"),
            ..edit("Revised", None)
        },
    )
    .expect_err("damage");
    assert_eq!(
        failure.refusal.kind(),
        verity_record::RefusalKind::Record(verity_record::RecordRefusal::WordNeeded)
    );
    let report = failure.report.expect("opening evidence");
    let names: Vec<_> = report
        .findings
        .iter()
        .map(|finding| finding.refusal.name)
        .collect();
    assert_eq!(names, ["unsound_run", "asset_bytes_missing"]);
    assert!(report.word_needed());
    assert_eq!(fs::read(path).expect("unchanged"), bytes);
}
