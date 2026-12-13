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

/// Opn 5 and Dmg 5. Replay through a reconstructed header without concealing damage.
#[test]
fn a_joined_title_survives_header_loss_but_still_requires_a_word() -> Result<(), String> {
    use verity_record::{Coverage, TitleEdit, append_title};
    let mut table = Table::default();
    let dir = super::Folder::new("header-title");
    let path = dir.path();
    let original = include_bytes!("../fixtures/complete-append.verity");
    let mut broken = original.to_vec();
    broken[0] ^= 1;
    let expected =
        open_file(Path::new("tests/fixtures/complete-append.verity")).expect("sound file");
    table.each(
        [(&broken[..], 132), (&original[132..], 0)],
        |(_, length)| format!("header length {length}"),
        |(bytes, length)| {
            std::fs::write(&path, bytes).expect("write fixture");
            let view = open_file(&path).expect("checked snapshot");
            assert_eq!(view.document, expected.document);
            let mut change = view.last_change.expect("replayed title");
            assert_eq!(change.offset, if length == 0 { 1205 } else { 1337 });
            change.offset = 1337;
            assert_eq!(Some(&change), expected.last_change.as_ref());
            assert_eq!(view.coverage, Coverage::Current);
            let r = &view.report;
            assert_eq!(r.state_at, expected.report.state_at);
            assert_eq!(r.last_joined.expect("joined").number, 3);
            assert_eq!(r.first_unapplied, None);
            assert_eq!(r.verified_end, if length == 0 { r.captured_len } else { 0 });
            assert_eq!(r.findings.len(), 1);
            let f = &r.findings[0];
            assert_eq!(
                (f.refusal.name, f.offset, f.byte_count),
                ("header_unsound", 0, length)
            );
            assert!(view.unsupported.is_none());
            assert!(r.warning.is_some() && r.word_needed());
            let edit = TitleEdit {
                expected: crate::open_file(&path)
                    .expect("author revision")
                    .report
                    .state_at
                    .expect("applied"),
                title: "Later".into(),
                time: None,
                actor: 1,
                given: vec![],
                worked_from: vec![],
            };
            let failure = append_title(&path, edit).expect_err("cannot write through damage");
            assert_eq!(failure.refusal.name, "word_needed");
            assert_eq!(failure.report.as_deref(), Some(r));
            assert_eq!(std::fs::read(&path).expect("unchanged"), bytes);
        },
    );
    table.finish()
}
