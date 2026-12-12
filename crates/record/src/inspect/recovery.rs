//! Reports physical damage and the state retained after a replay stop.
//! Used by: the captured-file scanner and its open result.
use super::Walk;
use crate::RecordRefusal;
use crate::types::finding;
use crate::wire::Part;
use crate::{InTheWay, Position};

impl Walk<'_> {
    pub(super) fn stop(&mut self, offset: u64, number: Option<u64>) {
        self.report
            .first_unapplied
            .get_or_insert(Position { offset, number });
    }
    /// Opn 2 and 6. A byte gap ends verification, but only the records decide what joins.
    pub(super) fn run(&mut self, start: u64, end: u64, next: Option<u64>) {
        if start == end {
            return;
        }
        let name = if start == 0 {
            RecordRefusal::HeaderUnsound
        } else {
            RecordRefusal::UnsoundRun
        };
        self.report.findings.push(finding(
            name,
            (start, end.saturating_sub(start)),
            (self.previous.map(|p| p.number), next),
            InTheWay::None,
        ));
    }
    /// Keep the first incomplete tail position when no later record supplied a number.
    pub(super) fn trailing_damage(&mut self) {
        if let Some(gap) = self
            .report
            .findings
            .iter()
            .skip(self.numbered_findings)
            .find(|f| f.name == RecordRefusal::UnsoundRun.name())
        {
            self.stop(gap.offset, None);
        }
    }
    /// Opn 5 and 8. Skipped records have an extent, but supply neither neighbor.
    pub(super) fn out_of_turn(&mut self, part: Part) {
        self.report.findings.push(finding(
            RecordRefusal::RecordOutOfTurn,
            (part.offset, part.end.saturating_sub(part.offset)),
            (self.previous.map(|p| p.number), None),
            InTheWay::None,
        ));
    }
    /// Fill only outstanding right neighbors. Never overwrite a break's own number.
    pub(super) fn number_findings(&mut self, next: u64) {
        for entry in self.report.findings.iter_mut().skip(self.numbered_findings) {
            entry.after.get_or_insert(next);
        }
    }
    pub(super) fn problem(
        &mut self,
        extent: (u64, u64),
        number: u64,
        issue: crate::journal::Issue,
    ) {
        let after = if extent.1 > 0 && self.journal.as_ref().is_some_and(|p| p.changes.is_some()) {
            None
        } else {
            Some(number)
        };
        let neighbors = (self.previous.map(|p| p.number), after);
        self.report
            .findings
            .push(finding(issue.0, extent, neighbors, issue.1));
        self.stop(extent.0, Some(number));
    }
    pub(super) fn recovery_warning(&self) -> Option<String> {
        let f = self.report.findings.first()?;
        let mut warning = match self.report.verified_end {
            0 => format!(
                "{} At byte {}. The file could not be verified from the start.",
                f.sentence, f.offset
            ),
            end => format!(
                "{} At byte {}. The first {end} bytes verified.",
                f.sentence, f.offset
            ),
        };
        if self.journal.as_ref().is_some_and(|p| p.changes.is_some())
            && let InTheWay::Field {
                kind, group, slot, ..
            } = f.cause
        {
            use std::fmt::Write;
            write!(warning, " Kind {kind}, {group:?} field {slot}.").ok()?;
        }
        let Some(head) = self.report.state_at else {
            return Some(warning);
        };
        if self.journal.as_ref().is_some_and(|p| p.changes.is_some()) {
            return Some(format!(
                "{warning} Showing record {}. Any edits beyond this revision remain unverified.",
                head.number
            ));
        }
        Some(format!("{warning} Showing record {}.", head.number))
    }
}
