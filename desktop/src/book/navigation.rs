//! Resolve destinations and project running labels, folios and links for display.
pub(super) use super::tideline::article;
use super::tideline::{Kind, Link};
use super::*;
use threads::Dest;
use workspace::Do;
pub(super) fn headline(t: &Text) -> String {
    t.paragraphs
        .iter()
        .map(|p| p.text.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
impl<'a> Book<'a> {
    pub(super) fn outline(&self) -> Vec<(String, Do)> {
        let mut rows: Vec<_> = self
            .work
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(_, t)| match self.work.role(t) {
                Some(fields::Role::Heading(_)) => true,
                None => tideline::is_target(&t.id),
                _ => false,
            })
            .collect();
        let mut all: Vec<_> = rows.drain(..).map(|(i, _)| Dest(i, None)).collect();
        all.extend(
            self.work
                .entries(3)
                .into_iter()
                .map(|e| e.0)
                .filter(|d| d.1.is_some()),
        );
        all.retain(|d| self.work.paging.order.contains(&self.work.location(*d).0));
        all.sort_by_key(|d| self.work.reading(*d));
        all.into_iter()
            .map(|d| {
                (
                    format!(
                        "Outline   /   {}   {}",
                        self.link_label(d),
                        self.work.name_of(d)
                    ),
                    d.1.map_or(Do::Outline(d.0), |_| Do::Jump(d)),
                )
            })
            .collect()
    }
    pub(super) fn value(&self, t: &Text) -> Option<String> {
        self.default_field(t).ok().flatten()
    }
    fn default_field(&self, t: &Text) -> R<Option<String>> {
        let Some(link) = tideline::link(&t.id) else {
            return Ok(None);
        };
        self.template(t, &t.id, link.heading())
    }
    pub(super) fn template(&self, t: &Text, id: &str, key: &str) -> R<Option<String>> {
        let Some(link) = tideline::link(id) else {
            return Ok(None);
        };
        if t.paragraphs.len() != 1 || t.paragraphs[0].text != link.original() || t.frames.len() != 1
        {
            return Ok(None);
        }
        let side = self.page_side(t.frames[0].page)?;
        if link.kind() == Kind::Folio && !side.visible {
            return Ok(Some(" ".into()));
        }
        let index = self
            .work
            .destination(key)
            .ok_or("Missing template destination")?;
        if self
            .work
            .paging
            .order
            .contains(&self.work.doc.stories[index].frames[0].page)
        {
            self.route(Dest(index, None))?;
        }
        Ok(self.work.template_with(t, (id, key, side.visible), |slot| {
            self.page_side(slot).ok().map(fields::padded)
        }))
    }
    pub(super) fn field(&self, i: usize) -> R<Option<Editor<'a>>> {
        let t = &self.work.doc.stories[i];
        if self.work.shared_link(i).is_some() {
            return self.projection(i);
        }
        let lines = self.field_lines(t)?;
        if lines.is_empty() {
            return self.inline_field(t);
        }
        let mut generated = t.clone();
        let contents = matches!(
            self.work.role(t),
            Some(fields::Role::Contents(_) | fields::Role::Continue(_))
        );
        generated.paragraphs = lines
            .into_iter()
            .map(|text| generated_line(t, text, contents))
            .collect();
        let item = self.work.live.editor(self.cap, &generated).map_err(|err| {
            let reason = err.replace("Overflow", "Overset");
            format!(
                "{reason} in generated text on page {}",
                self.work.number(t.frames[0].page)
            )
        })?;
        Ok(Some(item))
    }
    pub(super) fn field_lines(&self, t: &Text) -> R<Vec<String>> {
        match self.work.role(t) {
            Some(r) => self.resolve(t, r),
            None => Ok(self.default_field(t)?.into_iter().collect()),
        }
    }
    fn link_at(&self, v: View, page: usize, pos: (i64, i64)) -> Option<Dest> {
        let (x, y) = v.pixel(pos)?;
        let i = self.text_at(page, (x.into(), y.into()))?;
        let t = &self.work.doc.stories[i];
        let slot = t.frames.iter().position(|f| f.page == page)?;
        let f = &t.frames[slot];
        let (x, y) = transform::local(
            f.rect,
            transform::angle(&self.work.doc.pages[page], &f.id, true),
            (x.into(), y.into()),
        );
        if (self.work.has_inline(i)
            && matches!(
                self.work.role(t),
                None | Some(fields::Role::Heading(_) | fields::Role::Plain)
            ))
            || matches!(
                self.work.role(t),
                Some(fields::Role::Contents(_) | fields::Role::Continue(_))
            )
        {
            let mut ed = self.field(i).ok()??;
            ed.show_slot(slot).ok()?;
            let hit = ed.source_hit((x.try_into().ok()?, y.try_into().ok()?))?;
            return self.hit_dest(t, hit);
        }
        match self.work.role(t) {
            None => self
                .work
                .destination(tideline::link(&t.id)?.heading())
                .filter(|j| {
                    self.work
                        .paging
                        .order
                        .contains(&self.work.doc.stories[*j].frames[0].page)
                })
                .map(|i| Dest(i, None)),
            _ => self.field_dest(t),
        }
    }
}

