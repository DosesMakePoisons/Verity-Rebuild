//! Shared row storage for immutable Document revisions.
//!
//! Used by: Document and replay.

use crate::order::Order;
use crate::{Identity, Own, Row};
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

/// Canonical prefix-compressed 16-way persistent radix tree (`#![forbid(unsafe_code)]`, CF-05).
/// For 16,000 sequential identities, lookup depth is at most 4 direct array hops instead of 8 ordered maps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Rows {
    root: Option<Arc<Node>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Node {
    Leaf {
        key: u64,
        row: Arc<LiveRow>,
    },
    Branch {
        /// Canonical prefix bits strictly above `shift + 4` (lower bits always zero).
        prefix: u64,
        /// Nibble shift (`0, 4, 8, ..., 60`).
        shift: u8,
        children: [Option<Arc<Node>>; 16],
    },
}

const fn prefix_mask(shift: u8) -> u64 {
    if shift >= 60 {
        0
    } else {
        !0_u64 << (shift.saturating_add(4))
    }
}

fn nibble(key: u64, shift: u8) -> usize {
    usize::from((key >> shift).to_le_bytes()[0] & 15)
}

const fn diverge_shift(a: u64, b: u64) -> u8 {
    let diff = a ^ b;
    let highest_bit = 63_u32.saturating_sub(diff.leading_zeros());
    let bit = highest_bit.to_le_bytes()[0];
    (bit / 4).saturating_mul(4)
}

impl Node {
    fn key_sample(&self) -> u64 {
        match self {
            Self::Leaf { key, .. } => *key,
            Self::Branch { prefix, .. } => *prefix,
        }
    }

    fn get(&self, target: u64) -> Option<&LiveRow> {
        match self {
            Self::Leaf { key, row } => (*key == target).then_some(row.as_ref()),
            Self::Branch {
                prefix,
                shift,
                children,
            } if target & prefix_mask(*shift) == *prefix => children
                .get(nibble(target, *shift))?
                .as_deref()?
                .get(target),
            Self::Branch { .. } => None,
        }
    }

    fn insert(slot: &mut Option<Arc<Self>>, key: u64, row: Arc<LiveRow>) {
        let Some(existing) = slot.as_mut() else {
            *slot = Some(Arc::new(Self::Leaf { key, row }));
            return;
        };
        if matches!(existing.as_ref(), Self::Leaf{key:old,..} if *old==key) {
            *existing = Arc::new(Self::Leaf { key, row });
            return;
        }
        if let Self::Branch { prefix, shift, .. } = existing.as_ref()
            && key & prefix_mask(*shift) == *prefix
        {
            let index = nibble(key, *shift);
            Self::insert_child(existing, index, key, row);
            return;
        }
        // Both a distinct leaf and a divergent prefix need the same new branch.
        let old = existing.key_sample();
        let shift = diverge_shift(old, key);
        let prefix = key & prefix_mask(shift);
        let mut children: [Option<Arc<Self>>; 16] = Default::default();
        if let Some(cell) = children.get_mut(nibble(old, shift)) {
            *cell = Some(existing.clone());
        }
        if let Some(cell) = children.get_mut(nibble(key, shift)) {
            *cell = Some(Arc::new(Self::Leaf { key, row }));
        }
        *existing = Arc::new(Self::Branch {
            prefix,
            shift,
            children,
        });
    }

    fn insert_child(existing: &mut Arc<Self>, index: usize, key: u64, row: Arc<LiveRow>) {
        let Self::Branch { children, .. } = Arc::make_mut(existing) else {
            return;
        };
        let Some(child) = children.get_mut(index) else {
            return;
        };
        Self::insert(child, key, row);
    }
    fn remove(slot: &mut Option<Arc<Self>>, target: u64) {
        let Some(existing) = slot.as_mut() else {
            return;
        };
        if matches!(existing.as_ref(), Self::Leaf{key,..} if *key==target) {
            *slot = None;
            return;
        }
        let Self::Branch { prefix, shift, .. } = existing.as_ref() else {
            return;
        };
        if target & prefix_mask(*shift) != *prefix {
            return;
        }
        let idx = nibble(target, *shift);
        let Self::Branch { children, .. } = Arc::make_mut(existing) else {
            return;
        };
        let Some(child) = children.get_mut(idx) else {
            return;
        };
        Self::remove(child, target);
        let mut remaining = children.iter().flatten();
        let first = remaining.next();
        if remaining.next().is_none() {
            *slot = first.cloned();
        }
    }

    fn ordered<'rows>(&'rows self, ordered: &mut Vec<&'rows LiveRow>) {
        match self {
            Self::Leaf { row, .. } => ordered.push(row.as_ref()),
            Self::Branch { children, .. } => {
                children
                    .iter()
                    .flatten()
                    .for_each(|child| child.ordered(ordered));
            }
        }
    }
}

impl Rows {
    pub(crate) fn get(&self, id: Identity) -> Option<&LiveRow> {
        self.root.as_deref()?.get(id.value())
    }

    pub(crate) fn set(&mut self, id: Identity, row: Option<LiveRow>) {
        match row {
            Some(live) => Node::insert(&mut self.root, id.value(), Arc::new(live)),
            None => Node::remove(&mut self.root, id.value()),
        }
    }

    pub(crate) fn ordered<'rows>(&'rows self, ordered: &mut Vec<&'rows LiveRow>) {
        if let Some(root) = self.root.as_deref() {
            root.ordered(ordered);
        }
    }
}
