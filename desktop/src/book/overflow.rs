//! Physical slots persist for history. Only reading order changes on reflow.
use super::*;
use fields::Role;
use threads::Dest;
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Auto {
    pub(super) source: String,
    original: [u8; 32],
}
fn signature(page: &Page, stories: impl Iterator<Item = impl Serialize>) -> R<[u8; 32]> {
    let mut bare = page.clone();
    bare.auto = None;
    Ok(fingerprint(&ok(serde_json::to_vec(&(
        bare,
        stories.collect::<Vec<_>>(),
    )))?))
}
pub(super) fn frame(page: usize, rect: [i64; 4], text: &str, size: i64) -> Text {
    Text {
        id: uid(),
        frames: vec![Room {
            id: uid(),
            page,
            rect,
            anchor: None,
        }],
        paragraphs: vec![ParagraphData {
            rules: None,
            serial: 0,
            origins: vec![],
            text: text.into(),
            style: [0, 0, size, size + 5, 0, 0, 0, 0, 0],
            runs: vec![(text.len(), 0, 0, 0, 10, 0)],
            heights: vec![],
            advance: vec![],
        }],
    }
}
impl Book<'_> {
    pub(super) fn total(&self) -> usize {
        self.order.len()
    }
    pub(super) fn rank(&self, page: usize) -> usize {
        self.order.iter().position(|&p| p == page).unwrap_or(0)
    }
    pub(super) fn number(&self, page: usize) -> usize {
        self.rank(page) + 1
    }
    pub(super) fn reading(&self, d: Dest) -> (usize, i64, i64, usize) {
        let (page, y, x, j) = self.location(d);
        (self.rank(page), y, x, j)
    }
    pub(super) fn page_name(&self, n: usize) -> &str {
        &self.doc.pages[n].name
    }
    pub(super) fn check_overflow(&self) -> R<()> {
        self.overflow_error.clone().map_or(Ok(()), Err)
    }
    fn customized(&self, n: usize) -> bool {
        let p = &self.doc.pages[n];
        let Some(a) = &p.auto else { return false };
        let stories = self.doc.stories.iter().filter(|s| s.frames[0].page == n);
        signature(p, stories).ok() != Some(a.original)
    }
    pub(crate) fn parent_if_hidden(&self) -> Option<usize> {
        if self.order.contains(&self.page) {
            return None;
        }
        let parent = self.doc.pages[self.page]
            .auto
            .as_ref()
            .and_then(|a| self.destination(&a.source))
            .map(|i| self.doc.stories[i].frames[0].page);
        Some(
            parent
                .filter(|p| self.order.contains(p))
                .unwrap_or(self.order[0]),
        )
    }
    pub(super) fn paginate(&mut self) {
        let inputs = self.pagination_inputs();
        if self.pagination == inputs {
            return;
        }
        self.repaginate();
    }
    pub(super) fn repaginate(&mut self) {
        let pages = self.doc.pages.len();
        let stories = self.doc.stories.len();
        let order = self.order.clone();
        let live = self.live.clone();
        self.overflow_error = settle(self).err();
        if self.overflow_error.is_some() {
            self.live = live;
            self.order = order;
            self.doc.pages.truncate(pages);
            self.doc.stories.truncate(stories);
            self.art.observed.truncate(pages);
            self.editors.truncate(stories);
            self.previews.borrow_mut().truncate(pages);
        }
        self.pagination = self.pagination_inputs();
        if self.browse.is_some_and(|p| !self.order.contains(&p)) {
            self.browse = None
        }
    }
    fn append(&mut self, source: String, body: Text, live: &native::Live) -> R<()> {
        let n = self.doc.pages.len();
        let mut stories = [
            frame(n, [44, 28, 552, 58], "Contents   /   continued", 24),
            body,
            frame(n, [515, 784, 80, 40], "00", 14),
        ];
        let mut editors = vec![];
        for t in &mut stories {
            let e = live.editor(self.cap, t)?;
            e.snapshot(t)?;
            editors.push(Some(e));
        }
        let mut p = Page {
            shared: Default::default(),
            sequence: None,
            auto: None,
            levels: Default::default(),
            fields: BTreeMap::from([
                (stories[1].id.clone(), Role::Continue(source.clone())),
                (stories[2].id.clone(), Role::Number(false)),
            ]),
            angles: Default::default(),
            id: uid(),
            name: "Contents continued".into(),
            paper: 0xfff8e9,
            objects: vec![],
        };
        p.auto = Some(Auto {
            source,
            original: signature(&p, stories.iter())?,
        });
        self.art.observed.push(p.clone());
        self.doc.pages.push(p);
        self.doc.stories.extend(stories);
        self.editors.extend(editors);
        self.previews.borrow_mut().push(None);
        Ok(())
    }
}
// Compare only data used to fit and route contents rows. Body typing that
// leaves heading locations unchanged does not rebuild continuation sheets.
#[derive(PartialEq)]
pub(super) struct Inputs {
    custom: Vec<bool>,
    rows: Vec<(Dest, u8, usize, String)>,
    frames: Vec<FrameInput>,
}
#[derive(PartialEq)]
struct FrameInput {
    index: usize,
    id: String,
    role: fields::Role,
    rect: [i64; 4],
    page: usize,
    ink: Option<(usize, u8, u8, u8, u8, i8)>,
}
impl Book<'_> {
    fn pagination_inputs(&self) -> Option<Inputs> {
        let frames: Vec<_> = self
            .doc
            .stories
            .iter()
            .enumerate()
            .filter_map(|(index, t)| {
                let role = self.role(t)?;
                matches!(role, fields::Role::Contents(_) | fields::Role::Continue(_)).then_some(
                    FrameInput {
                        index,
                        id: t.id.clone(),
                        role: role.clone(),
                        rect: t.frames[0].rect,
                        page: t.frames[0].page,
                        ink: t.paragraphs[0].runs.first().copied(),
                    },
                )
            })
            .collect();
        if frames.is_empty() && self.doc.pages.iter().all(|p| p.auto.is_none()) {
            return None;
        }
        let rows = self
            .entries(3)
            .into_iter()
            .map(|(d, n)| (d, n, self.location(d).0, self.name_of(d)))
            .collect();
        Some(Inputs {
            rows,
            frames,
            custom: (0..self.doc.pages.len())
                .map(|i| self.customized(i))
                .collect(),
        })
    }
}

