//! Build and partition a linked table of contents.
use super::*;

use fields::Role;
impl Book<'_> {
    pub(in crate::book) fn location(&self, d: Dest) -> (usize, i64, i64, usize) {
        self.locate_heading(d, &self.work.paging.positions)
    }

    pub(in crate::book) fn locate_heading(
        &self,
        d: Dest,
        positions: &BTreeMap<(usize, u64), usize>,
    ) -> (usize, i64, i64, usize) {
        let t = &self.work.doc.stories[d.0];
        let slot =
            d.1.and_then(|j| positions.get(&(d.0, t.paragraphs[j].serial)))
                .copied()
                .unwrap_or(0);
        let f = &t.frames[slot];
        (f.page, f.rect[1], f.rect[0], d.1.unwrap_or(0))
    }

    pub(in crate::book) fn heading_order(
        &self,
        d: Dest,
        positions: &BTreeMap<(usize, u64), usize>,
    ) -> (usize, i64, i64, usize) {
        let (slot, y, x, j) = self.locate_heading(d, positions);
        (self.rank(slot), y, x, j)
    }

    pub(in crate::book) fn entries(&self, depth: u8) -> Vec<(Dest, u8)> {
        self.entries_by(depth, |d| self.reading(d))
    }

    pub(in crate::book) fn entries_by(
        &self,
        depth: u8,
        rank: impl Fn(Dest) -> (usize, i64, i64, usize),
    ) -> Vec<(Dest, u8)> {
        let mut list: Vec<_> = self
            .headings(depth)
            .into_iter()
            .map(|i| {
                (
                    Dest(i, None),
                    self.level(&self.work.doc.stories[i]).unwrap(),
                )
            })
            .collect();
        list.extend(
            self.work
                .paging
                .positions
                .keys()
                .filter_map(|&(i, serial)| {
                    let t = &self.work.doc.stories[i];
                    let n = self.work.doc.pages[t.frames[0].page].levels[&t.id][&serial];
                    let j = t.paragraphs.iter().position(|p| p.serial == serial)?;
                    (n <= depth).then_some((Dest(i, Some(j)), n))
                }),
        );
        list.retain(|(d, _)| self.work.paging.order.contains(&self.location(*d).0));
        list.sort_by_key(|(d, _)| rank(*d));
        list
    }

    fn chain(&self, t: &Text) -> R<(Vec<usize>, u8)> {
        let key = match self.role(t) {
            Some(Role::Continue(k)) => k,
            _ => &t.id,
        };
        let start = self.destination(key).ok_or("Missing contents frame")?;
        let Some(Role::Contents(depth)) = self.role(&self.work.doc.stories[start]) else {
            return Err("Restore the first contents frame".into());
        };
        let plan = self.sequence();
        let mut chain = vec![start];
        chain.extend(
            self.work
                .doc
                .stories
                .iter()
                .enumerate()
                .filter_map(|(i, s)| {
                    (plan.enabled(self, s.frames[0].page)
                        && matches!(self.role(s),Some(Role::Continue(k)) if k==key))
                    .then_some(i)
                }),
        );
        chain[1..].sort_by_key(|i| {
            let loc = self.location(Dest(*i, None));
            let auto = self.work.doc.pages[loc.0].auto.is_some();
            (
                auto,
                self.work.doc.pages[loc.0]
                    .auto
                    .as_ref()
                    .map_or_else(|| self.reading(Dest(*i, None)), |_| loc),
            )
        });
        Ok((chain, *depth))
    }
    pub(in crate::book) fn capacity(&self, t: &Text, lines: &[String]) -> R<usize> {
        fitting_prefix(lines.len(), |mid| {
            let mut test = t.clone();
            test.paragraphs = lines[..mid]
                .iter()
                .map(|s| navigation::generated_line(t, s.clone(), true))
                .collect();
            Editor::contents_fit(self.cap, &test)
        })
    }
    pub(in crate::book) fn flow(&self, t: &Text) -> R<Flow> {
        self.flow_with(
            t,
            |d| self.reading(d),
            |d| Ok(format!("{:02}", self.reading(d).0 + 1)),
        )
    }
    pub(in crate::book) fn flow_with(
        &self,
        t: &Text,
        rank: impl Fn(Dest) -> (usize, i64, i64, usize),
        mut label: impl FnMut(Dest) -> R<String>,
    ) -> R<Flow> {
        let (chain, depth) = self.chain(t)?;
        let mut lines = vec![];
        let mut dests = vec![];
        for (d, n) in self.entries_by(depth, rank) {
            let title = nonempty(self.name_of(d))?;
            let indent = "   ".repeat(usize::from(n - 1));
            lines.push(format!("{indent}{}    {title}", label(d)?));
            dests.push(d);
        }

        let mut start = 0;
        let mut ranges = BTreeMap::new();
        let tail =
            self.work.doc.stories[*chain.last().ok_or("Missing contents frame")?].frames[0].page;
        for i in chain {
            let frame = &self.work.doc.stories[i];
            let end = start + self.capacity(frame, &lines[start..])?;
            ranges.insert(i, start..end);
            start = end;
        }
        Ok(Flow {
            tail,
            lines,
            dests,
            ranges,
            start,
        })
    }
    pub(in crate::book) fn partition(&self, t: &Text) -> R<(Vec<String>, Vec<Dest>)> {
        if let Some(Role::Continue(k)) = self.role(t)
            && !self.destination(k).is_some_and(|i| {
                self.work
                    .paging
                    .order
                    .contains(&self.work.doc.stories[i].frames[0].page)
                    && matches!(
                        self.role(&self.work.doc.stories[i]),
                        Some(Role::Contents(_))
                    )
            })
        {
            return Ok((vec![" ".into()], vec![]));
        }
        let Flow {
            lines,
            dests,
            ranges,
            ..
        } = self.flow(t)?;
        let result = ranges
            .get(&self.destination(&t.id).ok_or("Missing contents")?)
            .cloned();
        let range = result.ok_or("Unknown contents frame")?;
        let mut result = (lines[range.clone()].to_vec(), dests[range].to_vec());
        if result.0.is_empty() {
            result.0.push(" ".into());
        }
        Ok(result)
    }
}

fn nonempty(s: String) -> R<String> {
    if s.is_empty() {
        return Err("Empty heading in contents".into());
    }
    Ok(s)
}

pub(in crate::book) struct Flow {
    pub tail: usize,
    pub lines: Vec<String>,
    pub dests: Vec<Dest>,
    pub ranges: BTreeMap<usize, std::ops::Range<usize>>,
    pub start: usize,
}

fn fitting_prefix(mut hi: usize, fits: impl Fn(usize) -> R<bool>) -> R<usize> {
    let mut lo = 0;
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if fits(mid)? {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    Ok(lo)
}
