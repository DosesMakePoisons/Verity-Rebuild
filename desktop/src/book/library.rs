//! Publication-local definitions. Direct links only, with geometry owned by each frame.
use super::*;
use workspace::Do;
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Link {
    source: String,
    style: bool,
    name: String,
}
#[derive(Clone, Copy)]
pub(super) enum Action {
    Open,
    Images,
    Create(bool),
    Place(usize),
    Bind(usize),
    Source(usize),
    Rename,
    Detach,
}
fn title(o: &Object) -> String {
    if o.asset.is_some() {
        o.title()
    } else {
        o.kind.clone()
    }
}
fn styled(p: &mut ParagraphData, s: &ParagraphData) {
    p.style = s.style;
    if let Some(mut run) = s.runs.first().copied().filter(|_| !p.text.is_empty()) {
        run.0 = p.text.len();
        p.runs = vec![run];
        p.heights.clear();
        p.advance.clear();
    }
}
impl<'a> Book<'a> {
    pub(super) fn invalidate_shared_text(&self) {
        for (i, _) in self
            .work
            .doc
            .pages
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.shared.is_empty())
        {
            self.viewing.previews.borrow_mut()[i] = None
        }
    }
    pub(super) fn styled_live(&self, i: usize, e: &Editor) -> R<Option<Editor<'a>>> {
        let mut item = self.projection(i).unwrap_or_default();
        if let Some(ed) = &mut item {
            ed.mirror_caret(e, |_, at| at)?
        }
        Ok(item)
    }
    pub(super) fn projection(&self, i: usize) -> R<Option<Editor<'a>>> {
        let Some(l) = self.work.shared_link(i) else {
            return Ok(None);
        };
        let src = &self.work.doc.stories[self
            .work
            .destination(&l.source)
            .ok_or("Missing text source")?];
        let mut t = self.work.doc.stories[i].clone();
        if l.style {
            t.paragraphs
                .iter_mut()
                .for_each(|p| styled(p, &src.paragraphs[0]));
        } else {
            t.paragraphs.clone_from(&src.paragraphs)
        }
        for p in &mut t.paragraphs {
            p.serial = 0;
            p.origins.clear()
        }
        self.work
            .live
            .editor(self.cap, &t)
            .map(Some)
            .map_err(|err| {
                format!(
                    "{} on page {} / {}",
                    l.name,
                    self.work.number(t.frames[0].page),
                    err.replace("Overflow", "Overset")
                )
            })
    }
    fn chosen(&self) -> R<String> {
        if self.insert_selected() {
            return Err("Use Edit for a technical insert".into());
        }
        if let Some(j) = self.single_art() {
            return Ok(self.work.doc.pages[self.page].objects[j].id.clone());
        }
        let i = self.field_index()?;
        let t = &self.work.doc.stories[i];
        if self.work.doc.pages[self.page].levels.contains_key(&t.id)
            || self.work.has_inline(i)
            || self.value(t).is_some()
            || !matches!(self.work.role(t), None | Some(fields::Role::Plain))
        {
            return Err("Use a plain standalone frame".into());
        }
        Ok(t.id.clone())
    }
    fn create_shared(&mut self, style: bool) -> R<()> {
        let source = self.chosen()?;
        let p = &mut self.work.doc.pages[self.page];
        if p.shared.contains_key(&source) {
            return Err("Detach first".into());
        }
        let title = if let Some(o) = p.art_by_id(&source) {
            title(o)
        } else {
            navigation::headline(&self.work.doc.stories[self.single_text().unwrap()])
        };
        let name = short_name(&title);
        self.work.doc.pages[self.page].shared.insert(
            source.clone(),
            Link {
                source,
                style,
                name,
            },
        );
        Ok(())
    }
    fn bind_shared(&mut self, i: usize) -> R<()> {
        let (n, l) = self.work.definition(i)?;
        let id = self.chosen()?;
        if kind(&self.work.doc, self.page, &id)? != kind(&self.work.doc, n, &l.source)? {
            return Err("Choose the same type of frame".into());
        }
        let src = self.work.doc.pages[n].art_by_id(&l.source).cloned();
        let p = &mut self.work.doc.pages[self.page];
        if p.shared.contains_key(&id) {
            return Err("Detach first".into());
        }
        if let Some(o) = src {
            apply(
                p.objects.iter_mut().find(|o| o.id == id).unwrap(),
                &o,
                l.style,
            )
        }
        p.shared.insert(id.clone(), l);
        if let Some(i) = self.work.destination(&id)
            && let Err(err) = self.projection(i)
        {
            self.work.doc.pages[self.page].shared.remove(&id);
            return Err(err);
        }
        Ok(())
    }
    fn detach_shared(&mut self) -> R<()> {
        let k = self.chosen()?;
        let link = self.work.doc.pages[self.page]
            .shared
            .get(&k)
            .ok_or("Select a linked item")?;
        if link.source == k {
            self.work
                .doc
                .pages
                .iter_mut()
                .for_each(|p| p.shared.retain(|_, v| v.source != k));
        } else {
            self.work.doc.pages[self.page].shared.remove(&k);
        }
        Ok(())
    }
    fn place_shared(&mut self, i: usize) -> R<()> {
        let (n, l) = self.work.definition(i)?;
        let mut o = self.work.doc.pages[n]
            .art_by_id(&l.source)
            .ok_or("Link a standalone text frame")?
            .clone();
        let rotation = transform::angle(&self.work.doc.pages[n], &o.id, false);
        o.id = uid();
        let (width, _) = crate::paper::counts();
        if !o.has_docket() && rotation == 0 && n == self.page && o.rect[0] + o.rect[2] + 16 <= width
        {
            o.rect[0] += 16
        }
        self.leave_select();
        let p = &mut self.work.doc.pages[self.page];
        if rotation != 0 {
            p.angles.insert(transform::key(&o.id, false), rotation);
        }
        p.shared.insert(o.id.clone(), l);
        let i = p.objects.len();
        p.objects.push(o);
        self.select_art(Some(i));
        Ok(())
    }
}

