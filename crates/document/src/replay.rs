//! Apply checked writes to a private Document revision and publish it after validation.
//!
//! Used by: author commands and Record.

use crate::validation::holds_locally;
use crate::{Document, Finding, Identity, LiveRow, Own, Refusal, Row};
use std::collections::BTreeMap;

/// Record's direction for a complete group of writes.
/// Used by: `Document::replay`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Original order and values.
    /// Used by: `Document::apply` and Record forward replay.
    Forward,
    /// Reverse order, restoring the earlier values.
    /// Used by: Record backward replay and the Document cases.
    Backward,
}

/// The four saved shapes used by Document and Record.
/// Used by: `Outcome::Done`, `Document::replay`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Write {
    /// A whole thing made.
    /// Used by: thing creation, removal reversal and Record.
    Made(Row),
    /// A whole thing removed.
    /// Used by: thing deletion, creation reversal and Record.
    Removed(Row),
    /// Replaced own fields, with both values.
    /// Used by: project, docket and format changes and Record.
    Own {
        /// Thing whose fields change.
        /// Used by: `Document::replay` and the Record write interface.
        id: Identity,
        /// Own fields before the change.
        /// Used by: `Document::replay` and the Record write interface.
        earlier: Own,
        /// Own fields after the change.
        /// Used by: `Document::replay` and the Record write interface.
        new: Own,
    },
    /// Owner, one-based list number, zero-based place, earlier items and new items.
    /// Used by: docket and page order changes and Record.
    List {
        /// Thing owning the list.
        /// Used by: `Document::replay` and the Record write interface.
        id: Identity,
        /// One-based list number.
        /// Used by: `Document::replay` and the Record write interface.
        list: u8,
        /// Zero-based splice position.
        /// Used by: `Document::replay` and the Record write interface.
        place: usize,
        /// Items removed from this position.
        /// Used by: `Document::replay` and the Record write interface.
        earlier: Vec<Identity>,
        /// Items inserted at this position.
        /// Used by: `Document::replay` and the Record write interface.
        new: Vec<Identity>,
    },
}

/// Failure of a write to fit or of the final trial state to validate.
/// Used by: `Document::replay` and Record recovery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    /// The first write that fails to fit, including a change to an imported reference's asset.
    /// Used by: `Document::replay` write-fit reporting.
    Refused(Refusal),
    /// Every distinct final-state finding.
    /// Used by: `Document::replay` final validation reporting.
    Broken(Vec<Finding>),
}

#[derive(Clone, Copy)]
struct ListPlace {
    id: Identity,
    list: u8,
    place: usize,
}

impl Document {
    /// Applies a complete change in one direction, checking each earlier value.
    ///
    /// # Errors
    /// The first write that fails to fit or rebinds an imported reference names its owner
    /// or row in the requested direction. A fitting group with an invalid final state
    /// gives all sorted findings. Both failures preserve the input.
    /// Used by: `Document::apply`, Record and the Document cases.
    pub fn replay(&self, writes: &[Write], direction: Direction) -> Result<Self, ReplayError> {
        let mut trial = self.clone();
        // A removed imported reference keeps its asset binding throughout this group.
        let mut removed_originals = BTreeMap::new();
        let put = |write| trial.put(write, direction, &mut removed_originals);
        match direction {
            Direction::Forward => writes.iter().try_for_each(put),
            Direction::Backward => writes.iter().rev().try_for_each(put),
        }
        .map_err(ReplayError::Refused)?;
        if holds_locally(self, &trial, writes) {
            return Ok(trial);
        }
        let findings = trial.findings();
        if findings.is_empty() {
            Ok(trial)
        } else {
            Err(ReplayError::Broken(findings))
        }
    }

    fn put(
        &mut self,
        write: &Write,
        direction: Direction,
        removed_originals: &mut BTreeMap<Identity, Identity>,
    ) -> Result<(), Refusal> {
        match (write, direction) {
            (Write::Made(row), Direction::Forward) | (Write::Removed(row), Direction::Backward) => {
                self.make_row(row, removed_originals)
            }
            (Write::Removed(row), Direction::Forward) | (Write::Made(row), Direction::Backward) => {
                self.remove_row(row, removed_originals)
            }
            (Write::Own { id, earlier, new }, Direction::Forward)
            | (
                Write::Own {
                    id,
                    earlier: new,
                    new: earlier,
                },
                Direction::Backward,
            ) => self.replace_own(*id, earlier, new),
            (
                Write::List {
                    id,
                    list,
                    place,
                    earlier,
                    new,
                },
                Direction::Forward,
            )
            | (
                Write::List {
                    id,
                    list,
                    place,
                    earlier: new,
                    new: earlier,
                },
                Direction::Backward,
            ) => self.splice(
                ListPlace {
                    id: *id,
                    list: *list,
                    place: *place,
                },
                earlier,
                new,
            ),
        }
    }

    fn splice(
        &mut self,
        address: ListPlace,
        earlier: &[Identity],
        new: &[Identity],
    ) -> Result<(), Refusal> {
        let ListPlace { id, list, place } = address;
        let mut changed = self.row(id).ok_or(Refusal::DoesNotFit(id))?.clone();
        if list != 1 || !matches!(changed.own, Own::Project(_) | Own::Docket(_)) {
            return Err(Refusal::DoesNotFit(id));
        }
        changed.members = changed
            .members
            .spliced(place, earlier, new)
            .ok_or(Refusal::DoesNotFit(id))?;
        self.rows.set(id, Some(changed));
        Ok(())
    }

    fn make_row(
        &mut self,
        row: &Row,
        removed_originals: &BTreeMap<Identity, Identity>,
    ) -> Result<(), Refusal> {
        if self.rows.get(row.id).is_some() {
            return Err(Refusal::DoesNotFit(row.id));
        }
        if let Own::Original { asset, .. } = row.own
            && removed_originals
                .get(&row.id)
                .is_some_and(|old| *old != asset)
        {
            return Err(Refusal::DoesNotFit(row.id));
        }
        self.counter = self.counter.including(row.id);
        self.index.insert_row(row.id, &row.own);
        self.rows.set(row.id, Some(LiveRow::from_row(row.clone())));
        Ok(())
    }

    fn remove_row(
        &mut self,
        row: &Row,
        removed_originals: &mut BTreeMap<Identity, Identity>,
    ) -> Result<(), Refusal> {
        if !self.row(row.id).is_some_and(|live| live.fits(row)) {
            return Err(Refusal::DoesNotFit(row.id));
        }
        if let Own::Original { asset, .. } = row.own {
            removed_originals.insert(row.id, asset);
        }
        self.index.remove_row(row.id, &row.own);
        self.rows.set(row.id, None);
        Ok(())
    }

    fn replace_own(&mut self, id: Identity, before: &Own, after: &Own) -> Result<(), Refusal> {
        let mut row = self.rows.get(id).ok_or(Refusal::DoesNotFit(id))?.clone();
        if row.own != *before || !before.is_replacement_allowed(after) {
            return Err(Refusal::DoesNotFit(row.id));
        }
        self.index.replace_own(id, before, after);
        row.own.clone_from(after);
        self.rows.set(id, Some(row));
        Ok(())
    }
}
