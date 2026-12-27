//! Task T15: the answer writer for the two builds (roster W1; X12; B3). For fixed seeds it makes
//! small requests from `draws.rs`, and from a share of them a request with one number put out of
//! its range, and writes what the build gives for each in one plain text form: the request, then
//! its refusal by name, or its method, fallback reason, total, work and nothing left unplaced,
//! and each line's first piece, end, cost and findings. The same seed gives the same requests on
//! every machine, so the files two builds write can be compared line by line, on answers,
//! refusals and findings alike, through the public interface only.
//!
//! **Where it writes.** To the build folder Cargo hands an integration test
//! (`CARGO_TARGET_TMPDIR`, under the worktree's own build folder, B5), in a file named for the
//! run and this process, so that no two runs share a file (X5). The file's head states the seed
//! and the counts.
//!
//! **Its size.** The Full run makes 2,500 requests, which takes well under a second in a release
//! build; the Deep run makes twenty times as many and is marked to be run on its own
//! (`--ignored`), since no switch tells a test which gate runs it.
//!
//! **What it holds itself to,** so that it can fail: every answer's total is the sum of its
//! lines' costs (guide section 2, "Cost"); its lines follow on, each starting after the break
//! the one before it ends at, the last at the paragraph's end; its method is `first_fit` with no
//! fallback reason; and the file is written.

use std::fmt::Write as _;
use std::path::PathBuf;

use super::draws::{Drawn, corners, plain_words};
use super::finish;
use super::first_fit_reckoning::{EndOfLine, FindingSeen};
use super::seeded::Seeded;
use super::seen::{AnswerSeen, Outcome, run_exact};

/// The seed of every run.
const SEED: u64 = 20_261_222;

/// One run: its name, and its count of plain draws and of corner draws. One draw in four is
/// written again with one number out of its range.
const FULL: (&str, usize, usize) = ("full", 1_000, 1_000);

/// The Deep run, twenty times the Full one.
const DEEP: (&str, usize, usize) = ("deep", 20_000, 20_000);

/// The ways a draw is put out of range, one number each.
const OUT_OF_RANGE: usize = 8;

/// `drawn` with one number put out of its range, the `way`th of `OUT_OF_RANGE`.
fn out_of_range(drawn: &Drawn, way: usize) -> Drawn {
    let mut changed = drawn.clone();
    let add_setting = |settings: &str, pair: &str| {
        if settings == "-" {
            pair.to_owned()
        } else {
            format!("{settings} {pair}")
        }
    };
    match way {
        0 => changed.pieces = format!("b-1 {}", drawn.pieces),
        1 => changed.pieces = drawn.pieces.replacen(" s ", " s/-1/0 ", 1),
        2 => "none".clone_into(&mut changed.widths),
        3 => changed.settings = add_setting(&drawn.settings, "work=2000001"),
        4 => changed.settings = add_setting(&drawn.settings, "step=3175/4096"),
        5 => changed.pieces = format!("b5~1/0 {}", drawn.pieces),
        6 => changed.widths = format!("{},100+0/0/0/1/0/0", drawn.widths),
        _ => changed.settings = add_setting(&drawn.settings, "line=1001"),
    }
    changed
}

/// A finding written out.
fn finding_text(finding: &FindingSeen) -> String {
    match finding {
        FindingSeen::LastResortBreak => "last_resort_break".to_owned(),
        FindingSeen::Overrun(excess) => format!("overrun {excess}"),
    }
}

/// An end written out.
fn end_text(end: EndOfLine) -> String {
    match end {
        EndOfLine::Break(at) => at.to_string(),
        EndOfLine::ParagraphEnd => "paragraph end".to_owned(),
    }
}