fn settle(b: &mut Book) -> R<()> {
    for _ in 0..4 {
        let order = plan_pages(b)?;
        if order == b.order {
            return Ok(());
        }
        b.order = order;
        b.previews.borrow_mut().fill(None);
    }
    Err("Contents page numbers did not stabilize. Resize the contents frame.".into())
}
fn plan_pages(b: &mut Book) -> R<Vec<usize>> {
    let mut used = std::collections::BTreeSet::new();
    let mut tails = BTreeMap::new();
    let leads: Vec<_> = b
        .doc
        .stories
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            b.order.contains(&t.frames[0].page) && matches!(b.role(t), Some(Role::Contents(_)))
        })
        .map(|(i, _)| i)
        .collect();
    for i in leads {
        let flow = fill_shared(b, i)?;
        let source = &b.doc.stories[i];
        let tail = collect_pages(b, flow, &mut used, source.frames[0].page);
        tails.insert(source.id.clone(), tail);
    }
    Ok(arrange_pages(b, used, tails))
}
fn collect_pages(
    b: &Book,
    flow: threads::Flow,
    used: &mut std::collections::BTreeSet<usize>,
    mut tail: usize,
) -> usize {
    for (j, r) in flow.ranges {
        let n = b.doc.stories[j].frames[0].page;
        if b.doc.pages[n].auto.is_none() && b.rank(n) > b.rank(tail) {
            tail = n;
        }
        if !r.is_empty() {
            used.insert(n);
        }
    }
    tail
}
fn arrange_pages(
    b: &Book,
    used: std::collections::BTreeSet<usize>,
    tails: BTreeMap<String, usize>,
) -> Vec<usize> {
    let mut after: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let plan = b.sequence();
    let order = plan.pages;
    for (n, p) in b.doc.pages.iter().enumerate() {
        let Some(a) = &p.auto else {
            continue;
        };
        if order.contains(&n)
            || plan.removed.contains(&n)
            || (!used.contains(&n) && !b.customized(n))
        {
            continue;
        }
        let parent = tails
            .get(&a.source)
            .copied()
            .or_else(|| {
                b.destination(&a.source)
                    .map(|i| b.doc.stories[i].frames[0].page)
            })
            .unwrap_or(0);
        let parent = if order.contains(&parent) {
            parent
        } else {
            order[0]
        };
        after.entry(parent).or_default().push(n);
    }
    order
        .into_iter()
        .flat_map(|i| std::iter::once(i).chain(after.remove(&i).unwrap_or_default()))
        .collect()
}
fn fill_shared(b: &mut Book, i: usize) -> R<threads::Flow> {
    let flow = b.flow(&b.doc.stories[i])?;
    if flow.start == flow.lines.len() {
        return Ok(flow);
    }
    let (live, bodies) = proposal(b, i, &flow)?;
    let source = b.doc.stories[i].id.clone();
    for body in bodies {
        b.append(source.clone(), body, &live)?;
    }
    b.live = live;
    let result = b.flow(&b.doc.stories[i])?;
    if result.start != result.lines.len() {
        return Err("Contents measurement changed during placement".into());
    }
    Ok(result)
}

#[cfg(test)]
fn fill_chain(b: &mut Book, i: usize) -> R<threads::Flow> {
    let mut flow = b.flow(&b.doc.stories[i])?;
    while flow.start < flow.lines.len() {
        let n = b.doc.pages.len();
        let body = frame(n, [44, 100, 552, 676], " ", 16);
        if b.capacity(&body, &flow.lines[flow.start..])? == 0 {
            return Err("A contents entry cannot fit on a blank page. Shorten its heading.".into());
        }
        let mut live = b.live.clone();
        live.grow(flow.tail, n)?;
        b.append(b.doc.stories[i].id.clone(), body, &live)?;
        b.live = live;
        flow = b.flow(&b.doc.stories[i])?;
    }
    Ok(flow)
}

/// Measure the exact remaining ranges before allocating any slots.
fn proposal(b: &Book, i: usize, flow: &threads::Flow) -> R<(native::Live, Vec<Text>)> {
    let mut bodies = vec![];
    let mut ends = vec![];
    let mut at = flow.start;
    while at < flow.lines.len() {
        let body = frame(
            b.doc.pages.len() + bodies.len(),
            [44, 100, 552, 676],
            " ",
            16,
        );
        let count = b.capacity(&body, &flow.lines[at..])?;
        if count == 0 {
            return Err("A contents entry cannot fit on a blank page. Shorten its heading.".into());
        }
        at += count;
        bodies.push(body);
        ends.push(at);
    }
    let live = b.contents(&b.doc.stories[i].id, flow.tail, &ends)?;
    Ok((live, bodies))
}

#[cfg(test)]
mod comparison;
