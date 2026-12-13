//! Fil 4 and Rec 3 require every write to have a defined group spelling before its record joins.
//! Used by: the public first-file regression suite.
#![allow(
    clippy::expect_used,
    reason = "The case must fail when its checked public result is missing."
)]
use std::path::Path;
use verity_record::open_file;

#[test] // Rec 3, Fil 5
fn an_empty_list_instead_of_a_write_does_not_extend_the_verified_chain() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/malformed-shallow-write.bin");
    let view = open_file(&path).expect("earlier checked snapshot");
    assert_eq!(view.report.state_at.expect("snapshot").number, 2);
    assert_eq!(
        view.report.last_joined.expect("verified snapshot").number,
        2
    );
    assert_eq!(view.report.verified_end, 1337);
    assert!(
        view.report
            .findings
            .iter()
            .any(|f| f.refusal.name == "unsound_run" && f.offset == 1337 && f.byte_count == 234)
    );
}
