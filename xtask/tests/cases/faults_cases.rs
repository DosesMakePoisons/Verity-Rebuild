//! Named cases for the Deep gate's fault planting (build guide B2 and X6, and B3 as ruled on
//! 2026-12-04: Deep plants faults only in the code a change touches, compared with `main`):
//! the step's scope, the diff it writes, which is measured from where the branch left `main`
//! (audit finding DEEP_TOOLING-09), and how it fails when the diff cannot be made.
//!
//! Each case that needs a repository makes its own under the system's temporary folder,
//! which lies in no repository, and sets its own user and its own `main`, since the
//! machine's git defaults are unknown. No case runs `cargo-mutants`.

use std::fs;
use std::path::Path;
use std::process::Command;

use xtask::faults::{self, BASE_BRANCH, DIFF_FILE, FAULT_PLANTING_ARGS};

use super::fixture::Fixture;
use super::{expect, finish};

/// The start of every failure line for a diff git could not make.
const COMPARE_FAILED: &str =
    "fault planting: git could not compare the change with `main`, so no faults were planted: ";

/// Runs git with `args` in `root`, and reports a run that fails as a failing case.
fn git(failures: &mut Vec<String>, root: &Path, args: &[&str]) {
    match Command::new("git").args(args).current_dir(root).output() {
        Ok(output) if output.status.success() => {}
        Ok(output) => failures.push(format!(
            "fixture: git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )),
        Err(error) => failures.push(format!("fixture: git {args:?} did not start: {error}")),
    }
}

/// Makes a repository on the branch `branch` with one first record holding `a.txt` and
/// `b.txt`, and with its own user, no signing, no line-ending changes and no hooks.
fn repository(failures: &mut Vec<String>, name: &str, branch: &str) -> Fixture {
    let fixture = Fixture::new(failures, name);
    let root = fixture.root().to_path_buf();
    git(failures, &root, &["init", "-q", "-b", branch]);
    for (key, value) in [
        ("user.name", "Case Writer"),
        ("user.email", "cases@example.invalid"),
        ("commit.gpgsign", "false"),
        ("core.autocrlf", "false"),
    ] {
        git(failures, &root, &["config", "--local", key, value]);
    }
    fixture.write(failures, "a.txt", "first a\n");
    fixture.write(failures, "b.txt", "first b\n");
    record(failures, &root, "first");
    fixture
}

/// Stages every change in `root` and records it with `message`.
fn record(failures: &mut Vec<String>, root: &Path, message: &str) {
    git(failures, root, &["add", "-A"]);
    git(
        failures,
        root,
        &["commit", "-q", "--no-verify", "-m", message],
    );
}

/// The failure line from `write_change_diff`, or a failing case when it gave a path.
fn diff_error(failures: &mut Vec<String>, root: &Path) -> String {
    match faults::write_change_diff(root) {
        Ok(path) => {
            failures.push(format!(
                "write_change_diff gave {} where it must fail",
                path.display()
            ));
            String::new()
        }
        Err(line) => line,
    }
}

/// The diff written for `root`, or empty text and a failing case when it could not be.
fn diff_text(failures: &mut Vec<String>, root: &Path) -> String {
    match faults::write_change_diff(root).map(|path| fs::read_to_string(&path)) {
        Ok(Ok(text)) => text,
        Ok(Err(error)) => {
            failures.push(format!("the diff was written but cannot be read: {error}"));
            String::new()
        }
        Err(line) => {
            failures.push(format!("write_change_diff failed: {line}"));
            String::new()
        }
    }
}

/// Whether `line` is a failure line for a diff git could not make, naming rule B2.
fn is_compare_failure(line: &str) -> bool {
    line.starts_with(COMPARE_FAILED) && line.ends_with(" (B2)")
}

#[test]
fn fault_scope_cases() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "B3 ruled 2026-12-04: faults are planted in the whole workspace, only in the lines the diff touches",
        &FAULT_PLANTING_ARGS.to_vec(),
        &vec![
            "mutants",
            "--workspace",
            "--jobs",
            "6",
            "--output",
            "target",
            "--test-tool",
            "nextest",
            "--gitignore",
            "true",
            "--cap-lints",
            "true",
            "--in-diff",
            "target/gate-diff.txt",
        ],
    );
    expect(
        &mut failures,
        "B3 ruled 2026-12-04: a change is compared with main",
        &BASE_BRANCH,
        &"main",
    );
    expect(
        &mut failures,
        "B3 ruled 2026-12-04: the diff is written in the build folder",
        &DIFF_FILE,
        &"target/gate-diff.txt",
    );
    expect(
        &mut failures,
        "B3 ruled 2026-12-04: the step's name says how it was scoped",
        &faults::step_name(),
        &"fault planting (code changed since main)".to_owned(),
    );
    finish(&failures);
}

