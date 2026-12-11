//! Named cases for Gen 6 (brief 3.1, decision 14; guide H3, X8): no double type in the part.
//! Every source file of the part is read at run time. None may name `f32` or `f64`, as the
//! lead's answer C4 has it, since the function map lists names and not signatures; that scan
//! covers comments too, as the plan asked. And, after review (finding 6a), none may hold a
//! double literal written without a type, such as `1.5` or `1e3`, outside comments, strings
//! and character literals (`double_scan.rs`). Each scan has controls that must be found and
//! controls that must not. Task list group K-Gen6.

use std::fs;
use std::path::Path;

use super::double_scan::has_double_literal;
use super::{expect, finish};

/// Whether `text` names a double type: the word `f32` or `f64`, or a number written with
/// either as its suffix, such as `1.5f64` or `2_f32`.
fn names_a_double(text: &str) -> bool {
    text.split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_'))
        .any(|word| {
            let is_number = word.starts_with(|letter: char| letter.is_ascii_digit());
            let suffixed = word.ends_with("f32") || word.ends_with("f64");
            word == "f32" || word == "f64" || (is_number && suffixed)
        })
}

/// Every `.rs` file under `folder`, with its text, or the reason one could not be read.
pub(crate) fn source_files(
    folder: &Path,
    found: &mut Vec<(String, String)>,
    failures: &mut Vec<String>,
) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            return failures.push(format!(
                "H3 Gen 6 {} could not be read: {error}",
                folder.display()
            ));
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            source_files(&path, found, failures);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            match fs::read_to_string(&path) {
                Ok(text) => found.push((path.display().to_string(), text)),
                Err(error) => failures.push(format!(
                    "H3 Gen 6 {} could not be read: {error}",
                    path.display()
                )),
            }
        }
    }
}

#[test]
fn no_double_cases() {
    let mut failures = Vec::new();
    let mut found = Vec::new();
    source_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
        &mut failures,
    );
    expect(
        &mut failures,
        "H3 Gen 6 the part's source files are found",
        &found.iter().any(|(path, _)| path.ends_with("lib.rs")),
        &true,
    );
    let naming: Vec<&String> = found
        .iter()
        .filter(|(_, text)| names_a_double(text))
        .map(|(path, _)| path)
        .collect();
    expect(
        &mut failures,
        "H3 Gen 6 X8 no source file of the part names f32 or f64",
        &naming,
        &Vec::<&String>::new(),
    );
    expect(
        &mut failures,
        "H3 Gen 6 control: the scan finds f64 in a type",
        &names_a_double("let value: f64 = 0;"),
        &true,
    );
    expect(
        &mut failures,
        "H3 Gen 6 control: the scan finds f32 in a type, so both words are looked for",
        &names_a_double("fn half(value: f32) {}"),
        &true,
    );
    expect(
        &mut failures,
        "H3 Gen 6 control: the scan finds a suffixed number",
        &names_a_double("let value = 2_f32;"),
        &true,
    );
    expect(
        &mut failures,
        "H3 Gen 6 control: the scan passes a word that only holds f64",
        &names_a_double("fn of64() {}"),
        &false,
    );
    let literal: Vec<&String> = found
        .iter()
        .filter(|(_, text)| has_double_literal(text))
        .map(|(path, _)| path)
        .collect();
    expect(
        &mut failures,
        "H3 Gen 6 X8 no source file of the part holds a double literal written without a type",
        &literal,
        &Vec::<&String>::new(),
    );
    finish(&failures);
}

/// Texts the literal scan must find, each a double written without naming a type.
const MUST_FIND: [(&str, &str); 12] = [
    ("a range ending in a double", "let limit = ..1.5;"),
    ("a bounded range ending in a double", "let bounds = 0..1.5;"),
    (
        "underscores before the exponent digits",
        "let value = 1e_3;",
    ),
    ("a signed exponent with underscores", "let value = 2E-__5;"),
    ("an unsuffixed 1.5", "let value = 1.5;"),
    (
        "a comparison with 2.0",
        "let value = 1.5; if value > 2.0 { return 0; }",
    ),
    ("an exponent, 1e3", "let value = 1e3;"),
    ("an exponent with a sign, 2E-5", "let value = 2E-5;"),
    ("a constant comparison", "const IS_ABOVE: bool = 1.5 > 2.0;"),
    (
        "constant arithmetic",
        "const IS_ABOVE: bool = 1.5 * 2.0 > 4.0;",
    ),
    ("a bare point, 1.", "let value = 1.;"),
    (
        "a double after a comment and a string",
        "// 1.5 here is a comment\nlet text = \"2.5\"; let value = 3.5;",
    ),
];

/// Texts the literal scan must pass, each only like a double.
const MUST_PASS: [(&str, &str); 12] = [
    ("a range", "for index in 0..18 {}"),
    ("an inclusive range", "matches!(count, 1..=3)"),
    ("a method on a whole number", "let most = 1.max(2);"),
    (
        "a method on a typed whole number",
        "let ten = 10_i128.checked_pow(2);",
    ),
    ("a tuple field", "let first = pair.0;"),
    ("a nested tuple field", "let inner = pair.0.1;"),
    (
        "a hexadecimal literal holding e",
        "const BITS: u64 = 0x3FE0_0000_0000_00E5;",
    ),
    (
        "version text in a comment",
        "// built with 1.98.1\nlet value = 1;",
    ),
    (
        "a number in a block comment",
        "/* 1.5 and 1e3 /* nested 2.5 */ */ let value = 1;",
    ),
    ("a number in a string", "let text = \"1.5e3\";"),
    (
        "a number in a raw string",
        "let text = r#\"a \"quoted\" 1.5\"#;",
    ),
    (
        "a character literal and a lifetime",
        "fn first<'a>(text: &'a str) -> char { '.' }",
    ),
];

#[test]
fn double_literal_scan_cases() {
    let mut failures = Vec::new();
    for (name, text) in MUST_FIND {
        let case = format!("H3 Gen 6 control: the literal scan finds {name}");
        expect(&mut failures, &case, &has_double_literal(text), &true);
    }
    for (name, text) in MUST_PASS {
        let case = format!("H3 Gen 6 control: the literal scan passes {name}");
        expect(&mut failures, &case, &has_double_literal(text), &false);
    }
    finish(&failures);
}
