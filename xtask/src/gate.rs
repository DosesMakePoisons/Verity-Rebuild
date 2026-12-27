//! The gate: the checks a change must pass (build guide, section 21).
//!
//! Quick checks layout, lints, spelling, hygiene, the parts table and the maps. Full adds the
//! default and all-feature test runs and checks on outside code, and lints the Windows host
//! in `desktop/`. Deep also runs the host's tests, checks for known flaws over the network,
//! runs the X10 and X11 cases in `proofs.rs` and plants faults in code changed since `main`
//! (`faults.rs`).
//!
//! Used by: `main.rs`, `budget.rs` (for `Level`), and the gate cases.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::error::GateError;
use crate::maps::{self, SourceFile};
use crate::parts::{self, Manifest, Violation};
use crate::steps::StepResult;
use crate::{budget, faults, hook, hygiene, manifest, proofs, report, steps, walk};

/// Which gate to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The fast checks, run while working.
    Quick,
    /// Everything, needed for a commit.
    Full,
    /// Full and the long proofs, needed for a merge.
    Deep,
}

impl Level {
    /// Reads a level from the word typed on the command line.
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "quick" => Some(Self::Quick),
            "full" => Some(Self::Full),
            "deep" => Some(Self::Deep),
            _ => None,
        }
    }

    /// The word for this level, as typed and as written in the budget file.
    pub fn word(self) -> &'static str {
        match self {
            Self::Quick => "quick",
            Self::Full => "full",
            Self::Deep => "deep",
        }
    }
}

/// Signal a running gate to the edit guard with `target/gate.lock` (build guide B7).
///
/// The guard holds the file open with an exclusive lock from the operating system for as
/// long as it lives; `hook::gate_is_running` tests that lock. If the gate process ends
/// without dropping the guard, the system releases the lock and the file left behind no
/// longer reads as a running gate. On drop, if the file appears to exist, the guard tries to
/// remove it and reports any error from that attempt, then releases the lock and reports if
/// that fails.
///
/// Used by: `run_gate`, and the test cases in `tests/cases.rs`.
#[derive(Debug)]
pub struct GateLock {
    path: PathBuf,
    /// Held open only for its lock and never read.
    file: File,
}

impl GateLock {
    /// Creates the build folder under `root` if it is missing, then opens or creates
    /// `target/gate.lock` there without changing its contents and takes its exclusive lock.
    /// While the lock is refused, it waits and tries again for about one second
    /// (`lock_file`).
    ///
    /// # Errors
    ///
    /// Returns `GateError::Io` when the folder cannot be made or the file cannot be opened
    /// or locked, and when the lock is still refused after the last try, with the cause
    /// saying a gate is already running there.
    ///
    /// Used by: `run_gate`, and the test cases in `tests/cases.rs`.
    pub fn take(root: &Path) -> Result<Self, GateError> {
        let folder = root.join(hook::BUILD_FOLDER);
        fs::create_dir_all(&folder).map_err(|cause| io_error(&folder, &cause))?;
        let path = root.join(hook::GATE_LOCK);
        match lock_file(&path)? {
            Some(file) => Ok(Self { path, file }),
            None => Err(GateError::Io {
                path: path.to_string_lossy().into_owned(),
                cause: "a gate is already running there".to_owned(),
            }),
        }
    }
}

impl Drop for GateLock {
    /// Removes the file while the lock is still held, then releases the lock, so no probe
    /// finds the file free before it is gone.
    fn drop(&mut self) {
        if self.path.exists() && fs::remove_file(&self.path).is_err() {
            report::say("gate lock: could not be removed; delete target/gate.lock by hand");
        }
        if self.file.unlock().is_err() {
            report::say("gate lock: could not be released; it is released when the file closes");
        }
    }
}

/// One command the gate runs.
///
/// Used by: `commands`, `run_gate`, and the gate cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Planned {
    /// The step's name, as reported.
    pub name: &'static str,
    /// Folder under the repository root the command runs in; "" is the root itself.
    pub folder: &'static str,
    /// The program run.
    pub program: &'static str,
    /// Its arguments.
    pub args: &'static [&'static str],
    /// Whether the step fails unless it reports at least one passing test.
    pub needs_tests: bool,
}

impl Planned {
    /// Runs the step in `root.join(self.folder)`; when `needs_tests`, applies `require_tests`.
    ///
    /// Used by: `run_gate`, and the desktop cases.
    pub fn run(&self, root: &Path) -> StepResult {
        let mut step = steps::run_in(&root.join(self.folder), self.name, self.program, self.args);
        if self.needs_tests {
            require_tests(&mut step);
        }
        step
    }
}

