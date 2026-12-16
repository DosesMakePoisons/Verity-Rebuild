//! Bounded forward replay from an authenticated starting snapshot.
//! Used by: `Replay::apply` and `Progress::apply`.
mod saved;
use crate::digest::Fingerprint;
use crate::grammar::parse_source_name;
use crate::journal::{
    Issue, RULES, has_normalized_names, has_valid_given_items, is_known_source, replay_issue,
};
use crate::project::ThingKind;
use crate::snapshot::Record;
use std::collections::{BTreeMap, BTreeSet};
use verity_document::{Direction, Document, Identity, Own, Write};

#[derive(Debug, Default)]
pub(crate) struct History {
    ceiling: u64,
    kinds: BTreeMap<Identity, ThingKind>,
    assets: BTreeMap<Identity, Fingerprint>,
}

/// Identify the row whose final state must be compared with the starting document, including
/// rows made or removed in this change.
/// Used by: `GroupFacts::add`.
pub(crate) fn owner(write: &Write) -> Identity {
    match write {
        Write::Own { id, .. } | Write::List { id, .. } => *id,
        Write::Made(row) | Write::Removed(row) => row.id,
    }
}
/// Opn 11. Compare each surviving format's final requested binding with the published
/// revision, even if a different write cannot fit. A temporary detach may be restored.
/// Used by: `saved::decode`.
fn keeps_originals(before: &Document, writes: &[Write], removed: &BTreeSet<Identity>) -> bool {
    let mut checked = BTreeSet::new();
    for write in writes.iter().rev() {
        let Write::Own {
            id,
            new: Own::Format { original, .. },
            ..
        } = write
        else {
            continue;
        };
        if removed.contains(id) || !checked.insert(*id) {
            continue;
        }
        let Some(Own::Format {
            original: Some(prior),
            ..
        }) = before.row(*id).map(|row| &row.own)
        else {
            continue;
        };
        if original.as_ref() != Some(prior) {
            return false;
        }
    }
    true
}

#[derive(Debug, Default)]
struct GroupFacts {
    touched: BTreeSet<Identity>,
    removed: BTreeSet<Identity>,
    new_history: History,
}

impl GroupFacts {
    /// Collect the touched and removed identities for this change. Refuse reused numbers and
    /// changes to an asset's fingerprint before trying the writes on Document.
    /// Used by: `saved::decode`.
    fn add(&mut self, write: &Write, verified: &History) -> Result<(), Issue> {
        self.touched.insert(owner(write));
        match write {
            Write::Made(row) => self.new_history.reserve(row, verified.ceiling),
            Write::Removed(row) => {
                self.removed.insert(row.id);
                Ok(())
            }
            Write::Own {
                id,
                earlier: Own::Asset {
                    fingerprint: prior, ..
                },
                new: Own::Asset { fingerprint, .. },
            } if prior != fingerprint
                || verified
                    .assets
                    .get(id)
                    .is_some_and(|known| known != fingerprint) =>
            {
                Err(RULES)
            }
            Write::Own { .. } | Write::List { .. } => Ok(()),
        }
    }

    /// Except for the whole document, a source must exist before the change and cannot be made
    /// or removed by it.
    /// Used by: `saved::decode`.
    fn has_valid_name(&self, value: &crate::FieldValue, before: &Document) -> bool {
        let Some((number, list)) = parse_source_name(value) else {
            return false;
        };
        if (number, list) == (0, Some(0)) {
            return true;
        }
        let Some(id) = u64::try_from(number).ok().and_then(Identity::new) else {
            return false;
        };
        // After omitting all creations and removals, a name's owner and list kind
        // are the same at both boundaries of this fitting, forward Change.
        !self.new_history.kinds.contains_key(&id)
            && !self.removed.contains(&id)
            && is_known_source(before, value)
    }
}

