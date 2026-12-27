//! Page drafts built off the book: an empty or blank page, or a copy of a page
//! with its story fragments, fresh identities and remapped links. Nothing here
//! changes the book. `pages::preparation` allocates the slot, builds the editors
//! and installs a draft. `creation` uses the empty page for a new publication.
use super::{Book, Page, Publication, R, Text, fields::Role, overflow, threads, tideline, uid};
use crate::editor::Editor;
use crate::publication_format::PublicationFormat;
use std::collections::BTreeMap;
use verity_door::{Capture, story::Overrides};

#[derive(Clone)]
pub(super) struct Draft {
    pub(super) page: Page,
    pub(super) stories: Vec<Text>,
    pub(super) links: Vec<threads::Inline>,
}

/// What an added blank page copies from the pages already there.
#[derive(Clone, Copy)]
pub(super) struct Look {
    paper: u32,
    numbered: bool,
}

impl Publication {
    /// The commonest paper, and a page number only if most pages have one. Contents pages the
    /// program added are not counted.
    pub(super) fn page_look(&self) -> Look {
        let slots = || {
            self.paging
                .order
                .iter()
                .copied()
                .filter(|&n| self.doc.pages[n].auto.is_none())
        };
        let mut papers = BTreeMap::new();
        for n in slots() {
            *papers.entry(self.doc.pages[n].paper).or_insert(0) += 1;
        }
        let most = papers.values().max().copied();
        // Two papers used equally often leave the choice to the earlier page.
        let paper = slots()
            .map(|n| self.doc.pages[n].paper)
            .find(|paper| papers.get(paper).copied() == most)
            .unwrap_or(self.format.fresh_paper);
        let numbered = slots().filter(|&n| self.has_number(n)).count();
        Look {
            paper,
            numbered: numbered * 2 > slots().count(),
        }
    }

    /// Whether the page has a page number frame. A sample page's number still counts after its
    /// text is changed. A copy made after that holds plain text and does not count.
    fn has_number(&self, page: usize) -> bool {
        let folio =
            |id: &str| tideline::link(id).is_some_and(|l| l.kind() == tideline::Kind::Folio);
        self.doc
            .stories
            .iter()
            .filter(|t| t.frames.iter().any(|f| f.page == page))
            .any(|t| match self.role(t) {
                Some(Role::Number(_)) => true,
                Some(Role::Template(id, _)) => folio(id),
                Some(_) => false,
                None => folio(&t.id),
            })
    }
}

pub(super) fn empty_page(n: usize, paper: u32, format: &PublicationFormat) -> (Page, Text) {
    let mut body = overflow::starting_frame(n, &format.body);
    let style = Overrides {
        composition: format.composition,
        ..Default::default()
    };
    // The first stored number is the line-breaking choice.
    body.paragraphs[0].style[0] = style.stored()[0];
    body.paragraphs[0].runs.clear();
    let page = Page {
        shared: Default::default(),
        id: uid(),
        name: "New page".into(),
        paper,
        sequence: None,
        auto: None,
        levels: Default::default(),
        angles: Default::default(),
        fields: BTreeMap::new(),
        objects: vec![],
    };
    (page, body)
}

pub(super) fn blank(n: usize, look: Look, format: &PublicationFormat) -> Draft {
    let (mut page, body) = empty_page(n, look.paper, format);
    let mut stories = vec![body];
    if look.numbered {
        let folio = overflow::starting_frame(n, &format.folio);
        page.fields.insert(folio.id.clone(), Role::Number(false));
        stories.push(folio);
    }
    Draft {
        page,
        stories,
        links: vec![],
    }
}

