//! Named cases on the traits of the part's public types, read from its source at run time
//! (fourth round of faults, 2026-12-10): no public type has a trait plan section 4 does not
//! fix, and none lacks one it fixes. A trait is a way to read a value back that the item scan
//! does not see, such as `From<UnroundedLength> for i128` or a `Display` that prints an
//! unrounded count's top (Chi 9), or to make one without its checked maker (Gen 2).
//!
//! Each type's traits are its `derive(...)` names, however many attributes they are split
//! over, and the trait of every `impl Trait for Type` under `src/`, by the last segment of
//! the path. A part type named in the generic arguments of a trait `impl` for another type is
//! held to that `impl` too. Only the seventeen types plan section 2 makes public are
//! compared: the builder's private types may implement what they like. Whether a trait is
//! derived or written by hand is not compared; Rat 6 and Dec 2 prove the two orders the plan
//! has written by hand. Task list groups K-Build's Gen 2 and Chi 9 (added).

use std::collections::BTreeSet;
use std::path::Path;

use super::interface_scan::{Found, scan};
use super::no_double_cases::source_files;
use super::{expect, finish};

/// The five every type of the part has, by plan section 4.
const PLAIN: [&str; 5] = ["Debug", "Clone", "Copy", "PartialEq", "Eq"];
/// The five, and an order.
const ORDERED: [&str; 7] = [
    "Debug",
    "Clone",
    "Copy",
    "PartialEq",
    "Eq",
    "PartialOrd",
    "Ord",
];

/// Each public type of plan section 2 with the traits sections 2 and 4 fix for it.
const PLANNED: [(&str, &[&str]); 17] = [
    (
        "Refusal",
        &[
            "Debug",
            "Clone",
            "Copy",
            "PartialEq",
            "Eq",
            "Display",
            "Error",
        ],
    ),
    ("Direction", &PLAIN),
    ("Cause", &PLAIN),
    ("Rounding", &PLAIN),
    ("Mark", &PLAIN),
    ("ExactLoss", &PLAIN),
    ("Loss", &PLAIN),
    ("Rounded", &PLAIN),
    ("Ratio", &ORDERED),
    ("Length", &ORDERED),
    ("ChildSteps", &ORDERED),
    ("UnroundedLength", &["Debug", "Clone", "Copy"]),
    ("UnroundedChildSteps", &["Debug", "Clone", "Copy"]),
    ("Decimal", &ORDERED),
    ("Angle", &ORDERED),
    ("Skew", &ORDERED),
    ("QuarterTurns", &PLAIN),
];

/// The traits `found` gives the public type `owner`.
fn traits_of(found: &Found, owner: &str) -> BTreeSet<String> {
    found
        .traits
        .iter()
        .filter(|(name, _)| name == owner)
        .map(|(_, held)| held.clone())
        .collect()
}

/// For each public type, the traits it has that the plan does not fix, and those the plan
/// fixes that it lacks.
fn differences(found: &Found) -> Vec<(&'static str, Vec<String>, Vec<String>)> {
    PLANNED
        .iter()
        .map(|(owner, planned)| {
            let planned: BTreeSet<String> = planned.iter().map(|held| (*held).to_owned()).collect();
            let had = traits_of(found, owner);
            (
                *owner,
                had.difference(&planned).cloned().collect(),
                planned.difference(&had).cloned().collect(),
            )
        })
        .collect()
}

#[test]
fn planned_trait_cases() {
    let mut failures = Vec::new();
    let mut files = Vec::new();
    source_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
        &mut failures,
    );
    let mut found = Found::default();
    for (_, text) in &files {
        scan(text, &mut found);
    }
    for (owner, extra, missing) in differences(&found) {
        let case = format!(
            "Gen 2 Chi 9 plan s4 {owner} has exactly the traits the plan fixes: none more, none fewer"
        );
        expect(
            &mut failures,
            &case,
            &(extra, missing),
            &(Vec::new(), Vec::new()),
        );
    }
    finish(&failures);
}

/// The traits a sample text gives each named type, as (type, trait) pairs.
fn sample(text: &str) -> BTreeSet<(String, String)> {
    let mut found = Found::default();
    scan(text, &mut found);
    found.traits
}

