//! The first physical sheet stores the reading sequence. Its normal artwork
//! transaction records the sequence change, including across save and reopen.
use super::*;
use fields::Role;
use std::collections::BTreeSet;
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Sequence {
    pub(super) pages: Vec<usize>,
    pub(super) removed: Vec<usize>,
}
impl Default for Sequence {
    fn default() -> Self {
        Self {
            pages: (0..8).collect(),
            removed: vec![],
        }
    }
}
impl Sequence {
    pub(super) fn enabled(&self, b: &Book, n: usize) -> bool {
        self.pages.contains(&n) || b.doc.pages[n].auto.is_some() && !self.removed.contains(&n)
    }
    pub(super) fn move_manual(&mut self, slot: usize, target: usize, after: bool) -> R<()> {
        let prior = self
            .pages
            .iter()
            .position(|&n| n == slot)
            .ok_or("Missing moved page")?;
        self.pages.remove(prior);
        let at = self
            .pages
            .iter()
            .position(|&n| n == target)
            .ok_or("Missing move target")?;
        self.pages.insert(at + usize::from(after), slot);
        Ok(())
    }
    fn remove(&mut self, n: usize) {
        self.pages.retain(|p| *p != n);
        self.removed.push(n);
    }
}
pub(super) fn validate(doc: &Issue, p: &Page) -> R<()> {
    let Some(s) = &p.sequence else { return Ok(()) };
    let mut seen = BTreeSet::new();
    if p.id != doc.pages[0].id
        || s.pages.is_empty()
        || !s
            .pages
            .iter()
            .chain(&s.removed)
            .all(|&i| i < doc.pages.len() && seen.insert(i))
    {
        return Err("Invalid page sequence".into());
    }
    Ok(())
}
pub(super) fn initial(doc: &Issue) -> R<Vec<usize>> {
    validate(doc, &doc.pages[0])?;
    Ok(doc.pages[0].sequence.clone().unwrap_or_default().pages)
}
pub(super) use verity_studio::pages::commands::Edit as Action;
pub(super) type PageTarget = verity_studio::pages::commands::Target<String>;