pub(super) fn duplicate<'a>(b: &Book<'a>, e: &Editor<'a>, n: usize) -> R<Draft> {
    let mut page = b.work.doc.pages[n].clone();
    page.id = uid();
    page.name = format!("{} copy", page.name);
    page.auto = None;
    page.sequence = None;
    page.fields.clear();
    page.levels.clear();
    let mut ids = BTreeMap::new();
    for o in &mut page.objects {
        renew(&mut o.id, &mut ids);
        if let Some(p) = &mut o.insert {
            p.separate()
        }
    }
    let mut stories = vec![];
    let mut links = vec![];
    for (i, t) in b.work.doc.stories.iter().enumerate() {
        let Some(slot) = t.frames.iter().position(|f| f.page == n) else {
            continue;
        };
        let mut copy = b.copy_story(e, i, slot)?;
        renew(&mut copy.id, &mut ids);
        copy_levels(b, (i, n), &copy, &mut page);
        let f = &mut copy.frames[0];
        renew(&mut f.id, &mut ids);
        f.page = b.work.doc.pages.len();
        f.anchor = f.anchor.as_ref().and_then(|k| ids.get(k).cloned());
        if let Some(role) = b.work.copy_role(t) {
            page.fields.insert(copy.id.clone(), role);
        }
        stories.push(copy);
    }
    remap(&mut page, &ids);
    for link in &b.work.inline {
        if let Some(copy) = link.duplicate(&ids) {
            links.push(copy);
        }
    }
    Ok(Draft {
        page,
        stories,
        links,
    })
}

impl<'a> Book<'a> {
    fn copy_story(&self, e: &Editor<'a>, i: usize, slot: usize) -> R<Text> {
        let mut t = self.work.doc.stories[i].clone();
        if t.frames.len() > 1 {
            let ed = self.editors[i].as_ref().unwrap_or(e);
            ed.isolate(&mut t, slot)?;
            fit_fragment(self.cap, &mut t)?;
        } else if matches!(self.work.role(&t), Some(Role::Continue(_))) {
            self.field(i)?.ok_or("Missing contents")?.snapshot(&mut t)?;
        }
        Ok(t)
    }
}

// A cut through a justified paragraph makes the last line ragged. Preserve
// the frame and all visible words by tightening only that paragraph if needed.
fn fit_fragment(cap: &Capture, t: &mut Text) -> R<()> {
    for _ in 0..=6 {
        match Editor::restore(cap, t) {
            Ok(_) => return Ok(()),
            Err(s) if s.contains("Overflow") => {}
            Err(err) => return Err(err),
        }
        for r in &mut t.paragraphs.last_mut().ok_or("Missing paragraph")?.runs {
            r.5 = r.5.saturating_sub(1);
        }
    }
    Err("Copied text no longer fits. Enlarge the linked frame before duplicating.".into())
}

fn copy_levels(b: &Book, (i, n): (usize, usize), copy: &Text, p: &mut Page) {
    let original = &b.work.doc.stories[i];
    let Some(levels) = b.work.doc.pages[original.frames[0].page]
        .levels
        .get(&original.id)
    else {
        return;
    };
    let copied: BTreeMap<_, _> = levels
        .iter()
        .filter(|(serial, _)| {
            b.work
                .paging
                .positions
                .get(&(i, **serial))
                .is_some_and(|slot| original.frames[*slot].page == n)
        })
        .map(|(&k, &v)| (k, v))
        .collect();
    if !copied.is_empty() {
        p.levels.insert(copy.id.clone(), copied);
    }
}

fn renew(key: &mut String, map: &mut BTreeMap<String, String>) {
    let fresh = uid();
    map.insert(std::mem::replace(key, fresh.clone()), fresh);
}

fn remap(p: &mut Page, ids: &BTreeMap<String, String>) {
    p.shared = std::mem::take(&mut p.shared)
        .into_iter()
        .filter_map(|(old, link)| Some((ids.get(&old)?.clone(), link)))
        .collect();
    p.angles = std::mem::take(&mut p.angles)
        .into_iter()
        .filter_map(|(k, a)| {
            let (kind, id) = k.split_once('/')?;
            Some((format!("{kind}/{}", ids.get(id)?), a))
        })
        .collect();
    for role in p.fields.values_mut() {
        if let Role::Template(_, k)
        | Role::Equation(k)
        | Role::Reference(k, _)
        | Role::Paragraph(k, ..)
        | Role::Continue(k) = role
            && let Some(new) = ids.get(k)
        {
            k.clone_from(new)
        }
    }
}
