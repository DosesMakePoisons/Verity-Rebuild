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
impl Page {
    pub(super) fn defines(&self) -> bool {
        self.shared.iter().any(|(k, v)| k == &v.source)
    }
    fn art_by_id(&self, id: &str) -> Option<&Object> {
        self.objects.iter().find(|o| o.id == id)
    }
}
fn kind(doc: &Issue, n: usize, k: &str) -> R<&'static str> {
    if let Some(o) = doc.pages[n].art_by_id(k) {
        return Ok(if o.asset.is_some() { "Image" } else { "Shape" });
    }
    if doc
        .stories
        .iter()
        .any(|t| t.id == k && t.frames.len() == 1 && t.frames[0].page == n)
    {
        return Ok("Text");
    }
    Err("Missing library item".into())
}
pub(super) fn validate(doc: &Issue) -> R<()> {
    let links = || {
        doc.pages
            .iter()
            .enumerate()
            .flat_map(|(n, p)| p.shared.iter().map(move |pair| (n, pair)))
    };
    let mut defs = BTreeMap::new();
    for (n, (k, v)) in links() {
        if k == &v.source && defs.insert(k, (v, kind(doc, n, k)?)).is_some() {
            return Err("Duplicate definition".into());
        }
    }
    for (n, (k, v)) in links() {
        if defs.get(&v.source) != Some(&(v, kind(doc, n, k)?)) {
            return Err("Broken library link".into());
        }
    }
    Ok(())
}
fn apply(o: &mut Object, src: &Object, style: bool) {
    if !style {
        o.kind.clone_from(&src.kind);
        o.photo.clone_from(&src.photo);
        o.asset.clone_from(&src.asset);
    }
    o.fit = src.fit;
    o.color = src.color;
    o.photo.caption = src.photo.caption;
}
pub(super) fn propagate(old: &[Page], pages: &mut [Page], active: usize) {
    let Some(before) = old.get(active) else {
        return;
    };
    let p = &pages[active];
    let edits = p
        .objects
        .iter()
        .filter_map(|o| {
            let link = p.shared.get(&o.id)?;
            let prev = before.art_by_id(&o.id)?;
            if before.shared.get(&o.id) != Some(link) {
                return None;
            }
            let mut copy = prev.clone();
            apply(&mut copy, o, link.style);
            (copy != *prev).then(|| (link.clone(), o.clone()))
        })
        .collect::<Vec<_>>();
    for (link, src) in edits {
        for p in &mut *pages {
            sync_page(p, &link, &src)
        }
    }
}
fn sync_page(p: &mut Page, l: &Link, src: &Object) {
    for o in p
        .objects
        .iter_mut()
        .filter(|o| p.shared.get(&o.id) == Some(l))
    {
        apply(o, src, l.style)
    }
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
            .doc
            .pages
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.shared.is_empty())
        {
            self.previews.borrow_mut()[i] = None
        }
    }
    pub(super) fn styled_live(&self, i: usize, e: &Editor) -> R<Option<Editor<'a>>> {
        let mut item = self.projection(i).unwrap_or_default();
        if let Some(ed) = &mut item {
            ed.mirror_caret(e, |_, at| at)?
        }
        Ok(item)
    }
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
    pub(super) fn projection(&self, i: usize) -> R<Option<Editor<'a>>> {
        let Some(l) = self.shared_link(i) else {
            return Ok(None);
        };
        let src = &self.doc.stories[self.destination(&l.source).ok_or("Missing text source")?];
        let mut t = self.doc.stories[i].clone();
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
        Editor::restore(self.cap, &t).map(Some).map_err(|err| {
            format!(
                "{} on page {} / {}",
                l.name,
                self.number(t.frames[0].page),
                err.replace("Overflow", "Overset")
            )
        })
    }
    fn chosen(&self) -> R<String> {
        if self.insert_selected() {
            return Err("Use Edit for a technical insert".into());
        }
        if let Some(j) = self.single_art() {
            return Ok(self.doc.pages[self.page].objects[j].id.clone());
        }
        let i = self.field_index()?;
        let t = &self.doc.stories[i];
        if self.doc.pages[self.page].levels.contains_key(&t.id)
            || self.has_inline(i)
            || self.value(t).is_some()
            || !matches!(self.role(t), None | Some(fields::Role::Plain))
        {
            return Err("Use a plain standalone frame".into());
        }
        Ok(t.id.clone())
    }
    fn definitions(&self) -> Vec<(usize, Link)> {
        self.order
            .iter()
            .flat_map(|&n| {
                self.doc.pages[n]
                    .shared
                    .iter()
                    .filter(|(id, l)| **id == l.source)
                    .map(move |(_, l)| (n, l.clone()))
            })
            .collect()
    }
    fn definition(&self, i: usize) -> R<(usize, Link)> {
        self.definitions()
            .get(i)
            .cloned()
            .ok_or("Missing definition".into())
    }
    fn create_shared(&mut self, style: bool) -> R<()> {
        let source = self.chosen()?;
        let p = &mut self.doc.pages[self.page];
        if p.shared.contains_key(&source) {
            return Err("Detach first".into());
        }
        let title = if let Some(o) = p.art_by_id(&source) {
            title(o)
        } else {
            navigation::headline(&self.doc.stories[self.single_text().unwrap()])
        };
        let name = short_name(&title);
        self.doc.pages[self.page].shared.insert(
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
        let (n, l) = self.definition(i)?;
        let id = self.chosen()?;
        if kind(&self.doc, self.page, &id)? != kind(&self.doc, n, &l.source)? {
            return Err("Choose the same type of frame".into());
        }
        let src = self.doc.pages[n].art_by_id(&l.source).cloned();
        let p = &mut self.doc.pages[self.page];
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
        if let Some(i) = self.destination(&id)
            && let Err(err) = self.projection(i)
        {
            self.doc.pages[self.page].shared.remove(&id);
            return Err(err);
        }
        Ok(())
    }
    fn detach_shared(&mut self) -> R<()> {
        let k = self.chosen()?;
        let link = self.doc.pages[self.page]
            .shared
            .get(&k)
            .ok_or("Select a linked item")?;
        if link.source == k {
            self.doc
                .pages
                .iter_mut()
                .for_each(|p| p.shared.retain(|_, v| v.source != k));
        } else {
            self.doc.pages[self.page].shared.remove(&k);
        }
        Ok(())
    }
    fn place_shared(&mut self, i: usize) -> R<()> {
        let (n, l) = self.definition(i)?;
        let mut o = self.doc.pages[n]
            .art_by_id(&l.source)
            .ok_or("Link a standalone text frame")?
            .clone();
        let rotation = transform::angle(&self.doc.pages[n], &o.id, false);
        o.id = uid();
        if rotation == 0 && n == self.page && o.rect[0] + o.rect[2] + 16 <= 640 {
            o.rect[0] += 16
        }
        self.leave_select();
        let p = &mut self.doc.pages[self.page];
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

fn row(name: &str, a: Action) -> (String, Option<Do>) {
    (name.into(), Some(Do::Library(a)))
}
impl Book<'_> {
    pub(super) fn library_rows(&self) -> Vec<(String, Option<Do>)> {
        use Action::*;
        let mut rows = vec![row("< Images     /     Library", Images)];
        let key = self.chosen().ok();
        let selected = key
            .as_ref()
            .and_then(|k| self.doc.pages[self.page].shared.get(k));
        if let Some(l) = selected {
            rows.extend(selection(
                l,
                key.as_ref() == Some(&l.source),
                self.destination(&l.source).is_some(),
            ))
        } else if key.is_some() {
            rows.push(row("+ Create component", Create(false)));
            rows.push(row("+ Create shared style", Create(true)));
        } else {
            rows.push(("Select one plain frame".into(), None))
        }
        if selected.is_some() {
            rows.push(row("Rename in library...", Rename));
        }
        for (i, (n, l)) in self.definitions().into_iter().enumerate() {
            rows.extend(entry(
                self,
                i,
                (n, l),
                key.as_deref().filter(|_| selected.is_none()),
            ))
        }
        rows
    }
}
fn selection(l: &Link, master: bool, text: bool) -> Vec<(String, Option<Do>)> {
    let what = if master { "Source" } else { "Linked" };
    let label = if master {
        "Unlink all copies"
    } else if text {
        "Restore local text & style"
    } else {
        "Detach this copy"
    };
    vec![
        (format!("{what}   {}", l.name), None),
        row(label, Action::Detach),
    ]
}
fn entry(
    b: &Book,
    i: usize,
    (n, l): (usize, Link),
    key: Option<&str>,
) -> Vec<(String, Option<Do>)> {
    use Action::*;
    let mut rows = vec![];
    let count = b
        .order
        .iter()
        .flat_map(|&n| b.doc.pages[n].shared.values())
        .filter(|v| v.source == l.source)
        .count()
        .saturating_sub(1);
    let ty = if l.style { "Style" } else { "Component" };
    rows.push((format!("{ty}  /  {} linked", count), None));
    rows.push(row(
        &format!("p{}   {}   >", b.number(n), l.name),
        Source(i),
    ));
    let k = kind(&b.doc, n, &l.source).unwrap_or_default();
    if k != "Text" && !l.style {
        rows.push(row("Place linked copy", Place(i)))
    }
    if key.is_some_and(|id| kind(&b.doc, b.page, id) == Ok(k)) {
        rows.push(row(
            if l.style {
                "Apply style to selection"
            } else {
                "Link selected frame"
            },
            Bind(i),
        ))
    }
    rows
}
impl App<'_> {
    pub(super) fn library_action(&mut self, cmd: Action) -> R<()> {
        use Action::*;
        if matches!(cmd, Open | Images) {
            self.change_layout(Do::Show(docks::Panel::Assets))?;
            self.book.as_mut().unwrap().docks.library = matches!(cmd, Open);
            return Ok(());
        }
        if matches!(cmd, Place(_)) {
            self.activate_center()?
        }
        let b = self.book.as_mut().ok_or("Open a publication")?;
        b.publish(&self.editor)?;
        match cmd {
            Source(i) => return self.go_source(i),
            Create(style) => b.create_shared(style)?,
            Rename => b.rename_shared()?,
            Detach => b.detach_shared()?,
            Bind(i) => b.bind_shared(i)?,
            Place(i) => b.place_shared(i)?,
            _ => return Ok(()),
        }
        b.docks.top_assets();
        b.invalidate_shared_text();
        b.publish(&self.editor)?;
        self.enter_select_if_linked(cmd);
        Ok(())
    }
    fn enter_select_if_linked(&mut self, cmd: Action) {
        if matches!(cmd, Action::Bind(_) | Action::Place(_))
            && !self.book.as_ref().unwrap().transform.enabled
        {
            self.enter_select()
        }
    }
}

