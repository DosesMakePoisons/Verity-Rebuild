//! The tool's only output boundary. Stream without buffering an entire response.
//! Used by: command dispatch.

use std::{
    fmt::{self, Write},
    io,
};
use verity_door::{Capture, DISCOVERY_VERSION, Facts, FormatBatch, NotAsked, ReadError};

/// Convert sink failure to a formatting error and stop at that write.
/// Used by: Door's fixed line writers.
struct Sink<'a>(&'a mut dyn io::Write);

impl Write for Sink<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0.write_all(text.as_bytes()).map_err(|_| fmt::Error)
    }
}

/// Fixed lines always go to stdout. Ordinary errors go to stderr.
/// Used by: one tool run.
pub(super) struct Output<'a> {
    out: Sink<'a>,
    err: Sink<'a>,
    lines: bool,
}

impl<'a> Output<'a> {
    pub(super) fn new(out: &'a mut dyn io::Write, err: &'a mut dyn io::Write, lines: bool) -> Self {
        Self {
            out: Sink(out),
            err: Sink(err),
            lines,
        }
    }

    pub(super) fn finish(&mut self) -> io::Result<()> {
        self.out.0.flush()?;
        self.err.0.flush()
    }

    pub(super) fn exchange(&mut self, result: io::Result<String>) -> Result<u8, fmt::Error> {
        let error = match result {
            Ok(value) => {
                self.out.write_str(&value)?;
                return Ok(0);
            }
            Err(error) => error,
        };
        if self.lines {
            writeln!(self.out, "refused: exchange")?;
        } else {
            writeln!(self.err, "Refused: {error}")?;
        }
        Ok(
            if matches!(
                error.kind(),
                io::ErrorKind::InvalidData | io::ErrorKind::Other
            ) {
                1
            } else {
                3
            },
        )
    }

    pub(super) fn about(&mut self, version: bool) -> Result<u8, fmt::Error> {
        if version {
            writeln!(self.out, "verity {}", env!("CARGO_PKG_VERSION"))?;
        } else {
            writeln!(
                self.out,
                "verity inspect FILE\nverity discover FILE [OPERATION]\nverity read FILE REQUEST [--count]\nverity batch FILE REQUEST... [--count]\nverity view FILE ID\nverity view-mm FILE NAME\nverity preview FILE VIEW ACTOR\nverity accept FILE VIEW ACTOR TOKEN\nverity measure FILE NAME MM ACTOR\nverity apply-mm FILE NAME MM ACTOR TOKEN\nverity help | version\nUse --lines for fixed output.\nExample: verity read FILE \"read-format-users scope=project formats=[8]\" --count"
            )?;
        }
        Ok(0)
    }

    pub(super) fn syntax(&mut self, problem: &NotAsked<'_>) -> Result<u8, fmt::Error> {
        if self.lines {
            problem.write_lines(&mut self.out)?;
        } else {
            writeln!(self.err, "Not asked: {}", problem.name)?;
        }
        Ok(2)
    }

    pub(super) fn open_failure(
        &mut self,
        part: &str,
        name: &str,
        sentence: &str,
    ) -> Result<u8, fmt::Error> {
        if self.lines {
            writeln!(
                self.out,
                "answer: 1\noutcome: refused\ntrial: no\npart: {part}\nname: {name}"
            )?;
        } else {
            writeln!(self.err, "Refused: {sentence} ({part}/{name})")?;
        }
        Ok(3)
    }

    pub(super) fn inspect(&mut self, capture: &Capture) -> Result<u8, fmt::Error> {
        capture.write_inspection(&mut self.out)?;
        Ok(0)
    }

    pub(super) fn discover(
        &mut self,
        capture: &Capture,
        detail: Option<&str>,
    ) -> Result<u8, fmt::Error> {
        let operations = capture.operations();
        let Some(name) = detail else {
            self.list(&operations)?;
            return Ok(0);
        };
        let Some(op) = operations.iter().find(|op| op.name == name) else {
            return self.syntax(&NotAsked {
                name: "unknown_kind",
                word: name,
            });
        };
        writeln!(
            self.out,
            "discovery: {DISCOVERY_VERSION}\noperation: {}\nsupported: yes\npermitted: yes\navailable: {}\nscope: project",
            op.name,
            yes(op.available)
        )?;
        if !op.syntax.is_empty() {
            writeln!(
                self.out,
                "request: {} {}\nprojections: rows count",
                op.name, op.syntax
            )?;
        }
        Ok(0)
    }

    fn list(&mut self, operations: &[verity_door::Operation]) -> fmt::Result {
        writeln!(self.out, "discovery: {DISCOVERY_VERSION}")?;
        for op in operations {
            writeln!(
                self.out,
                "operation: {} available={}",
                op.name,
                yes(op.available)
            )?;
        }
        Ok(())
    }

    /// Keep opening evidence on the same stream as the outcome.
    /// Used by: all discovery and query outcomes. Inspection includes its own findings.
    pub(super) fn opening(&mut self, capture: &Capture, code: u8) -> Result<u8, fmt::Error> {
        let sink = if self.lines || code == 0 {
            &mut self.out
        } else {
            &mut self.err
        };
        if self.lines || capture.report().warning.is_some() {
            capture.write_findings(sink)?;
        }
        Ok(code)
    }

    pub(super) fn refusal(
        &mut self,
        capture: &Capture,
        error: &ReadError,
    ) -> Result<u8, fmt::Error> {
        if self.lines {
            error.write_lines(capture.revision(), &mut self.out)?;
        } else {
            writeln!(
                self.err,
                "Refused: {}/{}. Nothing changed.",
                error.part(),
                error.name()
            )?;
        }
        Ok(1)
    }

    pub(super) fn answers(&mut self, batch: &FormatBatch<'_>) -> Result<u8, fmt::Error> {
        if self.lines {
            batch.write_lines(&mut self.out)?;
        } else {
            batch
                .answers()
                .iter()
                .try_for_each(|answer| rows(&mut self.out, answer.facts()))?;
        }
        Ok(0)
    }
}

/// Human presentation of the same native facts, with an explicit empty result.
/// Used by: answer output.
fn rows(out: &mut impl Write, facts: &Facts<'_>) -> fmt::Result {
    match facts {
        Facts::UserCount(count) => writeln!(out, "Matching pages: {count}"),
        Facts::Users(users) => {
            writeln!(out, "Matching pages: {}", users.len())?;
            for (page, format) in users {
                writeln!(out, "Page {} uses format {}", page.value(), format.value())?;
            }
            Ok(())
        }
        Facts::Title(_) | Facts::Sources(_) | Facts::Places(_) => Err(fmt::Error),
    }
}

fn yes(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}
