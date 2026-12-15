// A docket or page order shared between retained Document revisions.
// Used by: live rows, replay and ordered traversal.

use crate::Identity;
use std::cmp::Ordering;
use std::sync::Arc;

/// Each AVL node counts the items below it. A splice copies the search paths
/// to edited positions and the nodes involved in restoring balance.
#[derive(Clone, Debug, Default)]
pub(crate) struct Order(Option<Arc<Node>>);

#[derive(Clone, Debug)]
struct Node {
    item: Identity,
    left: Order,
    right: Order,
    count: usize,
    height: usize,
}

impl PartialEq for Order {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl Eq for Order {}

impl Order {
    pub(crate) fn from_slice(items: &[Identity]) -> Self {
        let (left, rest) = items.split_at(items.len() / 2);
        let Some((&item, right)) = rest.split_first() else {
            return Self::default();
        };
        Self::branch(Self::from_slice(left), item, Self::from_slice(right))
    }

    fn branch(left: Self, item: Identity, right: Self) -> Self {
        Self(Some(Arc::new(Node {
            height: left.height().max(right.height()).saturating_add(1),
            count: left.len().saturating_add(1).saturating_add(right.len()),
            left,
            item,
            right,
        })))
    }

    pub(crate) fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |node| node.count)
    }

    fn height(&self) -> usize {
        self.0.as_ref().map_or(0, |node| node.height)
    }

    pub(crate) fn at(&self, place: usize) -> Option<Identity> {
        let node = self.0.as_deref()?;
        match place.cmp(&node.left.len()) {
            Ordering::Less => node.left.at(place),
            Ordering::Equal => Some(node.item),
            Ordering::Greater => node
                .right
                .at(place.checked_sub(node.left.len())?.checked_sub(1)?),
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = Identity> + '_ {
        let mut traversal = Traversal {
            pending: Vec::new(),
            next: self.0.as_deref(),
        };
        std::iter::from_fn(move || traversal.next_item())
    }

    pub(crate) fn spliced(
        &self,
        place: usize,
        earlier: &[Identity],
        new: &[Identity],
    ) -> Option<Self> {
        if place.checked_add(earlier.len())? > self.len() {
            return None;
        }
        let mut changed = self.clone();
        for &expected in earlier {
            let (remaining, removed) = changed.remove(place)?;
            (expected == removed).then_some(())?;
            changed = remaining;
        }
        for &item in new.iter().rev() {
            changed = changed.insert(place, item);
        }
        Some(changed)
    }

    fn insert(&self, place: usize, item: Identity) -> Self {
        let Some(node) = self.0.as_deref() else {
            return Self::branch(Self::default(), item, Self::default());
        };
        if place <= node.left.len() {
            Self::balanced(node.left.insert(place, item), node.item, node.right.clone())
        } else {
            let right_place = place.saturating_sub(node.left.len()).saturating_sub(1);
            Self::balanced(
                node.left.clone(),
                node.item,
                node.right.insert(right_place, item),
            )
        }
    }

    fn remove(&self, place: usize) -> Option<(Self, Identity)> {
        let node = self.0.as_deref()?;
        match place.cmp(&node.left.len()) {
            Ordering::Less => {
                let (left, removed) = node.left.remove(place)?;
                Some((Self::balanced(left, node.item, node.right.clone()), removed))
            }
            Ordering::Greater => {
                let right_place = place.saturating_sub(node.left.len()).saturating_sub(1);
                let (right, removed) = node.right.remove(right_place)?;
                Some((Self::balanced(node.left.clone(), node.item, right), removed))
            }
            Ordering::Equal if node.right.0.is_none() => Some((node.left.clone(), node.item)),
            Ordering::Equal => {
                let (right, successor) = node.right.remove(0)?;
                Some((
                    Self::balanced(node.left.clone(), successor, right),
                    node.item,
                ))
            }
        }
    }

    fn balanced(left: Self, item: Identity, right: Self) -> Self {
        if left.height() > right.height().saturating_add(1)
            && let Some(outer) = left.0.as_deref()
        {
            return outer.rotate_right(item, right);
        }
        if right.height() > left.height().saturating_add(1)
            && let Some(outer) = right.0.as_deref()
        {
            return outer.rotate_left(left, item);
        }
        Self::branch(left, item, right)
    }
}

struct Traversal<'a> {
    pending: Vec<&'a Node>,
    next: Option<&'a Node>,
}

impl Traversal<'_> {
    fn next_item(&mut self) -> Option<Identity> {
        while let Some(node) = self.next {
            self.pending.push(node);
            self.next = node.left.0.as_deref();
        }
        let node = self.pending.pop()?;
        self.next = node.right.0.as_deref();
        Some(node.item)
    }
}

impl Node {
    fn rotate_right(&self, item: Identity, right: Order) -> Order {
        if self.right.height() > self.left.height()
            && let Some(inner) = self.right.0.as_deref()
        {
            return Order::branch(
                Order::branch(self.left.clone(), self.item, inner.left.clone()),
                inner.item,
                Order::branch(inner.right.clone(), item, right),
            );
        }
        Order::branch(
            self.left.clone(),
            self.item,
            Order::branch(self.right.clone(), item, right),
        )
    }

    fn rotate_left(&self, left: Order, item: Identity) -> Order {
        if self.left.height() > self.right.height()
            && let Some(inner) = self.left.0.as_deref()
        {
            return Order::branch(
                Order::branch(left, item, inner.left.clone()),
                inner.item,
                Order::branch(inner.right.clone(), self.item, self.right.clone()),
            );
        }
        Order::branch(
            Order::branch(left, item, self.left.clone()),
            self.item,
            self.right.clone(),
        )
    }
}
