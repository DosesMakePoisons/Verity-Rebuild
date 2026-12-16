//! Exact Numbers mutation exemptions ruled on by the owner on 2026-12-11.
//! Used by: `faults.rs` after cargo-mutants finishes, and the gate cases.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use crate::report;
use crate::steps::StepResult;

// Each record is the exact cargo-mutants log header, including identity and unified diff.
const RULINGS: &str = include_str!("../../.cargo/approved-survivors.txt");
// cargo-mutants 27 reports baseline failures and timeouts with different exit codes.
const MISSED_MUTATIONS: i32 = 2;

/// Applies the owner's rulings only to a completed run whose sole failure was missed mutants.
/// A successful exemption prints the raw mutation report, including every surviving name.
pub fn apply(root: &Path, step: &mut StepResult) {
    if step.exit_code == Some(MISSED_MUTATIONS) {
        match matches_rulings(&root.join("target/mutants.out"), &step.output) {
            Ok(true) => {
                report::say(&step.output);
                report::say("All reported survivors match the owner's exact exemptions.");
                step.passed = true;
            }
            Ok(false) => {}
            Err(error) => report::warn(&format!("could not verify mutation exemptions: {error}")),
        }
    }
}

fn matches_rulings(folder: &Path, output: &str) -> io::Result<bool> {
    let missed = fs::read_to_string(folder.join("missed.txt"))?;
    let names: BTreeSet<_> = missed.lines().collect();
    let reported: BTreeSet<_> = output
        .lines()
        .filter_map(|line| line.strip_prefix("MISSED "))
        .map(|line| line.trim_start().rsplit_once(" in ").map(|(name, _)| name))
        .collect::<Option<_>>()
        .unwrap_or_default();
    if names.is_empty() || names != reported {
        return Ok(false);
    }
    let rulings: BTreeSet<_> = RULINGS
        .split("\n===\n")
        .filter_map(|record| record.split_once("\n\n*** mutation diff:\n"))
        .collect();
    let mut verified = BTreeSet::new();
    for entry in fs::read_dir(folder.join("log"))? {
        let raw = fs::read_to_string(entry?.path())?.replace("\r\n", "\n");
        if let Some((name, diff)) = mutation_record(&raw)
            && rulings.contains(&(name, diff))
        {
            verified.insert(name.to_owned());
        }
    }
    Ok(names.iter().all(|name| verified.contains(*name)))
}

fn mutation_record(log: &str) -> Option<(&str, &str)> {
    let header = log.strip_prefix("\n*** ")?;
    let (name, rest) = header.split_once("\n\n*** mutation diff:\n")?;
    let (diff, _) = rest.split_once("\n\n*** ")?;
    Some((name, diff))
}
