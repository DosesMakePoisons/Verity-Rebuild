//! Shared row storage for immutable Document revisions.
//!
//! Used by: Document and replay.

use crate::order::Order;
use crate::{Identity, Own, Row};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A live thing whose ordered members share storage with earlier revisions.
/// Used by: `Document::row`, whole-state validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveRow {
    /// Stable identity used for lookups, references and writes.
    /// Used by: author changes, validation, replay and borrowed row readers.
    pub id: Identity,
    /// Authored fields and kind of this thing.
    /// Used by: author changes, validation, replay and borrowed row readers.
    pub own: Own,
    pub(crate) members: Order,
}

impl LiveRow {
    /// Visits the members of list one in author order without materializing a copy.
    /// Used by: `Document::dockets`, `Document::pages`, validation and order readers.
    pub fn order(&self) -> impl Iterator<Item = Identity> + '_ {
        self.members.iter()
    }

    /// Copies all fields and lists into the transport representation.
    /// Used by: `Document::snapshot`, reversible removals and Record transport callers.
    pub fn to_row(&self) -> Row {
        Row {
            id: self.id,
            own: self.own.clone(),
            order: self.order().collect(),
        }
    }

    pub(crate) fn from_row(row: Row) -> Self {
        Self {
            id: row.id,
            own: row.own,
            members: Order::from_slice(&row.order),
        }
    }

    pub(crate) fn fits(&self, row: &Row) -> bool {
        self.own == row.own && self.order().eq(row.order.iter().copied())
    }
}

/// Changing one row copies at most eight maps of at most 256 branches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Rows {
    children: BTreeMap<u8, Arc<Self>>,
    row: Option<Arc<LiveRow>>,
}

impl Rows {
    pub(crate) fn get(&self, id: Identity) -> Option<&LiveRow> {
        let mut node = self;
        for byte in id.value().to_be_bytes() {
            node = node.children.get(&byte)?;
        }
        node.row.as_deref()
    }

    pub(crate) fn set(&mut self, id: Identity, row: Option<LiveRow>) {
        self.replace(&id.value().to_be_bytes(), row.map(Arc::new));
    }

    fn replace(&mut self, bytes: &[u8], row: Option<Arc<LiveRow>>) {
        let Some((first, rest)) = bytes.split_first() else {
            self.row = row;
            return;
        };
        let child = Arc::make_mut(self.children.entry(*first).or_default());
        child.replace(rest, row);
        if child.children.is_empty() && child.row.is_none() {
            self.children.remove(first);
        }
    }

    pub(crate) fn ordered<'rows>(&'rows self, ordered: &mut Vec<&'rows LiveRow>) {
        ordered.extend(self.row.as_deref());
        for child in self.children.values() {
            child.ordered(ordered);
        }
    }
}
