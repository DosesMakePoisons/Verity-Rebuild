//! Named cases for the gate lock and the guards that read it (build guide B7, and the agent
//! roster, section 7: a guard does not depend on any agent behaving well). Each case also
//! names the audit finding it was written for: an unknown guard name blocks (SWEEP_4A-02), a
//! lock that cannot be taken stops the gate (SWEEP_4A-01), and only a lock a gate still holds
//! blocks a worktree, so a gate that was killed leaves nothing in the way (DEEP_TOOLING-05).
//! The cases for the guards' probe name the review's findings: probes of a lock nobody holds
//! never block one another (G1), a gate can start while probes run (G2), and a lock path that
//! cannot be opened or tested counts as a running gate (G3).
//!
//! It also holds `hold_gate`, which the guard cases in the other files use to stand for a
//! running gate.

use std::path::Path;
use std::sync::Barrier;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, ScopedJoinHandle};

use xtask::error::GateError;
use xtask::gate::{self, GateLock, Level};
use xtask::hook;

use super::fixture::{Fixture, edit_request, json_path};
use super::shell_cases::bash_request;
use super::tree_cases::run_program;
use super::{expect, finish};

/// The start of the line a guard writes to the error stream when it is given a name it does
/// not know.
const UNKNOWN_GUARD: &str = "blocked: unknown guard";

/// The text the gate wrote to its lock before a lock had to be held to count, so a file
/// left by a gate that was killed may hold it.
const OLD_LOCK_TEXT: &str = "a gate is running";

/// How many threads probe the gate lock at the same moment in the probe cases.
const PROBE_THREADS: usize = 8;

/// How many probes each thread makes when every probe must find no gate.
const PROBES_EACH: usize = 200;

/// The most probes a thread makes while gates start, so the case ends even if it is never
/// told to stop.
const PROBE_LIMIT: usize = 5_000;

/// How many gates start, one after another, while the probes run.
const GATE_STARTS: usize = 50;

/// Takes the gate lock on `root`, as a running gate does, and reports a lock that cannot be
/// taken as a failing case. The lock is held until the value is dropped.
pub(crate) fn hold_gate(failures: &mut Vec<String>, root: &Path) -> Option<GateLock> {
    match GateLock::take(root) {
        Ok(lock) => Some(lock),
        Err(error) => {
            failures.push(format!(
                "B7 the gate lock on {} could not be taken: {error:?}",
                root.display()
            ));
            None
        }
    }
}

/// Whether `outcome` is the error for a file or folder that could not be used.
fn is_io_error<T>(outcome: &Result<T, GateError>) -> bool {
    matches!(outcome, Err(GateError::Io { .. }))
}

/// Whether one line of `text` starts with the unknown-guard refusal and names `name`.
fn names_unknown_guard(text: &str, name: &str) -> bool {
    text.lines()
        .any(|line| line.starts_with(UNKNOWN_GUARD) && line.contains(name))
}

/// Waits at `start` for the other threads, then probes the gate lock on `root` up to `limit`
/// times, stopping early once `keep_probing` is false. Hands back how many probes saw a
/// running gate.
fn probe(root: &Path, start: &Barrier, keep_probing: &AtomicBool, limit: usize) -> usize {
    start.wait();
    (0..limit)
        .take_while(|_| keep_probing.load(Ordering::Relaxed))
        .filter(|_| hook::gate_is_running(root))
        .count()
}

/// Waits for every thread in `threads` and hands back what each one that finished returned.
/// A thread that panicked hands back nothing, so it shows as a missing count.
fn join_all(threads: Vec<ScopedJoinHandle<'_, usize>>) -> Vec<usize> {
    threads
        .into_iter()
        .filter_map(|thread| thread.join().ok())
        .collect()
}

/// Takes and drops the gate lock on `root` `GATE_STARTS` times, as gates run one after
/// another, and reports each refused take as a failing case named `case`.
fn start_gates(failures: &mut Vec<String>, case: &str, root: &Path) {
    for start in 1..=GATE_STARTS {
        match GateLock::take(root) {
            Ok(lock) => drop(lock),
            Err(error) => failures.push(format!("{case}: start {start} refused: {error:?}")),
        }
    }
}

