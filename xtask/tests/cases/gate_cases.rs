//! Named cases for the gate itself: its levels, its lock, its budgets, how it reports a
//! failed step, and the checks it makes on the tree (build guide B3, B7, M2).

use std::fs;

use xtask::error::GateError;
use xtask::gate::{self, GateLock, Level};
use xtask::hook;
use xtask::steps::StepResult;

use super::fixture::Fixture;
use super::{expect, finish};

const MAP_NAMES: [&str; 3] = ["ARCHITECTURE.md", "FILES.md", "ITEMS.md"];

#[test]
fn level_word_cases() {
    let mut failures = Vec::new();
    for (word, level) in [
        ("quick", Level::Quick),
        ("full", Level::Full),
        ("deep", Level::Deep),
    ] {
        expect(
            &mut failures,
            &format!("B2 the word {word} names its gate"),
            &Level::from_word(word),
            &Some(level),
        );
        expect(
            &mut failures,
            &format!("B3 the {word} gate gives back its own word for the budget file"),
            &level.word(),
            &word,
        );
    }
    expect(
        &mut failures,
        "B2 a word that names no gate is not read as one",
        &Level::from_word("slow"),
        &None,
    );
    finish(&failures);
}

#[test]
fn gate_lock_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "gate-lock");
    fixture.folder(&mut failures, "target");
    let lock_file = fixture.at(hook::GATE_LOCK);
    expect(
        &mut failures,
        "B7 no gate is running before the lock is taken",
        &hook::gate_is_running(fixture.root()),
        &false,
    );
    let lock = GateLock::take(fixture.root());
    expect(
        &mut failures,
        "B7 the lock file exists while the gate holds it",
        &lock_file.exists(),
        &true,
    );
    expect(
        &mut failures,
        "B7 the edit guard sees a running gate",
        &hook::gate_is_running(fixture.root()),
        &true,
    );
    drop(lock);
    expect(
        &mut failures,
        "B7 the lock file is removed when the gate ends",
        &lock_file.exists(),
        &false,
    );
    expect(
        &mut failures,
        "B7 the edit guard sees no gate once it has ended",
        &hook::gate_is_running(fixture.root()),
        &false,
    );
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn budget_cases() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "B3 taking exactly the budget is within it",
        &gate::is_over_budget(60, 60),
        &false,
    );
    expect(
        &mut failures,
        "B3 one second over the budget fails",
        &gate::is_over_budget(61, 60),
        &true,
    );
    expect(
        &mut failures,
        "B3 a gate under its budget passes",
        &gate::is_over_budget(59, 60),
        &false,
    );

    let fixture = Fixture::new(&mut failures, "budget");
    expect(
        &mut failures,
        "B3 no budget file means no budget",
        &gate::budget(fixture.root(), Level::Quick),
        &None,
    );
    fixture.write(&mut failures, "gate-budget.txt", "quick 30\nfull 60\n");
    for (level, want) in [
        (Level::Quick, Some(30)),
        (Level::Full, Some(60)),
        (Level::Deep, None),
    ] {
        expect(
            &mut failures,
            &format!("B3 the {} gate reads its own line", level.word()),
            &gate::budget(fixture.root(), level),
            &want,
        );
    }
    fixture.remove(&mut failures);
    finish(&failures);
}

fn step(name: &str, passed: bool) -> StepResult {
    StepResult {
        name: name.to_owned(),
        passed,
        seconds: 1,
        output: String::new(),
    }
}

#[test]
fn step_failure_cases() {
    let steps = [
        step("format", true),
        step("lints", false),
        step("tests", true),
        step("spelling", false),
    ];
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "B2 every failed step is named, in order, and no passed one",
        &gate::step_failures(&steps),
        &vec!["lints failed".to_owned(), "spelling failed".to_owned()],
    );
    expect(
        &mut failures,
        "B2 steps that all passed give no failure",
        &gate::step_failures(&[step("format", true)]),
        &Vec::<String>::new(),
    );
    finish(&failures);
}

#[test]
fn not_at_root_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "not-at-root");
    expect(
        &mut failures,
        "B2 the gate checks the whole repository, so a folder with no Cargo.toml is refused",
        &gate::check_tree(fixture.root()),
        &Err(GateError::NotAtRoot),
    );
    fixture.write(
        &mut failures,
        "Cargo.toml",
        "[package]\nname = \"verity-numbers\"\n",
    );
    expect(
        &mut failures,
        "B2 the gate checks the whole repository, so a crate's own Cargo.toml is refused",
        &gate::check_tree(fixture.root()),
        &Err(GateError::NotAtRoot),
    );
    fixture.remove(&mut failures);
    finish(&failures);
}

fn stale_maps(failures: &mut Vec<String>, root: &std::path::Path) -> Vec<String> {
    match gate::check_tree(root) {
        Ok(lines) => lines
            .into_iter()
            .filter(|line| line.contains("is out of date"))
            .collect(),
        Err(error) => {
            failures.push(format!("check_tree could not read the fixture: {error:?}"));
            Vec::new()
        }
    }
}

#[test]
fn stale_map_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::repository(&mut failures, "stale-maps");
    if let Err(error) = gate::write_maps(fixture.root()) {
        failures.push(format!("write_maps failed on the fixture: {error:?}"));
    }
    let got = stale_maps(&mut failures, fixture.root());
    expect(
        &mut failures,
        "M2 maps just written are not out of date",
        &got,
        &Vec::<String>::new(),
    );
    for name in MAP_NAMES {
        if let Err(error) = fs::write(fixture.at(&format!("maps/{name}")), "stale\n") {
            failures.push(format!("maps/{name} not overwritten: {error}"));
        }
    }
    let stale = stale_maps(&mut failures, fixture.root());
    for name in MAP_NAMES {
        let named = format!("maps/{name} is out of date");
        expect(
            &mut failures,
            &format!("M2 a stale maps/{name} fails the gate"),
            &stale.iter().any(|line| line.contains(&named)),
            &true,
        );
    }
    fixture.remove(&mut failures);
    finish(&failures);
}
