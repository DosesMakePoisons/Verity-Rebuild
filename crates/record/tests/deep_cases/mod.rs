//! Public Record regressions for the 2026-12-12 changed-code planting run.
#![allow(
    clippy::expect_used,
    reason = "A failed fixture assumption identifies the failed case."
)]
#![allow(
    clippy::indexing_slicing,
    reason = "These assertions name exact, documented fixture slots."
)]
use super::Folder;
use crate::cases::table::Table;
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
/// X5. Reusing a label must leave the first case and its files alone.
#[test]
fn occupied_deep_folder_survives_a_second_claim() {
    let first = Folder::new("occupied");
    let sentinel = first.0.join("original");
    fs::write(&sentinel, b"first").expect("seed occupied directory");
    let second = Folder::new("occupied");
    assert_ne!(first.0, second.0);
    drop(second);
    assert_eq!(fs::read(sentinel).expect("first directory"), b"first");
}

#[test] // Sea 4, Ast 2
fn file_asset_reader_matches_independent_block_and_padding_vectors() -> Result<(), String> {
    fn check(view: &mut Inspection, length: usize) {
        let bytes: Vec<_> = (0_u8..251).cycle().take(length).collect();
        let mut recovered = Vec::new();
        view.asset_bytes(fingerprint(&bytes))
            .expect("authenticated asset")
            .read_to_end(&mut recovered)
            .expect("read captured body");
        assert_eq!(recovered, bytes, "length {length}");
    }

    let lengths = [0_usize, 55, 56, 63, 64, 65, 8191, 8192, 8193, 16384, 16433];
    let mut table = Table::default();
    for length in lengths {
        table.check(format!("asset length {length}"), || {
            check(&mut inspect("boundary-assets"), length);
        });
    }
    table.check("successive reads on one opening", || {
        let mut view = inspect("boundary-assets");
        for length in lengths {
            check(&mut view, length);
        }
    });
    table.finish()
}
#[test] // Ast 2, Opn 8
fn asset_evidence_deduplicates_per_fingerprint_and_preserves_distinct_losses() -> Result<(), String>
{
    let mut table = Table::default();
    let mut payload: Vec<u8> = (0..=255).collect();
    payload.extend_from_slice(b"\0\xff\x89VERITY\n");
    payload.extend((0..32).rev());
    let hash = fingerprint(&payload);
    for case in ["copy-retained", "copy-fallback"] {
        table.check(case, || {
            let mut view = inspect(case);
            assert!(view.report.findings.is_empty());
            let mut read = Vec::new();
            view.asset_bytes(hash)
                .expect(case)
                .read_to_end(&mut read)
                .expect(case);
            assert_eq!(read, payload);
        });
    }
    table.each(
        [
            ("copy-missing", 1, 1993, 0),
            ("copy-all-corrupt", 0, 2344, 351),
        ],
        |(case, _, _, _)| (*case).to_owned(),
        |(case, initial, offset, count)| {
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
        },
    );
    table.finish()
}
#[test] // Gen 3, Opn 8
fn filed_reports_preserve_error_extent_and_contract_sentence() -> Result<(), String> {
    let mut table = Table::default();
    let read = failed("no-such-fixture");
    assert_eq!(read.refusal.sentence, "That file could not be read.");
    for (case, end) in [("empty", 0), ("bad-start", 10)] {
        table.check(case, || {
            check_damaged_header(case, end);
        });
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
        table.check(case, || {
            let err = failed(case);
            assert_eq!(
                err.refusal.sentence,
                "The document in this file cannot be built."
            );
            let report = err.report.expect(case);
            assert_eq!(report.findings[0].refusal.sentence, sentence, "{case}");
        });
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
        table.check(case, || {
            assert_eq!(inspect(case).report.findings[0].refusal.sentence, message);
        });
    }
    table.finish()
}
#[test] // Snp 3, Opn 7
fn entry_checks_preserve_timestamp_and_reject_bad_actor_reason_or_roll() -> Result<(), String> {
    let mut table = Table::default();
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
        table.check(case, || {
            let r = report(case);
            assert_eq!(r.state_at, None, "{case}");
            assert_eq!(r.findings[0].refusal.name, "snapshot_unreadable", "{case}");
        });
    }
    for case in ["bad-roll-id", "bad-roll-maker"] {
        table.check(case, || {
            assert_eq!(
                report(case).findings[0].refusal.name,
                "not_by_the_rules",
                "{case}"
            );
        });
    }
    for case in [
        "snapshot-bad-reason",
        "bad-form",
        "huge-maker",
        "given-on-snapshot",
        "worked-on-snapshot",
        "untyped-snapshot-row",
    ] {
        table.check(case, || {
            let r = report(case);
            assert_eq!(r.findings[0].refusal.name, "unsound_run", "{case}");
            assert_eq!(r.verified_end, 379, "{case}");
            assert_eq!(r.last_joined.expect(case).number, 1, "{case}");
        });
    }
    table.finish()
}
#[test] // Fil 4, Opn 4
fn framing_and_versions_are_decided_from_the_verified_prefix() -> Result<(), String> {
    let mut table = Table::default();
    for case in ["layout-seven", "layout-exact-prefix"] {
        table.check(case, || {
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
        });
    }
    for (case, found) in [
        ("form-nineteen", 19),
        ("form-after-damaged-run", 29),
        ("across-buffer", 19),
    ] {
        table.check(case, || {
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
        });
    }
    for case in [
        "layout-zero",
        "head-marker",
        "head-check",
        "layout-count-1",
        "layout-count-9223372036854775808",
    ] {
        table.check(case, || {
            assert_eq!(failed(case).refusal.name, "not_a_save", "{case}");
        });
    }
    table.check("empty-opaque", || {
        assert_eq!(inspect("empty-opaque").coverage, Coverage::Current);
    });
    table.check("malformed-mark", || {
        let mark = inspect("malformed-mark");
        assert_eq!(mark.coverage, Coverage::Prefix);
        assert_eq!(mark.report.findings[0].refusal.name, "unsound_run");
        assert_eq!(mark.report.verified_end, 1337);
    });
    table.finish()
}
#[test] // Snp 3
fn all_actor_kinds_and_nondefault_formats_reopen() -> Result<(), String> {
    let mut table = Table::default();
    let dir = Folder::new("actors");
    let kinds = [
        ActorKind::Person,
        ActorKind::Script,
        ActorKind::Plugin,
        ActorKind::Ai,
        ActorKind::OtherProgram,
        ActorKind::Importer,
    ];
    for (i, kind) in kinds.into_iter().enumerate() {
        table.check(format!("actor kind {kind:?}"), || {
            let path = dir.0.join(i.to_string());
            let mut inputs = start();
            inputs.style.formats.slant = Slant::Slanted;
            inputs.style.formats.alignment =
                [Alignment::End, Alignment::Centre, Alignment::Justified][i % 3];
            inputs.docket.pagination.facing = [Facing::FirstRight, Facing::FirstLeft][i % 2];
            create_new(&path, [17; 32], kind, "名", Some(0), inputs.clone()).expect("create");
            let view = open_file(&path).expect("reopen");
            let rows = view.document.snapshot().rows;
            assert_eq!(rows[1].own, Own::Docket(inputs.docket));
            assert_eq!(rows[2].own, Own::Style(inputs.style));
            assert_eq!(view.roll[0].kind, kind);
        });
    }
    table.finish()
}
#[test] // Rec 3, Fil 5
fn malformed_nested_write_ends_physical_verification_at_the_snapshot() {
    let view = inspect("malformed-nested-write");
    assert_eq!(view.coverage, Coverage::Prefix);
    assert_eq!(view.report.verified_end, 1337);
    assert_eq!(view.report.last_joined.expect("snapshot").number, 2);
    assert_eq!(view.report.findings[0].refusal.name, "unsound_run");
}

#[path = "publication_and_fields.rs"]
mod publication_and_fields;

fn check_damaged_header(case: &str, end: u64) {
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
