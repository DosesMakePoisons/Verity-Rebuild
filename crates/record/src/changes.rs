//! Bounded forward replay from an authenticated starting snapshot.
//! Used by: native callers of `open_file` and the physical journal walker.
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

fn owner(write: &Write) -> Identity {
    match write {
        Write::Own { id, .. } | Write::List { id, .. } => *id,
        Write::Made(row) | Write::Removed(row) => row.id,
    }
}
fn has_kept_original(before: &Document, after: &Document, id: Identity) -> bool {
    let Some(Own::Format {
        original: Some(original),
        ..
    }) = before.row(id).map(|row| &row.own)
    else {
        return true;
    };
    after.row(id).is_none_or(|row| {
        matches!(&row.own,
        Own::Format { original: Some(kept), .. } if original == kept)
    })
}

#[derive(Debug, Default)]
struct GroupFacts {
    touched: BTreeSet<Identity>,
    removed: BTreeSet<Identity>,
    new_history: History,
}

impl GroupFacts {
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
    fn remember(&mut self, row: &verity_document::Row) {
        self.kinds.insert(row.id, ThingKind::of(&row.own));
        self.ceiling = self.ceiling.max(row.id.value());
        if let Own::Asset { fingerprint, .. } = row.own {
            self.assets.insert(row.id, fingerprint);
        }
    }
    fn reserve(&mut self, row: &verity_document::Row, entry_ceiling: u64) -> Result<(), Issue> {
        if row.id.value() <= entry_ceiling || self.kinds.contains_key(&row.id) {
            return Err(RULES);
        }
        self.remember(row);
        Ok(())
    }
    pub(crate) fn start(&mut self, document: &Document) {
        let snapshot = document.snapshot();
        self.ceiling = snapshot.counter;
        for row in snapshot.rows {
            self.remember(&row);
        }
    }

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
            || !facts
                .touched
                .iter()
                .all(|&id| has_kept_original(document, &next, id))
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
