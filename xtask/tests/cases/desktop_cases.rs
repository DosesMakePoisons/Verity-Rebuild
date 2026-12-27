//! Named cases for putting the Windows host under the gate (build guide B2, section 9's
//! Windows host). Quick plans no desktop step, Full lints the host, and Deep also tests it.
//!
//! The planning cases check which steps each gate plans and in what order, the folder each
//! step names, the exact commands of the two desktop steps, and that only `desktop tests`
//! must report a passing test. The running cases check that `Planned::run` runs a step in the
//! repository root joined with the step's folder, that `require_tests` keeps a step passed
//! only when its output reports at least one passing test, and that `run_in` on a folder that
//! does not exist fails with no exit code and names the program and the folder.

use std::path::Path;

use xtask::gate::{self, Level, Planned};
use xtask::steps::{self, StepResult};

use super::fixture::Fixture;
use super::{expect, finish};

const QUICK: [&str; 3] = ["layout", "lints", "spelling"];

const FULL: [&str; 9] = [
    "layout",
    "lints",
    "spelling",
    "tests",
    "tests with fault points",
    "unused outside code",
    "outside code",
    "desktop lints",
    "desktop lints with fault points",
];

const DEEP: [&str; 11] = [
    "layout",
    "lints",
    "spelling",
    "tests",
    "tests with fault points",
    "unused outside code",
    "outside code",
    "known flaws",
    "desktop lints",
    "desktop lints with fault points",
    "desktop tests",
];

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

/// The command whose printed line shows which manifest Cargo found from its working folder.
const LOCATE: [&str; 3] = ["locate-project", "--message-format", "plain"];

/// A planned step that prints the manifest Cargo finds from the folder `desktop`.
const LOCATE_HOST: Planned = Planned {
    name: "where",
    folder: "desktop",
    program: "cargo",
    args: &LOCATE,
    needs_tests: false,
};

/// A planned step that must report a passing test but whose command exits 0 and prints no
/// test result.
const VERSION_NEEDING_TESTS: Planned = Planned {
    name: "version",
    folder: "",
    program: "cargo",
    args: &["--version"],
    needs_tests: true,
};

/// The words `require_tests` appends to the output of a step that reported no passing test.
const NO_PASSING_TEST: &str = "\nNo passing test was reported.";

/// A line reporting many passing tests, as `cargo test` prints it.
const MANY_PASSED: &str =
    "test result: ok. 354 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n";

/// Output a passed step may carry, and whether the step is still passed after
/// `require_tests`.
const AFTER_PASSED: [(&str, &str, bool); 8] = [
    (
        "B2 a step whose every test result line reports 0 passed fails",
        "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\
         test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n",
        false,
    ),
    ("B2 a step with empty output fails", "", false),
    (
        "B2 a step reporting 1 passed stays passed",
        "running 1 test\n\
         test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n",
        true,
    ),
    (
        "B2 a 0 passed line followed by a 354 passed line stays passed",
        "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\
         test result: ok. 354 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n",
        true,
    ),
    (
        "B2 a 354 passed line followed by a 0 passed line stays passed",
        "test result: ok. 354 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\
         test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n",
        true,
    ),
    (
        "B2 a step reporting 10 passed stays passed",
        "test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n",
        true,
    ),
    (
        "B2 a FAILED test result line does not count, whatever it says passed",
        "test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n",
        false,
    ),
    (
        "B2 a count of passed tests outside a test result line does not count",
        "354 passed; 0 failed\n",
        false,
    ),
];

/// The repository's top folder: the parent of this crate's folder.
fn repository_root() -> Result<&'static Path, &'static str> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask has no parent folder, so the repository root is unknown (B2)")
}

/// The steps each gate plans, by name and in order: Quick plans no desktop step, Full ends
/// with the host's lints, and Deep ends with its lints and then its tests.
#[test]
fn step_order_cases() {
    let mut failures = Vec::new();
    for (level, want) in [
        (Level::Quick, QUICK.as_slice()),
        (Level::Full, FULL.as_slice()),
        (Level::Deep, DEEP.as_slice()),
    ] {
        let word = level.word();
        let names: Vec<&str> = gate::commands(level)
            .iter()
            .map(|planned| planned.name)
            .collect();
        expect(
            &mut failures,
            &format!("B2 the {word} gate plans its steps in this order, desktop steps last"),
            &names,
            &want.to_vec(),
        );
    }
    finish(&failures);
}

