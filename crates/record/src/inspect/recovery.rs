//! Reports physical damage and the state retained after a replay stop.
//! Used by: the captured-file scanner and its open result.
use super::{assets, chain::Link, state::Outcome};
use crate::RecordRefusal;
use crate::types::finding;
use crate::wire::{Part, PartKind};
use crate::{InTheWay, Position};
use crate::{Report, SealedRecord};

/// Only this stage owns the evidence needed to place findings.
#[derive(Default)]
pub(super) struct Evidence {
    pub(super) report: Report,
    pub(super) neighbors: assets::Neighbors,
    pub(super) assets: std::collections::BTreeMap<crate::digest::Fingerprint, Vec<Part>>,
    previous: Option<u64>,
    numbered_findings: usize,
    tail: Option<u64>,
}

/// A chain decision and the result of applying this record, without its saved bytes.
pub(super) struct Decision {
    pub(super) head: SealedRecord,
    pub(super) link: Option<Link>,
    pub(super) outcome: Outcome,
}

impl Evidence {
    /// Retain framed asset locations. The content is authenticated on demand.
    pub(super) fn asset(&mut self, part: Part) {
        self.neighbors.asset(part.seal);
        self.assets.entry(part.seal).or_default().push(part);
    }
    pub(super) fn has_record(&self) -> bool {
        self.previous.is_some()
    }
    pub(super) fn new(captured_len: u64) -> Self {
        Self {
            report: Report {
                captured_len,
                ..Report::default()
            },
            ..Self::default()
        }
    }
    /// A part at zero can prove the header absent without leaving a byte gap.
    pub(super) fn part(&mut self, start: u64, part: Part, number: Option<u64>) {
        if part.offset == 0 && part.kind != Some(PartKind::Header) {
            self.report.findings.push(finding(
                RecordRefusal::HeaderUnsound,
                (0, 0),
                (None, number),
                InTheWay::None,
            ));
        }
        if let Some(next) = number {
            self.neighbors.record(next);
            self.number_findings(next);
        }
        self.run(start, part.offset, number);
        if number.is_some() {
            self.tail = None;
            self.numbered_findings = self.report.findings.len();
        }
    }

    /// A broken link has zero extent. A failed application has the full record extent.
    pub(super) fn record(
        &mut self,
        start: u64,
        part: Part,
        Decision {
            head,
            link,
            outcome,
        }: Decision,
    ) {
        self.part(start, part, link.map(|_| head.number));
        match link {
            None => {
                self.out_of_turn(part);
                return;
            }
            Some(Link::Break(reason)) => {
                self.problem((part.offset, 0), head.number, (reason, InTheWay::None));
            }
            Some(Link::BeyondBreak) => {}
            Some(Link::Joined) => {
                self.report.last_joined = Some(head);
                self.outcome(
                    head,
                    (part.offset, part.end.saturating_sub(part.offset)),
                    outcome,
                );
                self.verified(part);
            }
        }
        self.previous = Some(head.number);
    }
    pub(super) fn verified(&mut self, part: Part) {
        if self.report.verified_end == part.offset {
            self.report.verified_end = part.end;
        }
    }

    /// Report the replay result at the extent of its own record.
    fn outcome(
        &mut self,
        head: crate::SealedRecord,
        extent: (u64, u64),
        outcome: super::state::Outcome,
    ) {
        match outcome {
            Outcome::Unchanged => {}
            Outcome::Applied => self.report.state_at = Some(head),
            Outcome::Unsupported => self.stop(extent.0, Some(head.number)),
            Outcome::Failed(issue) => self.problem(extent, head.number, issue),
        }
    }
    fn stop(&mut self, offset: u64, number: Option<u64>) {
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
            self.tail.get_or_insert(start);
            RecordRefusal::UnsoundRun
        };
        self.report.findings.push(finding(
            name,
            (start, end.saturating_sub(start)),
            (self.previous, next),
            InTheWay::None,
        ));
    }
    /// Keep the first incomplete tail position when no later record supplied a number.
    pub(super) fn trailing_damage(&mut self) {
        if let Some(offset) = self.tail {
            self.stop(offset, None);
        }
    }
    /// Opn 5 and 8. Skipped records have an extent, but supply neither neighbor.
    fn out_of_turn(&mut self, part: Part) {
        self.report.findings.push(finding(
            RecordRefusal::RecordOutOfTurn,
            (part.offset, part.end.saturating_sub(part.offset)),
            (self.previous, None),
            InTheWay::None,
        ));
    }
    /// Fill only outstanding right neighbors. Never overwrite a break's own number.
    fn number_findings(&mut self, next: u64) {
        for entry in self.report.findings.iter_mut().skip(self.numbered_findings) {
            entry.after.get_or_insert(next);
        }
    }
    fn problem(&mut self, extent: (u64, u64), number: u64, issue: crate::journal::Issue) {
        let after = if extent.1 > 0 { None } else { Some(number) };
        let neighbors = (self.previous, after);
        self.report
            .findings
            .push(finding(issue.0, extent, neighbors, issue.1));
        self.stop(extent.0, Some(number));
    }
    pub(super) fn recovery_warning(&self) -> Option<String> {
        let first_finding = self.report.findings.first()?;
        let mut warning = match self.report.verified_end {
            0 => format!(
                "{} At byte {}. The file could not be verified from the start.",
                first_finding.refusal.sentence, first_finding.offset
            ),
            end => format!(
                "{} At byte {}. The first {end} bytes verified.",
                first_finding.refusal.sentence, first_finding.offset
            ),
        };
        if let InTheWay::Field {
            kind, group, slot, ..
        } = first_finding.refusal.cause
        {
            use std::fmt::Write;
            write!(warning, " Kind {kind}, {group:?} field {slot}.").ok()?;
        }
        let Some(head) = self.report.state_at else {
            return Some(warning);
        };
        Some(format!(
            "{warning} Showing record {}. Any edits beyond this revision remain unverified.",
            head.number
        ))
    }
}
