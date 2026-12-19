//! Named cases for the guards the tooling runs before an action (agent roster, section 7):
//! which requests name an old folder (build guide A2), which file an edit request changes,
//! and which worktree a running gate locks (B7).
//!
//! Every old folder name here is built from pieces, so this file never names one whole and
//! the old-code guard does not block the tools that edit it.

use std::path::{Path, PathBuf};
use std::process;

use xtask::hook;

use super::fixture::{Fixture, edit_request, json_path};
use super::guard_cases::hold_gate;
use super::{expect, finish};

const DESIGN: &str = concat!("verity", "-design");
const DESIGN_APP: &str = concat!("verity", "-design-app");
const BUILDS: &str = concat!("verity", "-builds");
const TYPST: &str = concat!("verity", "-typst-only");
const AUDIT: &str = concat!("verity", "-audit-reports");
const SPIKE: &str = concat!("pub", "spike");

/// A request whose one field `key` holds `text`, which is already written as JSON.
fn json(key: &str, text: &str) -> String {
    format!("{{\"{key}\":\"{text}\"}}")
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn old_place_caught_cases() {
    let cases: Vec<(&str, String, &str)> = vec![
        (
            "A2 a forward-slash path into an old folder is caught",
            json(
                "file_path",
                &format!("C:/Users/x/Desktop/Projects/{DESIGN}/src/a.rs"),
            ),
            DESIGN,
        ),
        (
            "A2 a doubled-backslash path is caught",
            json(
                "file_path",
                &format!("C:\\\\Users\\\\x\\\\Projects\\\\{BUILDS}\\\\w\\\\a.rs"),
            ),
            BUILDS,
        ),
        (
            "A2 capital letters do not get past the guard",
            json(
                "command",
                &format!(
                    "cat C:/Users/x/PROJECTS/{}/a.md",
                    concat!("Verity", "-Audit-Reports")
                ),
            ),
            AUDIT,
        ),
        (
            "A2 a relative path up and into an old folder is caught",
            json("command", &format!("cat ../{DESIGN}/x")),
            DESIGN,
        ),
        (
            "A2 an old folder with no trailing slash is caught",
            json("command", &format!("ls C:/Users/x/Projects/{TYPST}")),
            TYPST,
        ),
        (
            "A2 a step up with cd then a relative read is caught",
            json("command", &format!("cd .. && cat {DESIGN}/x")),
            DESIGN,
        ),
        (
            "A2 git -C into an old folder in capitals is caught",
            json(
                "command",
                &format!("git -C ../{} log", concat!("VERITY", "-BUILDS")),
            ),
            BUILDS,
        ),
        (
            "A2 a name at the very start of the text is caught",
            format!("{DESIGN}/a.rs"),
            DESIGN,
        ),
        (
            "A2 a name just after a newline is caught",
            format!("first line\n{AUDIT}/a.md"),
            AUDIT,
        ),
        (
            "A2 a name just after an escaped newline is caught",
            json("content", &format!("first line\\n{SPIKE}/notes")),
            SPIKE,
        ),
        (
            "A2 a name hidden behind a unicode escape is caught",
            json(
                "command",
                &format!("cat ../{}/a.rs", concat!("\\u0076", "erity", "-design")),
            ),
            DESIGN,
        ),
        (
            "A2 a name just after an escaped quote is caught",
            json("command", &format!("cat \\\"{TYPST}/a.md\\\"")),
            TYPST,
        ),
        (
            "A2 naming an old folder in prose is caught",
            json("content", &format!("see {DESIGN} for the old code")),
            DESIGN,
        ),
    ];
    let mut failures = Vec::new();
    for (case, request, want) in &cases {
        expect(
            &mut failures,
            case,
            &hook::names_old_place(request),
            &Some(*want),
        );
    }
    for letter in ['n', 'r', 't', 'b', 'f'] {
        let request = json("command", &format!("echo x\\{letter}{DESIGN}/a.rs"));
        expect(
            &mut failures,
            &format!("A2 a name just after the escape backslash-{letter} is caught"),
            &hook::names_old_place(&request),
            &Some(DESIGN),
        );
    }
    for name in [DESIGN, DESIGN_APP, BUILDS, TYPST, AUDIT, SPIKE] {
        let request = json("file_path", &format!("C:/Users/x/Projects/{name}/a.rs"));
        expect(
            &mut failures,
            &format!("A2 the old folder {} is caught", name.replace('-', " ")),
            &hook::names_old_place(&request).is_some(),
            &true,
        );
    }
    finish(&failures);
}

#[test]
fn old_place_not_caught_cases() {
    let cases: Vec<(&str, String)> = vec![
        (
            "A2 this repository is not an old folder",
            json(
                "file_path",
                "C:/Users/x/Desktop/Projects/verity-rebuild/xtask/src/a.rs",
            ),
        ),
        (
            "A2 a longer name ending in an old name after a dash is not caught",
            json("command", &format!("ls ../my-{DESIGN}/a")),
        ),
        (
            "A2 a longer name ending in an old name after an underscore is not caught",
            json("command", &format!("ls ../x_{DESIGN}/a")),
        ),
        (
            "A2 a longer name ending in an old name after a letter is not caught",
            json("command", &format!("ls ../z{BUILDS}/a")),
        ),
        (
            "A2 a longer name ending in an old name after a digit is not caught",
            json("command", &format!("ls ../2{SPIKE}/a")),
        ),
        (
            "A2 a request naming no folder at all is not caught",
            json("command", "cargo xtask gate quick"),
        ),
    ];
    let mut failures = Vec::new();
    for (case, request) in &cases {
        expect(&mut failures, case, &hook::names_old_place(request), &None);
    }
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn edited_path_cases() {
    let mut failures = Vec::new();
    let temp = std::env::temp_dir();
    let base = temp.join(format!("verity-xtask-{}-edited-path", process::id()));
    let base_text = json_path(&base);
    let src_a = base.join("src").join("a.rs");
    let here = match std::env::current_dir() {
        Ok(here) => here,
        Err(error) => {
            failures.push(format!("B7 the current folder could not be read: {error}"));
            PathBuf::new()
        }
    };
    let cases: Vec<(&str, String, Option<PathBuf>)> = vec![
        (
            "B7 an absolute file_path is taken as it is",
            edit_request(&format!("{base_text}/src/a.rs")),
            Some(src_a.clone()),
        ),
        (
            "B7 a relative file_path is put under the request's cwd",
            format!("{{\"cwd\":\"{base_text}\",\"tool_input\":{{\"file_path\":\"src/a.rs\"}}}}"),
            Some(src_a.clone()),
        ),
        (
            "B7 a relative file_path with no cwd is put under the current folder",
            edit_request("src/a.rs"),
            Some(here.join("src").join("a.rs")),
        ),
        (
            "B7 a .. in an absolute file_path is resolved",
            edit_request(&format!("{base_text}/target/../src/a.rs")),
            Some(src_a.clone()),
        ),
        (
            "B7 a .. at the start of a relative file_path climbs out of the cwd",
            format!(
                "{{\"cwd\":\"{base_text}\",\"tool_input\":{{\"file_path\":\"../other/b.rs\"}}}}"
            ),
            Some(temp.join("other").join("b.rs")),
        ),
        (
            "B7 a . in a relative file_path is dropped",
            format!(
                "{{\"cwd\":\"{base_text}\",\"tool_input\":{{\"file_path\":\"./src/./a.rs\"}}}}"
            ),
            Some(src_a.clone()),
        ),
        (
            "B7 spaces around the colon do not hide the file_path",
            format!("{{\"tool_input\": {{\"file_path\" : \"{base_text}/src/a.rs\"}}}}"),
            Some(src_a),
        ),
        (
            "B7 a request with no file_path gives no path",
            json("command", "ls"),
            None,
        ),
        (
            "B7 a file_path that is not text gives no path",
            "{\"file_path\":3}".to_owned(),
            None,
        ),
    ];
    for (case, request, want) in &cases {
        expect(&mut failures, case, &hook::edited_path(request), want);
    }
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn locked_worktree_cases() {
    let mut failures = Vec::new();
    let locked = Fixture::new(&mut failures, "locked-worktree");
    let gate = hold_gate(&mut failures, locked.root());
    locked.write(&mut failures, "src/a.rs", "fn a() {}\n");
    let free = Fixture::new(&mut failures, "free-worktree");
    free.write(&mut failures, "src/a.rs", "fn a() {}\n");
    let root = Some(locked.root());
    let cases: Vec<(&str, PathBuf, Option<&Path>)> = vec![
        (
            "B7 a source file of the worktree under test is locked",
            locked.at("src/a.rs"),
            root,
        ),
        (
            "B7 a new file deep in the worktree under test is locked",
            locked.at("src/deep/deeper/new.rs"),
            root,
        ),
        (
            "B7 a file at the top of the worktree under test is locked",
            locked.at("Cargo.toml"),
            root,
        ),
        (
            "B7 the gate may write its log in the build folder",
            locked.at("target/x.log"),
            None,
        ),
        (
            "B7 the gate may write a log in a folder inside the build folder",
            locked.at("target/sub/x.log"),
            None,
        ),
        (
            "B7 a folder called target inside the source is not the build folder",
            locked.at("src/target/a.rs"),
            root,
        ),
        (
            "B7 a build folder written in other letters is not the gate's own",
            locked.at("TARGET/x.log"),
            root,
        ),
        (
            "B7 a worktree with no gate running above it is not locked",
            free.at("src/a.rs"),
            None,
        ),
    ];
    for (case, file, want) in &cases {
        expect(&mut failures, case, &hook::locked_worktree(file), want);
    }
    let climbing = edit_request(&format!("{}/target/../src/a.rs", json_path(locked.root())));
    let resolved = hook::edited_path(&climbing);
    expect(
        &mut failures,
        "B7 a path that climbs out of the build folder is locked once resolved",
        &resolved.as_deref().and_then(hook::locked_worktree),
        &root,
    );
    drop(gate);
    locked.remove(&mut failures);
    free.remove(&mut failures);
    finish(&failures);
}