/// The desktop steps Full and Deep plan, each compared whole: name, folder, program,
/// arguments and whether it must report a passing test.
#[test]
fn desktop_command_cases() {
    let mut failures = Vec::new();
    for (level, want) in [
        (Level::Full, DESKTOP_LINTS),
        (Level::Full, DESKTOP_FAULT_POINT_LINTS),
        (Level::Deep, DESKTOP_LINTS),
        (Level::Deep, DESKTOP_FAULT_POINT_LINTS),
        (Level::Deep, DESKTOP_TESTS),
    ] {
        let word = level.word();
        let found = gate::commands(level)
            .into_iter()
            .find(|planned| planned.name == want.name);
        let command = want.args.join(" ");
        expect(
            &mut failures,
            &format!(
                "B2 section 9 the {word} gate plans {} in desktop as exactly `cargo {command}`",
                want.name
            ),
            &found,
            &Some(want),
        );
    }
    finish(&failures);
}

/// The names of the steps the gate at `level` plans as needing a passing test.
fn steps_needing_tests(level: Level) -> Vec<&'static str> {
    gate::commands(level)
        .into_iter()
        .filter(|planned| planned.needs_tests)
        .map(|planned| planned.name)
        .collect()
}

/// Across all three gates, `desktop tests` in Deep is the only step that must report a
/// passing test; `desktop lints` and every other step need not.
#[test]
fn needs_tests_cases() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "B2 only Deep's desktop tests must report a passing test",
        &[
            steps_needing_tests(Level::Quick),
            steps_needing_tests(Level::Full),
            steps_needing_tests(Level::Deep),
        ],
        &[Vec::new(), Vec::new(), vec![DESKTOP_TESTS.name]],
    );
    finish(&failures);
}

/// The folder a step of this name should run in: `desktop` for the host steps, else the root.
fn folder_of(name: &str) -> &'static str {
    if [
        DESKTOP_LINTS.name,
        DESKTOP_FAULT_POINT_LINTS.name,
        DESKTOP_TESTS.name,
    ]
    .contains(&name)
    {
        "desktop"
    } else {
        ""
    }
}

/// The folder every planned step names: `desktop` for the host steps and the root for
/// every other step, so Quick names no desktop folder at all.
#[test]
fn step_folder_cases() {
    let mut failures = Vec::new();
    for level in [Level::Quick, Level::Full, Level::Deep] {
        let word = level.word();
        for planned in gate::commands(level) {
            let want = folder_of(planned.name);
            expect(
                &mut failures,
                &format!(
                    "B2 the {word} step {} names the folder {want:?}",
                    planned.name
                ),
                &planned.folder,
                &want,
            );
        }
    }
    expect(
        &mut failures,
        "B2 Quick runs no desktop step, so none of its steps names desktop",
        &gate::commands(Level::Quick)
            .iter()
            .any(|planned| planned.folder == "desktop"),
        &false,
    );
    finish(&failures);
}

/// Whether a line `cargo locate-project` printed names the host's own manifest, written
/// with either separator.
fn names_desktop_manifest(result: &StepResult) -> bool {
    result
        .output
        .lines()
        .map(str::trim)
        .any(|line| line.ends_with("desktop/Cargo.toml") || line.ends_with("desktop\\Cargo.toml"))
}

/// Whether a line `cargo locate-project` printed names any manifest.
fn names_a_manifest(result: &StepResult) -> bool {
    result
        .output
        .lines()
        .map(str::trim)
        .any(|line| line.ends_with("Cargo.toml"))
}

/// `run_in` runs a command in the folder it is given: from `desktop` Cargo finds the host's
/// manifest, and from the root it finds a manifest that is not the host's.
#[test]
fn run_in_folder_cases() -> Result<(), String> {
    let root = repository_root()?;
    let mut failures = Vec::new();
    let host = steps::run_in(&root.join("desktop"), "locate host", "cargo", &LOCATE);
    let top = steps::run_in(root, "locate root", "cargo", &LOCATE);
    for (case, got) in [
        ("section 9 a step run in desktop succeeds", host.passed),
        (
            "section 9 a step run in desktop finds the host's own manifest",
            names_desktop_manifest(&host),
        ),
        ("B2 a step run in the root succeeds", top.passed),
        (
            "B2 a step run in the root finds a manifest",
            names_a_manifest(&top),
        ),
    ] {
        expect(&mut failures, case, &got, &true);
    }
    expect(
        &mut failures,
        "B2 a step run in the root does not find the host's manifest",
        &names_desktop_manifest(&top),
        &false,
    );
    expect(
        &mut failures,
        "B2 run_in gives back the name each step was given",
        &(host.name.as_str(), top.name.as_str()),
        &("locate host", "locate root"),
    );
    finish(&failures);
    Ok(())
}