impl App<'_> {
    fn go_source(&mut self, i: usize) -> R<()> {
        let b = self.book.as_ref().unwrap();
        let (n, l) = b.definition(i)?;
        if let Some(j) = b.destination(&l.source) {
            return self.jump_heading(j);
        }
        let j = b.doc.pages[n]
            .objects
            .iter()
            .position(|o| o.id == l.source)
            .ok_or("Missing artwork")?;
        self.asset_action(assets::Action::Jump(n, j))
    }
}

fn short_name(s: &str) -> String {
    let value = s
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(15)
        .collect::<String>();
    if value.is_empty() {
        "Untitled".into()
    } else {
        value
    }
}
impl Book<'_> {
    fn rename_shared(&mut self) -> R<()> {
        use std::os::windows::process::CommandExt;
        let key = self.chosen()?;
        let l = self.doc.pages[self.page]
            .shared
            .get(&key)
            .ok_or("Select a linked frame")?;
        let output=ok(std::process::Command::new("powershell.exe").creation_flags(0x08000000)
.env("VERITY_NAME",&l.name)
.args(["-NoProfile","-STA","-Command",r#"
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName Microsoft.VisualBasic
[Console]::Write([Microsoft.VisualBasic.Interaction]::InputBox('Library name (15 characters)','Verity Studio',$env:VERITY_NAME))
"#]).output())?;
        if !output.status.success() {
            return Err("Could not open library name dialog".into());
        }
        let name = ok(String::from_utf8(output.stdout))?;
        if name.trim().is_empty() {
            return Ok(());
        }
        let source = l.source.clone();
        for link in self
            .doc
            .pages
            .iter_mut()
            .flat_map(|p| p.shared.values_mut())
            .filter(|v| v.source == source)
        {
            link.name = short_name(&name)
        }
        Ok(())
    }
    pub(crate) fn content_copy(&self) -> bool {
        self.selected().is_none() && self.shared_link(self.active).is_some_and(|v| !v.style)
    }
    pub(super) fn check_local_text(&self) -> R<()> {
        let t = &self.doc.stories[self.active];
        if self.doc.pages[t.frames[0].page].shared.contains_key(&t.id) {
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
