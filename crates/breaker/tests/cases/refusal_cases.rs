//! Every refusal caused, every number at its published limit and one past it, and the order of
//! the checks (task T13; the brief, section 6; readings 3, 4, 13, 21, 22 and 29; X1, X2, X4). The
//! rows are in `fixtures/refusals.cases`. A row expects an answer, or a refusal by its published
//! name; a refusal is seen by both the name the case writer copies for its variant and the name
//! the build gives it, so a wrong variant and a wrong name each fail. Under Exact, Exact is made
//! first, then the request, then the paragraph is broken; no row has a fault in Exact's fields
//! and in the request at once, so that order of the case's own making decides nothing.

use super::request_text::{Written, parts};
use super::seen::{Outcome, RefusalSeen, refused, run, run_exact};
use super::test_scheme::TestScheme;
use super::{expect, finish};

const ROWS: &str = include_str!("../fixtures/refusals.cases");

/// What a case compares of an outcome: that it is an answer, or its refusal.
type Verdict = Result<(), RefusalSeen>;

/// The verdict of an outcome.
fn verdict(outcome: Outcome) -> Verdict {
    outcome.map(|_| ())
}

/// The outcome of a written request under the scheme the row names.
fn outcome(written: &Written<'_>, scheme: &str) -> Result<Outcome, String> {
    if scheme == "exact" {
        return run_exact(written);
    }
    let scheme = TestScheme::named(scheme)?;
    Ok(run(parts(written)?, &scheme))
}

/// What the row expects: an answer, or the refusal it names.
fn wanted(text: &'static str) -> Verdict {
    if text == "answer" {
        return Ok(());
    }
    refused(text)
}

/// One row cut into its case, its request, its scheme and what it expects.
fn cut(row: &'static str) -> Option<(&'static str, Written<'static>, &'static str, &'static str)> {
    let mut columns = row.split(" | ");
    let case = columns.next()?;
    let written = Written {
        pieces: columns.next()?,
        widths: columns.next()?,
        settings: columns.next()?,
    };
    Some((case, written, columns.next()?, columns.next()?))
}

#[test]
fn refusal_table_cases() {
    let mut failures = Vec::new();
    let rows = ROWS
        .lines()
        .map(str::trim)
        .filter(|row| !row.is_empty() && !row.starts_with('#'));
    for text in rows {
        let Some((case, written, scheme, want)) = cut(text) else {
            failures.push(format!("{text}: the row cannot be read"));
            continue;
        };
        let got = outcome(&written, scheme).map(verdict);
        expect(&mut failures, case, &got, &Ok(wanted(want)));
    }
    finish(&failures);
}
