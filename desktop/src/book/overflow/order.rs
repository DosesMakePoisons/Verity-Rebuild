//! Reading order derived from contents coverage and the manual sequence.
//! `plan_pages` may append continuation pages and replace `live` through
//! `fill_shared`. The other functions only read. None writes `order`.
use super::continuation::fill_shared;
use super::fields::Role;
use super::{BTreeMap, Book, Problem, threads};
pub(super) fn leads(b: &Book) -> Vec<usize> {
    b.work
        .doc
        .stories
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            b.work.paging.order.contains(&t.frames[0].page)
                && matches!(b.work.role(t), Some(Role::Contents(_)))
        })
        .map(|(i, _)| i)
        .collect()
}
pub(super) fn plan_pages(b: &mut Book) -> Result<Vec<usize>, Problem> {
    let mut used = std::collections::BTreeSet::new();
    let mut tails = BTreeMap::new();
    for i in leads(b) {
        let flow = fill_shared(b, i)?;
        let source = &b.work.doc.stories[i];
        let tail = collect_pages(b, flow, &mut used, source.frames[0].page);
        tails.insert(source.id.clone(), tail);
    }
    Ok(arrange_pages(b, used, tails))
}
pub(super) fn collect_pages(
    b: &Book,
    flow: threads::Flow,
    used: &mut std::collections::BTreeSet<usize>,
    mut tail: usize,
) -> usize {
    for (j, r) in flow.ranges {
        let n = b.work.doc.stories[j].frames[0].page;
        if b.work.doc.pages[n].auto.is_none() && b.work.rank(n) > b.work.rank(tail) {
            tail = n;
        }
        if !r.is_empty() {
            used.insert(n);
        }
    }
    tail
}
pub(super) fn arrange_pages(
    b: &Book,
    used: std::collections::BTreeSet<usize>,
    tails: BTreeMap<String, usize>,
) -> Vec<usize> {
    let mut after: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let plan = b.work.sequence();
    let order = plan.pages;
    for (n, p) in b.work.doc.pages.iter().enumerate() {
        let Some(a) = &p.auto else {
            continue;
        };
        if order.contains(&n)
            || plan.removed.contains(&n)
            || (!used.contains(&n) && !b.work.customized(n))
        {
            continue;
        }
        let parent = tails
            .get(&a.source)
            .copied()
            .or_else(|| {
                b.work
                    .destination(&a.source)
                    .map(|i| b.work.doc.stories[i].frames[0].page)
            })
            .unwrap_or(0);
        let parent = if order.contains(&parent) {
            parent
        } else {
            order[0]
        };
        after.entry(parent).or_default().push(n);
    }
    let mut display = order
        .into_iter()
        .flat_map(|i| std::iter::once(i).chain(after.remove(&i).unwrap_or_default()))
        .collect::<Vec<_>>();
    b.work.arrange_tables(&mut display);
    display
}
