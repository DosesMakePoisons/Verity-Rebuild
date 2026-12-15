//! Fixed UTF-8 answer lines for the first written read. A view never prints a project seal.
//! Used by: hosts forwarding output to a tool or script without interpreting it.

use super::{
    Capture, DocketView, Facts, FormatUsers, NotAsked, ReadError, Replay, Revision, Scope,
};
use std::fmt::{self, Write};
use verity_document::Identity;

impl Capture {
    /// Write a whole-project reply requiring complete replay. The host binds the project.
    /// Use the typed interface for recovery inspection or to keep decision evidence.
    ///
    /// # Errors
    /// Returns a sink failure. Syntax errors and read refusals are written as outcomes.
    /// Used by: trusted text adapters.
    pub fn write_read(&self, expected: Revision, text: &str, out: &mut impl Write) -> fmt::Result {
        let state = self.revision();
        let request = match FormatUsers::parse(text) {
            Ok(request) => request,
            Err(error) => return unreadable(out, state, &error),
        };
        let answer = match request.in_project(self, expected, Replay::Complete) {
            Ok(answer) => answer,
            Err(error) => return refused(out, state, &error),
        };
        let Facts::Users(rows) = answer.facts() else {
            return Err(fmt::Error);
        };
        header(out, state, "done")?;
        listing(out, Scope::Project, true, rows)
    }
}

impl DocketView<'_> {
    /// Write an answer within this view. The host retains its binding to the state.
    ///
    /// # Errors
    /// Returns a sink failure. The output reports syntax and grant refusals separately.
    /// Used by: restricted text adapters.
    pub fn write_read(&self, text: &str, out: &mut impl Write) -> fmt::Result {
        let request = match FormatUsers::parse(text) {
            Ok(request) => request,
            Err(error) => return unreadable(out, None, &error),
        };
        match request.in_docket(self) {
            Ok(answer) => {
                header(out, None, "done")?;
                listing(
                    out,
                    answer.complete_in(),
                    answer.replay_complete(),
                    answer.users(),
                )
            }
            Err(error) => refused(out, None, &error),
        }
    }
}

/// The opening state belongs to the host, independent of untrusted request text.
/// Used by: every written outcome.
fn header(out: &mut impl Write, state: Option<Revision>, outcome: &str) -> fmt::Result {
    writeln!(out, "answer: 1\noutcome: {outcome}\ntrial: no")?;
    if let Some(base) = state {
        write!(out, "state: {}:", base.applied.number)?;
        for byte in base.applied.seal {
            write!(out, "{byte:02x}")?;
        }
        writeln!(out)?;
    }
    Ok(())
}

/// Emit coverage even when there are no rows. Preserve the native author order.
/// Used by: successful format-user reads.
fn listing(
    out: &mut impl Write,
    scope: Scope,
    complete: bool,
    rows: &[(Identity, Identity)],
) -> fmt::Result {
    match scope {
        Scope::Project => writeln!(out, "complete-in: project")?,
        Scope::Docket(docket) => writeln!(out, "complete-in: {}", docket.value())?,
    }
    writeln!(
        out,
        "replay: {}",
        if complete { "complete" } else { "prefix" }
    )?;
    for (page, format) in rows {
        writeln!(out, "user: {} {}", page.value(), format.value())?;
    }
    Ok(())
}

/// Keep the original part and cause, including Document's offending thing.
/// Used by: a valid request which could not be answered.
fn refused(out: &mut impl Write, state: Option<Revision>, error: &ReadError) -> fmt::Result {
    header(out, state, "refused")?;
    writeln!(out, "part: {}\nname: {}", error.part(), error.name())?;
    let sentence = match error {
        ReadError::DifferentRevision => "The requested revision differs from the current one.",
        ReadError::IncompleteReplay => "Only part of the history could be applied.",
        ReadError::OutsideGrant => "The request is outside the granted scope.",
        ReadError::Document(reason) => {
            if let Some(id) = reason.thing() {
                writeln!(out, "in-the-way: thing {}", id.value())?;
            }
            reason.sentence()
        }
    };
    write!(out, "sentence: ")?;
    quoted(out, sentence)
}

/// A syntax problem precedes any question to the document.
/// Used by: readers rejecting a written request.
fn unreadable(out: &mut impl Write, state: Option<Revision>, error: &NotAsked<'_>) -> fmt::Result {
    header(out, state, "not-asked")?;
    writeln!(out, "name: {}", error.name)?;
    write!(out, "word: ")?;
    quoted(out, error.word)
}

/// Escape only the scalars required by the written grammar, ending with one LF.
/// Used by: refusal sentences and untrusted words.
fn quoted(out: &mut impl Write, text: &str) -> fmt::Result {
    out.write_char('"')?;
    for ch in text.chars() {
        match ch {
            '"' | '\\' => write!(out, "\\{ch}")?,
            '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{2028}' | '\u{2029}' => {
                write!(out, "\\u{{{:X}}}", u32::from(ch))?;
            }
            _ => out.write_char(ch)?,
        }
    }
    writeln!(out, "\"")
}