impl Publication {
    pub(super) fn shared_link(&self, i: usize) -> Option<&Link> {
        let t = &self.doc.stories[i];
        self.doc.pages[t.frames[0].page]
            .shared
            .get(&t.id)
            .filter(|l| l.source != t.id)
    }
    pub(super) fn styled_instance(&self, i: usize) -> bool {
        self.shared_link(i).is_some_and(|v| v.style)
    }
}

impl Book<'_> {
    fn rename_shared(&mut self) -> R<bool> {
        let key = self.chosen()?;
        let l = self.work.doc.pages[self.page]
            .shared
            .get(&key)
            .ok_or("Select a linked frame")?;
        let Some([name]) = form::edit(
            "Rename in library",
            [("Library name (15 characters)", l.name.as_str())],
            15,
        )?
        else {
            return Ok(false);
        };
        if name.is_empty() {
            return Ok(false);
        }
        let source = l.source.clone();
        for link in self
            .work
            .doc
            .pages
            .iter_mut()
            .flat_map(|p| p.shared.values_mut())
            .filter(|v| v.source == source)
        {
            link.name.clone_from(&name);
        }
        Ok(true)
    }
    pub(crate) fn content_copy(&self) -> bool {
        self.selected().is_none() && self.work.shared_link(self.active).is_some_and(|v| !v.style)
    }
    pub(super) fn check_local_text(&self) -> R<()> {
        let t = &self.work.doc.stories[self.active];
        if self.work.doc.pages[t.frames[0].page]
            .shared
            .contains_key(&t.id)
        {
            return Err("Unlink this frame in Assets / Library first".into());
        }
        Ok(())
    }
}
impl App<'_> {
    pub(crate) fn inspect_copy(&mut self) -> R<()> {
        self.enter_select();
        self.library_action(Action::Open)?;
        self.refresh("Linked text   |   Open its source in Library to edit");
        Ok(())
    }
}

mod artwork;
mod commands;
mod definitions;
use artwork::apply;
pub(super) use artwork::propagate;
use commands::short_name;
use definitions::kind;
pub(super) use definitions::validate;
