//! Opn 2 requires a zero-byte `header_unsound` finding for a wholly absent header.
//! Used by: the public first-file regression suite.
#![allow(
    clippy::expect_used,
    reason = "The case must fail when its checked public result is missing."
)]
use crate::cases::table::Table;
use std::path::Path;
use verity_record::{FileFinding, open_file};

fn missing_header(findings: &[FileFinding]) -> bool {
    findings
        .iter()
        .any(|f| f.refusal.name == "header_unsound" && f.offset == 0 && f.byte_count == 0)
}
#[test] // Opn 3
fn missing_header_with_no_project_supplies_evidence_on_the_refusal() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/opaque-only.bin");
    let error = open_file(&path).expect_err("no project supported by this file");
    assert_eq!(error.refusal.name, "not_a_save");
    assert!(missing_header(&error.report.expect("report").findings));
}
#[test] // Opn 3
fn deriving_the_project_from_the_first_roll_preserves_the_missing_header_finding() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/roll-snapshot-no-header.bin");
    let view = open_file(&path).expect("recoverable snapshot");
    assert!(missing_header(&view.report.findings));
}

/// Opn 3, Opn 6. Ruling 1 covers gaps after byte zero. Header damage retains the snapshot-only boundary.
#[test]
fn absent_or_damaged_header_keeps_a_later_title_inspection_only() -> Result<(), String> {
    use verity_record::{AppendOutcome, Coverage, NotYetBuilt, Position, TitleEdit, append_title};
    let mut table = Table::default();
    let dir = super::Folder::new("header-title");
    let path = dir.path();
    let original = include_bytes!("../fixtures/complete-append.verity");
    let mut broken = original.to_vec();
    broken[0] ^= 1;
    table.each(
        [(&broken[..], 1337, 132), (&original[132..], 1205, 0)],
        |(_, _, length)| format!("header length {length}"),
        |(bytes, offset, length)| {
            std::fs::write(&path, bytes).expect("write fixture");
            let view = verity_record::open_file(&path).expect("checked snapshot");
            let first = Position {
                offset,
                number: Some(3),
            };
            assert_eq!(view.coverage, Coverage::Prefix);
            let r = &view.report;
            assert_eq!(r.state_at, Some(view.starting_snapshot));
            assert_eq!(r.last_joined.expect("joined").number, 3);
            assert_eq!(r.first_unapplied, Some(first));
            assert_eq!(r.verified_end, if length == 0 { r.captured_len } else { 0 });
            assert_eq!(r.findings.len(), 1);
            let f = &r.findings[0];
            assert_eq!(
                (f.refusal.name, f.offset, f.byte_count),
                ("header_unsound", 0, length)
            );
            assert_eq!(view.unsupported.expect("boundary").head.number, 3);
            let edit = TitleEdit {
                title: "Later".into(),
                time: None,
                actor: 1,
                given: vec![],
                worked_from: vec![],
            };
            let outcome = append_title(&path, edit).expect("inspection only");
            let AppendOutcome::InspectionOnly { reason, state } = outcome else {
                unreachable!("no write")
            };
            assert_eq!(reason, NotYetBuilt::UnprovedHistory { first });
            assert_eq!(&state.report, r);
            assert_eq!(std::fs::read(&path).expect("unchanged"), bytes);
        },
    );
    table.finish()
}
