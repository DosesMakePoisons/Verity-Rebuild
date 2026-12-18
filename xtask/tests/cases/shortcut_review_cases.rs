//! A reminder for Document decision 39(d): a new kind, field, link, list or rule uses the
//! whole check until the shortcut's proof is reviewed. No type can force that, so this case
//! fails when the code the proof rests on changes.
//!
//! It lives here, not in Document's own tests, because fault planting runs the tests of the
//! crate it alters. There it would fail for every planted fault and hide the gaps X6 looks for.

/// Each file the proof rests on, and the mark of its code when the proof was last reviewed.
/// `model` holds the stored shapes, `values` what one thing may hold, `validation` the rules
/// and the shortcut, `document` who calls the whole check, and `replay` how writes fit.
// Production review 2026-12-17. Membership conservation is checked independently
// for pages and dockets, with counted incoming edges and uniqueness keys.
// Authored graph changes take full validation. Only same-kind frame/paragraph
// replacements can use the local proof in documents containing those rows.
// See docs/plans/PRODUCTION_INTEGRATION_2026-12-17.md.
// Follow-up review in docs/plans/PUBLICATION_REVIEW_2026-12-17.md.
// The shortcut checks both content kinds and keeps the two membership
// balances separate. Radix compression and AVL rotations preserve row keys.
// C5 review, 2026-12-17. The two docket format slots are counted independently
// even if they name the same format. Both checks inspect the same edges.
// Removing or replacing a target checks incoming counts on the final trial.
// Numbering limits apply to every written docket. Membership is unchanged.
// See the C5 replay and full-open cases in crates/studio/tests/folios.rs.
// C6a review, 2026-12-17. Both checks require STORY on the second page
// edge. Story creation, replacement and deletion force full validation.
// Without content, no target satisfies STORY. Page-local purpose checks
// still run on all written rows. See crates/record/tests/roles.rs.
// C6c review. Role promotion and deletion eligibility are command rules.
// The content count is read without changing its maintenance. Page writes
// with stories or frames still force full validation in both directions.
// Without content the same membership and incoming link checks apply.
const REVIEWED: [(&str, &str, u64); 10] = [
    (
        "model.rs",
        include_str!("../../../crates/document/src/model.rs"),
        0x3bb0_7945_20d2_e6b9,
    ),
    (
        "values.rs",
        include_str!("../../../crates/document/src/values.rs"),
        0x62b7_478f_99f7_3fc2,
    ),
    (
        "validation.rs",
        include_str!("../../../crates/document/src/validation.rs"),
        0xef92_2fba_e8ed_262a,
    ),
    (
        "pagination.rs",
        include_str!("../../../crates/document/src/pagination.rs"),
        // C6d only reads existing frame chains before an author command.
        // The Story kind check, stored edges and replay proof are unchanged.
        // C7a shares the existing generator_frames read within Document.
        // Its kind check and all writes are unchanged.
        0x502f_6300_dd2c_2283,
    ),
    (
        "validation/local.rs",
        include_str!("../../../crates/document/src/validation/local.rs"),
        0xe9e2_d097_127a_b359,
    ),
    (
        "document.rs",
        include_str!("../../../crates/document/src/document.rs"),
        0x794c_67af_3d67_9ee5,
    ),
    (
        "replay.rs",
        include_str!("../../../crates/document/src/replay.rs"),
        0x8ae5_d5c3_c200_a7b0,
    ),
    (
        "publication.rs",
        include_str!("../../../crates/document/src/publication.rs"),
        // 2026-12-17. Composer, alignment and sparse overrides depend only
        // on the final paragraph. Both local_content and invalid call
        // Paragraph::valid. These checks add no links or ownership rules.
        // C7a checks host order and assignment only when planning placement.
        // Neither invalid nor local_content changes stored validity or edges.
        // C7d adds paragraph-local typed values only. Nonzero line counts
        // and break variants are checked on decode. No links or membership
        // change and both validation paths still call Paragraph::valid.
        // D2 bounds the source offset on the paragraph itself. Both local
        // replacement and full replay check the same final paragraph. No new
        // links, ownership or dependencies on untouched rows are introduced.
        0x9663_fc7c_1178_3c10,
    ),
    (
        "counts.rs",
        include_str!("../../../crates/document/src/counts.rs"),
        0x1a5c_7f27_a9c4_c3ce,
    ),
    (
        "rows.rs",
        include_str!("../../../crates/document/src/rows.rs"),
        0x914f_f7cd_0fb2_9be1,
    ),
];

/// A 64-bit FNV-1a mark of the code. Comments, blank lines and indentation do not count.
fn code_mark(source: &str) -> u64 {
    source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .flat_map(|line| line.bytes().chain(*b"\n"))
        .fold(0xcbf2_9ce4_8422_2325, |mark, byte| {
            (mark ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

#[test]
fn document_39d_the_shortcut_is_reviewed_again_when_its_rules_change() {
    let changed: Vec<_> = REVIEWED
        .iter()
        .map(|&(file, source, reviewed)| (file, code_mark(source), reviewed))
        .filter(|(_, now, reviewed)| now != reviewed)
        .map(|(file, now, _)| format!("crates/document/src/{file} is now {now:#018x}"))
        .collect();
    assert!(
        changed.is_empty(),
        "Document decision 39(d): {}. Ask whether `holds_locally` could now accept a document \
         that `check` refuses, above all where the broken row is not the row written. If it \
         could, or nobody has reviewed it, make `holds_locally` return false. Record the new \
         marks here only after that review.",
        changed.join(", ")
    );
}

#[test]
fn document_39d_only_code_moves_the_mark() {
    let code = "fn a() {\n    b();\n}\n";
    let same = "// why\r\nfn a() {\r\n\r\n  b(); \r\n}";
    assert_eq!(code_mark(code), code_mark(same));
    assert_ne!(code_mark(code), code_mark("fn a() {\n    c();\n}\n"));
    assert_ne!(code_mark("ab\nc"), code_mark("a\nbc"));
}
