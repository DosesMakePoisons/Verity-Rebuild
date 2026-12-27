//! Observe the actual point between publication of typing and trial mutation.
use super::*;
pub(in crate::book) mod addition;
mod cl07;
pub(super) mod manual;
pub(in crate::book) mod pagination;
pub(in crate::book) mod preparation;
mod replay;
use crate::editor::history::Location;
use verity_document::{Document, Identity};
use verity_door::story::Stamp;

thread_local! {
    static START: Cell<Option<Before>> = const {Cell::new(None)};
}

// History projection may warm caches. Always project a clone.
pub(in crate::book) fn parts(b: &Book, e: &Editor) -> R<magazine::Parts> {
    // History::update also advances each real editor's projection cursors.
    // Restore them before propagating any error from the temporary projection.
    let cursors = b
        .editors
        .iter()
        .flatten()
        .flat_map(|ed| &ed.cached)
        .chain(&e.cached)
        .map(|c| (c, c.get()))
        .collect::<Vec<_>>();
    let result = b
        .work
        .live
        .clone()
        .parts(b.cap, &b.work.doc, (&b.editors, e));
    for (c, value) in cursors {
        c.set(value);
    }
    let mut p = result?;
    b.work.art.store(&mut p)?;
    store_stack(&mut p, "inline", &b.work.inline)?;
    if let Some(bytes) = b.linked_selection(e)? {
        p.insert("linked-selection".into(), bytes);
    }
    Ok(p)
}

struct Draft {
    stamp: Stamp,
    revision: u64,
    selection: [Location; 2],
    binding: (Identity, Vec<Identity>),
    words: String,
}
impl Draft {
    fn read(e: &Editor) -> R<Self> {
        Ok(Self {
            stamp: e.draft_stamp(),
            revision: e.revision,
            selection: e.locations(),
            binding: e.binding(),
            words: e.draft_words()?,
        })
    }
    fn check(&self, e: &Editor) -> R<()> {
        assert!(e.matches_draft(&self.stamp));
        assert_eq!(e.revision, self.revision);
        assert_eq!(e.locations(), self.selection);
        assert_eq!(e.binding(), self.binding);
        assert_eq!(e.draft_words()?, self.words);
        Ok(())
    }
}

struct Before {
    doc: Document,
    slots: Vec<Identity>,
    orders: Orders,
    parts: magazine::Parts,
    drafts: Vec<Draft>,
    pages: Vec<Page>,
    stories: Vec<u8>,
    observed: Vec<Page>,
    saved: Vec<Page>,
    assets: BTreeMap<String, String>,
    images: Vec<String>,
    metadata: Vec<String>,
    focus: (usize, usize, Option<usize>, Option<String>),
    dirty: (bool, bool),
    positions: BTreeMap<(usize, u64), usize>,
    error: Option<overflow::Diagnostic>,
    fields: Vec<Vec<(usize, [u8; 32])>>,
    history: [usize; 2],
}
fn fields(b: &Book) -> Vec<Vec<(usize, [u8; 32])>> {
    (0..b.work.doc.pages.len()).map(|i| b.displays(i)).collect()
}
impl Before {
    fn read<'a>(b: &Book<'a>, e: &Editor<'a>) -> R<Self> {
        assert!(!b.retry_available());
        Ok(Self {
            doc: b.work.live.document.clone(),
            slots: b.work.live.slots.clone(),
            orders: orders(b),
            parts: parts(b, e)?,
            drafts: b
                .editors
                .iter()
                .map(|s| Draft::read(s.as_ref().unwrap_or(e)))
                .collect::<R<_>>()?,
            pages: b.work.doc.pages.clone(),
            stories: ok(serde_json::to_vec(&b.work.doc.stories))?,
            observed: b.work.art.observed.clone(),
            saved: b.changes.saved_pages.clone(),
            assets: b.work.doc.assets.clone(),
            images: b.pictures.images.keys().cloned().collect(),
            metadata: b.pictures.metadata.keys().cloned().collect(),
            focus: (b.page, b.active, b.viewing.browse, b.selected_id()),
            dirty: (b.changes.dirty, b.changes.history_dirty),
            positions: b.work.paging.positions.clone(),
            error: b.work.paging.overflow_error.clone(),
            fields: fields(b),
            history: history(b)?,
        })
    }
    fn check<'a>(&self, b: &Book<'a>, e: &Editor<'a>) -> R<()> {
        assert_eq!(b.work.live.document, self.doc);
        assert_eq!(b.work.live.slots, self.slots);
        assert_eq!(orders(b), self.orders);
        assert!(self.pages == b.work.doc.pages && self.observed == b.work.art.observed);
        assert!(self.saved == b.changes.saved_pages);
        assert!(self.stories == ok(serde_json::to_vec(&b.work.doc.stories))?);
        assert!(self.assets == b.work.doc.assets);
        assert!(
            self.images.iter().eq(b.pictures.images.keys())
                && self.metadata.iter().eq(b.pictures.metadata.keys())
        );
        assert_eq!(
            self.focus,
            (b.page, b.active, b.viewing.browse, b.selected_id())
        );
        assert_eq!(self.dirty, (b.changes.dirty, b.changes.history_dirty));
        assert_eq!(self.positions, b.work.paging.positions);
        assert_eq!(self.error, b.work.paging.overflow_error);
        assert_eq!(self.fields, fields(b));
        assert_eq!(b.viewing.previews.borrow().len(), self.pages.len());
        assert_eq!(self.drafts.len(), b.editors.len());
        for (draft, slot) in self.drafts.iter().zip(&b.editors) {
            draft.check(slot.as_ref().unwrap_or(e))?;
        }
        assert_eq!(self.history, history(b)?);
        assert!(self.parts == parts(b, e)?);
        assert!(!b.retry_available());
        Ok(())
    }
}
pub(in crate::book) fn enter<'a>(b: &Book<'a>, e: &Editor<'a>) -> R<()> {
    if TRACE.with_borrow(Option::is_some) {
        hit(Enter);
        assert!(START.replace(Some(Before::read(b, e)?)).is_none());
    }
    Ok(())
}
pub(in crate::book) fn candidate(b: &mut Book, point: Step) -> R<()> {
    if let Some(before) = START.take() {
        assert!(b.work.doc.pages.len() >= before.pages.len() + 2);
        assert!(b.work.live.slots.len() >= before.slots.len() + 2);
        if point == Published {
            assert!(b.work.doc.assets.len() >= before.assets.len() + 3);
            assert_ne!(before.doc, b.work.live.document);
            assert_eq!(history(b)?, [before.history[0] + 1, 0]);
        }
        if point == Grown && STOP.get() == Some(Record) {
            // Force a real first-sync failure on a newly grown page.
            assert!(b.work.live.story_count() != b.work.doc.stories.len());
            b.work.live.slots.pop().unwrap();
            STOP.set(None);
        }
        START.set(Some(before));
    }
    boundary(point)
}

