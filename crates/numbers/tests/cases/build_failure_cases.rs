//! The build-failure case (plan section 8; the lead's answers C1 and C14): mistakes the types
//! must make impossible to write, each shown not to build. Decision 10 (a length and a count
//! of child steps never mix), Gen 2 (a value is made only by its checked maker), Chi 9 (an
//! unrounded count is never read back or compared), Skw 1 (an angle and a skew never mix) and
//! Rnd 1 (a rounding's whole result cannot be dropped).
//!
//! A throwaway workspace is written under the system's temporary folder, named for this
//! process and this case (X5), with one small crate per mistake, since the compiler stops at
//! the first failing pass, and one control crate with every mistake put right. Each uses
//! `verity-numbers` by path. One `cargo check --workspace --keep-going --offline` is run; each
//! mistake must be named in a "could not compile" line, and every error in its own crate must
//! be the one its rule expects (review finding 3), so a mistake that fails for another reason
//! fails the case. The control must not be named, or the case proves nothing (X6). The folder
//! is removed at the end. The child runs without inherited compiler flags, because the Deep
//! gate's `--cap-lints` would turn the denied lint into a warning and the dropped rounding
//! would build. Task list group K-Build.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::{expect, finish};

/// The lines every crate opens with.
const HEAD: &str = "#![deny(unused_must_use)]\n#![allow(dead_code, unused_imports, unused_variables)]\n\nuse verity_numbers::angle::Angle;\nuse verity_numbers::child_steps::ChildSteps;\nuse verity_numbers::decimal::Decimal;\nuse verity_numbers::length::Length;\nuse verity_numbers::ratio::Ratio;\nuse verity_numbers::refusal::Refusal;\nuse verity_numbers::rounding::{Cause, Direction, ExactLoss, Loss, Rounded, Rounding};\nuse verity_numbers::skew::Skew;\nuse verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};\n\n";

/// The words of the compiler's message that name each reason a mistake must fail for. They
/// are matched rather than the error codes or the field names, because the words are what the
/// compiler keeps from one version to the next and the field names are each build's own
/// (plan s5). A privacy probe must fail because a field is private ("is private", "are
/// private"); a mixing, because the types do not match ("mismatched types", or for `==`
/// between two types "can't compare"); a comparison of a type with no `==`, because the
/// operation "cannot be applied"; a dropped rounding, because it "must be used".
const PRIVATE: &[&str] = &["private"];
const MISMATCHED: &[&str] = &["mismatched types"];
const NOT_COMPARABLE: &[&str] = &["mismatched types", "can't compare"];
const NO_EQUALITY: &[&str] = &["cannot be applied"];
const MUST_BE_USED: &[&str] = &["must be used"];