#[test]
fn flag_followed_by_value_cases() {
    let mut failures = Vec::new();
    let cases = [
        (
            "B3 Deep budget: --gitignore is followed by true, so folders git ignores are not copied",
            "--gitignore",
            "true",
        ),
        (
            "X6 a planted fault must be built to be caught: --cap-lints is followed by true",
            "--cap-lints",
            "true",
        ),
        (
            "B3 ruled 2026-12-04: --in-diff is followed by the diff file the step writes",
            "--in-diff",
            DIFF_FILE,
        ),
    ];
    for (case, flag, value) in cases {
        let held = FAULT_PLANTING_ARGS
            .windows(2)
            .any(|pair| pair == [flag, value]);
        expect(&mut failures, case, &held, &true);
    }
    finish(&failures);
}

#[test]
fn not_a_repository_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "faults-not-a-repository");
    let inside = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(fixture.root())
        .output()
        .is_ok_and(|output| output.status.success());
    if inside {
        failures.push("the temporary folder lies inside a repository, so the not-a-repository cases cannot be judged".to_owned());
    }
    let line = diff_error(&mut failures, fixture.root());
    expect(
        &mut failures,
        "B2 outside a repository the diff fails with a line naming B2",
        &is_compare_failure(&line),
        &true,
    );
    expect(
        &mut failures,
        "B2 outside a repository the line holds git's exit code",
        &line.contains("exit code: 129"),
        &true,
    );
    expect(
        &mut failures,
        "B2 outside a repository no diff file is written",
        &fixture.at(DIFF_FILE).exists(),
        &false,
    );
    let step = faults::plant_faults(fixture.root());
    let cases = [
        (
            "X6 a fault planting step that cannot make its diff is named for its scope",
            step.name == faults::step_name(),
        ),
        (
            "X6 a fault planting step that cannot make its diff fails",
            !step.passed,
        ),
        (
            "X6 a failed diff's step output is the diff's failure line",
            step.output.trim_end() == line,
        ),
        (
            "X6 a failed diff never starts cargo-mutants, so the step ends at once",
            step.seconds <= 2,
        ),
    ];
    for (case, held) in cases {
        expect(&mut failures, case, &held, &true);
    }
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn no_main_branch_cases() {
    let mut failures = Vec::new();
    let fixture = repository(&mut failures, "faults-no-main", "trunk");
    let line = diff_error(&mut failures, fixture.root());
    expect(
        &mut failures,
        "B2 a repository with no branch main fails with git's first line and B2",
        &(is_compare_failure(&line)
            && line.ends_with("exit code: 128 (fatal: bad revision 'main') (B2)")),
        &true,
    );
    fixture.write(&mut failures, "main", "a file, not a branch\n");
    record(&mut failures, fixture.root(), "a file called main");
    let line = diff_error(&mut failures, fixture.root());
    expect(
        &mut failures,
        "B2 a file called main is never taken for the branch main",
        &is_compare_failure(&line),
        &true,
    );
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn unchanged_repository_cases() {
    let mut failures = Vec::new();
    let fixture = repository(&mut failures, "faults-unchanged", "main");
    expect(
        &mut failures,
        "B3 ruled 2026-12-04: the build folder is missing before the diff",
        &fixture.at("target").exists(),
        &false,
    );
    expect(
        &mut failures,
        "B3 ruled 2026-12-04: the diff is written to DIFF_FILE under the top folder",
        &faults::write_change_diff(fixture.root()),
        &Ok(fixture.at(DIFF_FILE)),
    );
    expect(
        &mut failures,
        "B3 ruled 2026-12-04: a missing build folder is made for the diff",
        &fixture.at("target").is_dir(),
        &true,
    );
    let diff = diff_text(&mut failures, fixture.root());
    expect(
        &mut failures,
        "B3 ruled 2026-12-04: a tree identical to main gives an empty diff",
        &diff,
        &String::new(),
    );
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn changed_repository_cases() {
    let mut failures = Vec::new();
    let fixture = repository(&mut failures, "faults-changed", "main");
    let root = fixture.root().to_path_buf();
    git(&mut failures, &root, &["checkout", "-q", "-b", "work"]);
    fixture.write(&mut failures, "recorded.txt", "recorded on work\n");
    record(&mut failures, &root, "a change on another branch");
    fixture.write(&mut failures, "a.txt", "unstaged a\n");
    fixture.write(&mut failures, "b.txt", "staged b\n");
    git(&mut failures, &root, &["add", "b.txt"]);
    fixture.write(&mut failures, "untracked.txt", "untracked\n");
    let diff = diff_text(&mut failures, &root);
    let cases = [
        (
            "B3 ruled 2026-12-04: an unstaged edit to a tracked file is in the diff",
            diff.contains("+++ b/a.txt") && diff.contains("+unstaged a"),
            true,
        ),
        (
            "B3 ruled 2026-12-04: a staged edit is in the diff",
            diff.contains("+++ b/b.txt") && diff.contains("+staged b"),
            true,
        ),
        (
            "B3 ruled 2026-12-04: a change recorded on another branch is in the diff",
            diff.contains("+++ b/recorded.txt") && diff.contains("+recorded on work"),
            true,
        ),
        (
            "B3 ruled 2026-12-04: a file git does not track is not in the diff (guide B8)",
            diff.contains("untracked.txt"),
            false,
        ),
    ];
    for (case, got, want) in cases {
        expect(&mut failures, case, &got, &want);
    }
    fixture.remove(&mut failures);
    finish(&failures);
}

/// Makes a repository whose `main` moved on after the branch `work` was cut from it: `work`
/// records a change to `a.txt`, then `main` records a change to `b.txt`, and `work` is
/// checked out again.
fn moved_main_repository(failures: &mut Vec<String>, name: &str) -> Fixture {
    let fixture = repository(failures, name, "main");
    let root = fixture.root().to_path_buf();
    git(failures, &root, &["checkout", "-q", "-b", "work"]);
    fixture.write(failures, "a.txt", "changed on work\n");
    record(failures, &root, "a change on the branch");
    git(failures, &root, &["checkout", "-q", "main"]);
    fixture.write(failures, "b.txt", "changed on main\n");
    record(failures, &root, "main moves on after the branch was cut");
    git(failures, &root, &["checkout", "-q", "work"]);
    fixture
}

#[test]
fn moved_main_cases() {
    let mut failures = Vec::new();
    let fixture = moved_main_repository(&mut failures, "faults-moved-main");
    let root = fixture.root().to_path_buf();
    fixture.write(
        &mut failures,
        "a.txt",
        "changed on work\nunstaged on work\n",
    );
    fixture.write(&mut failures, "staged.txt", "staged on work\n");
    git(&mut failures, &root, &["add", "staged.txt"]);
    let diff = diff_text(&mut failures, &root);
    let cases = [
        (
            "B3 DEEP_TOOLING-09: a change recorded on the branch is in the diff",
            diff.contains("+++ b/a.txt") && diff.contains("+changed on work"),
            true,
        ),
        (
            "B3 DEEP_TOOLING-09: an unstaged edit on the branch is in the diff",
            diff.contains("+unstaged on work"),
            true,
        ),
        (
            "B3 DEEP_TOOLING-09: a staged edit on the branch is in the diff",
            diff.contains("+++ b/staged.txt") && diff.contains("+staged on work"),
            true,
        ),
        (
            "B3 DEEP_TOOLING-09: a change main made after the branch was cut is not in the diff",
            diff.contains("b.txt") || diff.contains("changed on main"),
            false,
        ),
    ];
    for (case, got, want) in cases {
        expect(&mut failures, case, &got, &want);
    }
    fixture.remove(&mut failures);
    finish(&failures);
}