impl Publication {
    pub(super) fn destination(&self, key: &str) -> Option<usize> {
        self.doc.stories.iter().position(|t| t.id == key)
    }
    pub(super) fn section(&self, page: usize) -> &str {
        if page >= self.doc.pages.len() {
            return "Contents";
        }
        self.doc
            .stories
            .iter()
            .find(|t| {
                t.frames[0].page == page
                    && tideline::link(&t.id).is_some_and(|l| l.kind() == Kind::Header)
            })
            .and_then(|t| self.destination(tideline::link(&t.id)?.heading()))
            .map_or(&self.doc.pages[page].name, |i| {
                &self.doc.stories[i].paragraphs[0].text
            })
    }
    pub(super) fn template_with(
        &self,
        t: &Text,
        (id, key, visible): (&str, &str, bool),
        number: impl Fn(usize) -> Option<String>,
    ) -> Option<String> {
        let link = tideline::link(id)?;
        let [p] = t.paragraphs.as_slice() else {
            return None;
        };
        if p.text != link.original() || t.frames.len() != 1 {
            return None;
        }
        let target = &self.doc.stories[self.destination(key)?];
        let value = match link.kind() {
            Kind::Number if !self.paging.order.contains(&target.frames[0].page) => "â€“".into(),
            Kind::Number => number(target.frames[0].page)?,
            Kind::Folio if !visible => return None,
            Kind::Folio => format!(
                "{}{}",
                link.original()
                    .trim_end_matches(|c: char| c.is_ascii_digit()),
                number(t.frames[0].page)?
            ),
            Kind::Label | Kind::Subtitle if !self.paging.order.contains(&target.frames[0].page) => {
                " ".into()
            }
            Kind::Subtitle => return None,
            Kind::Label | Kind::Header => label(link, target)?,
        };
        (value != p.text).then_some(value)
    }
}
impl App<'_> {
    pub(super) fn jump_heading(&mut self, i: usize) -> R<()> {
        self.jump_dest(Dest(i, None))
    }
    pub(crate) fn edit_link(&mut self) -> R<bool> {
        let (Some(b), Some(p)) = (&self.book, self.pointer) else {
            return Ok(false);
        };
        let page = b.under(&self.docks, self.view, p);
        let Some(i) = b.link_at(b.shift(&self.docks, self.view, page), page, p) else {
            return Ok(false);
        };
        self.jump_dest(i)?;
        Ok(true)
    }
    pub(super) fn proof_link(&mut self) -> R<()> {
        if let Some(b) = &self.book {
            b.guard_publication()?;
        }
        let (Some(b), Some(n), Some((x, y))) = (&self.book, self.bar.proof, self.pointer) else {
            return Ok(());
        };
        let (w, h) = self.view.size;
        let extra = bar::MAGAZINE_HEIGHT - bar::STRIP;
        let p = (x, y + i64::from(extra));
        let (mut v, a, z) = b.proof_origin(&self.docks, View::portrait((w, h + extra)), n);
        let width = v.screen(crate::paper::counts().0, 0).0 - v.offset.0;
        let mut page = a;
        if a != z && x >= v.offset.0 + width {
            v.offset.0 += width;
            page = z;
        }
        if let Some(i) = b.link_at(v, page, p) {
            self.bar.proof = Some(b.destination_slot(i)?);
            self.redraw();
        }
        Ok(())
    }
}

fn label(link: &Link, target: &Text) -> Option<String> {
    let title = headline(target);
    if title.is_empty() || title == link.headline() {
        return None;
    }
    Some(if link.kind() == Kind::Header {
        format!(
            "{}/     {}",
            link.original().split_once('/')?.0,
            title.to_uppercase()
        )
    } else {
        title
    })
}

pub(super) fn generated_line(t: &Text, text: String, contents: bool) -> ParagraphData {
    let mut p = t.paragraphs[0].clone();
    p.serial = 0;
    p.origins.clear();
    p.advance.clear();
    p.heights.clear();
    p.runs.truncate(1);
    if let Some(run) = p.runs.first_mut() {
        run.0 = text.len();
    }
    if contents {
        p.style = [0, 0, 16, 21, 0, 0, 0, 0, 3];
        if let Some(run) = p.runs.first_mut() {
            run.2 = 0;
        }
    }
    p.text = text;
    p
}

impl Book<'_> {
    fn hit_dest(&self, t: &Text, hit: (usize, usize)) -> Option<Dest> {
        if matches!(
            self.work.role(t),
            Some(fields::Role::Contents(_) | fields::Role::Continue(_))
        ) {
            return self.partition(t).ok()?.1.get(hit.0).copied();
        }
        self.inline_at(t, self.source_byte(t, hit)?)
    }
}

impl Publication {
    pub(super) fn copy_role(&self, t: &Text) -> Option<fields::Role> {
        use fields::Role;
        match self.role(t) {
            Some(Role::Continue(_)) => return None,
            Some(r) => return Some(r.clone()),
            None if article(t) => return Some(Role::Heading(1)),
            None => {}
        }
        let l = tideline::link(&t.id)?;
        if t.paragraphs[0].text != l.original() {
            return None;
        }
        Some(Role::Template(t.id.clone(), l.heading().to_owned()))
    }
}
