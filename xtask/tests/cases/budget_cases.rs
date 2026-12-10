//! Named cases for reading each gate's time budget from `gate-budget.txt` (build guide B3):
//! every way of not finding a budget is a failure of the gate with its own line, a gate run
//! with no budget for its level does not pass, and a gate run passes within its budget and
//! fails over it.

use xtask::budget;
use xtask::gate::Level;

use super::fixture::Fixture;
use super::tree_cases::run_program;
use super::{expect, finish};

/// The failure line for a budget line that holds anything but its word and one number.
fn not_whole(line: &str) -> Result<u64, String> {
    Err(format!(
        "gate-budget.txt: \"{line}\" is not a whole number of seconds (B3)"
    ))
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn budget_line_cases() {
    let cases: Vec<(&str, &str, Result<u64, String>)> = vec![
        (
            "B3 full 0 is a budget of no seconds, not a missing one",
            "full 0\n",
            Ok(0),
        ),
        (
            "B3 the largest number that fits in a u64 is a budget",
            "full 18446744073709551615\n",
            Ok(u64::MAX),
        ),
        (
            "B3 blank lines around the level's line are passed over",
            "\nquick 30\n\nfull 60\n\n",
            Ok(60),
        ),
        (
            "B3 a broken line for another level does not touch this one",
            "quick invalid\nfull 60\n",
            Ok(60),
        ),
        (
            "B3 an empty file has no budget for the level",
            "",
            Err("gate-budget.txt has no budget for full (B3)".to_owned()),
        ),
        (
            "B3 a file with only other levels has no budget for this one",
            "quick 30\ndeep 180\n",
            Err("gate-budget.txt has no budget for full (B3)".to_owned()),
        ),
        (
            "B3 two lines for one level are refused",
            "full 60\nfull 90\n",
            Err("gate-budget.txt has more than one budget for full (B3)".to_owned()),
        ),
        (
            "B3 two equal lines for one level are still refused",
            "full 60\nfull 60\n",
            Err("gate-budget.txt has more than one budget for full (B3)".to_owned()),
        ),
        (
            "B3 full invalid is not a budget",
            "full invalid\n",
            not_whole("full invalid"),
        ),
        (
            "B3 a negative budget is not a whole number of seconds",
            "full -5\n",
            not_whole("full -5"),
        ),
        (
            "B3 a fraction is not a whole number of seconds",
            "full 6.5\n",
            not_whole("full 6.5"),
        ),
        (
            "B3 a number one past what a u64 holds is not a budget",
            "full 18446744073709551616\n",
            not_whole("full 18446744073709551616"),
        ),
        (
            "B3 a number with words after it is not a budget",
            "full 60 seconds\n",
            not_whole("full 60 seconds"),
        ),
        (
            "B3 two numbers on the level's line are not a budget",
            "full 60 90\n",
            not_whole("full 60 90"),
        ),
        (
            "B3 the level's word with no number is not a budget",
            "full\n",
            not_whole("full"),
        ),
    ];
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "budget-lines");
    for (case, text, want) in &cases {
        fixture.write(&mut failures, "gate-budget.txt", text);
        let got = budget::budget(fixture.root(), Level::Full);
        expect(&mut failures, case, &got, want);
    }
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn budget_unreadable_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "budget-unreadable");
    // A folder by the file's name exists but cannot be read as a file.
    fixture.folder(&mut failures, "gate-budget.txt");
    let got = budget::budget(fixture.root(), Level::Quick);
    let is_read_failure = got.as_ref().is_err_and(|line| {
        line.starts_with("gate-budget.txt could not be read: ") && line.ends_with(" (B3)")
    });
    if !is_read_failure {
        failures.push(format!(
            "B3 a budget file that exists but cannot be read is named as unreadable: got {got:?}, want Err(\"gate-budget.txt could not be read: <cause> (B3)\")"
        ));
    }
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn program_budget_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::repository(&mut failures, "program-budget");
    let cases = [
        (
            "B3 the quick gate with no budget file does not pass",
            None,
            "gate-budget.txt is missing (B3)",
        ),
        (
            "B3 the quick gate with no line for quick does not pass",
            Some("full 60\ndeep 180\n"),
            "gate-budget.txt has no budget for quick (B3)",
        ),
        (
            "B3 the quick gate with a broken quick line does not pass",
            Some("quick soon\nfull 60\n"),
            "gate-budget.txt: \"quick soon\" is not a whole number of seconds (B3)",
        ),
    ];
    for (case, file, line) in cases {
        if let Some(text) = file {
            fixture.write(&mut failures, "gate-budget.txt", text);
        }
        let ran = run_program(&mut failures, fixture.root(), &["gate", "quick"], "");
        expect(&mut failures, case, &(ran.code == Some(0)), &false);
        expect(
            &mut failures,
            &format!("{case}, and its failure line says which"),
            &ran.said.contains(line),
            &true,
        );
    }
    fixture.remove(&mut failures);
    finish(&failures);
}

/// Writes a repository whose one crate has a build script that waits two seconds, so a gate
/// that builds it for the first time takes at least that long. Everything else in it passes
/// the quick gate.
fn slow_repository(failures: &mut Vec<String>) -> Fixture {
    let fixture = Fixture::repository(failures, "program-over-budget");
    let files = [
        (
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"1.98.1\"\ncomponents = [\"rustfmt\", \"clippy\"]\n",
        ),
        (
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/numbers\"]\n\n[workspace.lints.rust]\nunsafe_code = \"deny\"\n",
        ),
        (
            "crates/numbers/Cargo.toml",
            "[package]\nname = \"verity-numbers\"\nedition = \"2024\"\nversion = \"0.0.0\"\npublish = false\n\n[lints]\nworkspace = true\n",
        ),
        // The fixture is not a git repository, so no `.gitignore` hides its build folder
        // from the spelling check, and the compiler's random folder names can spell a typo.
        ("_typos.toml", "[files]\nextend-exclude = [\"/target\"]\n"),
        ("crates/numbers/src/lib.rs", "//! Numbers.\n"),
        (
            "crates/numbers/build.rs",
            "//! Waits.\n\nfn main() {\n    std::thread::sleep(std::time::Duration::from_secs(2));\n}\n",
        ),
    ];
    for (relative, text) in files {
        fixture.write(failures, relative, text);
    }
    if let Err(error) = xtask::gate::write_maps(fixture.root()) {
        failures.push(format!("write_maps failed on the fixture: {error:?}"));
    }
    fixture
}

#[test]
fn program_over_budget_cases() {
    let mut failures = Vec::new();
    let fixture = slow_repository(&mut failures);
    // The first run builds the crate, so it takes at least two seconds against a budget of 0.
    fixture.write(&mut failures, "gate-budget.txt", "quick 0\n");
    let over = run_program(&mut failures, fixture.root(), &["gate", "quick"], "");
    expect(
        &mut failures,
        "B3 a quick gate that takes longer than its budget does not pass",
        &(over.code == Some(0)),
        &false,
    );
    expect(
        &mut failures,
        "B3 a quick gate over its budget says so with the rule",
        &over.said.contains("over the budget of 0 s (B3)"),
        &true,
    );
    fixture.write(&mut failures, "gate-budget.txt", "quick 30\n");
    let within = run_program(&mut failures, fixture.root(), &["gate", "quick"], "");
    expect(
        &mut failures,
        "B3 the same quick gate within its budget passes",
        &within.code,
        &Some(0),
    );
    fixture.remove(&mut failures);
    finish(&failures);
}
