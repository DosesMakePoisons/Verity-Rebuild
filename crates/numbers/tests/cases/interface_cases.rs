//! Named cases on the part's interface, read from its source at run time (third round of
//! faults, 2026-12-10: f61 and c10), with nothing that depends on a private name:
//!
//! - **No field is visible outside the crate** (Gen 2: a value is made only by a checked
//!   maker), except the two the plan makes public, `Rounding.direction` and
//!   `Rounding.cause` (plan s3.2: every pairing is valid). A `pub(crate)` field is allowed:
//!   every caller outside the crate still meets the checked maker.
//! - **The public items are exactly plan section 2's,** at the top of each module and in
//!   each inherent `impl`, in both directions. An extra one is an interface the twin build
//!   will not have (M4); for the unrounded counts it would read one back (Chi 9).
//!
//! The scans read `src/` only (`interface_scan.rs`). Controls show they can fail both ways.
//! Task list groups K-Gen6's source reading, K-Build's Gen 2 and Chi 9 (added).

use std::collections::BTreeSet;
use std::path::Path;

use super::interface_scan::{Found, scan};
use super::no_double_cases::source_files;
use super::{expect, finish};

/// The top-level public items of plan section 2: twelve modules, seventeen types, four
/// functions and seven measures; and, from brief 3.9 and section 2 of
/// `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, the module `line` and its two
/// functions. The scan names a top-level function by its name alone, whatever its module.
/// The cause `LineBadness` and the refusals `StrainRange`, `NoWeight` and `WeightRange` are
/// variants of enums already listed, which the scan does not read.
const TOP_LEVEL: [&str; 43] = [
    "mod angle",
    "mod child_steps",
    "mod decimal",
    "mod double",
    "mod length",
    "mod line",
    "mod measure",
    "mod quarter_turn",
    "mod ratio",
    "mod refusal",
    "mod rounding",
    "mod skew",
    "mod unrounded",
    "enum Refusal",
    "enum Direction",
    "enum Cause",
    "struct Rounding",
    "enum Mark",
    "struct ExactLoss",
    "enum Loss",
    "struct Rounded",
    "struct Ratio",
    "struct Length",
    "struct ChildSteps",
    "struct UnroundedLength",
    "struct UnroundedChildSteps",
    "struct Decimal",
    "struct Angle",
    "struct Skew",
    "enum QuarterTurns",
    "fn length_from_bits",
    "fn child_steps_from_bits",
    "fn angle_from_bits",
    "fn skew_from_bits",
    "fn badness",
    "fn share_by_weights",
    "const UNITS_PER_POINT",
    "const UNITS_PER_INCH",
    "const UNITS_PER_MILLIMETRE",
    "const CHILD_STEPS_PER_POINT",
    "const CHILD_STEPS_PER_INCH",
    "const CHILD_STEPS_PER_MILLIMETRE",
    "const NANODEGREES_PER_DEGREE",
];

/// The public items of each inherent `impl` in plan section 2.
const MEMBERS: [(&str, &[&str]); 14] = [
    ("Refusal", &["fn name"]),
    ("Cause", &["fn name"]),
    ("Mark", &["fn name"]),
    ("ExactLoss", &["fn top", "fn bottom"]),
    ("Rounded", &["fn result", "fn lost", "fn cause"]),
    (
        "Ratio",
        &[
            "fn new",
            "fn top",
            "fn bottom",
            "fn multiply",
            "fn turn_over",
            "fn negate",
            "fn plus",
            "fn minus",
        ],
    ),
    (
        "Length",
        &[
            "const ZERO",
            "fn new",
            "fn count",
            "fn plus",
            "fn minus",
            "fn negate",
            "fn scale",
            "fn scale_to_child_steps",
            "fn to_child_steps",
        ],
    ),
    (
        "ChildSteps",
        &[
            "const ZERO",
            "fn new",
            "fn count",
            "fn plus",
            "fn minus",
            "fn negate",
            "fn scale",
            "fn scale_to_length",
            "fn to_length",
        ],
    ),
    (
        "UnroundedLength",
        &[
            "fn new",
            "fn negate",
            "fn plus",
            "fn scale",
            "fn scale_to_child_steps",
            "fn round",
        ],
    ),
    (
        "UnroundedChildSteps",
        &[
            "fn new",
            "fn negate",
            "fn plus",
            "fn scale",
            "fn scale_to_length",
            "fn round",
        ],
    ),
    (
        "Decimal",
        &[
            "fn new",
            "fn digits",
            "fn places",
            "fn compare_amount",
            "fn plus",
            "fn minus",
            "fn negate",
            "fn multiply",
            "fn multiply_to_places",
            "fn to_places",
            "fn divide",
            "fn to_ratio",
            "fn to_length",
            "fn to_child_steps",
            "fn to_angle",
            "fn to_skew",
        ],
    ),
    (
        "Angle",
        &[
            "fn new",
            "fn new_by_whole_turns",
            "fn count",
            "fn plus",
            "fn minus",
            "fn negate",
            "fn quarter_turns",
        ],
    ),
    ("Skew", &["fn new", "fn count", "fn negate"]),
    (
        "QuarterTurns",
        &[
            "fn turn_lengths",
            "fn turn_child_steps",
            "fn turn_unrounded_lengths",
            "fn turn_unrounded_child_steps",
        ],
    ),
];

/// The fields the plan makes public.
const PUBLIC_FIELDS: [&str; 2] = ["Rounding.direction", "Rounding.cause"];

