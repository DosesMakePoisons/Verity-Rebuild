//! H9 counts code and enforces the same policy for native, core and test files.
use super::fixture::Fixture;
use super::{expect, finish};
use xtask::gate;
use xtask::hygiene::{Finding, check_file};

const PATH: &str = "desktop/src/example.rs";
const WHY: &str =
    "//! One subject.\n// H9 reason: The complete state transition table is reviewed together.\n";
const REVIEW: &str =
    "| desktop/src/example.rs | 720 | Ada | Lee | Review 12, state transitions |\n";

fn source(n: usize) -> String {
    "const _: u8 = 2;\n".repeat(n)
}

fn advisory(n: usize) -> Finding {
    Finding::ReviewLength {
        path: PATH.into(),
        lines: n,
    }
}

#[test]
fn h9_counts_code_and_preserves_literal_text() {
    let mut failures = vec![];
    let cases = [
        (
            "line comments and blanks",
            "   // hi\n\n \t\n/// field\n//! note\n",
            0,
        ),
        (
            "nested blocks",
            "/* start /* inner */\n still a comment\n */ /* after */\n",
            0,
        ),
        (
            "mixed",
            "/* before */ x(); // after\nx(); /* start\nbody\n*/ y();",
            3,
        ),
        ("block with punctuation", "/* a / b * c\n */ x();", 1),
        (
            "nested punctuation",
            "/* /* a * b\ninner */ still hidden\n*/ y();",
            1,
        ),
        ("indented comments", "  /* no code */   \n  // no code\n", 0),
        (
            "escaped double quote character",
            "let x = '\\\"'; /*\nbody */",
            1,
        ),
        ("inline blocks", "x(); /* first */ /* second */ y();", 1),
        (
            "division before more code",
            "let a = b / c; // /*\n// ignored\nuse_value(a);",
            2,
        ),
        ("quoted", "let s = \"\\\"/*\";\n// ignored\nx();", 2),
        (
            "multiline",
            "let s = \"one\n// two\n/* three\n\"; // end\n// ignored",
            4,
        ),
        (
            "raw",
            "let s = br##\"one \"#\n// two\n/* three */\n\"##;\n// ignored",
            4,
        ),
        ("raw identifier", "let r#type = r\"//\"; /*\nend */", 1),
        ("characters", "let c = '\"'; let q = '\\''; /*\nbody */", 1),
        ("lifetimes", "fn f<'a>(s: &'a str) {} /*\nbody\n*/", 1),
        ("unicode", "/* 雪 */ let x = 'é'; // 🙂\n// ignored", 1),
    ];
    for (name, extra, n) in cases {
        let mut text = source(400);
        text.push_str(extra);
        expect(
            &mut failures,
            name,
            &check_file(PATH, &text),
            &vec![advisory(400usize.saturating_add(n))],
        );
    }
    finish(&failures);
}

#[test]
fn h9_boundaries_and_header() {
    let missing = |lines| Finding::MissingReason {
        path: PATH.into(),
        lines,
    };
    let over = Finding::TooLong {
        path: PATH.into(),
        lines: 701,
    };
    let mut failures = vec![];
    for (n, header, want) in [
        (399, "", vec![]),
        (400, "", vec![advisory(400)]),
        (500, "", vec![advisory(500)]),
        (501, "", vec![missing(501)]),
        (501, "// H9 reason:    \n", vec![missing(501)]),
        (501, "// H9 reason: ...\n", vec![missing(501)]),
        (501, WHY, vec![advisory(501)]),
        (501, "\n// H9 reason: One table.\n", vec![advisory(501)]),
        (700, "", vec![missing(700)]),
        (700, WHY, vec![advisory(700)]),
        (701, WHY, vec![over.clone()]),
        (701, "", vec![missing(701), over]),
    ] {
        let text = format!("{header}{}", source(n));
        expect(
            &mut failures,
            &format!("H9 at {n} with {header:?}"),
            &check_file(PATH, &text),
            &want,
        );
    }
    let fake = format!("const S: &str = \"\n{WHY}\";\n{}", source(497));
    expect(
        &mut failures,
        "H9 a string cannot justify its own length",
        &check_file(PATH, &fake),
        &vec![missing(501)],
    );
    finish(&failures);
}

