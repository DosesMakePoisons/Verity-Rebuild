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
        ["hook", guard] => return run_guard(guard),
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
/// reason written to the error stream. A guard name this program does not know blocks
/// every request, so a mistyped name in the hook settings cannot let actions through.
fn run_guard(guard: &str) -> ExitCode {
    let blocked = ExitCode::from(2);
    let request = std::io::read_to_string(std::io::stdin()).unwrap_or_default();
    match guard {
        "old-code" => {
            let Some(place) = hook::names_old_place(&request) else {
                return ExitCode::SUCCESS;
            };
            report::warn(&format!(
                "blocked: {place} holds old code or old notes (guide A2)"
            ));
            blocked
        }
        "gate-lock" => {
            let Some(reason) = gate_lock_reason(&request) else {
                return ExitCode::SUCCESS;
            };
            report::warn(&reason);
            blocked
        }
        "lead-only" => {
            let Some(word) = hook::history_change(&request) else {
                return ExitCode::SUCCESS;
            };
            if !hook::is_subagent(&request) {
                return ExitCode::SUCCESS;
            }
            report::warn(&format!(
                "blocked: only the lead runs git {word}, on the owner's word (roster A7)"
            ));
            blocked
        }
        unknown => {
            report::warn(&format!(
                "blocked: unknown guard {unknown}; check the hook settings"
            ));
            blocked
        }
    }
}

/// Why a running gate blocks this request, or `None` to let it pass (guide B7). A shell
/// command is judged by its working folder; any other request by the file it changes.
fn gate_lock_reason(request: &str) -> Option<String> {
    if let Some(folder) = hook::shell_folder(request) {
        let worktree = hook::locked_for_shell(&folder)?;
        return Some(format!(
            "blocked: a gate is running in {}; shell commands there wait until it ends (guide B7)",
            worktree.display()
        ));
    }
    let file = hook::edited_path(request)?;
    let worktree = hook::locked_worktree(&file)?;
    Some(format!(
        "blocked: a gate is running in {} (guide B7)",
        worktree.display()
    ))
}
