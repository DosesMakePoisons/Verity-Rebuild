//! Fixed UTF-8 answer lines for the first written read. A view never prints a project seal.
//! Used by: hosts forwarding output to a tool or script without interpreting it.

use super::{
    Answer, Capture, DocketView, Facts, FormatUsers, NotAsked, Projection, Question, ReadError,
    Replay, Revision, Scope,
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
        match self.written_batch(expected, std::slice::from_ref(&request), Projection::Rows) {
            Ok(batch) => batch.write_lines(out),
            Err(error) => refused(out, state, &error),
        }
    }

    /// Adapt written format requests to one revision before exposing any answer.
    /// Native callers use `Self::ask_batch` directly with borrowed questions.
    ///
    /// # Errors
    /// A stale base, incomplete replay, docket request or invalid subject refuses the batch.
    /// Used by: single and repeated project reads.
    pub fn written_batch<'a>(
        &'a self,
        expected: Revision,
        requests: &'a [FormatUsers],
        projection: Projection,
    ) -> Result<FormatBatch<'a>, ReadError> {
        self.check_read(expected, Replay::Complete)?;
        let answers = requests
            .iter()
            .map(|request| self.answer(request.project_question(projection)?))
            .collect::<Result<_, _>>()?;
        Ok(FormatBatch { answers })
    }

    /// Describe the applied state and opening findings without reading any payload.
    ///
    /// # Errors
    /// Returns output failures. A partial replay is explicitly labeled.
    /// Used by: project inspection.
    pub fn write_inspection(&self, out: &mut impl Write) -> fmt::Result {
        header(out, self.revision(), "done")?;
        self.write_findings(out)?;
        self.write_state(out)
    }

    /// Write opening findings for a trusted project caller, including recovery evidence.
    ///
    /// # Errors
    /// Returns output failures.
    /// Used by: trusted inspection and CLI opening reports.
    pub fn write_findings(&self, out: &mut impl Write) -> fmt::Result {
        let report = self.report();
        writeln!(
            out,
            "word-owed: {}",
            if report.word_needed() { "yes" } else { "no" }
        )?;
        if let Some(warning) = &report.warning {
            write!(out, "recovery-warning: ")?;
            quoted(out, warning)?;
        }
        for finding in &report.findings {
            finding_line(out, finding)?;
        }
        Ok(())
    }

    /// Describe the replay boundary and any title available there.
    /// Used by: project inspection after reporting findings.
    fn write_state(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(
            out,
            "replay: {}",
            if self.replay_complete() {
                "complete"
            } else {
                "prefix"
            }
        )?;
        let Some(base) = self.revision() else {
            return Ok(());
        };
        let answer = self
            .ask(base, Replay::AllowPrefix, Question::Title)
            .map_err(|_| fmt::Error)?;
        if let Facts::Title(title) = answer.facts() {
            write!(out, "title: ")?;
            quoted(out, title)?;
        }
        Ok(())
    }
}

/// Checked results tied to the exact questions and capture.
/// Used by: hosts presenting native answers or streaming fixed lines.
pub struct FormatBatch<'a> {
    answers: Vec<Answer<'a>>,
}

impl FormatBatch<'_> {
    /// Borrow each native answer without copying rows or serializing them.
    /// Used by: readers retaining evidence and showing results.
    pub fn answers(&self) -> &[Answer<'_>] {
        &self.answers
    }

    /// Write one complete answer per request in argument order.
    ///
    /// # Errors
    /// Stop on the first sink error. Discard unfinished output.
    /// Used by: hosts streaming machine-readable replies.
    pub fn write_lines(&self, out: &mut impl Write) -> fmt::Result {
        self.answers
            .iter()
            .try_for_each(|answer| project_lines(out, answer))
    }
}

/// Print only the projections admitted by the format query.
/// Used by: the checked batch writer.
fn project_lines(out: &mut impl Write, answer: &Answer<'_>) -> fmt::Result {
    header(out, answer.capture().revision(), "done")?;
    match answer.facts() {
        Facts::Users(rows) => listing(out, Scope::Project, true, rows),
        Facts::UserCount(n) => writeln!(out, "complete-in: project\nreplay: complete\ncount: {n}"),
        Facts::Title(_) | Facts::Sources(_) | Facts::Places(_) => Err(fmt::Error),
    }
}

impl NotAsked<'_> {
    /// Write a pre-open diagnostic with a bounded echo of the offending word.
    ///
    /// # Errors
    /// Returns sink failures.
    /// Used by: hosts parsing before opening a file.
    pub fn write_lines(&self, out: &mut impl Write) -> fmt::Result {
        unreadable(out, None, self)
    }
}

impl ReadError {
    /// Write a project refusal using the host's current revision.
    ///
    /// # Errors
    /// Returns sink failures.
    /// Used by: project adapters after a refused batch.
    pub fn write_lines(&self, current: Option<Revision>, out: &mut impl Write) -> fmt::Result {
        refused(out, current, self)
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
        hex(out, &base.applied.seal)?;
        writeln!(out)?;
    }
    Ok(())
}

/// Distinguish absent assets even when their offsets coincide.
/// Used by: project findings.
fn finding_line(out: &mut impl Write, finding: &verity_record::FileFinding) -> fmt::Result {
    write!(
        out,
        "finding: {} {} {}",
        finding.refusal.name, finding.offset, finding.byte_count
    )?;
    if let verity_record::InTheWay::Fingerprint(bytes) = &finding.refusal.cause {
        write!(out, " fingerprint=")?;
        hex(out, bytes)?;
    }
    writeln!(out)
}

/// Write a fixed-width digest without building an intermediate string.
/// Used by: applied seals and asset fingerprints.
fn hex(out: &mut impl Write, bytes: &[u8]) -> fmt::Result {
    for byte in bytes {
        write!(out, "{byte:02x}")?;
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
    // One input byte can require six output bytes. Never echo a partial token.
    if error.word.len() > 1024 {
        return writeln!(out, "word-omitted: yes");
    }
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