/// Each mistake: its crate's name, the case, the words its error must hold, and the body that
/// must not build. The privacy probes name no field: `T { ..value }` builds only when every
/// field of `T` is public, whatever the fields are called (review finding 3). It shows that at
/// least one field is private, not that none is public.
const MISTAKES: [(&str, &str, &[&str], &str); 16] = [
    (
        "length_plus_child_steps",
        "N7 decision 10 a length plus child steps does not build, for mismatched types",
        MISMATCHED,
        "pub fn mistake() -> Result<Length, Refusal> { Length::ZERO.plus(ChildSteps::ZERO) }\n",
    ),
    (
        "length_equals_child_steps",
        "N7 decision 10 a length compared with child steps does not build, for mismatched types",
        NOT_COMPARABLE,
        "pub fn mistake() -> bool { Length::ZERO == ChildSteps::ZERO }\n",
    ),
    (
        "child_rounded_with_length_origin",
        "N7 decision 10 an unrounded child-step count rounded with a length origin does not build, for mismatched types",
        MISMATCHED,
        "pub fn mistake(rounding: Rounding) -> bool { UnroundedChildSteps::new(ChildSteps::ZERO).round(Length::ZERO, rounding).is_ok() }\n",
    ),
    (
        "angle_plus_skew",
        "N5 Skw 1 an angle plus a skew does not build, for mismatched types",
        MISMATCHED,
        "pub fn mistake(skew: Skew) -> Angle { Angle::new_by_whole_turns(0).plus(skew) }\n",
    ),
    (
        "ratio_rebuilt",
        "N4 Gen 2 a ratio written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake() -> Result<Ratio, Refusal> { let made = Ratio::new(1, 1)?; Ok(Ratio { ..made }) }\n",
    ),
    (
        "length_rebuilt",
        "N1 Gen 2 a length written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake() -> Length { Length { ..Length::ZERO } }\n",
    ),
    (
        "child_steps_rebuilt",
        "N7 Gen 2 a count of child steps written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake() -> ChildSteps { ChildSteps { ..ChildSteps::ZERO } }\n",
    ),
    (
        "unrounded_length_rebuilt",
        "N7 Chi 9 Gen 2 an unrounded length written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake() -> UnroundedLength { UnroundedLength { ..UnroundedLength::new(Length::ZERO) } }\n",
    ),
    (
        "unrounded_child_steps_rebuilt",
        "N7 Chi 9 Gen 2 an unrounded count of child steps written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake() -> UnroundedChildSteps { UnroundedChildSteps { ..UnroundedChildSteps::new(ChildSteps::ZERO) } }\n",
    ),
    (
        "decimal_rebuilt",
        "N8 Gen 2 a decimal written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake() -> Result<Decimal, Refusal> { let made = Decimal::new(0, 0)?; Ok(Decimal { ..made }) }\n",
    ),
    (
        "angle_rebuilt",
        "N5 Gen 2 an angle written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake() -> Angle { Angle { ..Angle::new_by_whole_turns(0) } }\n",
    ),
    (
        "skew_rebuilt",
        "N5 Gen 2 a skew written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake() -> Result<Skew, Refusal> { let made = Skew::new(0)?; Ok(Skew { ..made }) }\n",
    ),
    (
        "exact_loss_rebuilt",
        "N3 Gen 2 an exact loss written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake(steps: ChildSteps, rounding: Rounding) -> Result<Option<ExactLoss>, Refusal> { let made = steps.to_length(rounding)?; Ok(match made.lost() { Loss::Exact(exact) => Some(ExactLoss { ..exact }), Loss::Mark(_) => None }) }\n",
    ),
    (
        "rounded_rebuilt",
        "N3 Gen 2 a rounding's result written by struct update does not build: a field is private",
        PRIVATE,
        "pub fn mistake(steps: ChildSteps, rounding: Rounding) -> Result<Rounded<Length>, Refusal> { let made = steps.to_length(rounding)?; Ok(Rounded { ..made }) }\n",
    ),
    (
        "unrounded_compared",
        "N7 Chi 9 two unrounded counts compared do not build: == cannot be applied",
        NO_EQUALITY,
        "pub fn mistake() -> bool { UnroundedLength::new(Length::ZERO) == UnroundedLength::new(Length::ZERO) }\n",
    ),
    (
        "rounding_dropped",
        "N3 Rnd 1 a rounding whose `Rounded` is dropped after `?` does not build: it must be used",
        MUST_BE_USED,
        "pub fn mistake(steps: ChildSteps, rounding: Rounding) -> Result<(), Refusal> { steps.to_length(rounding)?; Ok(()) }\n",
    ),
];

/// Every mistake put right, in one crate, which must build: each value made by its checked
/// maker and read through its accessors.
const CONTROL: &str = "pub fn plus() -> Result<Length, Refusal> { Length::ZERO.plus(Length::ZERO) }\npub fn equal() -> bool { Length::ZERO == Length::ZERO }\npub fn origin(rounding: Rounding) -> bool { UnroundedChildSteps::new(ChildSteps::ZERO).round(ChildSteps::ZERO, rounding).is_ok() }\npub fn angles() -> Angle { Angle::new_by_whole_turns(0).plus(Angle::new_by_whole_turns(0)) }\npub fn skews(skew: Skew) -> Skew { skew.negate() }\npub fn makers() -> Result<(Ratio, Length, ChildSteps, Decimal, Angle, Skew), Refusal> { Ok((Ratio::new(1, 1)?, Length::new(0)?, ChildSteps::new(0)?, Decimal::new(0, 0)?, Angle::new(0)?, Skew::new(0)?)) }\npub fn unrounded() -> (UnroundedLength, UnroundedChildSteps) { (UnroundedLength::new(Length::ZERO), UnroundedChildSteps::new(ChildSteps::ZERO)) }\npub fn exact(steps: ChildSteps, rounding: Rounding) -> Result<i128, Refusal> { Ok(match steps.to_length(rounding)?.lost() { Loss::Exact(exact) => exact.top(), Loss::Mark(_) => 0 }) }\npub fn read() -> Result<i64, Refusal> { let rounding = Rounding { direction: Direction::Nearest, cause: Cause::Scale }; Ok(UnroundedLength::new(Length::ZERO).round(Length::ZERO, rounding)?.result().count()) }\npub fn kept(steps: ChildSteps, rounding: Rounding) -> Result<i64, Refusal> { let kept = steps.to_length(rounding)?; Ok(kept.result().count()) }\n";