/// `Planned::run` runs in the root joined with the step's folder: with the folder `desktop`
/// Cargo finds the host's manifest, and the same step with no folder finds another manifest.
#[test]
fn planned_run_folder_cases() -> Result<(), String> {
    let root = repository_root()?;
    let mut failures = Vec::new();
    let host = LOCATE_HOST.run(root);
    let top = Planned {
        folder: "",
        ..LOCATE_HOST
    }
    .run(root);
    expect(
        &mut failures,
        "B2 section 9 a planned step with the folder desktop finds the host's manifest",
        &(host.passed, names_desktop_manifest(&host)),
        &(true, true),
    );
    expect(
        &mut failures,
        "B2 the same planned step with no folder finds a manifest that is not the host's",
        &(
            top.passed,
            names_a_manifest(&top),
            names_desktop_manifest(&top),
        ),
        &(true, true, false),
    );
    finish(&failures);
    Ok(())
}

/// Runs `require_tests` on a hand-made step that has `passed` and `output`, and gives back
/// whether it is passed and its output afterwards.
fn after_require_tests(passed: bool, output: &str) -> (bool, String) {
    let mut step = StepResult {
        name: "tests".to_owned(),
        passed,
        exit_code: Some(i32::from(!passed)),
        seconds: 0,
        output: output.to_owned(),
    };
    gate::require_tests(&mut step);
    (step.passed, step.output)
}

/// `require_tests` on hand-made steps: a passed step stays passed, with its output unchanged,
/// only when a `test result: ok.` line reports more than 0 passed; otherwise it fails and gains
/// the message. A step that already failed stays failed.
#[test]
fn require_tests_cases() {
    let mut failures = Vec::new();
    for (case, output, kept) in AFTER_PASSED {
        let want = if kept {
            output.to_owned()
        } else {
            format!("{output}{NO_PASSING_TEST}")
        };
        expect(
            &mut failures,
            case,
            &after_require_tests(true, output),
            &(kept, want),
        );
    }
    expect(
        &mut failures,
        "B2 a step that already failed stays failed though it reports 354 passed",
        &after_require_tests(false, MANY_PASSED).0,
        &false,
    );
    finish(&failures);
}

/// `Planned::run` applies `require_tests` only when the step needs tests: a command that
/// exits 0 and prints no test result fails when it needs tests and passes when it does not.
#[test]
fn planned_run_requires_tests_cases() -> Result<(), String> {
    let root = repository_root()?;
    let mut failures = Vec::new();
    let needing = VERSION_NEEDING_TESTS.run(root);
    let not_needing = Planned {
        needs_tests: false,
        ..VERSION_NEEDING_TESTS
    }
    .run(root);
    expect(
        &mut failures,
        "B2 a step that needs tests fails and says so when its command reports none",
        &(needing.passed, needing.output.ends_with(NO_PASSING_TEST)),
        &(false, true),
    );
    expect(
        &mut failures,
        "B2 that step fails although its command exited 0",
        &needing.exit_code,
        &Some(0),
    );
    expect(
        &mut failures,
        "B2 the same command passes when the step does not need tests",
        &(not_needing.passed, not_needing.exit_code),
        &(true, Some(0)),
    );
    finish(&failures);
    Ok(())
}

/// `run_in` on a folder that does not exist fails with no exit code, keeps the step's name,
/// and its output names the program and the missing folder; in a folder that exists the same
/// command passes.
#[test]
fn run_in_missing_folder_cases() {
    let missing_name = "no-such-host-folder";
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "run-in-missing-folder");
    let present = steps::run_in(fixture.root(), "folder present", "cargo", &["--version"]);
    let missing = fixture.at(missing_name);
    let absent = steps::run_in(&missing, "folder missing", "cargo", &["--version"]);
    expect(
        &mut failures,
        "B2 the same command in a folder that exists succeeds",
        &(present.passed, present.exit_code),
        &(true, Some(0)),
    );
    expect(
        &mut failures,
        "B2 a step whose folder does not exist fails and has no exit code",
        &(absent.passed, absent.exit_code),
        &(false, None),
    );
    expect(
        &mut failures,
        "B2 run_in gives back the name even when the folder is missing",
        &absent.name.as_str(),
        &"folder missing",
    );
    expect(
        &mut failures,
        "B2 the output of a step whose folder is missing names the program and the folder",
        &(
            absent.output.contains("cargo"),
            absent.output.contains(missing_name),
        ),
        &(true, true),
    );
    fixture.remove(&mut failures);
    finish(&failures);
}
