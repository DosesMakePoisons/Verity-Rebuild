//! Physical slots persist for history. Only reading order changes on reflow.
use super::*;
mod continuation;
mod inputs;
mod order;
mod outcome;
use crate::publication_format::StartingFrame;
use continuation::measure;
#[cfg(test)]
use continuation::{fill_chain, fill_shared, proposal};
#[cfg(test)]
use fields::Role;
pub(super) use inputs::Inputs;
use order::{arrange_pages, collect_pages, leads, plan_pages};
use outcome::Problem;
pub(super) use outcome::{Diagnostic, Standing};
#[cfg(test)]
use regression::page_baseline::acceptance::trial::pagination as probe;
use threads::Dest;

/// Where the pages and headings fall, worked out from the issue. Used by Book.
pub(super) struct Paging {
    /// The facts the latest pagination left behind. While they stay the same, it is not
    /// repeated. None forces a fresh run.
    pub(super) inputs: Option<Inputs>,
    /// Page slots in reading order.
    pub(super) order: Vec<usize>,
    pub(super) overflow_error: Option<Diagnostic>,
    /// Which of its frames holds each heading, by story and paragraph.
    pub(super) positions: BTreeMap<(usize, u64), usize>,
    pub(super) destinations: std::cell::OnceCell<R<verity_studio::pagination::Destinations>>,
}

impl Paging {
    pub(super) fn new(order: Vec<usize>) -> Self {
        Self {
            inputs: None,
            order,
            overflow_error: None,
            positions: BTreeMap::new(),
            destinations: Default::default(),
        }
    }
}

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
pub(super) fn starting_frame(page: usize, start: &StartingFrame) -> Text {
    frame(page, start.rect, start.text, start.size)
}
impl Book<'_> {
    pub(crate) fn parent_if_hidden(&self) -> Option<usize> {
        if self.work.paging.order.contains(&self.page) {
            return None;
        }
        let parent = self.work.doc.pages[self.page]
            .auto
            .as_ref()
            .and_then(|a| self.work.destination(&a.source))
            .map(|i| self.work.doc.stories[i].frames[0].page);
        Some(
            parent
                .filter(|p| self.work.paging.order.contains(p))
                .unwrap_or(self.work.paging.order[0]),
        )
    }
    pub(super) fn paginate(&mut self) {
        let inputs = self.work.pagination_inputs();
        if self.work.paging.inputs == inputs {
            return;
        }
        self.repaginate();
    }
    pub(super) fn repaginate(&mut self) {
        let pages = self.work.doc.pages.len();
        let stories = self.work.doc.stories.len();
        let order = self.work.paging.order.clone();
        let live = self.work.live.clone();
        self.work.paging.overflow_error = settle(self).err().map(|p| Diagnostic::record(self, p));
        if self.work.paging.overflow_error.is_some() {
            self.work.live = live;
            self.work.paging.order = order;
            self.work.doc.pages.truncate(pages);
            self.work.doc.stories.truncate(stories);
            self.work.art.observed.truncate(pages);
            self.editors.truncate(stories);
            self.viewing.previews.borrow_mut().truncate(pages);
        }
        self.work.paging.inputs = self.work.pagination_inputs();
        if self
            .viewing
            .browse
            .is_some_and(|p| !self.work.paging.order.contains(&p))
        {
            self.viewing.browse = None
        }
    }
}

impl Publication {
    pub(super) fn total(&self) -> usize {
        self.paging.order.len()
    }
    pub(super) fn rank(&self, page: usize) -> usize {
        self.paging
            .order
            .iter()
            .position(|&p| p == page)
            .unwrap_or(0)
    }
    pub(super) fn number(&self, page: usize) -> usize {
        self.rank(page) + 1
    }
    pub(super) fn reading(&self, d: Dest) -> (usize, i64, i64, usize) {
        self.heading_order(d, &self.paging.positions)
    }
    pub(super) fn page_name(&self, n: usize) -> &str {
        &self.doc.pages[n].name
    }
    pub(super) fn check_overflow(&self) -> R<()> {
        self.paging
            .overflow_error
            .as_ref()
            .map_or(Ok(()), |d| Err(d.message()))
    }
    fn customized(&self, n: usize) -> bool {
        let p = &self.doc.pages[n];
        let Some(a) = &p.auto else { return false };
        let stories = self.doc.stories.iter().filter(|s| s.frames[0].page == n);
        signature(p, stories).ok() != Some(a.original)
    }
}

fn settle(b: &mut Book) -> Result<(), Problem> {
    #[cfg(test)]
    probe::enter(b)?;
    for _ in 0..4 {
        let order = plan_pages(b)?;
        #[cfg(test)]
        let (order, forced) = {
            let mut seen = order;
            let forced = probe::exhaust(&mut seen);
            (seen, forced)
        };
        #[cfg(not(test))]
        let forced = false;
        if order == b.work.paging.order && !forced {
            return Ok(());
        }
        b.work.paging.order = order;
        b.invalidate_page_order();
    }
    Err(Problem::Unsettled)
}

#[cfg(test)]
mod comparison;
