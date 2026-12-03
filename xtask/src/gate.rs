//! The gate: the checks a change must pass (build guide, section 21).
//!
//! Quick checks layout, lints, hygiene, the parts table and the maps. Full adds the tests.
//! Deep will add the checks of rules X6, X10, X11, X13, X14, X15 and F8 as each is built.
//!
//! Used by: `main.rs`.

use std::fs;
use std::path::Path;
use std::time::Instant;

use crate::error::GateError;
use crate::maps::{self, SourceFile};
use crate::parts::{self, Manifest};
use crate::{hook, hygiene, manifest, report, steps, walk};

/// The file that holds each gate's time budget, as lines of a level and whole seconds.
const BUDGET_FILE: &str = "gate-budget.txt";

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

/// One cargo command the gate runs.
struct Planned {
    name: &'static str,
    args: &'static [&'static str],
}

const LAYOUT: Planned = Planned {
    name: "layout",
    args: &["fmt", "--all", "--check"],
};
const LINTS: Planned = Planned {
    name: "lints",
    args: &[
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ],
};
const TESTS: Planned = Planned {
    name: "tests",
    args: &["nextest", "run", "--workspace"],
};

/// Holds the gate lock from the moment it is taken until it is dropped, so the edit guard
/// can tell a gate is running (build guide B7). If the build folder does not exist yet the
/// lock is simply not taken.
struct GateLock {
    path: std::path::PathBuf,
}

impl GateLock {
    fn take(root: &Path) -> Self {
        let path = root.join(hook::GATE_LOCK);
        if fs::write(&path, "a gate is running").is_err() {
            report::say("gate lock: could not be taken; the edit guard is off for this run");
        }
        Self { path }
    }
}

impl Drop for GateLock {
    fn drop(&mut self) {
        if self.path.exists() && fs::remove_file(&self.path).is_err() {
            report::say("gate lock: could not be removed; delete target/gate.lock by hand");
        }
    }
}

/// What the gate read from the repository.
struct Tree {
    files: Vec<SourceFile>,
    manifests: Vec<Manifest>,
}

/// Runs the gate at `level` and says whether it passed.
///
/// # Errors
///
/// Fails if the repository cannot be read, or if `root` is not its top folder.
pub fn run_gate(root: &Path, level: Level) -> Result<bool, GateError> {
    let started = Instant::now();
    let tree = load(root)?;
    let _lock = GateLock::take(root);
    let mut failures = static_failures(root, &tree);
    for planned in commands(level) {
        let step = steps::run(planned.name, "cargo", planned.args);
        report::say(&format!(
            "{}: {} ({} s)",
            step.name,
            verdict(step.passed),
            step.seconds
        ));
        if !step.passed {
            report::say(&step.output);
            failures.push(format!("{} failed", step.name));
        }
    }
    if level == Level::Deep {
        report::say("deep: the long proofs are not built yet, so this ran as a full gate");
    }
    let seconds = started.elapsed().as_secs();
    if let Some(limit) = budget(root, level)
        && seconds > limit
    {
        failures.push(format!(
            "took {seconds} s, over the budget of {limit} s (B3)"
        ));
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

fn verdict(passed: bool) -> &'static str {
    if passed { "passed" } else { "FAILED" }
}

fn commands(level: Level) -> Vec<Planned> {
    match level {
        Level::Quick => vec![LAYOUT, LINTS],
        Level::Full | Level::Deep => vec![LAYOUT, LINTS, TESTS],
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

fn load(root: &Path) -> Result<Tree, GateError> {
    let top = fs::read_to_string(root.join("Cargo.toml")).map_err(|_| GateError::NotAtRoot)?;
    if !top.contains("[workspace]") {
        return Err(GateError::NotAtRoot);
    }
    let mut files = Vec::new();
    for path in walk::text_files(root)? {
        let text = fs::read_to_string(&path).map_err(|cause| io_error(&path, &cause))?;
        files.push(SourceFile {
            path: walk::shown(root, &path),
            text,
        });
    }
    let manifests = files
        .iter()
        .filter(|file| file.path.ends_with("/Cargo.toml"))
        .map(|file| manifest::read_manifest(&file.text))
        .collect();
    Ok(Tree { files, manifests })
}

/// The checks the gate makes itself, without running a command.
fn static_failures(root: &Path, tree: &Tree) -> Vec<String> {
    let mut failures = Vec::new();
    for file in &tree.files {
        failures.extend(
            hygiene::check_file(&file.path, &file.text)
                .iter()
                .map(ToString::to_string),
        );
    }
    for manifest in &tree.manifests {
        failures.extend(parts::check(manifest).iter().map(ToString::to_string));
    }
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

/// Reads the time budget for `level`, in seconds. No budget file, or no line for the level,
/// means no budget.
fn budget(root: &Path, level: Level) -> Option<u64> {
    let text = fs::read_to_string(root.join(BUDGET_FILE)).ok()?;
    for line in text.lines() {
        let mut words = line.split_whitespace();
        if words.next() == Some(level.word()) {
            return words.next().and_then(|seconds| seconds.parse().ok());
        }
    }
    None
}
