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
/// For 16,000 sequential identities, lookup depth is at most 4 direct array hops instead of 8 BTreeMaps.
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

const fn nibble(key: u64, shift: u8) -> usize {
    ((key >> shift) & 0xF) as usize
}

const fn diverge_shift(a: u64, b: u64) -> u8 {
    let diff = a ^ b;
    let highest_bit = 63_u32.saturating_sub(diff.leading_zeros());
    #[expect(clippy::cast_possible_truncation, reason = "highest_bit <= 63")]
    let bit = highest_bit as u8;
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
        let mut node = self;
        loop {
            match node {
                Self::Leaf { key, row } => return (*key == target).then_some(row.as_ref()),
                Self::Branch {
                    prefix,
                    shift,
                    children,
                } => {
                    if (target & prefix_mask(*shift)) != *prefix {
                        return None;
                    }
                    let slot = nibble(target, *shift);
                    node = children.get(slot)?.as_deref()?;
                }
            }
        }
    }

    fn insert(slot: &mut Option<Arc<Self>>, key: u64, row: Arc<LiveRow>) {
        let Some(existing) = slot.as_mut() else {
            *slot = Some(Arc::new(Self::Leaf { key, row }));
            return;
        };
        match existing.as_ref() {
            Self::Leaf { key: old_key, .. } if *old_key == key => {
                *existing = Arc::new(Self::Leaf { key, row });
            }
            Self::Leaf { key: old_key, .. } => {
                let shift = diverge_shift(*old_key, key);
                let prefix = key & prefix_mask(shift);
                let mut children: [Option<Arc<Self>>; 16] = Default::default();
                let old_node = Arc::clone(existing);
                let old_idx = nibble(*old_key, shift);
                let new_idx = nibble(key, shift);
                if let Some(cell) = children.get_mut(old_idx) {
                    *cell = Some(old_node);
                }
                if let Some(cell) = children.get_mut(new_idx) {
                    *cell = Some(Arc::new(Self::Leaf { key, row }));
                }
                *existing = Arc::new(Self::Branch {
                    prefix,
                    shift,
                    children,
                });
            }
            Self::Branch { prefix, shift, .. } => {
                let mask = prefix_mask(*shift);
                if (key & mask) == *prefix {
                    let idx = nibble(key, *shift);
                    if let Self::Branch { children, .. } = Arc::make_mut(existing)
                        && let Some(child_slot) = children.get_mut(idx)
                    {
                        Self::insert(child_slot, key, row);
                    }
                } else {
                    let branch_key = existing.key_sample();
                    let new_shift = diverge_shift(branch_key, key);
                    let new_prefix = key & prefix_mask(new_shift);
                    let mut children: [Option<Arc<Self>>; 16] = Default::default();
                    let old_branch = Arc::clone(existing);
                    let old_idx = nibble(branch_key, new_shift);
                    let new_idx = nibble(key, new_shift);
                    if let Some(cell) = children.get_mut(old_idx) {
                        *cell = Some(old_branch);
                    }
                    if let Some(cell) = children.get_mut(new_idx) {
                        *cell = Some(Arc::new(Self::Leaf { key, row }));
                    }
                    *existing = Arc::new(Self::Branch {
                        prefix: new_prefix,
                        shift: new_shift,
                        children,
                    });
                }
            }
        }
    }

    fn remove(slot: &mut Option<Arc<Self>>, target: u64) {
        let Some(existing) = slot.as_mut() else {
            return;
        };
        match existing.as_ref() {
            Self::Leaf { key, .. } => {
                if *key == target {
                    *slot = None;
                }
            }
            Self::Branch { prefix, shift, .. } => {
                if (target & prefix_mask(*shift)) != *prefix {
                    return;
                }
                let idx = nibble(target, *shift);
                let collapse = if let Self::Branch { children, .. } = Arc::make_mut(existing) {
                    if let Some(child_slot) = children.get_mut(idx) {
                        Self::remove(child_slot, target);
                    }
                    let mut remaining_count = 0_usize;
                    let mut sole_idx = 0_usize;
                    for (i, c) in children.iter().enumerate() {
                        if c.is_some() {
                            remaining_count = remaining_count.saturating_add(1);
                            sole_idx = i;
                        }
                    }
                    if remaining_count == 0 {
                        Some(None)
                    } else if remaining_count == 1 {
                        children.get_mut(sole_idx).map(Option::take)
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(replacement) = collapse {
                    *slot = replacement;
                }
            }
        }
    }

    fn ordered<'rows>(&'rows self, ordered: &mut Vec<&'rows LiveRow>) {
        match self {
            Self::Leaf { row, .. } => ordered.push(row.as_ref()),
            Self::Branch { children, .. } => {
                for child in children.iter().flatten() {
                    child.ordered(ordered);
                }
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
