//! Named cases for the gate program. Every case cites the rule it proves (build guide X4),
//! and a failing run names every failing case (X2).

use std::fmt::Debug;

use xtask::hook;
use xtask::hygiene::{self, Finding};
use xtask::manifest::read_manifest;
use xtask::maps::{self, SourceFile};
use xtask::parts::{self, Manifest, Violation};

fn expect<T: PartialEq + Debug>(failures: &mut Vec<String>, case: &str, got: &T, want: &T) {
    if got != want {
        failures.push(format!("{case}: got {got:?}, want {want:?}"));
    }
}

fn finish(failures: &[String]) {
    assert!(
        failures.is_empty(),
        "failing cases: {}",
        failures.join(" | ")
    );
}

fn krate(name: &str, uses: &[&str], test_uses: &[&str]) -> Manifest {
    Manifest {
        name: name.to_owned(),
        uses: uses.iter().map(|used| (*used).to_owned()).collect(),
        test_uses: test_uses.iter().map(|used| (*used).to_owned()).collect(),
        inherits_lints: true,
    }
}

fn forbidden(name: &str, uses: &str) -> Vec<Violation> {
    vec![Violation::ForbiddenUse {
        krate: name.to_owned(),
        uses: uses.to_owned(),
    }]
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn parts_table_cases() {
    let outside_code = vec![Violation::UnapprovedOutsideCode {
        krate: "verity-document".to_owned(),
        uses: "serde".to_owned(),
    }];
    let unknown = vec![Violation::UnknownPart {
        krate: "verity-mystery".to_owned(),
    }];
    let cases: Vec<(&str, Manifest, Vec<Violation>)> = vec![
        (
            "H8 numbers may use nothing",
            krate("verity-numbers", &["verity-document"], &[]),
            forbidden("verity-numbers", "verity-document"),
        ),
        (
            "H8 document may use numbers",
            krate("verity-document", &["verity-numbers"], &[]),
            vec![],
        ),
        (
            "H8 placement may not name the text engine",
            krate("verity-placement", &["verity-text-engine"], &[]),
            forbidden("verity-placement", "verity-text-engine"),
        ),
        (
            "H8 placement may not build against the stand-in",
            krate("verity-placement", &["verity-stand-in"], &[]),
            forbidden("verity-placement", "verity-stand-in"),
        ),
        (
            "H8 placement tests may use the stand-in",
            krate(
                "verity-placement",
                &["verity-text-seam"],
                &["verity-stand-in"],
            ),
            vec![],
        ),
        (
            "H8 the door may not use an engine",
            krate("verity-door", &["verity-record", "verity-text-engine"], &[]),
            forbidden("verity-door", "verity-text-engine"),
        ),
        (
            "H8 the script host uses the door",
            krate("verity-script-host", &["verity-door"], &[]),
            vec![],
        ),
        (
            "H8 the window may not reach past the door",
            krate("verity-window", &["verity-record"], &[]),
            forbidden("verity-window", "verity-record"),
        ),
        (
            "H8 an outside item may use the door and shape work",
            krate("verity-out-xhtml", &["verity-door", "verity-shapes"], &[]),
            vec![],
        ),
        (
            "H8 an outside item may not use the record",
            krate("verity-out-xhtml", &["verity-record"], &[]),
            forbidden("verity-out-xhtml", "verity-record"),
        ),
        (
            "H8 the program may use everything",
            krate(
                "verity",
                &["verity-door", "verity-text-engine", "verity-stand-in"],
                &[],
            ),
            vec![],
        ),
        (
            "H8 a crate outside the table is refused",
            krate("verity-mystery", &[], &[]),
            unknown,
        ),
        (
            "H14 outside code needs a ruling",
            krate("verity-document", &["serde"], &[]),
            outside_code,
        ),
    ];
    let mut failures = Vec::new();
    for (case, manifest, want) in &cases {
        expect(&mut failures, case, &parts::check(manifest), want);
    }
    finish(&failures);
}

#[test]
fn lint_inheritance_cases() {
    let mut failures = Vec::new();
    let mut without = krate("verity-numbers", &[], &[]);
    without.inherits_lints = false;
    let want = vec![Violation::LintsNotInherited {
        krate: "verity-numbers".to_owned(),
    }];
    expect(
        &mut failures,
        "standard s2 a crate must take the shared lints",
        &parts::check(&without),
        &want,
    );
    finish(&failures);
}

#[test]
fn manifest_reading_cases() {
    let text = "
# a comment with = in it
[package]
name = \"verity-placement\"
edition.workspace = true

[dependencies]
verity-numbers = { path = \"../numbers\" }
verity-text-seam.workspace = true

[dependencies.verity-shapes]
path = \"../shapes\"

[dev-dependencies]
verity-stand-in = { path = \"../stand-in\" }

[lints]
workspace = true
";
    let want = krate(
        "verity-placement",
        &["verity-numbers", "verity-text-seam", "verity-shapes"],
        &["verity-stand-in"],
    );
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "H8 a manifest is read in all three layouts",
        &read_manifest(text),
        &want,
    );
    let bare = read_manifest(
        "[package]
name = \"verity-numbers\"
",
    );
    expect(
        &mut failures,
        "standard s2 no lints table means not inherited",
        &bare.inherits_lints,
        &false,
    );
    finish(&failures);
}

#[test]
fn hygiene_cases() {
    let carriage_return = char::from(13_u8);
    let long = "fn a() {}
"
    .repeat(401);
    let leftover = concat!("let x = 1; // TO", "DO later");
    let path = "src/a.rs".to_owned();
    let cases: Vec<(&str, &str, String, Vec<Finding>)> = vec![
        (
            "H13 a clean file passes",
            "src/a.rs",
            "fn a() {}".to_owned(),
            vec![],
        ),
        (
            "H13 Windows line endings are found",
            "src/a.rs",
            format!("fn a() {{}}{carriage_return}"),
            vec![Finding::CarriageReturn { path: path.clone() }],
        ),
        (
            "H9 a source file over 400 lines is found",
            "src/a.rs",
            long.clone(),
            vec![Finding::TooLong {
                path: path.clone(),
                lines: 401,
            }],
        ),
        (
            "H9 a long document is not a long source file",
            "docs/a.md",
            long,
            vec![],
        ),
        (
            "H12 a leftover word is found with its line",
            "src/a.rs",
            leftover.to_owned(),
            vec![Finding::Leftover {
                path,
                line: 1,
                word: concat!("TO", "DO"),
            }],
        ),
        (
            "H12 a leftover word in a document is allowed",
            "docs/a.md",
            leftover.to_owned(),
            vec![],
        ),
    ];
    let mut failures = Vec::new();
    for (case, path, text, want) in &cases {
        expect(&mut failures, case, &hygiene::check_file(path, text), want);
    }
    finish(&failures);
}

#[test]
fn map_cases() {
    let source = "//! doc
pub fn first(a: u8) -> u8 { a }
pub(crate) fn hidden() {}
    pub struct Second {
pub const THIRD: u8 = 3;
fn private() {}
";
    let mut failures = Vec::new();
    let want = vec![
        "pub fn first".to_owned(),
        "pub struct Second".to_owned(),
        "pub const THIRD: u8".to_owned(),
    ];
    expect(
        &mut failures,
        "M1 public items are listed and private ones are not",
        &maps::public_items(source),
        &want,
    );

    let files = vec![
        SourceFile {
            path: "maps/FILES.md".to_owned(),
            text: "old".to_owned(),
        },
        SourceFile {
            path: "xtask/src/a.rs".to_owned(),
            text: source.to_owned(),
        },
    ];
    let manifests = vec![krate("xtask", &[], &[])];
    let built = maps::build(&manifests, &files);
    expect(
        &mut failures,
        "M6 the same inputs give the same maps",
        &built,
        &maps::build(&manifests, &files),
    );
    expect(
        &mut failures,
        "M1 the file map leaves out the maps themselves",
        &built.files.contains("maps/FILES.md"),
        &false,
    );
    expect(
        &mut failures,
        "M1 the file map counts lines",
        &built.files.contains("| xtask/src/a.rs | 6 |"),
        &true,
    );
    expect(
        &mut failures,
        "M1 the architecture map lists the crates that exist",
        &built.architecture.contains("| xtask | nothing | nothing |"),
        &true,
    );
    finish(&failures);
}

#[test]
fn old_code_guard_cases() {
    let cases: Vec<(&str, &str, Option<&str>)> = vec![
        (
            "A2 a forward-slash path into the old repository is blocked",
            "{\"file_path\":\"C:/Users/x/Desktop/Projects/verity-design/src/a.rs\"}",
            Some("projects/verity-design/"),
        ),
        (
            "A2 a doubled-backslash path is blocked",
            "{\"file_path\":\"C:\\\\Users\\\\x\\\\Projects\\\\verity-builds\\\\w\\\\a.rs\"}",
            Some("projects/verity-builds/"),
        ),
        (
            "A2 capital letters do not get past the guard",
            "{\"command\":\"cat C:/Users/x/PROJECTS/Verity-Audit-Reports/a.md\"}",
            Some("projects/verity-audit-reports/"),
        ),
        (
            "A2 this repository is not an old place",
            "{\"file_path\":\"C:/Users/x/Desktop/Projects/verity-rebuild/xtask/src/a.rs\"}",
            None,
        ),
        (
            "A2 naming the old repository in prose is not a path",
            "{\"content\":\"see verity-design\"}",
            None,
        ),
    ];
    let mut failures = Vec::new();
    for (case, request, want) in &cases {
        expect(&mut failures, case, &hook::names_old_place(request), want);
    }
    finish(&failures);
}
