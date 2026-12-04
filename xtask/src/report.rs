//! The one place the gate program writes to the screen.
//!
//! Every other file hands its text here, so the printing lints stay on everywhere else
//! (code standard, section 2).
//!
//! Used by: `gate.rs`, `steps.rs`, `faults.rs`, `main.rs`.

/// Writes one line to the screen.
#[allow(
    clippy::print_stdout,
    reason = "this module owns the gate program's output"
)]
pub fn say(line: &str) {
    println!("{line}");
}

/// Writes one line to the error stream. A guard's reason for blocking goes here, because
/// that is where the tooling reads it.
#[allow(
    clippy::print_stderr,
    reason = "this module owns the gate program's output"
)]
pub fn warn(line: &str) {
    eprintln!("{line}");
}
