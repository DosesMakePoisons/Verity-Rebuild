//! Apply a joined record to the last accepted document (Opn 6 and 7).
//! Used by: the opening scan, which sends each result to the report.
use crate::grammar::{RecordKind, SnapshotReason};
use crate::journal::{Issue, Joined, Progress, RULES};
use crate::snapshot;
use crate::{Actor, InTheWay, RecordRefusal};
use verity_document::Document;

/// A roll alone supplies no document. Later records cannot heal a failed change.
pub(super) enum Outcome {
    Unchanged,
    Applied,
    Unsupported,
    Failed(Issue),
}

#[derive(Default)]
pub(super) struct Replay {
    journal: Progress,
    first: Option<Actor>,
    time: Option<i64>,
    document: Option<Document>,
    stopped: bool,
}

impl Replay {
    /// Keep validating physical history after the first application boundary.
    /// Used by: `inspect::decide`.
    pub(super) fn advance(&mut self, entry: Joined<'_>) -> Outcome {
        if self.stopped {
            return Outcome::Unchanged;
        }
        let result = self.apply(entry).unwrap_or_else(Outcome::Failed);
        self.stopped = matches!(result, Outcome::Failed(_) | Outcome::Unsupported);
        result
    }
    /// The first two records must supply the actor and a readable snapshot in order. Only a
    /// first snapshot can replay subsequent changes. The chain has checked the header link.
    /// Used by: `Replay::advance`.
    fn apply(&mut self, entry: Joined<'_>) -> Result<Outcome, Issue> {
        let record = entry.record;
        match (record.number, record.kind) {
            (1, RecordKind::Roll) => {
                self.first = Some(snapshot::parse_first_actor(record).ok_or(RULES)?);
                self.time = record.time;
                Ok(Outcome::Unchanged)
            }
            (2, RecordKind::Snapshot) => {
                let first = self
                    .first
                    .as_ref()
                    .ok_or((RecordRefusal::SnapshotUnreadable, InTheWay::None))?;
                let (document, history) = snapshot::restore_document(record, first, self.time)?;
                self.journal.changes = history;
                self.journal.starting_snapshot = Some(entry.head);
                self.journal.can_replay = record.content.first().and_then(SnapshotReason::parse)
                    == Some(SnapshotReason::First);
                self.document = Some(document);
                Ok(Outcome::Applied)
            }
            (1 | 2, _) => Err(RULES),
            _ => self.change(entry),
        }
    }
    /// Replace the document only after the whole change succeeds. Missing prerequisites or an
    /// unsupported change leave the earlier revision available.
    /// Used by: `Replay::apply`.
    fn change(&mut self, entry: Joined<'_>) -> Result<Outcome, Issue> {
        let (Some(document), Some(first)) = (&self.document, &self.first) else {
            return Ok(Outcome::Unsupported);
        };
        let Some(next) = self.journal.apply(entry, first, document)? else {
            return Ok(Outcome::Unsupported);
        };
        // Only successful changes reach here. Reconstruct record 2 once, while
        // the original rows are still available. Never bridge intervening parts.
        let interval = if entry.head.number == 3 {
            crate::write::ordinary_start(document, entry.record.project, self.time, first)
                .filter(|(start, _)| Some(start.head) == self.journal.starting_snapshot)
                .map(|(start, size)| (start.byte_len, crate::append::interval(size)))
        } else {
            self.journal.interval
        };
        let (offset, len) = entry.extent;
        self.journal.interval = interval
            .filter(|(end, _)| *end == offset)
            .map(|(_, left)| (offset.saturating_add(len), left.saturating_sub(len)));
        self.document = Some(next);
        Ok(Outcome::Applied)
    }
    /// Hand the checked revision, initial actor and time to the report builder together with
    /// any replay boundary.
    /// Used by: `inspect::finish`.
    pub(super) fn finish(self) -> (Option<Document>, Option<Actor>, Option<i64>, Progress) {
        (self.document, self.first, self.time, self.journal)
    }
}