/// The rules an answer breaks, of those the writer holds it to, each by its statement.
fn rules_broken(answer: &AnswerSeen) -> Vec<&'static str> {
    let mut failing = Vec::new();
    let sum = answer
        .lines
        .iter()
        .try_fold(0_i128, |sum, line| sum.checked_add(line.cost));
    if sum != Some(answer.total) {
        failing.push("the total is not the sum of the lines' costs");
    }
    let mut next = 0_usize;
    for line in &answer.lines {
        if line.first != next {
            failing.push("a line does not start after the break before it");
        }
        next = match line.end {
            EndOfLine::Break(at) => at.saturating_add(1),
            EndOfLine::ParagraphEnd => usize::MAX,
        };
    }
    if next != usize::MAX {
        failing.push("the last line does not end at the paragraph's end");
    }
    if answer.method != "first_fit" || answer.fallback.is_some() {
        failing.push("the method is not first_fit with no fallback reason");
    }
    failing
}

/// The outcome written out, after the request's own lines.
fn outcome_text(text: &mut String, outcome: &Outcome) -> Result<(), std::fmt::Error> {
    let answer = match outcome {
        Ok(answer) => answer,
        Err((name, given)) => return writeln!(text, "  refused {name} (named {given})"),
    };
    let fallback = answer.fallback.unwrap_or("none");
    let rest = answer
        .rest
        .map_or("none".to_owned(), |rest| rest.to_string());
    writeln!(
        text,
        "  method {}, fallback {fallback}, total {}, work {}, rest {rest}",
        answer.method, answer.total, answer.work
    )?;
    for (index, line) in answer.lines.iter().enumerate() {
        let findings: Vec<String> = line.findings.iter().map(finding_text).collect();
        let findings = if findings.is_empty() {
            "none".to_owned()
        } else {
            findings.join(", ")
        };
        writeln!(
            text,
            "  line {index}: first {}, end {}, cost {}, findings {findings}",
            line.first,
            end_text(line.end),
            line.cost
        )?;
    }
    Ok(())
}

/// The requests of one run, from the seed: its plain draws, its corner draws, and every fourth
/// draw again with one number out of range.
fn requests(plain: usize, corner: usize) -> Vec<(&'static str, Drawn)> {
    let mut seeded = Seeded::new(SEED);
    let mut made = Vec::new();
    for index in 0..plain.saturating_add(corner) {
        let (kind, drawn) = if index < plain {
            ("plain", plain_words(&mut seeded))
        } else {
            ("corner", corners(&mut seeded))
        };
        if index % 4 == 3 {
            made.push((
                "out of range",
                out_of_range(&drawn, (index / 4) % OUT_OF_RANGE),
            ));
        }
        made.push((kind, drawn));
    }
    made
}

/// Writes one run, and names what failed.
fn write_run((run, plain, corner): (&str, usize, usize)) -> Vec<String> {
    let mut failures = Vec::new();
    let made = requests(plain, corner);
    let refused = made.len().saturating_sub(plain).saturating_sub(corner);
    let mut text = format!(
        "Verity breaker answers (task T15), first fit under Exact\nrun {run}\nseed {SEED}\nrequests {} (plain {plain}, corner {corner}, out of range {refused})\n",
        made.len()
    );
    for (index, (kind, drawn)) in made.iter().enumerate() {
        let head = writeln!(
            text,
            "request {index} ({kind})\n  pieces {}\n  widths {}\n  settings {}",
            drawn.pieces, drawn.widths, drawn.settings
        );
        let outcome = run_exact(&drawn.written());
        let written = match &outcome {
            Ok(outcome) => head.and_then(|()| outcome_text(&mut text, outcome)),
            Err(why) => head.and_then(|()| writeln!(text, "  cannot be read: {why}")),
        };
        if written.is_err() {
            failures.push(format!("request {index}: its text cannot be formed"));
        }
        if let Ok(Ok(answer)) = &outcome {
            failures.extend(
                rules_broken(answer)
                    .iter()
                    .map(|rule| format!("guide s2 request {index}: {rule}")),
            );
        }
    }
    let name = format!("breaker_answers_{run}_{}.txt", std::process::id());
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    if let Err(why) = std::fs::write(&path, text) {
        failures.push(format!(
            "T15 the answers cannot be written to {}: {why}",
            path.display()
        ));
    }
    failures
}

#[test]
fn answer_writer_full() {
    finish(&write_run(FULL));
}

#[test]
#[ignore = "the Deep run of the answer writer, twenty times the Full one: run it with --ignored"]
fn answer_writer_deep() {
    finish(&write_run(DEEP));
}
