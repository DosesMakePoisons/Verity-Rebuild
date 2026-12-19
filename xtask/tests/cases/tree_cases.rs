//! Named cases for reading the repository on disk and for the gate program's own commands:
//! which files the gate reads, whether a crate takes the shared lints, and what the
//! program's `maps` and `hook` commands do (build guide A2, B7, H9, M2; code standard s2).

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use xtask::manifest::read_manifest;
use xtask::walk;

use super::fixture::{Fixture, edit_request, json_path};
use super::guard_cases::hold_gate;
use super::{expect, finish};

#[test]
fn text_file_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "text-files");
    let read = [
        "Cargo.toml",
        "README.md",
        "xtask/src/lib.rs",
        "crates/numbers/tests/fixtures/angles.cases",
        "docs/proofs/deep/note.md",
    ];
    let skipped = [
        "target/debug/build.rs",
        ".git/config.toml",
        "xtask/target/a.rs",
        "notes.txt",
    ];
    for relative in read.iter().chain(skipped.iter()) {
        fixture.write(&mut failures, relative, "text\n");
    }
    let mut want: Vec<PathBuf> = read.iter().map(|relative| fixture.at(relative)).collect();
    want.sort();
    expect(
        &mut failures,
        "H13 the gate reads every text file in every folder, sorted, but never target or .git",
        &walk::text_files(fixture.root()),
        &Ok(want),
    );
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn lint_table_cases() {
    let cases = [
        (
            "standard s2 workspace = true in [lints] takes the shared list",
            "[package]\nname = \"verity-numbers\"\n\n[lints]\nworkspace = true\n",
            true,
        ),
        (
            "standard s2 another key after workspace = true does not undo it",
            "[package]\nname = \"verity-numbers\"\n\n[lints]\nworkspace = true\nrust.unused = \"deny\"\n",
            true,
        ),
        (
            "standard s2 another key in [lints] does not take the shared list",
            "[package]\nname = \"verity-numbers\"\n\n[lints]\nrust.unused = \"deny\"\n",
            false,
        ),
        (
            "standard s2 workspace = false does not take the shared list",
            "[package]\nname = \"verity-numbers\"\n\n[lints]\nworkspace = false\n",
            false,
        ),
        (
            "standard s2 workspace = true under [package] does not take the shared list",
            "[package]\nname = \"verity-numbers\"\nworkspace = true\n",
            false,
        ),
        (
            "standard s2 another key set to true in [lints] does not take the shared list",
            "[package]\nname = \"verity-numbers\"\n\n[lints]\nclippy = true\n",
            false,
        ),
        (
            "standard s2 a key set to true outside [lints] does not take the shared list",
            "[package]\nname = \"verity-numbers\"\npublish = true\n",
            false,
        ),
        (
            "standard s2 workspace = true in [lints.rust] does not take the shared list",
            "[package]\nname = \"verity-numbers\"\n\n[lints.rust]\nworkspace = true\n",
            false,
        ),
        (
            "standard s2 a dependency's workspace = true does not take the shared list",
            "[package]\nname = \"verity-numbers\"\n\n[dependencies]\nverity-door.workspace = true\nverity-record = { workspace = true }\n",
            false,
        ),
    ];
    let mut failures = Vec::new();
    for (case, text, want) in cases {
        expect(
            &mut failures,
            case,
            &read_manifest(text).inherits_lints,
            &want,
        );
    }
    finish(&failures);
}

/// What one run of the gate program gave back.
pub(crate) struct Ran {
    /// The exit code, or `None` when the program did not start or end cleanly.
    pub(crate) code: Option<i32>,
    /// Everything it wrote to its standard output and then its standard error.
    pub(crate) said: String,
    /// What it wrote to its standard error alone, where a guard gives its reason.
    pub(crate) error_output: String,
}

