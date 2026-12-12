//! Reports physical damage and the state retained after a replay stop.
//! Used by: the captured-file scanner and its open result.
use super::Walk;
use crate::RecordRefusal;
use crate::types::finding;
use crate::{InTheWay, Position};

impl Walk<'_> {
    pub(super) fn stop(&mut self, offset: u64, number: Option<u64>) {
        self.report
            .first_unapplied
            .get_or_insert(Position { offset, number });
    }
    pub(super) fn run(&mut self, end: u64, next: Option<u64>) {
        let Some(start) = self.bad_start.take() else {
            return;
        };
        // An initial run can include more than the header. Record 1 joins the header's
        // fingerprint as worked from the project, whether or not the header's own part is
        // sound (Opn 5), so the run is reported and the records after it decide what joins.
        // Later runs also stop replay.
        let header = start == 0;
        let name = if header {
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
        if !header {
            self.chain_broken = true;
            self.stop(start, None);
        }
    }
    pub(super) fn problem(
        &mut self,
        extent: (u64, u64),
        number: u64,
        issue: crate::journal::Issue,
    ) {
        let after = if extent.1 > 0 && self.journal.as_ref().is_some_and(|p| p.changes.is_some()) {
            self.record_finding = Some(self.report.findings.len());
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
