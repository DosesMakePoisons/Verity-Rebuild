//! Planting faults only in the code a change touches, the Deep gate's last step (build guide
//! B2 and X6).
//!
//! The owner ruled on 2026-12-04 that the Deep gate plants faults with `cargo-mutants` only
//! in the code a change touches, compared with `main`, and that Deep's budget stays 180 s.
//! So the change's diff is written to the build folder first, and `cargo-mutants` is then
//! told to plant faults only in the lines that diff touches. A change that touches no code
//! plants no faults. If the diff cannot be made, the step fails: it never falls back to
//! planting faults nowhere, or everywhere.
//!
//! Used by: `gate.rs`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::steps::{self, StepResult};
use crate::{exemptions, report};

/// The branch a change is compared with to find the code it touches. The owner ruled on
/// 2026-12-04 ("Yes, changed code") that the Deep gate plants faults only in the code
/// changed since this branch.
///
/// Used by: `step_name`, `write_change_diff`, `plant_faults`.
pub const BASE_BRANCH: &str = "main";

/// Where the change's diff is written, as a path from the repository's top folder. It is in
/// the build folder, so it is never taken for a source file.
///
/// Used by: `FAULT_PLANTING_ARGS`, `write_change_diff`.
pub const DIFF_FILE: &str = "target/gate-diff.txt";

/// The arguments given to `cargo` to plant faults in every crate of the workspace, but only
/// in the lines the diff in `DIFF_FILE` touches. `cargo-mutants` writes its results under
/// `target` and runs the tests with `cargo-nextest`. Build folders named in `.gitignore`, the
/// Windows host's `desktop/target` included, are not copied into each scratch tree. Lints are
/// turned off for the planted builds, so a fault that leaves a parameter or import unused is
/// still built and tested rather than set aside.
///
/// Used by: `plant_faults`; public so the test cases can check the step's scope without
/// running `cargo-mutants`.
pub const FAULT_PLANTING_ARGS: &[&str] = &[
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
    DIFF_FILE,
];

/// The step's name as the gate prints it, saying how the step was scoped:
/// `fault planting (code changed since main)`. A failed step's line in the gate's list of
/// failures is this name followed by ` failed`.
///
/// Used by: `plant_faults`; public so the test cases can find the step's lines.
pub fn step_name() -> String {
    format!("fault planting (code changed since {BASE_BRANCH})")
}

/// Writes the change's diff against `BASE_BRANCH` to `DIFF_FILE` under `root`, creating the
/// build folder if it is missing, and returns the path written.
///
/// The diff is the output of
/// `git diff --no-color --no-ext-diff --default-prefix --merge-base main --`, run in `root`,
/// which must be the repository's top folder. It compares the working tree with the merge
/// base of `main` and the current commit, the point where the change left `main`: what is
/// committed on the branch since then, and staged and unstaged edits to files git tracks.
/// Commits made on `main` after that point are not in it. A file git does not track yet is
/// not in it either, which is one reason new files are added to git before the gate (build
/// guide B8). A working tree identical to the merge base gives an empty file.
/// `--default-prefix` keeps the usual `a/` and `b/` before each path whatever the user's git
/// settings say, so `cargo-mutants` can match the paths to files. The final `--` makes git
/// read `main` as a branch only: without it, a repository with no branch `main` but a file
/// of that name would give an empty diff and plant no faults, silently.
///
/// Known limit: if `root` is not itself a repository but lies inside one, git uses the
/// enclosing repository, and the diff's paths start from that repository's top folder.
///
/// # Errors
///
/// Returns the step's failure line, which names rule B2, when git cannot be started; when
/// git reports failure, for example because `root` is not in a repository, there is no
/// branch `main`, or `main` and the current commit have no single merge base (the first
/// line of git's own message is included); or when the file cannot be written.
///
/// Used by: `plant_faults`; public so the test cases can check the diff without running
/// `cargo-mutants`.
pub fn write_change_diff(root: &Path) -> Result<PathBuf, String> {
    let ran = Command::new("git")
        .args([
            "diff",
            "--no-color",
            "--no-ext-diff",
            "--default-prefix",
            "--merge-base",
            BASE_BRANCH,
            "--",
        ])
        .current_dir(root)
        .output();
    let outcome = match ran {
        Ok(outcome) => outcome,
        Err(cause) => {
            return Err(format!(
                "fault planting: could not start git to compare the change with `{BASE_BRANCH}`, so no faults were planted: {cause} (B2)"
            ));
        }
    };
    if !outcome.status.success() {
        let said = String::from_utf8_lossy(&outcome.stderr);
        let message = said.lines().next().unwrap_or_default().trim();
        return Err(format!(
            "fault planting: git could not compare the change with `{BASE_BRANCH}`, so no faults were planted: {} ({message}) (B2)",
            outcome.status
        ));
    }
    let path = root.join(DIFF_FILE);
    let folder = path.parent().unwrap_or(root);
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(&path, &outcome.stdout))
        .map_err(|cause| {
            format!(
                "fault planting: could not write {DIFF_FILE}, so no faults were planted: {cause} (B2)"
            )
        })?;
    Ok(path)
}

/// Runs the Deep gate's fault planting step, named by `step_name`: writes the change's diff
/// with `write_change_diff`, then runs `cargo` with `FAULT_PLANTING_ARGS`, so faults are
/// planted only in the code changed since `BASE_BRANCH`.
///
/// When the diff cannot be written the step fails at once, without running `cargo-mutants`,
/// and its output is the failure line from `write_change_diff`. When the diff is empty, a
/// line says that nothing changed since `main` and so no faults are planted; `cargo-mutants`
/// still runs, finds the diff empty and passes.
///
/// `cargo-mutants` runs in the gate program's own working folder and reads `DIFF_FILE` from
/// there. The gate program is started in the repository's top folder, which is `root`.
///
/// Used by: `gate::run_gate`; public so the test cases can check a failing diff without
/// running `cargo-mutants`.
pub fn plant_faults(root: &Path) -> StepResult {
    let started = Instant::now();
    let name = step_name();
    let path = match write_change_diff(root) {
        Ok(path) => path,
        Err(line) => {
            return StepResult {
                name,
                passed: false,
                exit_code: None,
                seconds: started.elapsed().as_secs(),
                output: line,
            };
        }
    };
    if fs::metadata(&path).is_ok_and(|written| written.len() == 0) {
        report::say(&format!(
            "fault planting: nothing changed since `{BASE_BRANCH}`, so no faults are planted"
        ));
    }
    let mut step = steps::run(&name, "cargo", FAULT_PLANTING_ARGS);
    exemptions::apply(root, &mut step);
    step
}
