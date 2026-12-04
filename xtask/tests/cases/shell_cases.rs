//! Named cases for the guard that holds back shell commands while a gate runs (build guide
//! B7, ruled 2026-12-03): which requests are shell commands and from which folder they run,
//! which folders a running gate locks for them, and what the `hook gate-lock` command does
//! with a shell request.

use std::path::{Path, PathBuf};
use std::process;

use xtask::hook;

use super::fixture::{Fixture, edit_request, json_path};
use super::tree_cases::run_program;
use super::{expect, finish};

/// The words the guard's refusal of a shell command must hold.
const SHELL_REFUSAL: &str = "shell commands there wait until it ends (guide B7)";

/// A shell request as the tooling hands it over, run from `cwd`, already written as JSON.
fn bash_request(cwd: &str) -> String {
    format!("{{\"tool_name\":\"Bash\",\"cwd\":\"{cwd}\",\"tool_input\":{{\"command\":\"ls\"}}}}")
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn shell_folder_cases() {
    let mut failures = Vec::new();
    let base = std::env::temp_dir().join(format!("verity-xtask-{}-shell-folder", process::id()));
    let base_text = json_path(&base);
    let work = base.join("work");
    let here = match std::env::current_dir() {
        Ok(here) => here,
        Err(error) => {
            failures.push(format!("B7 the current folder could not be read: {error}"));
            PathBuf::new()
        }
    };
    let cases: Vec<(&str, String, Option<PathBuf>)> = vec![
        (
            "B7 a Bash request runs in its cwd",
            bash_request(&format!("{base_text}/work")),
            Some(work.clone()),
        ),
        (
            "B7 a .. in a Bash request's cwd is resolved",
            bash_request(&format!("{base_text}/other/../work")),
            Some(work.clone()),
        ),
        (
            "B7 a . in a Bash request's cwd is dropped",
            bash_request(&format!("{base_text}/./work/.")),
            Some(work.clone()),
        ),
        (
            "B7 a Bash request with no cwd runs in the current folder",
            "{\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"ls\"}}".to_owned(),
            Some(here),
        ),
        (
            "B7 a request with a command and no tool_name is a shell command",
            format!("{{\"cwd\":\"{base_text}/work\",\"tool_input\":{{\"command\":\"ls\"}}}}"),
            Some(work.clone()),
        ),
        (
            "B7 a Bash request is a shell command even when it carries a file_path",
            format!(
                "{{\"tool_name\":\"Bash\",\"cwd\":\"{base_text}/work\",\"tool_input\":{{\"command\":\"ls\",\"file_path\":\"a.rs\"}}}}"
            ),
            Some(work.clone()),
        ),
        (
            "B7 a command beside a file_path that is not text is a shell command",
            format!(
                "{{\"cwd\":\"{base_text}/work\",\"tool_input\":{{\"command\":\"ls\",\"file_path\":3}}}}"
            ),
            Some(work),
        ),
        (
            "B7 a command beside a file_path with no tool_name is not a shell command",
            format!(
                "{{\"cwd\":\"{base_text}/work\",\"tool_input\":{{\"command\":\"ls\",\"file_path\":\"a.rs\"}}}}"
            ),
            None,
        ),
        (
            "B7 an Edit request is not a shell command",
            edit_request(&format!("{base_text}/work/a.rs")),
            None,
        ),
        (
            "B7 a request with neither tool_name nor command is not a shell command",
            format!("{{\"cwd\":\"{base_text}/work\",\"tool_input\":{{}}}}"),
            None,
        ),
    ];
    for (case, request, want) in &cases {
        expect(&mut failures, case, &hook::shell_folder(request), want);
    }
    finish(&failures);
}

#[test]
fn locked_for_shell_cases() {
    let mut failures = Vec::new();
    let locked = Fixture::new(&mut failures, "shell-locked-worktree");
    locked.write(&mut failures, hook::GATE_LOCK, "");
    locked.folder(&mut failures, "src/deep");
    locked.folder(&mut failures, "target/debug");
    let free = Fixture::new(&mut failures, "shell-free-worktree");
    free.folder(&mut failures, "src");
    let root = Some(locked.root());
    let cases: Vec<(&str, PathBuf, Option<&Path>)> = vec![
        (
            "B7 a shell command at the top of the worktree under test is locked",
            locked.root().to_path_buf(),
            root,
        ),
        (
            "B7 a shell command in a nested folder of the worktree under test is locked",
            locked.at("src/deep"),
            root,
        ),
        (
            "B7 a shell command in the build folder of the worktree under test is locked",
            locked.at("target"),
            root,
        ),
        (
            "B7 a shell command in a folder inside the build folder is locked",
            locked.at("target/debug"),
            root,
        ),
        (
            "B7 a shell command in a sibling folder with no gate running is not locked",
            free.root().to_path_buf(),
            None,
        ),
        (
            "B7 a shell command deep in a sibling folder with no gate running is not locked",
            free.at("src"),
            None,
        ),
    ];
    for (case, folder, want) in &cases {
        expect(&mut failures, case, &hook::locked_for_shell(folder), want);
    }
    locked.remove(&mut failures);
    free.remove(&mut failures);
    finish(&failures);
}

#[test]
fn program_shell_lock_cases() {
    let mut failures = Vec::new();
    let locked = Fixture::repository(&mut failures, "program-shell-lock");
    locked.write(&mut failures, hook::GATE_LOCK, "");
    // The program runs in a second folder, so only the cwd field can place the command.
    let free = Fixture::new(&mut failures, "program-shell-lock-free");
    let at_top = bash_request(&json_path(locked.root()));
    let guard = |failures: &mut Vec<String>, request: &str| {
        run_program(failures, free.root(), &["hook", "gate-lock"], request)
    };
    let cases = [
        (
            "B7 the gate-lock guard blocks a shell command in the worktree under test",
            at_top.clone(),
        ),
        (
            "B7 the gate-lock guard blocks a shell command in the worktree's build folder",
            bash_request(&json_path(&locked.at("target"))),
        ),
    ];
    for (case, request) in &cases {
        let ran = guard(&mut failures, request);
        expect(&mut failures, case, &ran.code, &Some(2));
        expect(
            &mut failures,
            &format!("{case}, saying why"),
            &ran.said.contains(SHELL_REFUSAL),
            &true,
        );
    }
    let elsewhere = bash_request(&json_path(free.root()));
    let got = guard(&mut failures, &elsewhere).code;
    expect(
        &mut failures,
        "B7 the gate-lock guard lets a shell command in an unlocked folder pass",
        &got,
        &Some(0),
    );
    if let Err(error) = std::fs::remove_file(locked.at(hook::GATE_LOCK)) {
        failures.push(format!("B7 the gate lock could not be removed: {error}"));
    }
    let got = guard(&mut failures, &at_top).code;
    expect(
        &mut failures,
        "B7 the gate-lock guard lets the same shell command pass once the gate ends",
        &got,
        &Some(0),
    );
    locked.remove(&mut failures);
    free.remove(&mut failures);
    finish(&failures);
}
