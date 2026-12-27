//! Measure the proposed output on private rows. A blank consumes a side,
//! never a slot. No page allocation or document write is available here.
mod live;
mod targets;
use super::*;
use crate::book::{fields::Role, navigation, threads::Dest};
use crate::editor::Binding;
use std::collections::BTreeSet;
use std::sync::Arc;
use verity_studio::pagination::{Destinations, Error, Layout, Reference, Side, confirm_reading};

const PASSES: usize = 8;

impl Version {
    pub(in crate::book) fn confirm(
        &self,
        book: &Book,
        measured: Option<(Identity, &[Fragment])>,
    ) -> R<()> {
        if !self.document.pages().map(Some).eq(self
            .order
            .iter()
            .map(|&i| book.work.live.slots.get(i).copied()))
        {
            return Err("The proposed reading order changed".into());
        }
        let (layout, _) = book.settled_output(&self.document, PASSES)?;
        if let Some((owner, expected)) = measured
            && page_breaks(&layout, owner) != expected
        {
            return Err("The story no longer fits the measured pages".into());
        }
        Ok(())
    }
}

// C4 compares every line. Frame release records the last occupied
// boundary of each page, including when several rooms share that page.
fn page_breaks(layout: &Layout, owner: Identity) -> Vec<Fragment> {
    let mut pages: Vec<Fragment> = vec![];
    for line in layout.fragments.iter().filter(|f| f.owner == owner) {
        if let Some(last) = pages.last_mut().filter(|p| p.page == line.page) {
            last.end = line.end;
        } else {
            pages.push(line.clone());
        }
    }
    pages
}

impl Book<'_> {
    #[cfg(test)]
    pub(in crate::book) fn settle_pages(&self, doc: &Document, passes: usize) -> R<Layout> {
        self.settled_output(doc, passes).map(|(layout, _)| layout)
    }

    // The live document reads in the manual order, even after a move. A
    // proposal reads in its own page order, which `Version::confirm` has
    // already matched to the manual order exactly.
    // Remeasure on every pass. Changing the count in one docket can move
    // references in any other docket, even across a numbering restart.
    // The live table's policy selects the numbering: legacy dockets take
    // continuous folios in this order, explicit numbering keeps C5 and
    // refuses an order that differs from its dockets.
    pub(in crate::book) fn settled_output(
        &self,
        doc: &Document,
        passes: usize,
    ) -> R<(Layout, Destinations)> {
        targets::check_headings(self)?;
        let previous = &self.work.live.document;
        let pages = if doc == previous {
            self.work.manual_pages()?
        } else {
            doc.pages().collect()
        };
        let mut positions = self.work.paging.positions.clone();
        let shared = Arc::new(doc.clone());
        let reading = (self.reading_policy(doc, &pages), passes);
        confirm_reading(previous, doc, reading, |_, sides| {
            let mut pass = Measurement::new(self, &shared, sides, &positions);
            let next = pass.measure().map_err(Error::Measurement)?;
            let pending = positions != next;
            let layout = pass.layout;
            positions = next;
            Ok((layout, pending))
        })
        .map_err(|err| err.message(|_| None))
    }
}

impl Publication {
    // The visible pages in manual order, shared with the live table.
    fn manual_pages(&self) -> R<Vec<Identity>> {
        self.paging
            .order
            .iter()
            .map(|&slot| {
                self.live
                    .slots
                    .get(slot)
                    .copied()
                    .ok_or_else(|| "Missing page slot".into())
            })
            .collect()
    }
}

type Positions = BTreeMap<(usize, u64), usize>;

struct Measurement<'b, 'a> {
    book: &'b Book<'a>,
    doc: &'b Arc<Document>,
    sides: BTreeMap<Identity, &'b Side>,
    positions: &'b Positions,
    layout: Layout,
}

impl<'b, 'a> Measurement<'b, 'a> {
    fn new(
        book: &'b Book<'a>,
        doc: &'b Arc<Document>,
        plan: &'b [Side],
        positions: &'b Positions,
    ) -> Self {
        let (layout, sides) = resolve(plan);
        Self {
            book,
            doc,
            sides,
            positions,
            layout,
        }
    }

