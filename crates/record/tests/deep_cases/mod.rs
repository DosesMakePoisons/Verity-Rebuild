//! Public Record regressions for the 2026-12-12 changed-code planting run.
#![allow(
    clippy::expect_used,
    reason = "A failed fixture assumption identifies the failed case."
)]
#![allow(
    clippy::indexing_slicing,
    reason = "These assertions name exact, documented fixture slots."
)]
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};
use verity_document::{Alignment, Facing, Own, ProjectStart, Slant};
use verity_record::{
    ActorKind, Coverage, InTheWay, Inspection, RecordError, Report, create_new, fingerprint,
    open_file,
};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(format!("{name}.bin"))
}
fn inspect(name: &str) -> Inspection {
    open_file(&fixture(name)).expect(name)
}
fn failed(name: &str) -> RecordError {
    open_file(&fixture(name)).expect_err(name)
}
fn report(name: &str) -> Report {
    *failed(name).report.expect("file report")
}
fn start() -> ProjectStart {
    let rows = inspect("atlas").document.snapshot().rows;
    let (Own::Project(project), Own::Docket(docket), Own::Style(style)) =
        (&rows[0].own, &rows[1].own, &rows[2].own)
    else {
        unreachable!("Atlas row kinds")
    };
    ProjectStart {
        project: project.clone(),
        docket: docket.clone(),
        style: style.clone(),
    }
}
struct Target(PathBuf);
impl Target {
    /// Makes a folder no other case or earlier run holds: a leftover from a killed run
    /// under the same process number is passed over, never reused (guide X5).
    fn new(label: &str) -> Self {
        let process = std::process::id();
        let dir = (0..1024)
            .map(|attempt| {
                std::env::temp_dir().join(format!("record-deep-{process}-{label}-{attempt}"))
            })
            .find(|dir| match fs::create_dir(dir) {
                Ok(()) => true,
                Err(error) => {
                    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists, "{error}");
                    false
                }
            })
            .expect("new case directory");
        Self(dir)
    }
}
#[test]
fn occupied_deep_folder_survives_a_second_claim() {
    let first = Target::new("occupied");
    let sentinel = first.0.join("original");
    fs::write(&sentinel, b"first").expect("seed occupied directory");
    let second = Target::new("occupied");
    assert_ne!(first.0, second.0);
    drop(second);
    assert_eq!(fs::read(sentinel).expect("first directory"), b"first");
}

impl Drop for Target {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("own case directory");
    }
}

