//! X6 cases for the owner's exact survivor rulings and native mutation-run status.

use super::fixture::Fixture;
use super::{expect, finish};
use xtask::exemptions;
use xtask::steps::{self, StepResult};

const MISSES: &str = "target/mutants.out/missed.txt";
const LOG: &str = "target/mutants.out/log/example.log";
const RULINGS: &str = include_str!("../../../.cargo/approved-survivors.txt");

fn accepted(tree: &Fixture, status: Option<i32>, output: &str) -> bool {
    let mut step = StepResult {
        name: "fault planting".into(),
        passed: false,
        exit_code: status,
        seconds: 0,
        output: output.into(),
    };
    exemptions::apply(tree.root(), &mut step);
    step.passed
}

#[test]
fn exact_survivor_cases() {
    let mut failures = Vec::new();
    let tree = Fixture::new(&mut failures, "exact-survivors");
    tree.folder(&mut failures, "target/mutants.out/log");
    let first = RULINGS.split("\n===\n").next().unwrap_or_default();
    let name = first.lines().next().unwrap_or_default();
    let output = format!("MISSED   {name} in 1s build + 0s test");
    let log = format!("\n*** {first}\n\n*** cargo nextest");
    tree.write(&mut failures, MISSES, name);
    tree.write(&mut failures, LOG, &log.replace('\n', "\r\n"));
    for (case, status, want) in [
        ("X6 exact planted survivor accepted", Some(2), true),
        ("X6 timeout remains failed", Some(3), false),
        ("X6 baseline failure remains failed", Some(4), false),
        ("X6 interrupted job remains failed", None, false),
    ] {
        expect(
            &mut failures,
            case,
            &accepted(&tree, status, &output),
            &want,
        );
    }
    for (case, record, live, misses) in [
        (
            "X6 changed edit",
            log.replace("@@", "@"),
            output.clone(),
            name.to_owned(),
        ),
        (
            "X6 stale report",
            log.clone(),
            String::new(),
            name.to_owned(),
        ),
        ("X6 empty report", log.clone(), String::new(), String::new()),
        (
            "X6 unapproved survivor mixed in",
            log.clone(),
            format!("{output}\nMISSED   other in 1s build + 0s test"),
            format!("{name}\nother"),
        ),
    ] {
        tree.write(&mut failures, MISSES, &misses);
        tree.write(&mut failures, LOG, &record);
        expect(
            &mut failures,
            case,
            &accepted(&tree, Some(2), &live),
            &false,
        );
    }
    tree.remove(&mut failures);
    finish(&failures);
}

#[test]
fn command_status_cases() {
    let mut failures = Vec::new();
    let success = steps::run("version", "git", &["--version"]);
    let failure = steps::run("bad command", "git", &["no-such-verity-command"]);
    expect(
        &mut failures,
        "B2 native success",
        &(success.passed, success.exit_code),
        &(true, Some(0)),
    );
    expect(
        &mut failures,
        "B2 native failure",
        &(failure.passed, failure.exit_code),
        &(false, Some(1)),
    );
    finish(&failures);
}
