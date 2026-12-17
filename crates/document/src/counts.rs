//! Persistent occurrence counts. An edit copies one AVL path and rotated nodes.
//! Exact key comparison also keeps equal counts independent of insertion order.
use std::sync::Arc;
type Tree<K> = Option<Arc<Node<K>>>;
#[derive(Clone, Debug)]
struct Node<K> {
    key: K,
    count: usize,
    height: usize,
    size: usize,
    left: Tree<K>,
    right: Tree<K>,
}
#[derive(Clone, Debug)]
pub(crate) struct Counts<K>(Tree<K>);
impl<K> Default for Counts<K> {
    fn default() -> Self {
        Self(None)
    }
}
fn height<K>(t: Option<&Arc<Node<K>>>) -> usize {
    t.map_or(0, |n| n.height)
}
fn size<K>(t: Option<&Arc<Node<K>>>) -> usize {
    t.map_or(0, |n| n.size)
}
fn node<K>(k: K, count: usize, left: Tree<K>, right: Tree<K>) -> Arc<Node<K>> {
    Arc::new(Node {
        key: k,
        count,
        height: height(left.as_ref())
            .max(height(right.as_ref()))
            .strict_add(1),
        size: size(left.as_ref())
            .strict_add(size(right.as_ref()))
            .strict_add(1),
        left,
        right,
    })
}
fn rotate<K: Clone>(n: &Arc<Node<K>>, left: bool) -> Arc<Node<K>> {
    if left && let Some(r) = &n.right {
        return node(
            r.key.clone(),
            r.count,
            Some(node(n.key.clone(), n.count, n.left.clone(), r.left.clone())),
            r.right.clone(),
        );
    }
    if !left && let Some(l) = &n.left {
        return node(
            l.key.clone(),
            l.count,
            l.left.clone(),
            Some(node(
                n.key.clone(),
                n.count,
                l.right.clone(),
                n.right.clone(),
            )),
        );
    }
    n.clone()
}
fn balance<K: Clone>(k: K, count: usize, mut l: Tree<K>, mut r: Tree<K>) -> Arc<Node<K>> {
    if height(l.as_ref()) > height(r.as_ref()).strict_add(1) {
        if let Some(a) = &l
            && height(a.right.as_ref()) > height(a.left.as_ref())
        {
            l = Some(rotate(a, true));
        }
        return rotate(&node(k, count, l, r), false);
    }
    if height(r.as_ref()) > height(l.as_ref()).strict_add(1) {
        if let Some(b) = &r
            && height(b.left.as_ref()) > height(b.right.as_ref())
        {
            r = Some(rotate(b, false));
        }
        return rotate(&node(k, count, l, r), true);
    }
    node(k, count, l, r)
}
fn extract_min<K: Clone>(n: &Arc<Node<K>>) -> (K, usize, Tree<K>) {
    let Some(left) = &n.left else {
        return (n.key.clone(), n.count, n.right.clone());
    };
    let (key, count, l) = extract_min(left);
    (
        key,
        count,
        Some(balance(n.key.clone(), n.count, l, n.right.clone())),
    )
}
fn update<K: Ord + Clone>(tree: Option<&Arc<Node<K>>>, key: &K, add: bool) -> Tree<K> {
    let Some(n) = tree else {
        return add.then(|| node(key.clone(), 1, None, None));
    };
    let (mut left, mut right, mut count) = (n.left.clone(), n.right.clone(), n.count);
    match key.cmp(&n.key) {
        std::cmp::Ordering::Less => left = update(left.as_ref(), key, add),
        std::cmp::Ordering::Greater => right = update(right.as_ref(), key, add),
        std::cmp::Ordering::Equal if add => count = count.strict_add(1),
        std::cmp::Ordering::Equal if count > 1 => count = count.strict_sub(1),
        std::cmp::Ordering::Equal => {
            let Some(r) = &right else { return left };
            let (k, c, rest) = extract_min(r);
            return Some(balance(k, c, left, rest));
        }
    }
    Some(balance(n.key.clone(), count, left, right))
}
impl<K: Ord> Counts<K> {
    pub(crate) fn get(&self, key: &K) -> usize {
        let mut t = &self.0;
        while let Some(n) = t {
            match key.cmp(&n.key) {
                std::cmp::Ordering::Less => t = &n.left,
                std::cmp::Ordering::Greater => t = &n.right,
                std::cmp::Ordering::Equal => return n.count,
            }
        }
        0
    }
    pub(crate) fn adjust(&mut self, key: &K, add: bool)
    where
        K: Clone,
    {
        self.0 = update(self.0.as_ref(), key, add);
    }
    fn contains_all(&self, t: Option<&Arc<Node<K>>>) -> bool {
        t.is_none_or(|n| {
            self.get(&n.key) == n.count
                && self.contains_all(n.left.as_ref())
                && self.contains_all(n.right.as_ref())
        })
    }
}
impl<K: Ord> PartialEq for Counts<K> {
    fn eq(&self, other: &Self) -> bool {
        size(self.0.as_ref()) == size(other.0.as_ref()) && self.contains_all(other.0.as_ref())
    }
}
impl<K: Ord> Eq for Counts<K> {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshots_match_ordered_counts() {
        let mut tree = Counts::default();
        let mut reference = std::collections::BTreeMap::new();
        for i in 0..1024 {
            let key = i * 71 % 617;
            tree.adjust(&key, true);
            *reference.entry(key).or_insert(0) += 1;
        }
        let saved = tree.clone();
        for i in 0..1024 {
            let key = i * 37 % 617;
            tree.adjust(&key, false);
            reference
                .entry(key)
                .and_modify(|v| *v = usize::saturating_sub(*v, 1));
            assert!(height(tree.0.as_ref()) < 15);
            assert!(reference.iter().all(|(k, v)| tree.get(k) == *v));
        }
        assert_eq!(size(saved.0.as_ref()), 617);
    }
}
