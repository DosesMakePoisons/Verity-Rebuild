//! Named cases for the gate itself: its levels, its lock, its budgets, how it reports a
//! failed step, and the checks it makes on the tree, including the order of its failure
//! lines (build guide B2, B3, B7, H8, H14, M2, X2).

use std::fs;

use xtask::budget;
use xtask::error::GateError;
use xtask::gate::{self, Level};
use xtask::hook;
use xtask::steps::StepResult;

use super::fixture::Fixture;
use super::guard_cases::hold_gate;
use super::manifest_cases::{NUMBERS_MANIFEST, REVIEWED};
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
    let lock = hold_gate(&mut failures, fixture.root());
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
        "B3 no budget file is a failure of the gate, not a budget left out",
        &budget::budget(fixture.root(), Level::Quick),
        &Err("gate-budget.txt is missing (B3)".to_owned()),
    );
    fixture.write(&mut failures, "gate-budget.txt", "quick 30\nfull 60\n");
    for (level, want) in [
        (Level::Quick, Ok(30)),
        (Level::Full, Ok(60)),
        (
            Level::Deep,
            Err("gate-budget.txt has no budget for deep (B3)".to_owned()),
        ),
    ] {
        expect(
            &mut failures,
            &format!("B3 the {} gate reads its own line", level.word()),
            &budget::budget(fixture.root(), level),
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
        exit_code: Some(i32::from(!passed)),
        seconds: 1,
        output: String::new(),
    }
}

#[test]
fn deep_proof_commands() {
    let mut failures = Vec::new();
    let commands: Vec<_> = xtask::proofs::PROOFS
        .iter()
        .map(|proof| proof.args().join(" "))
        .collect();
    let scopes = [
        "verity-door long_proof_x10_",
        "verity-shapes long_proof_x10_",
        "verity-placement long_proof_x10_",
        "verity-window long_proof_f8_",
        "verity-stand-in long_proof_x10_",
        "verity-shapes long_proof_x11_",
        "verity-shapes --release long_proof_x11_",
        "verity-out-cli long_proof_x15_",
    ];
    let options = "--include-ignored --format pretty --color never";
    let wanted: Vec<_> = scopes
        .iter()
        .map(|scope| format!("test --locked --all-features -p {scope} -- {options}"))
        .collect();
    expect(
        &mut failures,
        "B2 X10 X11 each package and build has its own run",
        &commands,
        &wanted,
    );
    finish(&failures);
}

#[test]
fn deep_proof_results() {
    let mut failures = Vec::new();
    for proof in xtask::proofs::PROOFS {
        let args = proof.args();
        let prefix = if args.contains(&"long_proof_f8_") {
            "long_proof_f8_"
        } else if args.contains(&"long_proof_x10_") {
            "long_proof_x10_"
        } else if args.contains(&"long_proof_x15_") {
            "long_proof_x15_"
        } else {
            "long_proof_x11_"
        };
        let passed = format!("test cases::{prefix}drift ... ok");
        for (case, output, success, want) in [
            ("missing output", String::new(), true, false),
            (
                "empty run",
                "test result: ok. 0 passed".to_owned(),
                true,
                false,
            ),
            (
                "ignored",
                format!("test {prefix}drift ... ignored"),
                true,
                false,
            ),
            (
                "module only",
                format!("test {prefix}cases::drift ... ok"),
                true,
                false,
            ),
            (
                "substring only",
                format!("test other_{prefix}drift ... ok"),
                true,
                false,
            ),
            ("failed command", passed.clone(), false, false),
            (
                "top level",
                format!("test {prefix}drift ... ok"),
                true,
                true,
            ),
            ("nested", passed, true, true),
        ] {
            let mut result = step("proof", success);
            result.output = output;
            proof.require_result(&mut result);
            expect(
                &mut failures,
                &format!("X10 X11 {case} {args:?}"),
                &result.passed,
                &want,
            );
        }
    }
    finish(&failures);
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
        "X2 every failed step is named, in order, and no passed one",
        &gate::step_failures(&steps),
        &vec!["lints failed".to_owned(), "spelling failed".to_owned()],
    );
    expect(
        &mut failures,
        "X2 steps that all passed give no failure",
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
    expect(
        &mut failures,
        "B2 a live gate also refuses to run outside a workspace",
        &gate::run_gate(fixture.root(), Level::Quick),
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

/// The index of the first line holding `words`, or `None`.
fn position(lines: &[String], words: &str) -> Option<usize> {
    lines.iter().position(|line| line.contains(words))
}

#[test]
fn tree_unread_line_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::repository(&mut failures, "tree-unread-lines");
    fixture.write(
        &mut failures,
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/numbers\"]\n",
    );
    let text = format!("{REVIEWED}\n[workspace.dependencies]\nverity-record = \"1\"\n");
    fixture.write(&mut failures, NUMBERS_MANIFEST, &text);
    if let Err(error) = gate::write_maps(fixture.root()) {
        failures.push(format!("write_maps failed on the fixture: {error:?}"));
    }
    fixture.write(&mut failures, "maps/FILES.md", "stale\n");
    let lines = gate::check_tree(fixture.root()).unwrap_or_else(|error| {
        failures.push(format!("check_tree could not read the fixture: {error:?}"));
        Vec::new()
    });
    let forbidden = position(&lines, "verity-numbers: may not use verity-door (H8)");
    let outside = position(
        &lines,
        "verity-numbers: outside code example has no ruling (H14)",
    );
    let unread_line = format!(
        "{NUMBERS_MANIFEST}: cannot read `[workspace.dependencies]`, so its uses cannot be judged (H8)"
    );
    let unread = lines.iter().position(|line| *line == unread_line);
    let stale = position(&lines, "maps/FILES.md is out of date");
    for (case, found) in [
        (
            "H8 the gate shows the use of the door under a cfg target",
            forbidden,
        ),
        (
            "H14 the gate shows the outside code in single quotes",
            outside,
        ),
        ("H8 the gate shows the manifest line it cannot read", unread),
        (
            "M2 the gate still shows a stale map after an unread line",
            stale,
        ),
    ] {
        expect(&mut failures, case, &found.is_some(), &true);
    }
    expect(
        &mut failures,
        "H8 the gate lists unread lines after the parts table and before stale maps",
        &(forbidden.max(outside) < unread && unread < stale),
        &true,
    );
    fixture.remove(&mut failures);
    finish(&failures);
}
