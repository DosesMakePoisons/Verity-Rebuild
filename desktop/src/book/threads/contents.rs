//! Build and partition a linked table of contents.
use super::*;

use fields::Role;
impl Book<'_> {
    fn chain(&self, t: &Text) -> R<(Vec<usize>, u8)> {
        let key = match self.role(t) {
            Some(Role::Continue(k)) => k,
            _ => &t.id,
        };
        let start = self.destination(key).ok_or("Missing contents frame")?;
        let Some(Role::Contents(depth)) = self.role(&self.doc.stories[start]) else {
            return Err("Restore the first contents frame".into());
        };
        let plan = self.sequence();
        let mut chain = vec![start];
        chain.extend(self.doc.stories.iter().enumerate().filter_map(|(i, s)| {
            (plan.enabled(self, s.frames[0].page)
                && matches!(self.role(s),Some(Role::Continue(k)) if k==key))
            .then_some(i)
        }));
        chain[1..].sort_by_key(|i| {
            let loc = self.location(Dest(*i, None));
            let auto = self.doc.pages[loc.0].auto.is_some();
            (
                auto,
                self.doc.pages[loc.0]
                    .auto
                    .as_ref()
                    .map_or_else(|| self.reading(Dest(*i, None)), |_| loc),
            )
        });
        Ok((chain, *depth))
    }
    pub(in crate::book) fn capacity(&self, t: &Text, lines: &[String]) -> R<usize> {
        let mut lo = 0;
        let mut hi = lines.len();
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            let mut test = t.clone();
            test.paragraphs = lines[..mid]
                .iter()
                .map(|s| navigation::generated_line(t, s.clone(), true))
                .collect();
            match Editor::restore(self.cap, &test) {
                Ok(_) => lo = mid,
                Err(e) if e.contains("Overflow") => hi = mid - 1,
                Err(e) => return Err(e),
            }
        }
        Ok(lo)
    }
    pub(in crate::book) fn flow(&self, t: &Text) -> R<Flow> {
        let (chain, depth) = self.chain(t)?;
        let mut lines = vec![];
        let mut dests = vec![];
        for (d, n) in self.entries(depth) {
            let title = nonempty(self.name_of(d))?;
            let indent = "   ".repeat(usize::from(n - 1));
            lines.push(format!("{indent}{:02}    {title}", self.reading(d).0 + 1));
            dests.push(d);
        }

        let mut start = 0;
        let mut ranges = BTreeMap::new();
        let tail = self.doc.stories[*chain.last().ok_or("Missing contents frame")?].frames[0].page;
        for i in chain {
            let frame = &self.doc.stories[i];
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
                self.order.contains(&self.doc.stories[i].frames[0].page)
                    && matches!(self.role(&self.doc.stories[i]), Some(Role::Contents(_)))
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
