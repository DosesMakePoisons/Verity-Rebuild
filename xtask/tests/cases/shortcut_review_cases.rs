//! A reminder for Document decision 39(d): a new kind, field, link, list or rule uses the
//! whole check until the shortcut's proof is reviewed. No type can force that, so this case
//! fails when the code the proof rests on changes.
//!
//! It lives here, not in Document's own tests, because fault planting runs the tests of the
//! crate it alters. There it would fail for every planted fault and hide the gaps X6 looks for.

/// Each file the proof rests on, and the mark of its code when the proof was last reviewed.
/// `model` holds the stored shapes, `values` what one thing may hold, `validation` the rules
/// and the shortcut, `document` who calls the whole check, and `replay` how writes fit.
const REVIEWED: [(&str, &str, u64); 5] = [
    (
        "model.rs",
        include_str!("../../../crates/document/src/model.rs"),
        0x83fc_bb53_721f_5482,
    ),
    // C2 A-C: check_style calls the existing style rules for a detached draft.
    // No stored facts, incoming references or replay checks changed.
    (
        "values.rs",
        include_str!("../../../crates/document/src/values.rs"),
        0x8a65_6b85_ee00_f944,
    ),
    // Carbon21 CF-04: StructuralIndex maintains keys + incoming_links in O(log N);
    // holds_locally verifies page & docket conservation, links_intact for changed/removed kinds,
    // and unique keys via StructuralIndex, proven equivalent against all 82 document tests.
    (
        "validation.rs",
        include_str!("../../../crates/document/src/validation.rs"),
        0xc117_6eeb_2415_ec66,
    ),
    (
        "document.rs",
        include_str!("../../../crates/document/src/document.rs"),
        0xc373_0f11_caac_b862,
    ),
    (
        "replay.rs",
        include_str!("../../../crates/document/src/replay.rs"),
        0x8ae5_d5c3_c200_a7b0,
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