impl Book<'_> {
    pub(super) fn page_target(&self, position: usize) -> Option<PageTarget> {
        let page = self.doc.pages.get(*self.order.get(position)?)?;
        Some(PageTarget {
            id: page.id.clone(),
            position,
        })
    }
    pub(super) fn resolve_page(&self, target: &PageTarget) -> R<usize> {
        let position = target.resolve(|i| self.page_target(i).map(|p| p.id))?;
        Ok(self.order[position])
    }
    fn capture_edit(&self, cmd: Action) -> R<Vec<(usize, PageTarget)>> {
        let moved = match cmd {
            Action::Move(from, to, _) if from == to => {
                return Err("Choose two different pages".into());
            }
            Action::Move(from, to, _) => Some([from, to]),
            _ => None,
        };
        std::iter::once(self.visible_page())
            .chain(moved.into_iter().flatten())
            .map(|slot| {
                let position = self
                    .order
                    .iter()
                    .position(|&n| n == slot)
                    .ok_or("Contents has changed")?;
                Ok((
                    slot,
                    self.page_target(position).ok_or("Contents has changed")?,
                ))
            })
            .collect()
    }
    pub(super) fn check_page(&self, cmd: Action, active_frame: bool) -> R<()> {
        let n = self.visible_page();
        let deleting = matches!(cmd, Action::Delete);
        cmd.check(
            self.gesture.is_some() || self.transform.drag.is_some() || active_frame,
            deleting && self.doc.pages[n].defines(),
            !deleting
                || self.doc.pages[0]
                    .sequence
                    .as_ref()
                    .is_none_or(|seq| seq.pages.iter().any(|&i| i != n)),
        )?;
        Ok(())
    }
}
impl App<'_> {
    pub(super) fn page_action(&mut self, cmd: Action) -> R<()> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        // Publishing pending text can replace or reorder overflow pages.
        let targets = b.capture_edit(cmd)?;
        b.check_page(cmd, self.editor.active_frame().is_some())?;
        let n = b.visible_page();
        b.publish(&self.editor)?;
        if b.visible_page() != n
            || targets
                .iter()
                .any(|(slot, target)| b.resolve_page(target).ok() != Some(*slot))
        {
            return Err("Reading order changed. Choose the target again.".into());
        }
        let rank = b.rank(n);
        let mut seq = b.sequence();
        let next = change(b, &self.editor, &mut seq, cmd)?;
        if matches!(cmd, Action::Move(..)) && seq == b.sequence() {
            return Ok(());
        }
        if !b.commit_move(cmd, &seq)? {
            b.doc.pages[0].sequence = Some(seq);
        }
        b.reset_order()?;
        let focus = if b.order.contains(&next) {
            next
        } else {
            b.order[rank.min(b.total() - 1)]
        };
        b.publish(&self.editor)?;
        if matches!(cmd, Action::Add | Action::Duplicate) {
            b.art.group_growth(b.live.growth(next, n)?)?;
        }
        self.visit(focus)?;
        self.enter_select();
        self.bar.report = self.book.as_ref().unwrap().page_feedback(cmd, n);
        Ok(())
    }
}
impl<'a> Book<'a> {
    pub(super) fn sequence(&self) -> Sequence {
        self.doc.pages[0].sequence.clone().unwrap_or_default()
    }
    pub(super) fn reset_order(&mut self) -> R<()> {
        self.order = initial(&self.doc)?;
        self.previews.borrow_mut().fill(None);
        self.repaginate();
        Ok(())
    }
    pub(super) fn insertion(&self, s: &Sequence, target: usize, after: bool) -> usize {
        let cut = self.rank(target) + usize::from(after);
        self.order[..cut]
            .iter()
            .filter(|i| s.pages.contains(i))
            .count()
    }
    pub(super) fn create_page(&mut self, e: &Editor<'a>, n: usize, copy: bool) -> R<usize> {
        let page = self.doc.pages.len();
        let mut draft = if copy {
            duplicate(self, e, n)?
        } else {
            blank(page, 0xfff8e9)
        };
        let mut live = self.live.clone();
        live.grow(n, page)?;
        let mut editors = vec![];
        for t in &mut draft.stories {
            let editor = live.editor(self.cap, t)?;
            editor.snapshot(t)?;
            editors.push(Some(editor));
        }
        self.live = live;
        self.inline.extend(draft.links);
        let mut base = draft.page.clone();
        base.shared.clear();
        self.art.observed.push(base);
        self.doc.pages.push(draft.page);
        self.doc.stories.extend(draft.stories);
        self.editors.extend(editors);
        self.previews.borrow_mut().push(None);
        Ok(page)
    }
    fn copy_story(&self, e: &Editor<'a>, i: usize, slot: usize) -> R<Text> {
        let mut t = self.doc.stories[i].clone();
        if t.frames.len() > 1 {
            let ed = self.editors[i].as_ref().unwrap_or(e);
            ed.isolate(&mut t, slot)?;
            fit_fragment(self.cap, &mut t)?;
        } else if matches!(self.role(&t), Some(Role::Continue(_))) {
            self.field(i)?.ok_or("Missing contents")?.snapshot(&mut t)?;
        }
        Ok(t)
    }
}
struct Draft {
    page: Page,
    stories: Vec<Text>,
    links: Vec<threads::Inline>,
}
fn blank(n: usize, paper: u32) -> Draft {
    let mut body = overflow::frame(n, [44, 52, 552, 700], "", 18);
    body.paragraphs[0].runs.clear();
    let folio = overflow::frame(n, [515, 784, 80, 40], "00", 14);
    let page = Page {
        shared: Default::default(),
        id: uid(),
        name: "New page".into(),
        paper,
        sequence: None,
        auto: None,
        levels: Default::default(),
        angles: Default::default(),
        fields: BTreeMap::from([(folio.id.clone(), Role::Number(false))]),
        objects: vec![],
    };
    Draft {
        page,
        stories: vec![body, folio],
        links: vec![],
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
fn duplicate<'a>(b: &Book<'a>, e: &Editor<'a>, n: usize) -> R<Draft> {
    let mut page = b.doc.pages[n].clone();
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
    for (i, t) in b.doc.stories.iter().enumerate() {
        let Some(slot) = t.frames.iter().position(|f| f.page == n) else {
            continue;
        };
        let mut copy = b.copy_story(e, i, slot)?;
        renew(&mut copy.id, &mut ids);
        copy_levels(b, (i, n), &copy, &mut page);
        let f = &mut copy.frames[0];
        renew(&mut f.id, &mut ids);
        f.page = b.doc.pages.len();
        f.anchor = f.anchor.as_ref().and_then(|k| ids.get(k).cloned());
        if let Some(role) = b.copy_role(t) {
            page.fields.insert(copy.id.clone(), role);
        }
        stories.push(copy);
    }
    remap(&mut page, &ids);
    for link in &b.inline {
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
fn change<'a>(b: &mut Book<'a>, e: &Editor<'a>, seq: &mut Sequence, cmd: Action) -> R<usize> {
    let n = b.visible_page();
    let next = match cmd {
        Action::Add | Action::Duplicate => {
            let page = b.create_page(e, n, matches!(cmd, Action::Duplicate))?;
            let at = b.insertion(seq, n, true);
            seq.pages.insert(at, page);
            page
        }
        Action::Delete => {
            seq.remove(n);
            usize::MAX
        }
        Action::Move(from, target, after)
            if seq.pages.contains(&from) && seq.pages.contains(&target) =>
        {
            seq.move_manual(from, target, after)?;
            from
        }
        Action::Move(from, target, after) => {
            seq.pages.retain(|p| *p != from);
            let at = b.insertion(seq, target, after);
            seq.pages.insert(at, from);
            from
        }
    };
    Ok(next)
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

impl Book<'_> {
    fn page_feedback(&self, cmd: Action, n: usize) -> String {
        if !matches!(cmd, Action::Delete) {
            return "Pages updated   /   Ctrl+Z to undo".into();
        }
        if self.doc.pages[n].auto.is_some() {
            return "Page deleted. Overflow can create a replacement. Ctrl+Z to undo".into();
        }
        if self
            .doc
            .stories
            .iter()
            .any(|t| t.frames.len() > 1 && t.frames.iter().any(|f| f.page == n))
        {
            return "Deleted page retained in thread history. Ctrl+Z restores it".into();
        }
        "Page deleted   /   Ctrl+Z to undo".into()
    }
}

fn copy_levels(b: &Book, (i, n): (usize, usize), copy: &Text, p: &mut Page) {
    let original = &b.doc.stories[i];
    let Some(levels) = b.doc.pages[original.frames[0].page]
        .levels
        .get(&original.id)
    else {
        return;
    };
    let copied: BTreeMap<_, _> = levels
        .iter()
        .filter(|(serial, _)| {
            b.positions
                .get(&(i, **serial))
                .is_some_and(|slot| original.frames[*slot].page == n)
        })
        .map(|(&k, &v)| (k, v))
        .collect();
    if !copied.is_empty() {
        p.levels.insert(copy.id.clone(), copied);
    }
}
