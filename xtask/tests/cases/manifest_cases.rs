//! Named cases for reading what a crate uses out of its `Cargo.toml` (build guide H8, H14):
//! every table layout that lists a dependency is read as a use, and every line the reader
//! cannot follow is reported instead of skipped without a word.

use xtask::manifest::{read_manifest, unread_lines};
use xtask::parts::{self, Violation};

use super::{expect, finish};

/// The manifest path the unread-line cases report.
pub(crate) const NUMBERS_MANIFEST: &str = "crates/numbers/Cargo.toml";

/// What a crate uses when built and what only its tests use, as owned names.
type Uses = (Vec<String>, Vec<String>);

fn uses(built: &[&str], tests: &[&str]) -> Uses {
    let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    (owned(built), owned(tests))
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn dependency_layout_cases() {
    let door = uses(&["verity-door"], &[]);
    let door_in_tests = uses(&[], &["verity-door"]);
    let cases: Vec<(&str, &str, Uses)> = vec![
        (
            "H8 a dependency under a single-quoted cfg target is a use",
            "[target.'cfg(windows)'.dependencies]\nverity-door = \"1\"\n",
            door.clone(),
        ),
        (
            "H8 a dependency under a double-quoted cfg target is a use",
            "[target.\"cfg(unix)\".dependencies]\nverity-door = \"1\"\n",
            door.clone(),
        ),
        (
            "H8 a dependency under a bare target triple is a use",
            "[target.x86_64-pc-windows-msvc.dependencies]\nverity-door = \"1\"\n",
            door.clone(),
        ),
        (
            "H8 a target's dev-dependencies are used by the tests only",
            "[target.'cfg(windows)'.dev-dependencies]\nverity-door = \"1\"\n",
            door_in_tests.clone(),
        ),
        (
            "H8 a target's build-dependencies are used by the crate",
            "[target.'cfg(windows)'.build-dependencies]\nverity-door = \"1\"\n",
            door.clone(),
        ),
        (
            "H8 a dependency's own table under a target is a use",
            "[target.'cfg(windows)'.dependencies.verity-door]\npath = \"../door\"\n",
            door.clone(),
        ),
        (
            "H8 build-dependencies are used by the crate",
            "[build-dependencies]\nverity-door = \"1\"\n",
            door.clone(),
        ),
        (
            "H8 the old spelling dev_dependencies is used by the tests only",
            "[dev_dependencies]\nverity-door = \"1\"\n",
            door_in_tests,
        ),
        (
            "H8 the old spelling build_dependencies is used by the crate",
            "[build_dependencies]\nverity-door = \"1\"\n",
            door.clone(),
        ),
        (
            "H14 a version in single quotes is a use",
            "[dependencies]\nexample = '1'\n",
            uses(&["example"], &[]),
        ),
        (
            "H8 a double-quoted key is unquoted",
            "[dependencies]\n\"verity-door\" = \"1\"\n",
            door.clone(),
        ),
        (
            "H8 a single-quoted key is unquoted",
            "[dependencies]\n'verity-door' = { path = \"../door\" }\n",
            door.clone(),
        ),
        (
            "H8 a quoted name in a dependency's own table header is unquoted",
            "[dependencies.\"verity-door\"]\npath = \"../door\"\n",
            door.clone(),
        ),
        (
            "H8 a header with a trailing comment is read",
            "[dependencies] # the parts we use\nverity-door = \"1\"\n",
            door.clone(),
        ),
        (
            "H8 a dotted key at the top reaches the dependency table",
            "dependencies.verity-door = \"1\"\n[package]\nname = \"verity-numbers\"\n",
            door.clone(),
        ),
        (
            "H8 a dotted key under a target table reaches its dependency table",
            "[target.'cfg(unix)']\ndependencies.verity-door = \"1\"\n",
            door.clone(),
        ),
        (
            "H8 a dotted key under the target table reaches a platform's dependencies",
            "[target]\n'cfg(unix)'.dependencies.verity-door = \"1\"\n",
            door.clone(),
        ),
        (
            "H8 a dotted key from the top reaches a target's dev-dependencies",
            "target.'cfg(unix)'.dev-dependencies.verity-door = \"1\"\n",
            uses(&[], &["verity-door"]),
        ),
        (
            "H8 a crate listed twice for the crate itself is kept once",
            "[dependencies]\nverity-door = \"1\"\n\n[target.'cfg(unix)'.dependencies]\nverity-door = \"1\"\n",
            door,
        ),
        (
            "H8 a line it cannot follow is not read as a use",
            "[workspace.dependencies]\nverity-door = \"1\"\n",
            uses(&[], &[]),
        ),
    ];
    let mut failures = Vec::new();
    for (case, text, want) in &cases {
        let manifest = read_manifest(text);
        expect(
            &mut failures,
            case,
            &(manifest.uses, manifest.test_uses),
            want,
        );
    }
    finish(&failures);
}

/// The reviewer's manifest: a numbers part using outside code in single quotes and the door
/// under a quoted cfg target.
pub(crate) const REVIEWED: &str = "[package]
name = \"verity-numbers\"

[dependencies]
example = '1'

[target.'cfg(windows)'.dependencies]
verity-door = { path = \"../door\" }

[lints]
workspace = true
";

#[test]
fn reviewed_manifest_cases() {
    let mut failures = Vec::new();
    let manifest = read_manifest(REVIEWED);
    expect(
        &mut failures,
        "H8 the reviewed manifest shows both uses",
        &manifest.uses,
        &vec!["example".to_owned(), "verity-door".to_owned()],
    );
    let found = parts::check(&manifest);
    let wanted = [
        (
            "H8 numbers using the door under a cfg target is refused",
            Violation::ForbiddenUse {
                krate: "verity-numbers".to_owned(),
                uses: "verity-door".to_owned(),
            },
        ),
        (
            "H14 numbers using outside code in single quotes is refused",
            Violation::UnapprovedOutsideCode {
                krate: "verity-numbers".to_owned(),
                uses: "example".to_owned(),
            },
        ),
    ];
    for (case, violation) in &wanted {
        expect(&mut failures, case, &found.contains(violation), &true);
    }
    expect(
        &mut failures,
        "H8 the reviewed manifest gives those two violations and no other",
        &found.len(),
        &2,
    );
    expect(
        &mut failures,
        "H8 every line of the reviewed manifest is followed",
        &unread_lines(NUMBERS_MANIFEST, REVIEWED),
        &Vec::new(),
    );
    finish(&failures);
}

/// The unread-line violations for `lines` of the numbers manifest, in the order given.
fn unread(lines: &[&str]) -> Vec<Violation> {
    lines
        .iter()
        .map(|line| Violation::UnreadManifest {
            manifest: NUMBERS_MANIFEST.to_owned(),
            line: (*line).to_owned(),
        })
        .collect()
}

/// A manifest using every layout the reader follows, so no line of it is unread.
const EVERY_LAYOUT: &str = "# [dependencies] in a comment
[package]
name = \"verity-placement\"
edition.workspace = true

[dependencies] # parts
verity-numbers = { path = \"../numbers\" }
verity-text-seam.workspace = true
\"verity-shapes\" = '1'

[dependencies.verity-record]
path = \"../record\"

[target.'cfg(windows)'.dependencies]
verity-door = \"1\"

[target.\"cfg(unix)\".dev-dependencies]
verity-stand-in = { path = \"../stand-in\" }

[target.x86_64-pc-windows-msvc.build-dependencies.verity-door]
path = \"../door\"

[target.'cfg(unix)']
dependencies.verity-door = \"1\"

[[bin]]
name = \"tool\"

[lints]
workspace = true
";

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn unread_line_cases() {
    let cases: Vec<(&str, &str, Vec<Violation>)> = vec![
        (
            "H8 a manifest in every layout the reader follows has no unread line",
            EVERY_LAYOUT,
            vec![],
        ),
        (
            "H8 a header with no closing bracket is unread, and the lines under it are not judged again",
            "[dependencies\nbad key = \"1\"\n[package]\nother key = \"1\"\n",
            unread(&["[dependencies", "other key = \"1\""]),
        ),
        (
            "H8 a header with text after its bracket is unread",
            "[dependencies] verity-door = \"1\"\n",
            unread(&["[dependencies] verity-door = \"1\""]),
        ),
        (
            "H8 an array table that names a dependency table is unread",
            "[[dependencies]]\nname = \"verity-door\"\n",
            unread(&["[[dependencies]]"]),
        ),
        (
            "H8 an array table that names a target's dependency table is unread",
            "[[target.'cfg(unix)'.dependencies]]\n",
            unread(&["[[target.'cfg(unix)'.dependencies]]"]),
        ),
        (
            "H8 workspace.dependencies is unread, and the lines under it are not judged again",
            "[workspace.dependencies]\nverity-door = \"1\"\nbad key = \"1\"\n",
            unread(&["[workspace.dependencies]"]),
        ),
        (
            "H8 a dependency table under package.metadata is unread",
            "[package.metadata.dependencies]\nverity-door = \"1\"\n",
            unread(&["[package.metadata.dependencies]"]),
        ),
        (
            "H8 a key that names a dependency table under workspace is unread",
            "[workspace]\nmembers = []\ndependencies.verity-door = \"1\"\n",
            unread(&["dependencies.verity-door = \"1\""]),
        ),
        (
            "H8 a whole dependency table given as one value is unread",
            "dependencies = { verity-door = \"1\" }\n",
            unread(&["dependencies = { verity-door = \"1\" }"]),
        ),
        (
            "H8 a target's whole dependency table given as one value is unread",
            "[target.'cfg(unix)']\ndependencies = { verity-door = \"1\" }\n",
            unread(&["dependencies = { verity-door = \"1\" }"]),
        ),
        (
            "H8 a key that cannot be parsed is unread",
            "[dependencies]\nverity door = \"1\"\n",
            unread(&["verity door = \"1\""]),
        ),
        (
            "H8 each line holding a triple double quote is unread",
            "[package]\ndescription = \"\"\"\nsome words\n\"\"\"\n",
            unread(&["description = \"\"\"", "\"\"\""]),
        ),
        (
            "H8 a line holding a triple single quote is unread",
            "[package]\ndescription = '''one line'''\n",
            unread(&["description = '''one line'''"]),
        ),
        (
            "H8 unread lines are given in file order",
            "[[dependencies]]\n[package]\nbad key = 1\n[workspace.dependencies]\n",
            unread(&[
                "[[dependencies]]",
                "bad key = 1",
                "[workspace.dependencies]",
            ]),
        ),
    ];
    let mut failures = Vec::new();
    for (case, text, want) in &cases {
        expect(
            &mut failures,
            case,
            &unread_lines(NUMBERS_MANIFEST, text),
            want,
        );
    }
    finish(&failures);
}

#[test]
fn record_rustix_approval_is_limited_to_the_linux_pin() {
    let record = include_str!("../../../crates/record/Cargo.toml");
    let path = "crates/record/Cargo.toml";
    assert!(unread_lines(path, record).is_empty());
    assert!(parts::check(&read_manifest(record)).is_empty());
    for changed in [
        record.replace("linux", "windows"),
        record.replace("=1.1.6", "1.1.6"),
        record.replace("=1.1.6", "=1.1.7"),
        record.replace(".dependencies]", ".build-dependencies]"),
        record.replace("verity-record", "verity-numbers"),
    ] {
        assert!(
            !unread_lines(path, &changed).is_empty()
                || !parts::check(&read_manifest(&changed)).is_empty(),
            "H14: {changed}"
        );
    }
}
