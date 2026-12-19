//! Running one outside command as a step of the gate, with a watchdog beside it
//! (build guide B6).
//!
//! Used by: `gate.rs`, `faults.rs`, `proofs.rs`, and the gate cases.

use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use crate::report;

/// How long a step may run before the watchdog says so, and again each time after.
const QUIET_LIMIT: Duration = Duration::from_secs(180);

/// How one step went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepResult {
    /// The step's name.
    pub name: String,
    /// Whether the command reported success.
    pub passed: bool,
    /// The command's native exit code, absent if it could not run or was interrupted.
    pub exit_code: Option<i32>,
    /// How long it took, in whole seconds.
    pub seconds: u64,
    /// Everything the command wrote.
    pub output: String,
}

/// Runs `program` with `args` in the gate program's own working folder, as `run_in` does.
///
/// Used by: `faults::plant_faults`, `proofs::Proof::run`, and the exemption cases in
/// `xtask/tests/cases/exemption_cases.rs`.
pub fn run(name: &str, program: &str, args: &[&str]) -> StepResult {
    run_in(Path::new("."), name, program, args)
}

/// Runs `program` with `args` in `folder` and waits for it to end. The step is never killed
/// (build guide B7); the watchdog only reports. A program or folder that cannot be used
/// fails the step with no exit code and the output
/// `could not start {program} in {folder}: {cause}`.
///
/// Used by: `run`, `gate::Planned::run`, and the desktop cases in
/// `xtask/tests/cases/desktop_cases.rs`.
pub fn run_in(folder: &Path, name: &str, program: &str, args: &[&str]) -> StepResult {
    let started = Instant::now();
    let (finished, waiting) = mpsc::channel::<()>();
    let label = name.to_owned();
    let watchdog = thread::spawn(move || watch(&label, &waiting));
    let outcome = Command::new(program)
        .args(args)
        .current_dir(folder)
        .output();
    drop(finished);
    if watchdog.join().is_err() {
        report::say("watchdog: stopped unexpectedly");
    }
    let (exit_code, output) = match outcome {
        Ok(done) => {
            let mut text = String::from_utf8_lossy(&done.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&done.stderr));
            (done.status.code(), text)
        }
        Err(cause) => (
            None,
            format!("could not start {program} in {}: {cause}", folder.display()),
        ),
    };
    StepResult {
        name: name.to_owned(),
        passed: exit_code == Some(0),
        exit_code,
        seconds: started.elapsed().as_secs(),
        output,
    }
}

/// Reports each time the step has run another `QUIET_LIMIT`, until the step ends and the
/// channel closes.
fn watch(label: &str, waiting: &Receiver<()>) {
    let mut waited: u64 = 0;
    loop {
        match waiting.recv_timeout(QUIET_LIMIT) {
            Err(RecvTimeoutError::Timeout) => {
                waited = waited.saturating_add(QUIET_LIMIT.as_secs());
                report::say(&format!("watchdog: {label} still running after {waited} s"));
            }
            Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