const LAYOUT: Planned = Planned {
    name: "layout",
    folder: "",
    program: "cargo",
    args: &["fmt", "--all", "--check"],
    needs_tests: false,
};
const LINTS: Planned = Planned {
    name: "lints",
    folder: "",
    program: "cargo",
    args: &[
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ],
    needs_tests: false,
};
const SPELLING: Planned = Planned {
    name: "spelling",
    folder: "",
    program: "typos",
    args: &[],
    needs_tests: false,
};
const TESTS: Planned = Planned {
    name: "tests",
    folder: "",
    program: "cargo",
    args: &["nextest", "run", "--workspace"],
    needs_tests: false,
};
/// The same tests again with every feature on. Record's crash and rollback cases are built
/// only with its fault points, so the plain run leaves them out; the plain run stays
/// because it tests the build that ships.
const FAULT_POINT_TESTS: Planned = Planned {
    name: "tests with fault points",
    folder: "",
    program: "cargo",
    args: &["nextest", "run", "--workspace", "--all-features"],
    needs_tests: false,
};
const UNUSED_OUTSIDE_CODE: Planned = Planned {
    name: "unused outside code",
    folder: "",
    program: "cargo-machete",
    args: &[],
    needs_tests: false,
};
const OUTSIDE_CODE: Planned = Planned {
    name: "outside code",
    folder: "",
    program: "cargo",
    args: &["deny", "check", "licenses", "bans", "sources"],
    needs_tests: false,
};
const KNOWN_FLAWS: Planned = Planned {
    name: "known flaws",
    folder: "",
    program: "cargo",
    args: &["deny", "check", "advisories"],
    needs_tests: false,
};
/// The Windows host is its own Cargo workspace, so the workspace steps above miss it.
const DESKTOP_LINTS: Planned = Planned {
    name: "desktop lints",
    folder: "desktop",
    program: "cargo",
    args: &[
        "clippy",
        "--locked",
        "--offline",
        "--release",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ],
    needs_tests: false,
};
/// The host's failed-save tests are built only with their feature on, so the lints above
/// never compile them.
const DESKTOP_FAULT_POINT_LINTS: Planned = Planned {
    name: "desktop lints with fault points",
    folder: "desktop",
    program: "cargo",
    args: &[
        "clippy",
        "--locked",
        "--offline",
        "--release",
        "--all-targets",
        "--all-features",
        "--",
        "-D",
        "warnings",
    ],
    needs_tests: false,
};
const DESKTOP_TESTS: Planned = Planned {
    name: "desktop tests",
    folder: "desktop",
    program: "cargo",
    args: &["test", "--locked", "--offline", "--release"],
    needs_tests: true,
};

/// What the gate read from the repository.
struct Tree {
    files: Vec<SourceFile>,
    manifests: Vec<Manifest>,
    /// Every manifest line the manifest reader could not follow (build guide H8).
    unread: Vec<Violation>,
}

/// Runs the gate at `level` and says whether it passed.
///
/// The gate takes `GateLock` after checking the workspace marker and holds it until it
/// returns (build guide B7). It runs no check without it.
///
/// # Errors
///
/// Returns `GateError::NotAtRoot` for a missing marker or unreadable manifest.
/// Returns `GateError::Io` when `GateLock::take` fails, a gate already running there
/// included. Reading the repository can also return `GateError::Io`.
///
/// Every gate has a time budget (build guide B3): the gate does not pass when it runs over
/// its budget, or when `budget::budget` finds none for its level, and the failure line
/// says which.
pub fn run_gate(root: &Path, level: Level) -> Result<bool, GateError> {
    let started = Instant::now();
    require_root(root)?;
    let _lock = GateLock::take(root)?;
    let tree = load(root)?;
    let mut failures = static_failures(root, &tree, |note| {
        report::say(&format!("WARNING: {note}"));
    });
    let mut results = Vec::new();
    for planned in commands(level) {
        let step = planned.run(root);
        say_step(&step);
        results.push(step);
    }
    if level == Level::Deep {
        for proof in proofs::PROOFS {
            let step = proof.run();
            say_step(&step);
            results.push(step);
        }
        let step = faults::plant_faults(root);
        say_step(&step);
        results.push(step);
        report::say(
            "deep: X13 and X14 are pending. X15 covers the caption profile. F8 covers stand-in drawing only",
        );
    }
    failures.extend(step_failures(&results));
    let seconds = started.elapsed().as_secs();
    match budget::budget(root, level) {
        Ok(limit) if is_over_budget(seconds, limit) => failures.push(format!(
            "took {seconds} s, over the budget of {limit} s (B3)"
        )),
        Ok(_) => {}
        Err(problem) => failures.push(problem),
    }
    for failure in &failures {
        report::say(&format!("FAILED: {failure}"));
    }
    let passed = failures.is_empty();
    report::say(&format!(
        "{} gate: {} in {seconds} s",
        level.word(),
        verdict(passed)
    ));
    Ok(passed)
}

