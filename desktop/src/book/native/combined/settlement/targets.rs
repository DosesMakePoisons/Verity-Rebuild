//! Translate native keys and marked paragraph serials at the measurement
//! boundary. The shared table has no knowledge of editor or page slots.
use super::*;
use verity_studio::pagination::protection::Target;

impl Measurement<'_, '_> {
    pub(super) fn reference_site(
        &self,
        index: usize,
        paragraph: Option<usize>,
    ) -> R<(Identity, usize)> {
        let text = self
            .book
            .work
            .doc
            .stories
            .get(index)
            .ok_or("Missing destination story")?;
        let (serial, frame) = match paragraph {
            None => (0, 0),
            Some(n) => {
                let p = text
                    .paragraphs
                    .get(n)
                    .ok_or("Missing destination paragraph")?;
                let at = self
                    .positions
                    .get(&(index, p.serial))
                    .ok_or("Missing paragraph heading")?;
                (p.serial, *at)
            }
        };
        let room = text.frames.get(frame).ok_or("Missing destination frame")?;
        Ok((self.identity(text, serial)?, room.page))
    }

    pub(super) fn record_targets(
        &mut self,
        positions: &Positions,
        visible: Option<&[usize]>,
    ) -> R<()> {
        let stories = &self.book.work.doc.stories;
        let included = |t: &Text| visible.is_none_or(|order| order.contains(&t.frames[0].page));
        for text in stories.iter().filter(|t| included(t)) {
            self.place(text, None, 0)?;
        }
        for (&(index, serial), &frame) in positions {
            let text = stories.get(index).ok_or("Missing destination story")?;
            self.place_mark(text, (serial, frame), visible)?;
        }
        let sides = &self.sides;
        let pages = self
            .book
            .work
            .live
            .slots
            .iter()
            .enumerate()
            .filter(|(_, id)| sides.contains_key(id));
        for (index, &page) in pages {
            artwork(self.book, &mut self.layout.placements, index, page)?;
        }
        Ok(())
    }

    fn place_mark(
        &mut self,
        text: &Text,
        (serial, frame): (u64, usize),
        visible: Option<&[usize]>,
    ) -> R<()> {
        let room = text.frames.get(frame).ok_or("Missing destination frame")?;
        if visible.is_some_and(|order| {
            !order.contains(&text.frames[0].page) || !order.contains(&room.page)
        }) {
            return Ok(());
        }
        self.place(text, Some(serial), frame)
    }

    fn place(&mut self, text: &Text, serial: Option<u64>, frame: usize) -> R<()> {
        let first = text.frames.first().ok_or("Missing story frame")?;
        if self.book.work.live.archived_slot(first.page) {
            return Ok(());
        }
        let owner = self.identity(text, 0)?;
        let target = self.book.work.live.content_key(self.doc, text, serial)?;
        let room = text.frames.get(frame).ok_or("Missing destination frame")?;
        let id = rows::frame_id(owner.value(), frame)?;
        let Some(Own::Frame(host)) = self.doc.row(id).map(|r| &r.own) else {
            return Err("Missing destination frame".into());
        };
        if host.key != room.id || self.side(room.page)?.page != Some(host.page) {
            return Err("The destination frame changed during layout".into());
        }
        self.layout
            .placements
            .content(target, owner, id)
            .map_err(explain)
    }
}

impl Live {
    pub(super) fn content_key(
        &self,
        doc: &Document,
        text: &Text,
        serial: Option<u64>,
    ) -> R<Target> {
        let base = *self.bases.get(&text.id).ok_or("Missing story")?;
        Target::content(doc, (&text.id, serial), local(base, 0)?, |n| {
            local(base, n).ok()
        })
        .map_err(str::to_owned)
    }
}

fn explain(error: Error) -> String {
    error.message(|_| None)
}

fn artwork(
    book: &Book,
    placements: &mut verity_studio::pagination::Placements,
    index: usize,
    page: Identity,
) -> R<()> {
    let host = book
        .work
        .doc
        .pages
        .get(index)
        .ok_or("Missing destination page")?;
    for item in &host.objects {
        placements.object(item.id.clone(), page).map_err(explain)?;
    }
    Ok(())
}

// The legacy heading sorter indexes frames by cached position. Check
// its inputs before the first measurement can visit a stale heading.
pub(super) fn check_headings(book: &Book) -> R<()> {
    for (&(index, serial), &frame) in &book.work.paging.positions {
        let text = book
            .work
            .doc
            .stories
            .get(index)
            .ok_or("Missing destination story")?;
        let first = text.frames.first().ok_or("Missing story frame")?;
        let levels = book
            .work
            .doc
            .pages
            .get(first.page)
            .and_then(|p| p.levels.get(&text.id));
        if frame >= text.frames.len()
            || !levels.is_some_and(|map| map.contains_key(&serial))
            || !text.paragraphs.iter().any(|p| p.serial == serial)
        {
            return Err("Missing paragraph heading".into());
        }
    }
    Ok(())
}