#[test]
fn program_unknown_guard_cases() {
    let mut failures = Vec::new();
    let folder = Fixture::new(&mut failures, "program-unknown-guard");
    // Harmless to every known guard: no old folder, no git, and no gate runs in the folder.
    let request = bash_request(&json_path(folder.root()));
    for name in ["gate_lock", "Gate-Lock", "lead_only", "old-codes"] {
        let ran = run_program(&mut failures, folder.root(), &["hook", name], &request);
        let case = format!("B7 SWEEP_4A-02 the unknown guard {name} blocks a harmless request");
        expect(&mut failures, &case, &ran.code, &Some(2));
        expect(
            &mut failures,
            &format!("{case}, naming the guard on the error stream"),
            &names_unknown_guard(&ran.error_output, name),
            &true,
        );
    }
    for name in ["old-code", "gate-lock", "lead-only"] {
        let got = run_program(&mut failures, folder.root(), &["hook", name], &request).code;
        expect(
            &mut failures,
            &format!("B7 SWEEP_4A-02 the known guard {name} still lets a harmless request pass"),
            &got,
            &Some(0),
        );
    }
    folder.remove(&mut failures);
    finish(&failures);
}

#[test]
fn gate_lock_missing_folder_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "gate-lock-no-build-folder");
    expect(
        &mut failures,
        "B7 SWEEP_4A-01 the worktree starts with no build folder",
        &fixture.at("target").exists(),
        &false,
    );
    let lock = GateLock::take(fixture.root());
    expect(
        &mut failures,
        "B7 SWEEP_4A-01 a missing build folder is made, so the lock is taken",
        &lock.is_ok(),
        &true,
    );
    expect(
        &mut failures,
        "B7 SWEEP_4A-01 the lock file exists in the build folder that was made",
        &fixture.at(hook::GATE_LOCK).is_file(),
        &true,
    );
    expect(
        &mut failures,
        "B7 SWEEP_4A-01 the edit guard sees the gate that made its build folder",
        &hook::gate_is_running(fixture.root()),
        &true,
    );
    drop(lock);
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn gate_lock_refused_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::repository(&mut failures, "gate-lock-refused");
    // A file where the build folder belongs: neither the folder nor the lock can be made.
    fixture.write(&mut failures, "target", "a file, not the build folder\n");
    let taken = GateLock::take(fixture.root());
    expect(
        &mut failures,
        "B7 SWEEP_4A-01 a lock that cannot be written is an error, not a warning",
        &is_io_error(&taken),
        &true,
    );
    drop(taken);
    expect(
        &mut failures,
        "B7 SWEEP_4A-01 the gate does not run when its lock cannot be taken",
        &is_io_error(&gate::run_gate(fixture.root(), Level::Quick)),
        &true,
    );
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn gate_lock_held_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "gate-lock-held");
    let lock_file = fixture.at(hook::GATE_LOCK);
    let lock = hold_gate(&mut failures, fixture.root());
    expect(
        &mut failures,
        "B7 DEEP_TOOLING-05 a lock a gate holds reads as a running gate",
        &hook::gate_is_running(fixture.root()),
        &true,
    );
    // The second take is refused only after a short retry, so this case may take up to about
    // a second.
    let second = GateLock::take(fixture.root());
    expect(
        &mut failures,
        "B7 DEEP_TOOLING-05 G2 a second gate cannot take a lock another gate holds",
        &is_io_error(&second),
        &true,
    );
    drop(second);
    expect(
        &mut failures,
        "B7 DEEP_TOOLING-05 the refused second gate leaves the first gate's lock in force",
        &(lock_file.is_file() && hook::gate_is_running(fixture.root())),
        &true,
    );
    drop(lock);
    expect(
        &mut failures,
        "B7 DEEP_TOOLING-05 no gate is running once the lock is dropped",
        &hook::gate_is_running(fixture.root()),
        &false,
    );
    expect(
        &mut failures,
        "B7 DEEP_TOOLING-05 the lock file is gone once the lock is dropped",
        &lock_file.exists(),
        &false,
    );
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn stale_gate_lock_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "gate-lock-stale");
    for (left, text) in [("an empty", ""), ("the old", OLD_LOCK_TEXT)] {
        fixture.write(&mut failures, hook::GATE_LOCK, text);
        let case = format!("B7 DEEP_TOOLING-05 {left} lock file nobody holds");
        expect(
            &mut failures,
            &format!("{case} is not a running gate"),
            &hook::gate_is_running(fixture.root()),
            &false,
        );
        let lock = GateLock::take(fixture.root());
        expect(
            &mut failures,
            &format!("{case} does not stop a new gate taking the lock"),
            &lock.is_ok(),
            &true,
        );
        expect(
            &mut failures,
            &format!("{case}, once taken by a new gate, reads as running"),
            &hook::gate_is_running(fixture.root()),
            &true,
        );
        drop(lock);
    }
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn program_stale_lock_cases() {
    let mut failures = Vec::new();
    let left = Fixture::repository(&mut failures, "program-stale-lock");
    left.write(&mut failures, hook::GATE_LOCK, OLD_LOCK_TEXT);
    // The program runs in a second folder, so only the request can place the action.
    let free = Fixture::new(&mut failures, "program-stale-lock-free");
    let cases = [
        (
            "B7 DEEP_TOOLING-05 a lock file left by a killed gate does not block a shell command",
            bash_request(&json_path(left.root())),
        ),
        (
            "B7 DEEP_TOOLING-05 a lock file left by a killed gate does not block an edit",
            edit_request(&json_path(&left.at("src/a.rs"))),
        ),
    ];
    for (case, request) in &cases {
        let got = run_program(&mut failures, free.root(), &["hook", "gate-lock"], request).code;
        expect(&mut failures, case, &got, &Some(0));
    }
    left.remove(&mut failures);
    free.remove(&mut failures);
    finish(&failures);
}

