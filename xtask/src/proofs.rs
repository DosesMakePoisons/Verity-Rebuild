//! The Deep gate's repetition cases (X10) and strict-double cases (X11), plus processor drawing (F8).
//! X15 runs the outside caption editor against the native command-line program.
//! Each package and profile runs separately so one cannot cover for an empty run.
//!
//! Used by: `gate.rs` and the gate cases.

use crate::steps::{self, StepResult};

/// A test name prefix in one package and one build profile.
///
/// Used by: `PROOFS`, `gate::run_gate` and the gate cases.
#[derive(Debug)]
pub struct Proof {
    package: &'static str,
    prefix: &'static str,
    profile: &'static [&'static str],
}

const X10: &str = "long_proof_x10_";
const X11: &str = "long_proof_x11_";

/// Repetition in Door, Shapes, Placement and Stand-in, processor drawing in Window,
/// saved bits in both Shapes builds and the outside caption exchange in the CLI.
///
/// Used by: `gate::run_gate` and the gate cases.
pub const PROOFS: &[Proof] = &[
    Proof {
        package: "verity-door",
        prefix: X10,
        profile: &[],
    },
    Proof {
        package: "verity-shapes",
        prefix: X10,
        profile: &[],
    },
    Proof {
        package: "verity-placement",
        prefix: X10,
        profile: &[],
    },
    Proof {
        package: "verity-window",
        prefix: "long_proof_f8_",
        profile: &[],
    },
    Proof {
        package: "verity-stand-in",
        prefix: X10,
        profile: &[],
    },
    Proof {
        package: "verity-shapes",
        prefix: X11,
        profile: &[],
    },
    Proof {
        package: "verity-shapes",
        prefix: X11,
        profile: &["--release"],
    },
    Proof {
        package: "verity-out-cli",
        prefix: "long_proof_x15_",
        profile: &[],
    },
];

impl Proof {
    /// The arguments for Cargo. Request named, uncoloured results even on a terminal.
    ///
    /// Used by: `run` and the gate cases.
    pub fn args(&self) -> Vec<&'static str> {
        let mut args = vec!["test", "--locked", "--all-features", "-p", self.package];
        args.extend_from_slice(self.profile);
        args.extend([
            self.prefix,
            "--",
            "--include-ignored",
            "--format",
            "pretty",
            "--color",
            "never",
        ]);
        args
    }

    /// Runs the proof under the gate watchdog and checks that it ran.
    ///
    /// Used by: `gate::run_gate`.
    pub(crate) fn run(&self) -> StepResult {
        let args = self.args();
        let mut step = steps::run(&format!("cargo {}", args.join(" ")), "cargo", &args);
        self.require_result(&mut step);
        step
    }

    /// Cargo can succeed with zero tests. Require a passing test whose own name starts
    /// with the prefix, even when Cargo's substring filter also finds unrelated cases.
    /// A failed command stays failed, including when an earlier case passed.
    ///
    /// Used by: `run` and the gate cases.
    pub fn require_result(&self, step: &mut StepResult) {
        let found = step.output.lines().any(|line| {
            line.strip_prefix("test ")
                .and_then(|rest| rest.strip_suffix(" ... ok"))
                .and_then(|name| name.rsplit("::").next())
                .is_some_and(|name| name.starts_with(self.prefix))
        });
        if !found {
            step.passed = false;
            step.output
                .push_str("\nNo passing proof with the required name prefix was reported.");
        }
    }
}