/// Every public item the plan fixes, written as the scan writes them.
fn planned() -> BTreeSet<String> {
    let members = MEMBERS
        .iter()
        .flat_map(|(owner, items)| items.iter().map(move |item| format!("{owner}::{item}")));
    TOP_LEVEL
        .iter()
        .map(|item| (*item).to_owned())
        .chain(members)
        .collect()
}

/// What the part's source makes visible, read from `src/`.
fn the_part(failures: &mut Vec<String>) -> Found {
    let mut files = Vec::new();
    source_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
        failures,
    );
    let mut found = Found::default();
    for (_, text) in &files {
        scan(text, &mut found);
    }
    found
}

/// What one sample text makes visible.
fn sample(text: &str) -> Found {
    let mut found = Found::default();
    scan(text, &mut found);
    found
}

/// The items in `first` and not in `second`, those of `owner` alone if one is given.
fn missing_from(
    first: &BTreeSet<String>,
    second: &BTreeSet<String>,
    owner: Option<&str>,
) -> Vec<String> {
    let prefix = owner.map(|owner| format!("{owner}::"));
    let is_owned = |item: &&String| {
        prefix
            .as_ref()
            .is_none_or(|prefix| item.starts_with(prefix.as_str()))
    };
    first.difference(second).filter(is_owned).cloned().collect()
}

#[test]
fn public_field_cases() {
    let mut failures = Vec::new();
    let found = the_part(&mut failures);
    let allowed: BTreeSet<String> = PUBLIC_FIELDS
        .iter()
        .map(|field| (*field).to_owned())
        .collect();
    let extra = missing_from(&found.public_fields, &allowed, None);
    expect(
        &mut failures,
        "N1 Gen 2 no struct of the part has a field visible outside the crate but those the plan makes public",
        &extra,
        &Vec::new(),
    );
    let rounding = missing_from(&allowed, &found.public_fields, None);
    expect(
        &mut failures,
        "N3 Gen 5 plan s3.2 Rounding's direction and cause are public, as the plan fixes",
        &rounding,
        &Vec::new(),
    );
    finish(&failures);
}

#[test]
fn public_item_cases() {
    let mut failures = Vec::new();
    let found = the_part(&mut failures);
    let plan = planned();
    for owner in ["UnroundedLength", "UnroundedChildSteps"] {
        let case = format!(
            "N7 Chi 9 {owner} has no public method the plan does not fix, so nothing reads one back"
        );
        expect(
            &mut failures,
            &case,
            &missing_from(&found.items, &plan, Some(owner)),
            &Vec::new(),
        );
        let case = format!("N7 Chi 9 {owner} has every public method the plan fixes");
        expect(
            &mut failures,
            &case,
            &missing_from(&plan, &found.items, Some(owner)),
            &Vec::new(),
        );
    }
    expect(
        &mut failures,
        "M4 plan s2 the part makes nothing public that plan section 2 does not fix",
        &missing_from(&found.items, &plan, None),
        &Vec::new(),
    );
    expect(
        &mut failures,
        "M4 plan s2 the part makes public everything plan section 2 fixes",
        &missing_from(&plan, &found.items, None),
        &Vec::new(),
    );
    finish(&failures);
}

/// Sample texts, each with the fields and the items the scan must find in it.
const SAMPLES: [(&str, &str, &[&str], &[&str]); 7] = [
    (
        "one public field among private ones",
        "pub struct Pair { top: i128, pub bottom: i128 }",
        &["Pair.bottom"],
        &["struct Pair"],
    ),
    (
        "a tuple struct with a public field",
        "pub struct Wrapped(i64, pub i64);",
        &["Wrapped.1"],
        &["struct Wrapped"],
    ),
    (
        "an extra public accessor in an inherent impl",
        "impl<T: Copy> Rounded<T> { pub fn result(self) -> T { if 1 < 2 { self.result } else { self.result } } pub fn top(self) -> i128 { 0 } }",
        &[],
        &["Rounded::fn result", "Rounded::fn top"],
    ),
    (
        "crate-only fields and methods",
        "pub struct Pair { pub(crate) top: i128, pub(super) bottom: i128 } impl Pair { pub(crate) fn top(self) -> i128 { self.top } }",
        &[],
        &["struct Pair"],
    ),
    (
        "pub inside a comment and a string",
        "struct Pair { top: i128 /* pub bottom */ } // pub fn read\nconst TEXT: &str = \"pub fn top\";",
        &[],
        &[],
    ),
    (
        "a trait impl, a function of the trait",
        "impl std::fmt::Display for Pair { fn fmt(&self, f: &mut Formatter<'_>) -> Result { Ok(()) } }",
        &[],
        &[],
    ),
    (
        "an attribute on a public field, and a const fn",
        "pub struct Pair { #[allow(dead_code)] pub top: i128 } impl Pair { pub const fn new() -> Pair { Pair { top: 0 } } }",
        &["Pair.top"],
        &["struct Pair", "Pair::fn new"],
    ),
];

#[test]
fn interface_scan_control_cases() {
    let mut failures = Vec::new();
    for (name, text, fields, items) in SAMPLES {
        let found = sample(text);
        let want_fields: BTreeSet<String> =
            fields.iter().map(|field| (*field).to_owned()).collect();
        let want_items: BTreeSet<String> = items.iter().map(|item| (*item).to_owned()).collect();
        expect(
            &mut failures,
            &format!("N1 Gen 2 control: the field scan of {name}"),
            &found.public_fields,
            &want_fields,
        );
        expect(
            &mut failures,
            &format!("M4 plan s2 control: the item scan of {name}"),
            &found.items,
            &want_items,
        );
    }
    finish(&failures);
}