/// The control crate's name.
const CONTROL_NAME: &str = "every_mistake_put_right";

/// Writes the throwaway workspace into `root`.
fn write_workspace(root: &Path, failures: &mut Vec<String>) {
    let numbers = env!("CARGO_MANIFEST_DIR");
    let names: Vec<&str> = MISTAKES
        .iter()
        .map(|(name, _, _, _)| *name)
        .chain([CONTROL_NAME])
        .collect();
    let members = names
        .iter()
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<String>>()
        .join(", ");
    let mut files = vec![(
        "Cargo.toml".to_owned(),
        format!("[workspace]\nresolver = \"3\"\nmembers = [{members}]\n"),
    )];
    let bodies = MISTAKES
        .iter()
        .map(|(name, _, _, body)| (*name, *body))
        .chain([(CONTROL_NAME, CONTROL)]);
    for (name, body) in bodies {
        let manifest = format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[dependencies]\nverity-numbers = {{ path = '{numbers}' }}\n"
        );
        files.push((format!("{name}/Cargo.toml"), manifest));
        files.push((format!("{name}/src/lib.rs"), format!("{HEAD}{body}")));
    }
    for (relative, text) in files {
        let path = relative
            .split('/')
            .fold(root.to_path_buf(), |path, piece| path.join(piece));
        let made = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&path, text));
        if let Err(error) = made {
            failures.push(format!("K-Build: {relative} not written: {error}"));
        }
    }
}

/// The error lines `cargo` gave for the crate `name`: those that begin with its folder.
fn error_lines<'said>(said: &'said str, name: &str) -> Vec<&'said str> {
    said.lines()
        .filter(|line| {
            let line = line.trim_start();
            let in_crate =
                line.starts_with(&format!("{name}\\")) || line.starts_with(&format!("{name}/"));
            in_crate && line.contains("error")
        })
        .collect()
}

/// Checks what `cargo` said: each mistake named in a "could not compile" line, with at least
/// one error of its own, and every one of its errors holding its expected words; and the
/// control not named.
fn check_said(said: &str, failures: &mut Vec<String>) {
    let named = |name: &str| said.contains(&format!("could not compile `{name}`"));
    for (name, case, words, _) in MISTAKES {
        let lines = error_lines(said, name);
        let wrong: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|line| !words.iter().any(|word| line.contains(word)))
            .collect();
        let got = (named(name), !lines.is_empty(), wrong);
        expect(failures, case, &got, &(true, true, Vec::new()));
    }
    let control_checked = said.contains(&format!("Checking {CONTROL_NAME}"));
    expect(
        failures,
        "X6 the control, every mistake put right, builds",
        &(control_checked, named(CONTROL_NAME)),
        &(true, false),
    );
}

/// Takes from the child the target folder and every way compiler flags reach a child `cargo`:
/// the general ones, and any `CARGO_TARGET_<triple>_RUSTFLAGS`.
fn remove_inherited_settings(command: &mut Command) {
    for name in [
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_RUSTFLAGS",
    ] {
        command.env_remove(name);
    }
    for (name, _) in std::env::vars_os() {
        let per_target = name
            .to_str()
            .is_some_and(|name| name.starts_with("CARGO_TARGET_") && name.ends_with("_RUSTFLAGS"));
        if per_target {
            command.env_remove(name);
        }
    }
}

#[test]
fn build_failure_cases() {
    let mut failures = Vec::new();
    let root = std::env::temp_dir().join(format!(
        "verity-numbers-{}-build-failure",
        std::process::id()
    ));
    if root.exists()
        && let Err(error) = fs::remove_dir_all(&root)
    {
        failures.push(format!("K-Build: an old folder was not removed: {error}"));
    }
    write_workspace(&root, &mut failures);
    let mut command = Command::new(env!("CARGO"));
    command
        .args([
            "check",
            "--workspace",
            "--keep-going",
            "--offline",
            "--message-format=short",
        ])
        .current_dir(&root);
    remove_inherited_settings(&mut command);
    let run = command.output();
    match run {
        Ok(output) => {
            let said = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            let before = failures.len();
            check_said(&said, &mut failures);
            if failures.len() > before {
                failures.push(format!("what cargo said: {said}"));
            }
        }
        Err(error) => failures.push(format!("K-Build: cargo could not be run: {error}")),
    }
    if let Err(error) = fs::remove_dir_all(&root) {
        failures.push(format!(
            "K-Build: the throwaway folder was not removed: {error}"
        ));
    }
    finish(&failures);
}
