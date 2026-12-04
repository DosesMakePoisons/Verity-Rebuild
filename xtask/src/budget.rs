//! Reading each gate's time budget from `gate-budget.txt` (build guide B3).
//!
//! Every gate has a budget, so a budget that cannot be found is a failure of the gate, never
//! a check left out. Judging a gate's time against its budget is the gate's own work.
//!
//! Used by: `gate.rs`.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::gate::Level;

/// The file that holds each gate's time budget, as lines of a level and whole seconds.
const BUDGET_FILE: &str = "gate-budget.txt";

/// Reads the time budget for `level`, in whole seconds, from `gate-budget.txt` under `root`.
/// The level's line is its word and the number, such as `full 60`, separated by spaces.
///
/// # Errors
///
/// Every gate has a budget (build guide B3), so each way of not finding one is an error,
/// given as the gate's failure line:
/// - `gate-budget.txt is missing (B3)` when there is no such file;
/// - `gate-budget.txt could not be read: <cause> (B3)` when it exists but cannot be read;
/// - `gate-budget.txt has no budget for <level> (B3)` when no line starts with the level's
///   word;
/// - `gate-budget.txt has more than one budget for <level> (B3)` when two lines do;
/// - `gate-budget.txt: "<line>" is not a whole number of seconds (B3)` when the line holds
///   anything but its word and one whole number that fits in a `u64`.
///
/// Used by: `gate::run_gate`, and the test cases in `tests/cases.rs`.
pub fn budget(root: &Path, level: Level) -> Result<u64, String> {
    let text = match fs::read_to_string(root.join(BUDGET_FILE)) {
        Ok(text) => text,
        Err(cause) if cause.kind() == ErrorKind::NotFound => {
            return Err(format!("{BUDGET_FILE} is missing (B3)"));
        }
        Err(cause) => return Err(format!("{BUDGET_FILE} could not be read: {cause} (B3)")),
    };
    let word = level.word();
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| line.split_whitespace().next() == Some(word))
        .collect();
    let line = match lines.as_slice() {
        [line] => line.trim(),
        [] => return Err(format!("{BUDGET_FILE} has no budget for {word} (B3)")),
        [..] => {
            return Err(format!(
                "{BUDGET_FILE} has more than one budget for {word} (B3)"
            ));
        }
    };
    let not_whole = || format!("{BUDGET_FILE}: \"{line}\" is not a whole number of seconds (B3)");
    let mut numbers = line.split_whitespace().skip(1);
    match (numbers.next(), numbers.next()) {
        (Some(seconds), None) => seconds.parse().map_err(|_| not_whole()),
        _ => Err(not_whole()),
    }
}