/// Runs the gate program in `root` with `args`, hands it `input` on its standard input, and
/// returns its exit code and what it wrote.
pub(crate) fn run_program(
    failures: &mut Vec<String>,
    root: &Path,
    args: &[&str],
    input: &str,
) -> Ran {
    let mut ran = Ran {
        code: None,
        said: String::new(),
        error_output: String::new(),
    };
    let started = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match started {
        Ok(child) => child,
        Err(error) => {
            failures.push(format!("xtask {args:?} did not start: {error}"));
            return ran;
        }
    };
    // A program may end before it reads its input, as a guard refusing a name it does not
    // know may; its exit code still says what it did.
    if let Some(mut stdin) = child.stdin.take()
        && let Err(error) = stdin.write_all(input.as_bytes())
        && error.kind() != ErrorKind::BrokenPipe
    {
        failures.push(format!("xtask {args:?} did not take its input: {error}"));
    }
    match child.wait_with_output() {
        Ok(output) => {
            ran.code = output.status.code();
            ran.error_output = String::from_utf8_lossy(&output.stderr).into_owned();
            ran.said = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                ran.error_output
            );
        }
        Err(error) => failures.push(format!("xtask {args:?} did not end cleanly: {error}")),
    }
    ran
}

#[test]
fn program_maps_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::repository(&mut failures, "program-maps");
    let got = run_program(&mut failures, fixture.root(), &["maps"], "").code;
    expect(
        &mut failures,
        "M2 xtask maps writes the maps and succeeds",
        &got,
        &Some(0),
    );
    for name in ["ARCHITECTURE.md", "FILES.md", "ITEMS.md"] {
        expect(
            &mut failures,
            &format!("M2 xtask maps writes maps/{name}"),
            &fixture.at(&format!("maps/{name}")).exists(),
            &true,
        );
    }
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn program_old_code_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "program-old-code");
    // The old folder's name is built from pieces so this file never names it whole.
    let old_path = format!(
        "C:/Users/x/Desktop/Projects/{}/src/a.rs",
        concat!("verity", "-design")
    );
    let cases = [
        (
            "A2 the old-code guard blocks a read of an old folder",
            edit_request(&old_path),
            Some(2),
        ),
        (
            "A2 the old-code guard lets a read of this repository pass",
            edit_request("C:/Users/x/Desktop/Projects/verity-rebuild/a.rs"),
            Some(0),
        ),
    ];
    for (case, request, want) in &cases {
        let got = run_program(
            &mut failures,
            fixture.root(),
            &["hook", "old-code"],
            request,
        )
        .code;
        expect(&mut failures, case, &got, want);
    }
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn program_gate_lock_cases() {
    let mut failures = Vec::new();
    let locked = Fixture::repository(&mut failures, "program-gate-lock");
    // The program runs in a second folder, so a relative path proves it reads the cwd field.
    let free = Fixture::new(&mut failures, "program-gate-lock-free");
    let source = edit_request(&json_path(&locked.at("src/a.rs")));
    let guard = |failures: &mut Vec<String>, request: &str| {
        run_program(failures, free.root(), &["hook", "gate-lock"], request).code
    };
    let got = guard(&mut failures, &source);
    expect(
        &mut failures,
        "B7 the gate-lock guard lets an edit pass when no gate runs",
        &got,
        &Some(0),
    );
    let gate = hold_gate(&mut failures, locked.root());
    let relative = format!(
        "{{\"cwd\":\"{}\",\"tool_input\":{{\"file_path\":\"src/a.rs\"}}}}",
        json_path(locked.root())
    );
    let cases = [
        (
            "B7 the gate-lock guard blocks an edit to the worktree under test",
            source,
            2,
        ),
        (
            "B7 the gate-lock guard lets the gate write its own log",
            edit_request(&json_path(&locked.at("target/gate.log"))),
            0,
        ),
        (
            "B7 the gate-lock guard lets an edit to another worktree pass",
            edit_request(&json_path(&free.at("src/a.rs"))),
            0,
        ),
        (
            "B7 the gate-lock guard lets a request with no file_path pass",
            "{\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"ls\"}}".to_owned(),
            0,
        ),
        (
            "B7 the gate-lock guard puts a relative path under cwd and blocks it",
            relative,
            2,
        ),
    ];
    for (case, request, want) in &cases {
        let got = guard(&mut failures, request);
        expect(&mut failures, case, &got, &Some(*want));
    }
    drop(gate);
    locked.remove(&mut failures);
    free.remove(&mut failures);
    finish(&failures);
}