#[test]
fn h9_test_data_and_test_programs() {
    let body = source(900);
    assert!(check_file("tests/fixtures/sums.cases", &body).is_empty());
    assert!(matches!(
        check_file("tests/fixtures/sums.cases", "\r\n").as_slice(),
        [Finding::CarriageReturn { .. }]
    ));
    assert!(matches!(
        check_file("tests/cases.rs", &body).as_slice(),
        [Finding::MissingReason { .. }, Finding::TooLong { .. }]
    ));
    let mixed = format!("{}// {}", source(400), concat!("TO", "DO"));
    assert!(matches!(
        check_file(PATH, &mixed).as_slice(),
        [
            Finding::ReviewLength { .. },
            Finding::Leftover { line: 401, .. }
        ]
    ));
}

#[test]
fn h9_checks_rust_files_with_mixed_case_extensions() -> Result<(), String> {
    let mut failures = vec![];
    let fixture = Fixture::repository(&mut failures, "h9-mixed-case");
    let path = "desktop/src/extra.Rs";
    fixture.write(&mut failures, path, &source(501));
    gate::write_maps(fixture.root()).map_err(|e| format!("{e:?}"))?;
    let errors = gate::check_tree(fixture.root()).map_err(|e| format!("{e:?}"))?;
    fixture.remove(&mut failures);
    finish(&failures);
    assert!(matches!(errors.as_slice(), [one] if one.contains(path) && one.contains("(H9)")));
    Ok(())
}

#[test]
fn h9_only_an_independent_review_can_extend_the_limit() -> Result<(), String> {
    let mut failures = vec![];
    let fixture = Fixture::repository(&mut failures, "h9-reviewed");
    for (n, header, review, blocked) in [
        (400, "", String::new(), false),
        (500, "", String::new(), false),
        (501, "", String::new(), true),
        (501, WHY, String::new(), false),
        (700, WHY, String::new(), false),
        (701, WHY, String::new(), true),
        (701, "", REVIEW.into(), true),
        (701, WHY, REVIEW.into(), false),
        (720, WHY, REVIEW.into(), false),
        (721, WHY, REVIEW.into(), true),
        (701, WHY, REVIEW.replace(PATH, "other.rs"), true),
        (701, WHY, REVIEW.replace("Lee", "ADA"), true),
        (701, WHY, REVIEW.replace("Ada", " "), true),
        (701, WHY, REVIEW.replace("Lee", " "), true),
        (
            701,
            WHY,
            REVIEW.replace("Review 12, state transitions", " "),
            true,
        ),
        (701, WHY, REVIEW.replace("720", "any"), true),
        (701, WHY, REVIEW.replace(" | Ada", ""), true),
        (701, WHY, REVIEW.repeat(2), true),
    ] {
        fixture.write(&mut failures, PATH, &format!("{header}{}", source(n)));
        fixture.write(&mut failures, "docs/H9_REVIEWS.md", &review);
        gate::write_maps(fixture.root()).map_err(|e| format!("{e:?}"))?;
        let errors = gate::check_tree(fixture.root()).map_err(|e| format!("{e:?}"))?;
        if blocked {
            assert!(
                matches!(errors.as_slice(), [one] if one.contains(PATH) && one.contains("(H9)")),
                "{n} lines with {review:?} gave {errors:?}"
            );
        } else {
            assert!(
                errors.is_empty(),
                "{n} lines with {review:?} gave {errors:?}"
            );
        }
    }
    fixture.remove(&mut failures);
    finish(&failures);
    Ok(())
}
