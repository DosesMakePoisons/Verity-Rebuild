//! Opn 2 requires a zero-byte `header_unsound` finding for a wholly absent header.
//! Used by: the public first-file regression suite.
#![allow(
    clippy::expect_used,
    reason = "The case must fail when its checked public result is missing."
)]
use std::path::Path;
use verity_record::{FileFinding, inspect_first_file};

fn missing_header(findings: &[FileFinding]) -> bool {
    findings
        .iter()
        .any(|f| f.name == "header_unsound" && f.offset == 0 && f.byte_count == 0)
}
#[test]
fn missing_header_with_no_project_supplies_evidence_on_the_refusal() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/opaque-only.bin");
    let error = inspect_first_file(&path).expect_err("no project supported by this file");
    assert_eq!(error.refusal.name, "not_a_save");
    assert!(missing_header(&error.report.expect("report").findings));
}
#[test]
fn deriving_the_project_from_the_first_roll_preserves_the_missing_header_finding() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/roll-snapshot-no-header.bin");
    let view = inspect_first_file(&path).expect("recoverable snapshot");
    assert!(missing_header(&view.report.findings));
}
