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
    pub(super) fn advance(&mut self, entry: Joined<'_>, header_present: bool) -> Outcome {
        if self.stopped {
            return Outcome::Unchanged;
        }
        let result = self
            .apply(entry, header_present)
            .unwrap_or_else(Outcome::Failed);
        self.stopped = matches!(result, Outcome::Failed(_) | Outcome::Unsupported);
        result
    }
    fn apply(&mut self, entry: Joined<'_>, header_present: bool) -> Result<Outcome, Issue> {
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
                let document = snapshot::restore_document(record, first, self.time)?;
                self.journal.changes.start(&document);
                self.journal.starting_snapshot = Some(entry.head);
                self.journal.can_replay = header_present
                    && record.content.first().and_then(SnapshotReason::parse)
                        == Some(SnapshotReason::First);
                self.document = Some(document);
                Ok(Outcome::Applied)
            }
            (1 | 2, _) => Err(RULES),
            _ => self.change(entry),
        }
    }
    fn change(&mut self, entry: Joined<'_>) -> Result<Outcome, Issue> {
        let (Some(document), Some(first)) = (&self.document, &self.first) else {
            return Ok(Outcome::Unsupported);
        };
        let Some(next) = self.journal.apply(entry, first, document)? else {
            return Ok(Outcome::Unsupported);
        };
        self.document = Some(next);
        Ok(Outcome::Applied)
    }
    pub(super) fn finish(self) -> (Option<Document>, Option<Actor>, Option<i64>, Progress) {
        (self.document, self.first, self.time, self.journal)
    }
}