fn table() -> insert::Model {
    let mut model = insert::Model::new("Table");
    model.rows.resize(85, model.rows[1].clone());
    model
}

#[test]
fn e07_known_refusal_stops_before_trial() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let slots = std::mem::take(&mut b.work.live.slots);
    let refused = b.publish(&a.editor);
    b.work.live.slots = slots;
    assert!(refused.is_err() && b.retry_available());
    let message = b.pending_message().unwrap();
    let stamp = Draft::read(&a.editor)?;
    let doc = b.work.live.document.clone();
    let pages = b.work.doc.pages.clone();
    let (result, trace) = observe(None, || b.install(&a.editor, table(), uid()));
    assert_eq!(result.unwrap_err(), message);
    assert!(trace.is_empty() && START.take().is_none());
    let (result, trace) = observe(None, || b.check_trial_entry(&a.editor));
    assert_eq!(result.unwrap_err(), message);
    assert!(trace.is_empty() && START.take().is_none());
    assert_eq!(b.work.live.document, doc);
    assert!(b.work.doc.pages == pages && b.retry_available());
    stamp.check(&a.editor)?;
    b.retry_text(&a.editor)
}

#[test]
fn e07_rollback_after_growth() -> R<()> {
    exercise(Some(Grown))
}
#[test]
fn e07_rollback_after_publication_before_grouping() -> R<()> {
    exercise(Some(Published))
}
#[test]
fn e07_first_sync_failure_on_a_trial_page_has_no_editor_refusal() -> R<()> {
    exercise(Some(Record))
}
#[test]
fn e07_success_groups_only_the_table() -> R<()> {
    exercise(None)
}

fn exercise(stop: Option<Step>) -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    b.work.doc.pages[b.page].objects[1].rect[0] += 7;
    b.publish(&a.editor)?;
    b.object_history(&mut a.editor, false)?;
    save(&mut a, &file.path())?;
    let disk = ok(fs::read(file.path()))?;
    paragraph(&mut a)?;
    let draft = bytes(&mut a)?;
    let b = a.book.as_mut().unwrap();
    b.select_art(Some(1));
    let earlier = b.work.live.document.clone();
    let group = uid();
    let (result, trace) = observe(stop, || b.install(&a.editor, table(), group.clone()));
    let before = START
        .take()
        .ok_or_else(|| format!("trial never started: {result:?} {trace:?}"))?;
    assert_ne!(earlier, before.doc);
    assert_eq!(before.dirty, (true, true));
    assert!(before.history[1] > 0 && before.focus.3.is_some());
    assert_eq!(&trace[..TEXT.len()], TEXT);
    assert_eq!(trace[TEXT.len()], Enter);
    assert_eq!(trace[TEXT.len() + 1], Grown);
    assert_eq!(b.disk.path.as_ref(), Some(&file.path()));
    assert!(!b.disk.storage.pending() && b.disk.storage.notice.is_none());
    assert!(disk == ok(fs::read(file.path()))?);
    assert!(!file.path().with_extension("v11.bak").exists());
    if let Some(point) = stop {
        let expected = if point == Record {
            "Page".to_owned()
        } else {
            format!("E06/E07 interrupted at {point:?}")
        };
        assert_eq!(result.unwrap_err(), expected);
        assert_eq!(trace.last(), Some(&point));
        before.check(b, &a.editor)?;
        assert!(b.work.insert_parts(&group).is_empty());
        unchanged(b, &a.editor)?;
    } else {
        result?;
        assert_eq!(trace.last(), Some(&Grouped));
        assert!(b.work.insert_parts(&group).len() >= 3);
        assert_eq!(history(b)?, [before.history[0] + 1, 0]);
        b.object_history(&mut a.editor, false)?;
        assert_eq!(orders(b), before.orders);
        assert!(b.work.insert_parts(&group).is_empty());
        b.object_history(&mut a.editor, true)?;
        assert!(b.work.insert_parts(&group).len() >= 3);
    }
    assert_eq!(
        ok(serde_json::to_vec(&b.work.doc.stories[before.focus.1]))?,
        draft
    );
    Ok(())
}

mod requests;

mod installation;

pub(in crate::book) mod tables;
