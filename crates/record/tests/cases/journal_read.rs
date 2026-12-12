//! Public cases for the bounded read-only journal. All opens are on closed fixture files.
#[path = "journal_admission.rs"]
mod admission;
use super::{ATLAS, Folder, field, hex, part, project, start};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};
use verity_document::{Broken, Document, Identity, Own, Refusal, Write};
use verity_record::FieldValue::{self, Bytes, Group, List, Nothing, Text, Whole};
use verity_record::{
    Coverage, InTheWay, JournalInspection, Position, fingerprint, inspect_first_file,
    inspect_journal,
};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}
fn journal_file(name: &str) -> PathBuf {
    fixtures().join("journal_fixtures").join(name)
}
fn checked(path: &Path) -> JournalInspection {
    let before = fs::read(path).expect("closed input");
    let result = inspect_journal(path).expect("checked Document");
    assert_eq!(fs::read(path).expect("unchanged file"), before);
    result
}
fn expected(title: &str) -> Document {
    let mut values = start();
    title.clone_into(&mut values.project.title);
    Document::new(values).expect("expected complete Document")
}
fn own(title: &str) -> Own {
    let mut facts = start().project;
    title.clone_into(&mut facts.title);
    Own::Project(facts)
}
fn stopped(report: &verity_record::Report, offset: u64, number: Option<u64>) {
    assert_eq!(report.first_unapplied, Some(Position { offset, number }));
}
#[test]
fn base_faults_and_version_refusals_preserve_first_file_evidence() {
    let path = fixtures().join("atlas.bin");
    let base = checked(&path);
    let first = inspect_first_file(&path).expect("first file");
    assert_eq!(base.inspection.document, expected("Atlas"));
    assert_eq!(base.inspection.report, first.report);
    assert_eq!(base.inspection.roll, first.roll);
    assert_eq!(base.inspection.project, project());
    assert_eq!(base.inspection.snapshot_time, Some(1_796_904_000));
    assert_eq!(Some(base.starting_snapshot), first.report.state_at);
    assert!(base.last_change.is_none() && base.unsupported.is_none());
    for name in ["empty", "cut-head", "layout-seven", "form-nineteen"] {
        let path = fixtures().join("fixtures").join(format!("{name}.bin"));
        let before = fs::read(&path).expect("fixture");
        let first = inspect_first_file(&path).expect_err("first-file failure");
        let journal = inspect_journal(&path).expect_err("journal failure");
        assert_eq!(journal.refusal, first.refusal);
        assert_eq!(journal.report, first.report);
        assert_eq!(fs::read(&path).expect("unchanged"), before);
    }
}
type TitleCase = (&'static str, &'static str, Option<i64>, u64, &'static str);
const TITLE_CASES: [TitleCase; 3] = [
    (
        "complete-append.verity",
        "Atlas revised",
        Some(1_796_904_003),
        1726,
        "b4eff11aa65d58ee1e821dd6ee4fa85f421be04c28ea0032a75af90a3d44a939",
    ),
    (
        "unicode-title.bin",
        "Cafe\u{301} · 東京 🧭",
        Some(1_796_904_003),
        1734,
        "456ba346156a2842a91efbc14d2f7eb3535870d527fcee50c0f7df2be3b8a5fc",
    ),
    (
        "writer-absent-time.verity",
        "Tide\tA\u{30a} 🧭",
        None,
        1718,
        "89c7a1d77f0b3cf836a6005b54c8226b535007d6cfb3838c3f67ceba47738450",
    ),
];
#[test]
fn complete_titles_replay_exact_bytes_and_preserve_the_complete_document() {
    for (name, title, time, end, seal) in TITLE_CASES {
        let path = journal_file(name);
        let view = checked(&path);
        let first = inspect_first_file(&path).expect("first-file comparison");
        let report = &view.inspection.report;
        assert_eq!(report.captured_len, end);
        assert_eq!(report.verified_end, end);
        assert_eq!(view.inspection.document, expected(title));
        assert_eq!(view.inspection.snapshot_time, Some(1_796_904_000));
        assert_eq!(view.inspection.roll, first.roll);
        assert_eq!(view.inspection.project, project());
        // Ruling 6: every opening applies the same title.
        assert_eq!(first.document, expected(title));
        assert_eq!(first.report, *report);
        assert_eq!(view.starting_snapshot.number, 2);
        assert_eq!(view.inspection.coverage, Coverage::Current);
        assert!(
            report.first_unapplied.is_none()
                && report.findings.is_empty()
                && report.warning.is_none()
        );
        assert!(view.unsupported.is_none());
        let change = view.last_change.expect("applied change");
        assert_eq!(change.head.number, 3);
        assert_eq!(hex(&change.head.seal), seal);
        assert_eq!(report.state_at, Some(change.head));
        assert_eq!(report.last_joined, Some(change.head));
        assert_eq!(first.report.last_joined, Some(change.head));
        assert_eq!(
            (change.offset, change.byte_count),
            (1337, end.saturating_sub(1337))
        );
        assert_eq!((change.actor, change.time), (1, time));
        assert_eq!(
            change.write,
            Write::Own {
                id: Identity::PROJECT,
                earlier: own("Atlas"),
                new: own(title)
            }
        );
    }
}
#[test]
fn wrong_earlier_value_stops_application_despite_a_fitting_joined_successor() {
    let view = checked(&journal_file("earlier-mismatch-and-successor.bin"));
    let report = &view.inspection.report;
    let (f, rest) = report.findings.split_first().expect("fit finding");
    assert!(rest.is_empty());
    assert_eq!(view.inspection.document, expected("Atlas"));
    assert_eq!(view.inspection.snapshot_time, Some(1_796_904_000));
    assert_eq!(report.state_at, Some(view.starting_snapshot));
    stopped(report, 1337, Some(3));
    assert_eq!(report.last_joined.expect("physical head").number, 4);
    assert_eq!((report.captured_len, report.verified_end), (2122, 2122));
    assert_eq!(
        (f.name, f.offset, f.byte_count, f.before, f.after),
        (
            "does_not_fit",
            1337,
            398,
            Some(2),
            Some(4) // Ruling 6: next record.
        )
    );
    assert_eq!(
        f.cause,
        InTheWay::Document(Refusal::DoesNotFit(Identity::PROJECT))
    );
    assert_eq!(f.sentence, "A change here does not fit the document.");
    assert!(
        report
            .warning
            .as_ref()
            .is_some_and(|w| w.contains("record 2"))
    );
    assert!(view.last_change.is_none() && view.unsupported.is_none());
}
#[test]
fn torn_bytes_and_malformed_sealed_writes_stop_physical_join() {
    for (name, offset, count, head, title) in [
        ("interrupted-body.verity", 1337_u64, 55, 2, "Atlas"),
        (
            "sealed-list-write.bin",
            1734,
            401,
            3,
            "Cafe\u{301} · 東京 🧭",
        ),
        (
            "interrupted-utf8.bin",
            1734,
            338,
            3,
            "Cafe\u{301} · 東京 🧭",
        ),
    ] {
        let view = checked(&journal_file(name));
        let report = &view.inspection.report;
        let [f] = report.findings.as_slice() else {
            unreachable!("one damaged extent")
        };
        assert_eq!(
            (report.captured_len, report.verified_end),
            (offset.saturating_add(count), offset)
        );
        assert_eq!(report.last_joined.expect("physical head").number, head);
        assert_eq!(report.state_at, report.last_joined);
        stopped(report, offset, None);
        assert_eq!(
            (f.name, f.offset, f.byte_count, f.before, f.after),
            ("unsound_run", offset, count, Some(head), None)
        );
        assert_eq!(view.inspection.document, expected(title));
        assert_eq!(view.inspection.coverage, Coverage::Prefix);
        assert!(
            report
                .warning
                .as_ref()
                .is_some_and(|w| w.contains(&format!("record {head}")))
        );
        assert!(view.unsupported.is_none());
    }
}
#[test]
fn two_writes_fail_together_and_later_parts_still_join() {
    let view = checked(&journal_file("atomic-misfit.verity"));
    let report = &view.inspection.report;
    assert_eq!((report.captured_len, report.verified_end), (2683, 2683));
    stopped(report, 1726, Some(4));
    assert_eq!(report.state_at.expect("checked revision").number, 3);
    assert_eq!(report.last_joined.expect("physical head").number, 5);
    assert_eq!(view.inspection.document, expected("Atlas revised"));
    // Rulings 3 and 6: check the complete group for fit.
    assert!(report.warning.is_some() && view.unsupported.is_none());
    let [f] = report.findings.as_slice() else {
        unreachable!("one misfit")
    };
    assert_eq!(
        (f.name, f.offset, f.before, f.after),
        ("does_not_fit", 1726, Some(3), Some(5))
    );
}
#[test]
fn wrong_predecessor_is_a_zero_byte_break_before_record_three() {
    let view = checked(&fixtures().join("native_file/fixtures/wrong-predecessor.bin"));
    let report = &view.inspection.report;
    let [f] = report.findings.as_slice() else {
        unreachable!("one break")
    };
    assert_eq!(
        (f.name, f.offset, f.byte_count, f.before, f.after),
        ("does_not_join", 1337, 0, Some(2), Some(3))
    );
    stopped(report, 1337, Some(3));
    assert_eq!(report.state_at, Some(view.starting_snapshot));
    assert_eq!(report.verified_end, 1337);
    assert_eq!(report.last_joined, Some(view.starting_snapshot));
    assert_eq!(view.inspection.document, expected("Atlas"));
    assert!(view.unsupported.is_none() && view.last_change.is_none());
}
#[test]
fn asset_reader_uses_the_original_handle_after_the_path_changes() {
    let dir = Folder::new("journal-asset");
    let path = dir.path();
    fs::copy(
        fixtures().join("native_file/fixtures/copy-fallback.bin"),
        &path,
    )
    .expect("private copy");
    let mut view = checked(&path);
    let moved = dir.0.join("original");
    fs::rename(&path, &moved).expect("rename existing opened file");
    fs::write(&path, ATLAS).expect("different project at the original path");
    let payload = include_bytes!("../native_file/fixtures/original-payload.bin");
    let mut got = Vec::new();
    view.inspection
        .asset_bytes(fingerprint(payload))
        .expect("original asset")
        .read_to_end(&mut got)
        .expect("whole asset");
    assert_eq!(got, payload);
}
fn title_part(actor: i64, worked: Vec<FieldValue>, title: &str) -> Vec<u8> {
    let own = |s: &str| {
        Group(vec![
            Text(s.to_owned()),
            Text("Ada".into()),
            Text("en".into()),
            List(vec![]),
        ])
    };
    let write = Group(vec![Whole(3), Whole(0), own("Atlas"), own(title)]);
    let body = field(&Group(vec![
        Whole(1),
        Bytes(project().into()),
        Whole(3),
        Bytes(ATLAS[1305..].into()),
        Whole(3),
        Whole(actor),
        Nothing,
        List(vec![]),
        List(worked),
        Group(vec![List(vec![write])]),
    ]));
    part(2, &body, fingerprint(&body))
}
#[test]
fn bad_actor_mixed_sentinel_and_invalid_final_state_have_typed_findings() {
    let name = Group(vec![Whole(0), Nothing]);
    let sentinel = Group(vec![Whole(0), Whole(0)]);
    for (actor, worked, title, problem) in [
        (0, vec![name.clone()], "New", "not_by_the_rules"),
        (2, vec![name.clone()], "New", "not_by_the_rules"),
        (1, vec![sentinel, name.clone()], "New", "not_by_the_rules"),
        (
            1,
            vec![Group(vec![Whole(7), Nothing])],
            "New",
            "not_by_the_rules",
        ),
        (
            1,
            vec![Group(vec![Whole(0), Whole(2)])],
            "New",
            "not_by_the_rules",
        ),
        (1, vec![name.clone()], "Atlas", "not_by_the_rules"),
        (1, vec![name], "Title\0", "state_broken"),
    ] {
        let dir = Folder::new("journal-semantic");
        let bytes = [ATLAS, &title_part(actor, worked, title)].concat();
        let path = dir.path();
        fs::write(&path, &bytes).expect("closed file");
        let view = checked(&path);
        let report = &view.inspection.report;
        let [f] = report.findings.as_slice() else {
            unreachable!("one rejected record")
        };
        assert_eq!(
            (f.name, f.offset, f.byte_count),
            (problem, 1337, report.captured_len.saturating_sub(1337))
        );
        assert_eq!(report.last_joined.expect("physical head").number, 3);
        assert_eq!(report.verified_end, report.captured_len);
        stopped(report, 1337, Some(3));
        assert_eq!(report.state_at, Some(view.starting_snapshot));
        assert_eq!(view.inspection.document, expected("Atlas"));
        assert!(view.unsupported.is_none());
        if problem == "state_broken" {
            assert_eq!(
                f.sentence,
                "A change in this file would have left the document broken."
            );
            assert!(
                matches!(&f.cause, InTheWay::Findings(items) if matches!(items.as_slice(), [item] if item.kind == Broken::CharacterNotAllowed && item.things == [Identity::PROJECT]))
            );
        } else {
            assert_eq!(
                f.sentence,
                "A change in this file breaks Verity's rules and was not used."
            );
        }
    }
}
#[test]
fn newer_form_after_stopped_application_refuses_the_whole_open() {
    let dir = Folder::new("journal-newer");
    let mut bytes = fs::read(journal_file("atomic-misfit.verity")).expect("unsupported group");
    bytes.extend(super::edit_record(19));
    let path = dir.path();
    fs::write(&path, &bytes).expect("closed input");
    let failed = inspect_journal(&path).expect_err("later newer form");
    assert_eq!(failed.refusal.name, "newer_form");
    assert_eq!(
        failed.refusal.cause,
        InTheWay::Version {
            found: 19,
            supported: 1
        }
    );
    let report = failed.report.expect("prior evidence");
    stopped(&report, 1726, Some(4));
    assert_eq!(report.verified_end, 2683);
    assert_eq!(report.state_at.expect("prior state").number, 3);
    assert_eq!(fs::read(path).expect("unchanged"), bytes);
}
#[cfg(feature = "io-fault-tests")]
#[test]
fn captured_read_error_preserves_system_words_and_the_last_checked_state() {
    use verity_record::test_support::{IoFault, IoPoint, with_io_faults};
    let path = journal_file("complete-append.verity");
    let before = fs::read(&path).expect("input");
    let fault = IoFault {
        point: IoPoint::ReadAt(1500),
        message: "failed inside saved title".into(),
    };
    let failed =
        with_io_faults(vec![fault], || inspect_journal(&path)).expect_err("captured read failed");
    assert_eq!(failed.refusal.name, "file_not_read");
    assert_eq!(
        failed.refusal.cause,
        InTheWay::System("failed inside saved title".into())
    );
    let report = failed.report.expect("partial read evidence");
    assert_eq!((report.captured_len, report.verified_end), (1726, 1337));
    assert_eq!(report.state_at.expect("starting snapshot").number, 2);
    assert_eq!(report.last_joined, report.state_at);
    assert_eq!(fs::read(path).expect("unchanged"), before);
}