impl History {
    /// Return asset IDs in identity order, including removed assets. Check liveness in the
    /// final revision before reporting missing bytes.
    /// Used by: `inspect::finish`.
    pub(crate) fn asset_ids(&self) -> impl Iterator<Item = Identity> + '_ {
        self.assets.keys().copied()
    }

    /// Keep the row's kind and any asset fingerprint beyond the lifetime of the row. Its number
    /// stays spent even after removal.
    /// Used by: `History::start`, `History::reserve`.
    fn remember(&mut self, id: Identity, own: &Own) {
        self.kinds.insert(id, ThingKind::of(own));
        self.ceiling = self.ceiling.max(id.value());
        if let Own::Asset { fingerprint, .. } = own {
            self.assets.insert(id, *fingerprint);
        }
    }
    /// New rows may arrive in any order. Reject numbers already spent on entry or claimed
    /// earlier in this change.
    /// Used by: `GroupFacts::add`.
    fn reserve(&mut self, row: &verity_document::Row, entry_ceiling: u64) -> Result<(), Issue> {
        if row.id.value() <= entry_ceiling || self.kinds.contains_key(&row.id) {
            return Err(RULES);
        }
        self.remember(row.id, &row.own);
        Ok(())
    }
    /// Borrow the checked rows by their saved identities, rejecting any out of order.
    /// Retain the spent ceiling even when the highest identity has been deleted.
    /// Used by: `snapshot::restore_document`.
    pub(crate) fn start(
        document: &Document,
        ceiling: u64,
        ids: impl Iterator<Item = Option<Identity>>,
    ) -> Option<Self> {
        let mut history = Self {
            ceiling,
            ..Self::default()
        };
        let mut previous = None;
        for candidate in ids {
            let id = candidate.filter(|id| previous.is_none_or(|last| *id > last))?;
            history.remember(id, &document.row(id)?.own);
            previous = Some(id);
        }
        Some(history)
    }

    /// Check the sources and writes, then replay the whole change. Reject an unchanged result
    /// or a lost original binding. A valid change with supplied inputs stops replay without
    /// committing its trial history.
    /// Used by: `Progress::apply`.
    pub(crate) fn apply(
        &mut self,
        record: &Record<'_>,
        document: &Document,
    ) -> Result<Option<(Document, Vec<Write>)>, Issue> {
        // Opn 6 and 11: a bad source or metadata refusal precedes any failure of fit.
        if !has_normalized_names(record.worked) || !has_valid_given_items(record.given) {
            return Err(RULES);
        }
        let (writes, facts) = saved::decode(self, record, document)?;
        let next = document
            .replay(&writes, Direction::Forward)
            .map_err(replay_issue)?;
        if facts
            .touched
            .iter()
            .all(|&id| next.row(id) == document.row(id))
        {
            return Err(RULES);
        }
        if !record.given.is_empty() {
            return Ok(None);
        }
        let added = facts.new_history;
        self.ceiling = self.ceiling.max(added.ceiling);
        self.kinds.extend(added.kinds);
        self.assets.extend(added.assets);
        Ok(Some((next, writes)))
    }
}

/// Opn 5. History must keep even the numbers no longer in the live rows.
#[test]
fn history_retains_spent_numbers_and_checks_strict_order() -> Result<(), String> {
    let view = crate::open_file(std::path::Path::new("tests/fixtures/atlas.bin"))
        .map_err(|error| error.refusal.name.to_owned())?;
    let ids = [
        Identity::PROJECT,
        Identity::STARTING_DOCKET,
        Identity::BASE_STYLE,
    ];
    let result =
        History::start(&view.document, 10, ids.into_iter().map(Some)).ok_or("ordered rows")?;
    assert_eq!(result.ceiling, 10);
    assert_eq!(result.kinds.len(), 3);
    let repeated = [Identity::PROJECT, Identity::PROJECT];
    assert!(History::start(&view.document, 10, repeated.into_iter().map(Some)).is_none());
    assert!(History::start(&view.document, 10, ids.into_iter().rev().map(Some)).is_none());
    Ok(())
}