#[test]
fn shared_probe_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "gate-lock-shared-probes");
    fixture.write(&mut failures, hook::GATE_LOCK, "");
    let root = fixture.root();
    let start = &Barrier::new(PROBE_THREADS);
    let keep_probing = &AtomicBool::new(true);
    let busy = thread::scope(|scope| {
        let probes: Vec<_> = (0..PROBE_THREADS)
            .map(|_| scope.spawn(move || probe(root, start, keep_probing, PROBES_EACH)))
            .collect();
        join_all(probes)
    });
    let case = "B7 G1 probes of a lock nobody holds, made from several threads at once";
    expect(
        &mut failures,
        &format!("{case}: every probe thread finishes"),
        &busy.len(),
        &PROBE_THREADS,
    );
    expect(
        &mut failures,
        &format!("{case}: no probe blocks another, so none reads as a running gate"),
        &busy.iter().sum::<usize>(),
        &0,
    );
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn gate_starts_while_probed_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "gate-lock-probed-start");
    fixture.write(&mut failures, hook::GATE_LOCK, "");
    let root = fixture.root();
    // The probe threads and the thread that starts the gates.
    let start = &Barrier::new(PROBE_THREADS.saturating_add(1));
    let keep_probing = &AtomicBool::new(true);
    let case = "B7 G2 a gate takes a lock nobody holds while other threads probe it";
    // A probe made while a gate holds the lock may see that gate; only the takes are checked.
    let finished = thread::scope(|scope| {
        let probes: Vec<_> = (0..PROBE_THREADS)
            .map(|_| scope.spawn(move || probe(root, start, keep_probing, PROBE_LIMIT)))
            .collect();
        start.wait();
        start_gates(&mut failures, case, root);
        keep_probing.store(false, Ordering::Relaxed);
        join_all(probes).len()
    });
    expect(
        &mut failures,
        &format!("{case}: every probe thread finishes"),
        &finished,
        &PROBE_THREADS,
    );
    fixture.remove(&mut failures);
    finish(&failures);
}

#[test]
fn untestable_gate_lock_cases() {
    let mut failures = Vec::new();
    let fixture = Fixture::new(&mut failures, "gate-lock-folder");
    // A folder where the lock file belongs: it cannot be opened or tested as a lock.
    fixture.folder(&mut failures, hook::GATE_LOCK);
    expect(
        &mut failures,
        "B7 G3 the lock path is a folder before the guard looks",
        &fixture.at(hook::GATE_LOCK).is_dir(),
        &true,
    );
    expect(
        &mut failures,
        "B7 G3 a lock path that cannot be opened or tested counts as a running gate",
        &hook::gate_is_running(fixture.root()),
        &true,
    );
    expect(
        &mut failures,
        "B7 G3 a gate cannot take a lock whose path is a folder",
        &is_io_error(&GateLock::take(fixture.root())),
        &true,
    );
    fixture.remove(&mut failures);
    finish(&failures);
}