/// Reads the repository at `root` and makes the checks the gate makes itself, without
/// running a command: file hygiene, the parts table, and whether the saved maps are up to
/// date.
///
/// Returns one line per failure, hygiene first, then the parts table, then every manifest
/// line the manifest reader could not follow (`manifest::unread_lines`), then stale maps;
/// an empty list means every check passed. It writes nothing and omits H9 advisories.
///
/// # Errors
///
/// Returns `GateError::NotAtRoot` if `Cargo.toml` cannot be read or lacks the text
/// `[workspace]`. Other repository read failures can return `GateError::Io`.
///
/// Used by: repository fixture cases in `tests/cases.rs`.
pub fn check_tree(root: &Path) -> Result<Vec<String>, GateError> {
    let tree = load(root)?;
    Ok(static_failures(root, &tree, |_| {}))
}

/// The failure line for each step that did not pass, `"<name> failed"`, in the order the
/// steps ran. Steps that passed give no line.
///
/// Used by: `run_gate`, and the test cases in `tests/cases.rs`.
pub fn step_failures(steps: &[StepResult]) -> Vec<String> {
    steps
        .iter()
        .filter(|step| !step.passed)
        .map(|step| format!("{} failed", step.name))
        .collect()
}

/// Cargo can succeed with zero tests. Fails `step` unless its output has a line
/// `test result: ok. N passed; ...` with N above zero; Cargo prints one such line per test
/// program, and one is enough. A step that already failed stays failed. When no such line
/// is found, appends "No passing test was reported." on a new line of `step.output`.
///
/// Used by: `Planned::run`, and the desktop cases.
pub fn require_tests(step: &mut StepResult) {
    let reported = step.output.lines().any(|line| {
        line.strip_prefix("test result: ok. ")
            .and_then(|rest| rest.split_once(" passed;"))
            .and_then(|(count, _)| count.parse::<u64>().ok())
            .is_some_and(|count| count > 0)
    });
    if !reported {
        step.passed = false;
        step.output.push_str("\nNo passing test was reported.");
    }
}

/// Whether a gate that took `seconds` broke its budget of `limit` seconds (build guide B3).
/// Taking exactly the budget is within it.
///
/// Used by: `run_gate`, and the test cases in `tests/cases.rs`.
pub fn is_over_budget(seconds: u64, limit: u64) -> bool {
    seconds > limit
}

/// Works out the maps and saves them in the maps folder.
///
/// # Errors
///
/// Fails if the repository cannot be read or a map cannot be written.
pub fn write_maps(root: &Path) -> Result<(), GateError> {
    let tree = load(root)?;
    let built = maps::build(&tree.manifests, &tree.files);
    for (name, text) in named_maps(&built) {
        let path = root.join(maps::MAPS_FOLDER).join(name);
        fs::write(&path, text).map_err(|cause| io_error(&path, &cause))?;
        report::say(&format!("wrote {}{name}", maps::MAPS_FOLDER));
    }
    Ok(())
}

/// The plain commands each level runs, in order. Deep's last step, fault planting, needs the
/// change's diff written first, so `run_gate` runs it after these through
/// `faults::plant_faults`.
///
/// Used by: `run_gate`, and the gate cases.
pub fn commands(level: Level) -> Vec<Planned> {
    match level {
        Level::Quick => vec![LAYOUT, LINTS, SPELLING],
        Level::Full => vec![
            LAYOUT,
            LINTS,
            SPELLING,
            TESTS,
            FAULT_POINT_TESTS,
            UNUSED_OUTSIDE_CODE,
            OUTSIDE_CODE,
            DESKTOP_LINTS,
            DESKTOP_FAULT_POINT_LINTS,
        ],
        Level::Deep => vec![
            LAYOUT,
            LINTS,
            SPELLING,
            TESTS,
            FAULT_POINT_TESTS,
            UNUSED_OUTSIDE_CODE,
            OUTSIDE_CODE,
            KNOWN_FLAWS,
            DESKTOP_LINTS,
            DESKTOP_FAULT_POINT_LINTS,
            DESKTOP_TESTS,
        ],
    }
}