#[test]
fn file_asset_reader_matches_independent_block_and_padding_vectors() {
    let mut view = inspect("boundary-assets");
    for length in [0_usize, 55, 56, 63, 64, 65, 8191, 8192, 8193, 16384, 16433] {
        let bytes: Vec<_> = (0_u8..251).cycle().take(length).collect();
        let mut recovered = Vec::new();
        view.asset_bytes(fingerprint(&bytes))
            .expect("authenticated asset")
            .read_to_end(&mut recovered)
            .expect("read captured body");
        assert_eq!(recovered, bytes, "length {length}");
    }
}
#[test]
fn asset_evidence_deduplicates_per_fingerprint_and_preserves_distinct_losses() {
    let mut payload: Vec<u8> = (0..=255).collect();
    payload.extend_from_slice(b"\0\xff\x89VERITY\n");
    payload.extend((0..32).rev());
    let hash = fingerprint(&payload);
    for case in ["copy-retained", "copy-fallback"] {
        let mut view = inspect(case);
        assert!(view.report.findings.is_empty());
        let mut read = Vec::new();
        view.asset_bytes(hash)
            .expect(case)
            .read_to_end(&mut read)
            .expect(case);
        assert_eq!(read, payload);
    }
    for (case, initial, offset, count) in [
        ("copy-missing", 1, 1993, 0),
        ("copy-all-corrupt", 0, 2344, 351),
    ] {
        let mut view = inspect(case);
        assert_eq!(view.report.findings.len(), initial);
        for _ in 0..2 {
            let err = view.asset_bytes(hash).expect_err(case);
            assert_eq!(err.refusal.cause, InTheWay::Fingerprint(hash));
            assert_eq!(
                err.refusal.sentence,
                "The bytes of a picture or font are lost or wrong."
            );
            let findings = &err.report.expect(case).findings;
            assert_eq!(findings.len(), 1);
            assert_eq!(
                (findings[0].offset, findings[0].byte_count),
                (offset, count)
            );
        }
        let another = fingerprint(b"different");
        assert!(view.asset_bytes(another).is_err());
        assert_eq!(view.report.findings.len(), 2);
        assert_eq!(
            view.report.findings[1].refusal.cause,
            InTheWay::Fingerprint(another)
        );
    }
}
#[test]
fn filed_reports_preserve_error_extent_and_contract_sentence() {
    let read = failed("no-such-fixture");
    assert_eq!(read.refusal.sentence, "That file could not be read.");
    for (case, end) in [("empty", 0), ("bad-start", 10)] {
        let e = failed(case);
        assert_eq!(
            e.refusal.sentence,
            "No Verity project can be found in this file."
        );
        let r = e.report.expect(case);
        assert_eq!(r.findings.len(), 1);
        let f = &r.findings[0];
        assert_eq!(
            (f.refusal.name, f.offset, f.byte_count),
            ("header_unsound", 0, end)
        );
        assert_eq!(f.refusal.sentence, "The start of this file is damaged.");
    }
    for (case, sentence) in [
        (
            "invalid-ceiling",
            "A whole state saved in this file is broken and was passed over.",
        ),
        (
            "present-empty-anchor",
            "A saved field is not supported by this version.",
        ),
        (
            "bad-roll-id",
            "A change in this file breaks Verity's rules and was not used.",
        ),
        (
            "cut-head",
            "Part of this file is unfinished or damaged and was not used.",
        ),
    ] {
        let err = failed(case);
        assert_eq!(
            err.refusal.sentence,
            "The document in this file cannot be built."
        );
        let report = err.report.expect(case);
        assert_eq!(report.findings[0].refusal.sentence, sentence, "{case}");
    }
    for (case, message) in [
        (
            "out-of-turn-after-snapshot",
            "A change in this file is out of its order and was not used.",
        ),
        (
            "gap-after-snapshot",
            "One or more changes are missing from this file.",
        ),
        (
            "wrong-predecessor",
            "A change in this file does not follow from the one before it.",
        ),
    ] {
        assert_eq!(inspect(case).report.findings[0].refusal.sentence, message);
    }
}
#[test]
fn entry_checks_preserve_timestamp_and_reject_bad_actor_reason_or_roll() {
    assert_eq!(inspect("atlas").snapshot_time, Some(1_796_904_000));
    assert!(
        inspect("reason-five-extra-docket")
            .report
            .findings
            .is_empty()
    );
    for case in [
        "actor-not-on-roll",
        "first-made-by-verity",
        "roll-kind-changed",
        "time-not-first-time",
        "reason-one-populated",
        "unsorted-rows",
    ] {
        let r = report(case);
        assert_eq!(r.state_at, None, "{case}");
        assert_eq!(r.findings[0].refusal.name, "snapshot_unreadable", "{case}");
    }
    for case in ["bad-roll-id", "bad-roll-maker"] {
        assert_eq!(
            report(case).findings[0].refusal.name,
            "not_by_the_rules",
            "{case}"
        );
    }
    for case in [
        "snapshot-bad-reason",
        "bad-form",
        "huge-maker",
        "given-on-snapshot",
        "worked-on-snapshot",
        "untyped-snapshot-row",
    ] {
        let r = report(case);
        assert_eq!(r.findings[0].refusal.name, "unsound_run", "{case}");
        assert_eq!(r.verified_end, 379, "{case}");
        assert_eq!(r.last_joined.expect(case).number, 1, "{case}");
    }
}
#[test]
fn framing_and_versions_are_decided_from_the_verified_prefix() {
    for case in ["layout-seven", "layout-exact-prefix"] {
        let failure = failed(case);
        assert_eq!(
            failure.refusal.sentence,
            "This file is laid out by a newer Verity."
        );
        assert_eq!(
            failure.refusal.cause,
            InTheWay::Version {
                found: 7,
                supported: 1
            }
        );
    }
    for (case, found) in [
        ("form-nineteen", 19),
        ("form-after-damaged-run", 29),
        ("across-buffer", 19),
    ] {
        let failure = failed(case);
        assert_eq!(
            failure.refusal.sentence,
            "This project was saved by a newer Verity."
        );
        assert_eq!(
            failure.refusal.cause,
            InTheWay::Version {
                found,
                supported: 1
            }
        );
    }
    for case in [
        "layout-zero",
        "head-marker",
        "head-check",
        "layout-count-1",
        "layout-count-9223372036854775808",
    ] {
        assert_eq!(failed(case).refusal.name, "not_a_save", "{case}");
    }
    assert_eq!(inspect("empty-opaque").coverage, Coverage::Current);
    let mark = inspect("malformed-mark");
    assert_eq!(mark.coverage, Coverage::Prefix);
    assert_eq!(mark.report.findings[0].refusal.name, "unsound_run");
    assert_eq!(mark.report.verified_end, 1337);
}
#[test]
fn all_actor_kinds_and_nondefault_formats_reopen() {
    let dir = Target::new("actors");
    let kinds = [
        ActorKind::Person,
        ActorKind::Script,
        ActorKind::Plugin,
        ActorKind::Ai,
        ActorKind::OtherProgram,
        ActorKind::Importer,
    ];
    for (i, kind) in kinds.into_iter().enumerate() {
        let path = dir.0.join(i.to_string());
        let mut inputs = start();
        inputs.style.formats.slant = Slant::Slanted;
        inputs.style.formats.alignment =
            [Alignment::End, Alignment::Centre, Alignment::Justified][i % 3];
        inputs.docket.facing = [Facing::FirstRight, Facing::FirstLeft][i % 2];
        create_new(&path, [17; 32], kind, "名", Some(0), inputs.clone()).expect("create");
        let view = open_file(&path).expect("reopen");
        let rows = view.document.snapshot().rows;
        assert_eq!(rows[1].own, Own::Docket(inputs.docket));
        assert_eq!(rows[2].own, Own::Style(inputs.style));
        assert_eq!(view.roll[0].kind, kind);
    }
}
#[test]
fn malformed_nested_write_ends_physical_verification_at_the_snapshot() {
    let view = inspect("malformed-nested-write");
    assert_eq!(view.coverage, Coverage::Prefix);
    assert_eq!(view.report.verified_end, 1337);
    assert_eq!(view.report.last_joined.expect("snapshot").number, 2);
    assert_eq!(view.report.findings[0].refusal.name, "unsound_run");
}

#[path = "publication_and_fields.rs"]
mod publication_and_fields;