/// Pairs written as `type: trait`.
fn pairs(list: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    list.iter()
        .map(|(owner, held)| ((*owner).to_owned(), (*held).to_owned()))
        .collect()
}

/// A sample text: its name, the text, and the (type, trait) pairs the scan must find in it.
type Sample = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

/// Sample texts, each with the (type, trait) pairs the scan must find in it.
const SAMPLES: [Sample; 9] = [
    (
        "an unplanned From that reads an unrounded count back",
        "impl From<UnroundedLength> for i128 { fn from(value: UnroundedLength) -> i128 { 0 } }",
        &[("i128", "From"), ("UnroundedLength", "From for i128")],
    ),
    (
        "an unplanned Display by its path",
        "impl std::fmt::Display for UnroundedLength { fn fmt(&self, f: &mut Formatter<'_>) -> Result { Ok(()) } }",
        &[("UnroundedLength", "Display")],
    ),
    (
        "an extra derive",
        "#[derive(Debug, Clone, Copy, Hash)]\npub struct Ratio { top: i64, bottom: i64 }",
        &[
            ("Ratio", "Debug"),
            ("Ratio", "Clone"),
            ("Ratio", "Copy"),
            ("Ratio", "Hash"),
        ],
    ),
    (
        "derives split over two attributes, by path, around another",
        "#[derive(Debug)]\n#[must_use]\n#[derive(core::clone::Clone, Copy)]\npub struct Rounded<T> { result: T }",
        &[
            ("Rounded", "Debug"),
            ("Rounded", "Clone"),
            ("Rounded", "Copy"),
        ],
    ),
    (
        "a planned derive on an enum",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub enum Direction { Nearest, Down, Up }",
        &[
            ("Direction", "Debug"),
            ("Direction", "Clone"),
            ("Direction", "Copy"),
            ("Direction", "PartialEq"),
            ("Direction", "Eq"),
        ],
    ),
    (
        "a generic impl for a generic type",
        "impl<T: Copy> core::fmt::Display for Rounded<T> {}",
        &[("Rounded", "Display"), ("T", "Display for Rounded")],
    ),
    (
        "an impl for a private type",
        "struct Fraction { top: i128 }\nimpl core::ops::Add for Fraction { type Output = Fraction; }",
        &[("Fraction", "Add")],
    ),
    (
        "impl in a comment and a string",
        "// impl Display for UnroundedLength\nconst TEXT: &str = \"impl From<Ratio> for i128\";",
        &[],
    ),
    (
        "an inherent impl, which has no trait",
        "impl UnroundedLength { pub fn new(length: Length) -> UnroundedLength { if 1 < 2 { todo() } } }",
        &[],
    ),
];

#[test]
fn trait_scan_control_cases() {
    let mut failures = Vec::new();
    for (name, text, want) in SAMPLES {
        expect(
            &mut failures,
            &format!("Gen 2 Chi 9 control: the trait scan of {name}"),
            &sample(text),
            &pairs(want),
        );
    }
    let private = sample(
        "struct Fraction { top: i128 }\nimpl core::ops::Add for Fraction { type Output = Fraction; }",
    );
    let found = Found {
        traits: private,
        ..Found::default()
    };
    let compared: Vec<String> = differences(&found)
        .into_iter()
        .flat_map(|(_, extra, _)| extra)
        .collect();
    expect(
        &mut failures,
        "Gen 2 Chi 9 control: a private type's trait is not held against any public type",
        &compared,
        &Vec::new(),
    );
    let found = Found {
        traits: sample("impl From<UnroundedLength> for i128 {}"),
        ..Found::default()
    };
    let unrounded = differences(&found)
        .into_iter()
        .find(|(owner, _, _)| *owner == "UnroundedLength")
        .map(|(_, extra, _)| extra);
    expect(
        &mut failures,
        "Gen 2 Chi 9 control: an unplanned From is held against UnroundedLength as extra",
        &unrounded,
        &Some(vec!["From for i128".to_owned()]),
    );
    finish(&failures);
}
