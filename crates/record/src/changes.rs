//! Bounded forward replay from an authenticated starting snapshot.
//! Used by: native callers of `inspect_changes` and the physical journal walker.
mod saved;
use crate::grammar::dependency;
use crate::journal::{
    Issue, Progress, RULES, name_exists, normalized_names, replay_issue, valid_given,
};
use crate::snapshot::Record;
use crate::{Cause, FileFailure, Head, Inspection, UnsupportedRecord};
pub(crate) use saved::{Declarations, SavedGroup};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use verity_document::{Direction, Document, Identity, Own, Write};

/// A read-only Document and the evidence for the accepted prefix of native Changes.
/// Used by: `inspect_changes`.
#[derive(Debug)]
pub struct ChangeInspection {
    /// Checked state, roll, optional snapshot time, retained asset access and physical evidence.
    /// Used by: `change_replay::read`.
    pub inspection: Inspection,
    /// Record number and seal of the checked base snapshot.
    /// Used by: `change_replay::read`.
    pub starting_snapshot: Head,
    /// The first authenticated operation outside this reader's coverage.
    /// Used by: `change_replay::read`.
    pub unsupported: Option<UnsupportedRecord>,
}

/// Checks one captured file extent and replays ordinary Changes from a reason-one snapshot.
/// # Errors
/// Returns physical read and whole-open version failures, or the evidence when no base is available.
/// Used by: `change_replay::read`, `tests/cases/post_coverage.rs`.
pub fn inspect_changes(path: &Path) -> Result<ChangeInspection, FileFailure> {
    let mut progress = Progress::for_changes();
    let inspection = crate::inspect::inspect(path, Some(&mut progress))?;
    let starting_snapshot = progress.starting_snapshot.ok_or_else(|| {
        FileFailure::record("working_fault", Cause::None).reported(&inspection.report)
    })?;
    Ok(ChangeInspection {
        inspection,
        starting_snapshot,
        unsupported: progress.unsupported,
    })
}

#[derive(Debug, Default)]
pub(crate) struct History {
    ceiling: u64,
    kinds: BTreeMap<Identity, u8>,
    assets: BTreeMap<Identity, [u8; 32]>,
    pub(crate) scan_kinds: Declarations,
}

fn kind_of(own: &Own) -> u8 {
    match own {
        Own::Project(_) => 1,
        Own::Docket(_) => 2,
        Own::Style(_) => 3,
        Own::Page(_) => 4,
        Own::Asset { .. } => 5,
        Own::Original { .. } => 6,
        Own::Format { .. } => 7,
    }
}
fn is_joinable(left: &Write, right: &Write) -> bool {
    match (left, right) {
        (Write::Own { id, .. }, Write::Own { id: other, .. }) => id == other,
        (
            Write::List {
                id,
                list,
                place: left_place,
                new,
                ..
            },
            Write::List {
                id: other,
                list: other_list,
                place: right_place,
                earlier,
                ..
            },
        ) => {
            id == other
                && list == other_list
                && *right_place <= left_place.saturating_add(new.len())
                && right_place.saturating_add(earlier.len()) >= *left_place
        }
        _ => false,
    }
}
fn owner(write: &Write) -> Identity {
    match write {
        Write::Own { id, .. } | Write::List { id, .. } => *id,
        Write::Made(row) | Write::Removed(row) => row.id,
    }
}
fn is_normal(writes: &[Write]) -> bool {
    !writes.is_empty()
        && writes.iter().all(|write| match write {
            Write::Own { earlier, new, .. } => earlier != new,
            Write::List { earlier, new, .. } => earlier != new,
            Write::Made(_) | Write::Removed(_) => true,
        })
        && !writes
            .windows(2)
            .any(|pair| matches!(pair, [left, right] if is_joinable(left, right)))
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
        let Some((number, list)) = dependency(value) else {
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
            && name_exists(before, value)
    }
}

impl History {
    fn remember(&mut self, row: &verity_document::Row) {
        self.kinds.insert(row.id, kind_of(&row.own));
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
        group: SavedGroup,
        document: &Document,
    ) -> Result<Option<Document>, Issue> {
        let writes = match group {
            SavedGroup::Writes(writes) => writes,
            SavedGroup::Populated(error) => return Err(crate::snapshot::issue(error)),
            SavedGroup::UnknownKind => return Ok(None),
        };
        if !is_normal(&writes) || !normalized_names(record.worked) || !valid_given(record.given) {
            return Err(RULES);
        }
        let mut facts = GroupFacts::default();
        for write in &writes {
            facts.add(write, self)?;
        }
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
            || !record
                .worked
                .iter()
                .all(|name| facts.has_valid_name(name, document))
        {
            return Err(RULES);
        }
        if !record.given.is_empty() {
            // Its Document remains unpublished, but the fitting group proves these row kinds.
            self.scan_kinds.confirm(facts.new_history.kinds);
            return Ok(None);
        }
        let added = facts.new_history;
        self.ceiling = self.ceiling.max(added.ceiling);
        self.kinds.extend(added.kinds);
        self.assets.extend(added.assets);
        Ok(Some(next))
    }
}
