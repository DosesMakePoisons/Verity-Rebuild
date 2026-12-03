//! Starts the gate program. All the work is in the library.

use std::path::Path;
use std::process::ExitCode;

use xtask::error::GateError;
use xtask::gate::{self, Level};
use xtask::{hook, report};

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let root = Path::new(".");
    let outcome = match words.as_slice() {
        ["maps"] => gate::write_maps(root).map(|()| true),
        ["gate", word] => match Level::from_word(word) {
            Some(level) => gate::run_gate(root, level),
            None => Err(GateError::Usage),
        },
        ["hook", guard] => return run_guard(root, guard),
        _ => Err(GateError::Usage),
    };
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(cause) => {
            report::say(&format!("gate program: {cause}"));
            ExitCode::from(2)
        }
    }
}

/// Runs one guard. The tooling treats exit code 2 as "block this action" and shows the
/// reason written to the error stream.
fn run_guard(root: &Path, guard: &str) -> ExitCode {
    let blocked = ExitCode::from(2);
    match guard {
        "old-code" => {
            let request = std::io::read_to_string(std::io::stdin()).unwrap_or_default();
            let Some(place) = hook::names_old_place(&request) else {
                return ExitCode::SUCCESS;
            };
            report::warn(&format!(
                "blocked: {place} holds old code or old notes (guide A2)"
            ));
            blocked
        }
        "gate-lock" if hook::gate_is_running(root) => {
            report::warn("blocked: a gate is running in this worktree (guide B7)");
            blocked
        }
        _ => ExitCode::SUCCESS,
    }
}