fn verdict(passed: bool) -> &'static str {
    if passed { "passed" } else { "FAILED" }
}

/// Prints a step's line, its name, verdict and time, and everything it wrote if it failed.
fn say_step(step: &StepResult) {
    report::say(&format!(
        "{}: {} ({} s)",
        step.name,
        verdict(step.passed),
        step.seconds
    ));
    if !step.passed {
        report::say(&step.output);
    }
}

fn named_maps(built: &maps::Maps) -> [(&'static str, &str); 3] {
    [
        ("ARCHITECTURE.md", built.architecture.as_str()),
        ("FILES.md", built.files.as_str()),
        ("ITEMS.md", built.items.as_str()),
    ]
}

fn io_error(path: &Path, cause: &std::io::Error) -> GateError {
    GateError::Io {
        path: path.to_string_lossy().into_owned(),
        cause: cause.to_string(),
    }
}

/// How many times `lock_file` tries the lock, and how long it waits after each refusal.
/// A guard's probe holds the lock only for an instant, so a lock refused for about one
/// second in all is a gate's.
const LOCK_TRIES: u32 = 40;
const LOCK_WAIT: Duration = Duration::from_millis(25);

/// Opens or creates the lock file at `path` and tries its exclusive lock, up to
/// `LOCK_TRIES` times, waiting `LOCK_WAIT` after each refusal. The file is opened afresh for
/// each try, so a file a closing gate has just removed is created again. Returns the locked
/// file, or `None` when every try was refused.
///
/// # Errors
///
/// Fails at once when the file cannot be opened or the lock cannot be tried.
fn lock_file(path: &Path) -> Result<Option<File>, GateError> {
    for _ in 0..LOCK_TRIES {
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(|cause| io_error(path, &cause))?;
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(TryLockError::WouldBlock) => thread::sleep(LOCK_WAIT),
            Err(TryLockError::Error(cause)) => return Err(io_error(path, &cause)),
        }
    }
    Ok(None)
}

/// Look for the literal marker `[workspace]` in the root manifest without parsing TOML.
fn require_root(root: &Path) -> Result<(), GateError> {
    let top = fs::read_to_string(root.join("Cargo.toml")).map_err(|_| GateError::NotAtRoot)?;
    if top.contains("[workspace]") {
        Ok(())
    } else {
        Err(GateError::NotAtRoot)
    }
}

fn load(root: &Path) -> Result<Tree, GateError> {
    require_root(root)?;
    let mut files = Vec::new();
    for path in walk::text_files(root)? {
        let text = fs::read_to_string(&path).map_err(|cause| io_error(&path, &cause))?;
        files.push(SourceFile {
            path: walk::shown(root, &path),
            text,
        });
    }
    let mut manifests = Vec::new();
    let mut unread = Vec::new();
    for file in files
        .iter()
        .filter(|file| file.path.ends_with("/Cargo.toml"))
    {
        manifests.push(manifest::read_manifest(&file.text));
        unread.extend(manifest::unread_lines(&file.path, &file.text));
    }
    Ok(Tree {
        files,
        manifests,
        unread,
    })
}

/// The checks the gate makes itself, without running a command.
fn static_failures(root: &Path, tree: &Tree, mut warn: impl FnMut(&str)) -> Vec<String> {
    let mut failures = Vec::new();
    let reviews = tree
        .files
        .iter()
        .find(|file| file.path == hygiene::REVIEWS)
        .map_or("", |file| file.text.as_str());
    let findings = tree
        .files
        .iter()
        .flat_map(|file| hygiene::check_with_reviews(&file.path, &file.text, reviews));
    for finding in findings {
        if matches!(finding, hygiene::Finding::ReviewLength { .. }) {
            warn(&finding.to_string());
        } else {
            failures.push(finding.to_string());
        }
    }
    for manifest in &tree.manifests {
        failures.extend(parts::check(manifest).iter().map(ToString::to_string));
    }
    failures.extend(tree.unread.iter().map(ToString::to_string));
    let built = maps::build(&tree.manifests, &tree.files);
    for (name, text) in named_maps(&built) {
        let saved = fs::read_to_string(root.join(maps::MAPS_FOLDER).join(name)).unwrap_or_default();
        if saved != text {
            failures.push(format!(
                "maps/{name} is out of date; run `cargo xtask maps` (M2)"
            ));
        }
    }
    failures
}