    fn side(&self, slot: usize) -> R<&'b Side> {
        let id = self
            .book
            .work
            .live
            .slots
            .get(slot)
            .ok_or("Missing page slot")?;
        self.sides
            .get(id)
            .copied()
            .ok_or_else(|| "Missing page in the output plan".into())
    }

    fn identity(&self, text: &Text, serial: u64) -> R<Identity> {
        local(
            *self
                .book
                .work
                .live
                .bases
                .get(&text.id)
                .ok_or("Missing story")?,
            serial,
        )
    }

    fn target(&mut self, Dest(i, paragraph): Dest) -> R<&'b Side> {
        let (id, slot) = self.reference_site(i, paragraph)?;
        let side = self.side(slot)?;
        let page = side.page.ok_or("A reference cannot target a blank")?;
        self.layout
            .references
            .insert(id, self.layout.references[&page].clone());
        Ok(side)
    }

    // Released pages contain no frames. The relative order of surviving
    // slots is unchanged, but a paragraph can move to a different slot.
    fn reading(&self, d: Dest) -> (usize, i64, i64, usize) {
        self.book.work.heading_order(d, self.positions)
    }

    fn destination(&self, text: &Text, role: &Role) -> R<Dest> {
        let target = if matches!(role, Role::Running) {
            let page = self.book.work.rank(text.frames[0].page);
            self.book
                .work
                .entries_by(1, |d| self.reading(d))
                .into_iter()
                .rev()
                .map(|(d, _)| d)
                .find(|&d| self.reading(d).0 <= page)
        } else {
            self.book.work.bound_dest(role)
        };
        target.ok_or_else(|| "Missing reference destination".into())
    }

    fn measure(&mut self) -> R<Positions> {
        let mut next = self.positions.clone();
        for (i, text) in self.book.work.doc.stories.iter().enumerate() {
            self.story(i, text, &mut next)?;
        }
        self.record_targets(&next, None)?;
        Ok(next)
    }

    fn story(&mut self, i: usize, text: &Text, next: &mut Positions) -> R<()> {
        if self.book.work.live.archived_slot(text.frames[0].page) {
            return Ok(());
        }
        if matches!(self.book.work.role(text), Some(Role::Contents(_))) {
            self.contents(text)?;
            return Ok(());
        }
        let generated = self.display(text)?;
        if generated.is_none() && text.frames.len() == 1 {
            return Ok(());
        }
        let editor = self.measure_text(text, generated.as_ref().unwrap_or(text))?;
        update_positions(next, (i, text), &editor)
    }

    fn display(&mut self, text: &Text) -> R<Option<Text>> {
        let book = self.book;
        let line = match book.work.copy_role(text) {
            Some(Role::Number(long)) => self.number(text, long)?,
            Some(Role::Template(id, key)) => {
                let i = book
                    .work
                    .destination(&key)
                    .ok_or("Missing template destination")?;
                self.target(Dest(i, None))?;
                let visible = self.side(text.frames[0].page)?.visible;
                let number = |slot| self.side(slot).ok().map(padded);
                book.work.template_with(text, (&id, &key, visible), number)
            }
            Some(role @ (Role::Reference(..) | Role::Paragraph(..) | Role::Running)) => {
                let dest = self.destination(text, &role)?;
                let side = self.target(dest)?;
                Some(fields::reference(book, dest, &role, &side.label))
            }
            _ => None,
        };
        if let Some(line) = line {
            let mut copy = text.clone();
            copy.paragraphs = vec![navigation::generated_line(text, line, false)];
            return Ok(Some(copy));
        }
        book.work
            .inline_copy(text, false, |d| Ok(self.target(d)?.label.clone()))
    }

    fn number(&self, text: &Text, long: bool) -> R<Option<String>> {
        let side = self.side(text.frames[0].page)?;
        let total = self.sides.len() + self.layout.blanks.len();
        Ok(fields::number(side, long, total))
    }

    fn measure_text(&mut self, source: &Text, display: &Text) -> R<Editor<'a>> {
        let owner = self.identity(source, 0)?;
        let pages = source
            .frames
            .iter()
            .map(|frame| {
                self.side(frame.page)?
                    .page
                    .ok_or_else(|| "Missing frame page".into())
            })
            .collect::<R<Vec<_>>>()?;
        let binding = Binding::shared(self.doc.clone(), pages)?;
        let label = &self.side(source.frames[0].page)?.label;
        let editor = Editor::restore_bound(
            self.book.cap,
            display,
            &binding,
            self.book.work.format.indent,
        )
        .map_err(|why| format!("Text on page {label} could not settle. {why}"))?;
        let mut occupied = BTreeSet::new();
        for (page, end) in editor.line_breaks(display)? {
            self.layout.fragments.push(Fragment { owner, page, end });
            let role = &self.doc.page_facts(page).map_err(|e| e.sentence())?.role;
            occupied.extend((*role == (PageRole::Continuation { owner })).then_some(page));
        }
        if source.frames.len() > 1 {
            self.layout.continuations.insert(owner, occupied.len());
        }
        Ok(editor)
    }

    fn contents(&mut self, text: &Text) -> R<()> {
        let book = self.book;
        let positions = self.positions;
        let flow = book.flow_with(
            text,
            |d| book.work.heading_order(d, positions),
            |d| Ok(padded(self.target(d)?)),
        )?;
        if flow.start != flow.lines.len() {
            return Err("The contents need another page before removal can be reviewed".into());
        }
        let owner = self.identity(text, 0)?;
        let mut ranges: Vec<_> = flow
            .ranges
            .into_iter()
            .filter(|(_, r)| !r.is_empty())
            .collect();
        ranges.sort_by_key(|(_, r)| r.start);
        let mut occupied = BTreeSet::new();
        let mut offset = 0;
        for (index, range) in ranges {
            let frame = &self.book.work.doc.stories[index];
            let slot = frame.frames[0].page;
            let page = self.side(slot)?.page.ok_or("Missing contents page")?;
            let generated = self.book.work.doc.pages[slot]
                .auto
                .as_ref()
                .is_some_and(|a| a.source == text.id);
            occupied.extend(generated.then_some(page));
            offset += self.contents_breaks(frame, &flow.lines[range], (owner, page, offset))?;
        }
        self.layout.continuations.insert(owner, occupied.len());
        Ok(())
    }

    fn contents_breaks(
        &mut self,
        frame: &Text,
        lines: &[String],
        (owner, page, offset): (Identity, Identity, usize),
    ) -> R<usize> {
        let mut display = frame.clone();
        display.paragraphs = lines
            .iter()
            .map(|line| navigation::generated_line(frame, line.clone(), true))
            .collect();
        let binding = Binding::shared(self.doc.clone(), vec![page])?;
        let editor = Editor::restore_bound(
            self.book.cap,
            &display,
            &binding,
            self.book.work.format.indent,
        )?;
        let breaks = editor.line_breaks(&display)?;
        let length = breaks.last().ok_or("Contents did not fit")?.1;
        self.layout
            .fragments
            .extend(breaks.into_iter().map(|(page, end)| Fragment {
                owner,
                page,
                end: offset + end,
            }));
        Ok(length)
    }
}

use fields::padded;

fn resolve(plan: &[Side]) -> (Layout, BTreeMap<Identity, &Side>) {
    let mut layout = Layout::default();
    let mut sides = BTreeMap::new();
    for side in plan {
        if let Some(page) = side.page {
            sides.insert(page, side);
            layout.references.insert(
                page,
                Reference {
                    page,
                    folio: side.folio,
                    label: side.label.clone(),
                },
            );
        } else {
            layout.blanks.push(side.docket);
        }
    }
    (layout, sides)
}

fn update_positions(next: &mut Positions, (i, text): (usize, &Text), editor: &Editor) -> R<()> {
    for (j, p) in text.paragraphs.iter().enumerate() {
        if let Some(slot) = next.get_mut(&(i, p.serial)) {
            *slot = editor.mark_slot(j).ok_or("Heading no longer fits")?;
        }
    }
    Ok(())
}
