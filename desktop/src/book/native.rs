//! Live publication rows and compatibility with earlier magazine files.
use super::*;
use crate::font::COLORS;
use verity_document::{
    Change, Document, Identity, Outcome, Own, PageSize, Row, publication as model,
};
use verity_numbers::length::Length;
use verity_record::publication;
#[derive(Serialize, Deserialize)]
struct Artwork {
    #[serde(default)]
    history: Vec<History>,
    version: u8,
    pages: Vec<Page>,
    assets: BTreeMap<String, String>,
}
fn color(index: u8) -> R<model::ColorSpec> {
    let packed = *COLORS.get(usize::from(index)).ok_or("Unknown swatch")?;
    let [_, r, g, b] = packed.to_be_bytes();
    Ok(model::ColorSpec::Rgb(
        model::RgbSpace::Srgb,
        [r, g, b].map(|x| u16::from(x) * 257),
    ))
}
fn palette(c: &model::ColorSpec) -> R<u8> {
    (0..COLORS.len() as u8)
        .find(|&i| color(i).as_ref() == Ok(c))
        .ok_or("Unsupported text colour".into())
}
// Each story has a fixed namespace. Retained paragraphs keep their original
// local identity across insertion and removal of neighbours.
const STRIDE: u64 = 1 << 32;
const FRAME: u64 = 1 << 31;
fn local(base: u64, n: u64) -> R<Identity> {
    Identity::new(base.checked_add(n).ok_or("Identity overflow")?).ok_or("Identity limit".into())
}
fn row(id: Identity, own: Own) -> Row {
    Row {
        id,
        own,
        order: vec![],
    }
}
fn story_rows(t: &Text, base: u64, pages: &[Identity]) -> R<Vec<Row>> {
    let mut out = vec![];
    let mut story = model::Story {
        key: t.id.clone(),
        paragraphs: vec![],
        frames: vec![],
    };
    for p in &t.paragraphs {
        if !(1..FRAME).contains(&p.serial) {
            return Err("Paragraph identity".into());
        }
        let id = local(base, p.serial)?;
        story.paragraphs.push(id);
        let formats = p
            .runs
            .iter()
            .map(|&(end, family, size, flags, c, tracking)| {
                Ok(model::FormatSpan {
                    end,
                    face: [family, size, flags],
                    tracking,
                    color: color(c)?,
                })
            })
            .collect::<R<Vec<_>>>()?;
        out.push(row(
            id,
            Own::Paragraph(model::Paragraph {
                rules: match p.rules {
                    Some(values) => verity_document::story::ParagraphRules::read(values)
                        .ok_or("Invalid paragraph rules")?,
                    None => Default::default(),
                },
                text: p.text.clone(),
                style: p.style,
                heights: p.heights.clone(),
                advances: p.advance.clone(),
                formats,
                provenance: p.origins.clone(),
            }),
        ));
    }
    for (n, f) in t.frames.iter().enumerate() {
        let id = local(base, FRAME + n as u64)?;
        story.frames.push(id);
        out.push(row(
            id,
            Own::Frame(model::Frame {
                key: f.id.clone(),
                page: *pages.get(f.page).ok_or("Page")?,
                rect: f.rect,
                anchor: f.anchor.clone(),
            }),
        ));
    }
    out.push(row(local(base, 0)?, Own::Story(story)));
    Ok(out)
}
fn build(cap: &Capture, issue: &Issue) -> R<Document> {
    let doc = foundation(cap, issue.pages.len())?;
    let pages = doc.pages().collect::<Vec<_>>();
    let mut snapshot = doc.snapshot();
    for (i, t) in issue.stories.iter().enumerate() {
        let base = (i as u64 + 1).checked_mul(STRIDE).ok_or("Story limit")?;
        snapshot.rows.extend(story_rows(t, base, &pages)?);
    }
    snapshot.counter = snapshot
        .rows
        .iter()
        .map(|r| r.id.value())
        .max()
        .unwrap_or(0)
        .max(snapshot.counter);
    let document =
        Document::open(snapshot).map_err(|e| format!("Invalid publication rows {e:?}"))?;
    Ok(document)
}
pub(super) fn foundation(cap: &Capture, count: usize) -> R<Document> {
    let mut doc = cap.publication_base();
    let owner = Identity::STARTING_DOCKET;
    let size = PageSize {
        width: Length::new(640).unwrap(),
        height: Length::new(840).unwrap(),
    };
    while doc.pages().count() < count {
        let at = doc.row(owner).ok_or("Missing docket")?.order().count();
        let Outcome::Done(next, _, _) = doc
            .apply(Change::AddPage(owner, at, size))
            .map_err(|e| format!("{e:?}"))?
        else {
            return Err("Page refused".into());
        };
        doc = next;
    }
    Ok(doc)
}
mod gestures;
pub(crate) use gestures::{FlowHost, generated_key};
mod history;
#[cfg(test)]
mod linked;
mod ownership;
mod reflow_history;
use history::Archive;
pub(super) use history::Growth;
pub(super) struct Source {
    archive: Archive,
    document: Document,
    slots: Vec<Identity>,
}
pub(super) fn encode(cap: &Capture, issue: &Issue, history: Vec<History>) -> R<Vec<u8>> {
    let document = build(cap, issue)?;
    let meta = ok(serde_json::to_vec(&Artwork {
        history,
        version: issue.version,
        pages: issue.pages.clone(),
        assets: issue.assets.clone(),
    }))?;
    Ok(publication::encode(&document, &meta))
}
pub(super) fn decode(bytes: &[u8]) -> R<(Issue, Vec<History>, Source)> {
    let (document, meta) = publication::decode(bytes).ok_or("Invalid publication records")?;
    let Artwork {
        history,
        version,
        pages,
        assets,
    } = ok(serde_json::from_slice(meta))?;
    let slots = document.pages().collect();
    let source = Source {
        document,
        slots,
        archive: Archive::default(),
    };
    Ok((project(&source, version, pages, assets)?, history, source))
}
fn project(
    source: &Source,
    version: u8,
    pages: Vec<Page>,
    assets: BTreeMap<String, String>,
) -> R<Issue> {
    let document = &source.document;
    let mut stories = vec![];
    for r in document.snapshot().rows {
        let Own::Story(s) = r.own else { continue };
        stories.push(project_story(document, s, &source.slots)?);
    }
    Ok(Issue {
        version,
        pages,
        assets,
        stories,
    })
}
#[derive(Clone, Serialize, Deserialize)]
struct Entry(
    String,
    [crate::editor::history::Location; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")] Vec<(usize, usize)>,
);
#[derive(Serialize, Deserialize, Default, Clone)]
pub(super) struct History {
    #[serde(default)]
    floor: u64,
    past: Vec<Entry>,
    future: Vec<Entry>,
}
impl History {
    pub(super) fn mark_cached(&self, e: &Editor) {
        e.cached[0].set(self.past.len());
        e.cached[1].set(self.future.len());
    }
    fn update(&mut self, cap: &Capture, t: &Text, e: &Editor) -> R<()> {
        for (n, list) in [&mut self.past, &mut self.future].into_iter().enumerate() {
            let more = encode_stack(cap, t, e, n == 1)?;
            list.truncate(e.cached[n].get());
            list.extend(more);
            e.cached[n].set(list.len());
        }
        Ok(())
    }
    pub(super) fn restore<'a>(
        &self,
        context: (&'a Capture, &crate::editor::Binding),
        t: &Text,
        e: &mut Editor<'a>,
    ) -> R<()> {
        e.import_steps(
            context,
            decode_stack(t, &self.past, &context.1.slots)?,
            decode_stack(t, &self.future, &context.1.slots)?,
        )?;
        // Only legacy non-journal history can omit the floor and default to zero.
        if self.floor >= FRAME || (self.floor != 0 && self.floor < e.fragment_floor()) {
            return Err("Invalid fragment floor".into());
        }
        e.reserve_fragments(self.floor);
        Ok(())
    }
}
use verity_document::{Direction, Write as Edit};
use verity_record::magazine::Parts;
#[derive(Clone)]
pub(super) struct Live {
    archive: Archive,
    pub(super) document: Document,
    pub(super) slots: Vec<Identity>,
    bases: BTreeMap<String, u64>,
    versions: BTreeMap<String, u64>,
    history: BTreeMap<String, History>,
    next: u64,
    pub(super) invalidated: Vec<usize>,
}
impl Live {
    pub(super) fn new(
        cap: &Capture,
        issue: &Issue,
        source: Option<Source>,
        history: Vec<History>,
    ) -> R<Self> {
        let Source {
            document,
            slots,
            archive,
        } = match source {
            Some(source) => source,
            None => {
                let document = build(cap, issue)?;
                let slots = document.pages().collect();
                Source {
                    document,
                    slots,
                    archive: Archive::default(),
                }
            }
        };
        if slots.len() != issue.pages.len() {
            return Err("Artwork page count".into());
        }
        let snap = document.snapshot();
        let bases = story_bases(snap.rows)?;
        let next = snap.counter / STRIDE + 1;
        let history = issue
            .stories
            .iter()
            .map(|t| t.id.clone())
            .zip(history)
            .collect();
        let (document, archive) = archive.split(&document)?;
        if pages::initial(issue)?
            .iter()
            .any(|&slot| document.row(slots[slot]).is_none())
        {
            return Err("Detached page in reading order".into());
        }
        Ok(Self {
            document,
            archive,
            slots,
            bases,
            versions: BTreeMap::new(),
            history,
            next,
            invalidated: vec![],
        })
    }
    // Publish all affected stories in one checked transition. Frame previews
    // never enter this path until the drag commits.
    pub(super) fn sync(
        &mut self,
        issue: &mut Issue,
        editors: &[Option<Editor>],
        active: &Editor,
    ) -> R<bool> {
        let changed = issue.stories.iter().enumerate().filter(|(i, t)| {
            self.versions.get(&t.id)
                != Some(&editors[*i].as_ref().map_or(active.revision, |e| e.revision))
        });
        let count_changed = self.bases.len() != issue.stories.len();
        if !count_changed && changed.clone().next().is_none() {
            return Ok(false);
        }
        // Ordinary typing never rebuilds the detached history projection.
        let include_archive = !self.archive.is_empty()
            && (count_changed
                || changed
                    .clone()
                    .flat_map(|(_, t)| &t.frames)
                    .filter_map(|frame| self.slots.get(frame.page))
                    .any(|page| self.archive.contains(page)));
        let full = if include_archive {
            self.archive.combined(&self.document)?
        } else {
            self.document.clone()
        };
        let mut edits = Vec::new();
        let mut changes = vec![];
        let mut next = self.next;
        let pages = &self.slots;
        let mut removed = vec![];
        for (key, base) in self
            .bases
            .iter()
            .filter(|(key, _)| !issue.stories.iter().any(|t| t.id == **key))
        {
            removed.push(key.clone());
            diff_rows(&full, *base, vec![], &mut edits)?;
        }
        for (i, t) in changed {
            let rev = editors[i].as_ref().map_or(active.revision, |e| e.revision);

            let mut text = Text {
                id: t.id.clone(),
                frames: t.frames.clone(),
                paragraphs: vec![],
            };
            match &editors[i] {
                Some(e) => e.snapshot(&mut text)?,
                None => active.snapshot(&mut text)?,
            };
            let base = story_base(self.bases.get(&t.id), &mut next)?;
            diff_rows(&full, base, story_rows(&text, base, pages)?, &mut edits)?;
            changes.push((i, text, rev, base));
        }
        if !edits.is_empty() {
            let revised = full
                .replay(&edits, Direction::Forward)
                .map_err(|err| format!("Publication refused {err:?}"))?;
            self.accept_revision(revised, include_archive)?;
        }
        if !removed.is_empty() {
            self.invalidated.extend(0..issue.pages.len());
        }
        for key in removed {
            self.bases.remove(&key);
            self.versions.remove(&key);
            self.history.remove(&key);
        }
        for (i, text, version, base) in changes {
            self.invalidated.extend(text.frames.iter().map(|f| f.page));
            self.bases.insert(text.id.clone(), base);
            self.versions.insert(text.id.clone(), version);
            issue.stories[i] = text;
        }
        self.next = next;
        Ok(!edits.is_empty())
    }
    pub(super) fn invalidate(&mut self) {
        self.versions.clear()
    }
    pub(super) fn parts(
        &mut self,
        cap: &Capture,
        issue: &Issue,
        (editors, active): (&[Option<Editor>], &Editor),
    ) -> R<Parts> {
        let mut parts = Parts::new();
        self.store_slots(&mut parts)?;
        self.archive.store(&mut parts);
        for (i, page) in issue.pages.iter().enumerate() {
            parts.insert(format!("page/{i}"), ok(serde_json::to_vec(page))?);
        }
        for (key, value) in &issue.assets {
            parts.insert(format!("asset/{key}"), ok(STANDARD.decode(value))?);
        }
        for (i, t) in issue.stories.iter().enumerate() {
            let h = self.history.entry(t.id.clone()).or_default();
            match &editors[i] {
                Some(e) => h.update(cap, t, e)?,
                None => h.update(cap, t, active)?,
            };
            let floor = editors[i]
                .as_ref()
                .map_or_else(|| active.fragment_floor(), Editor::fragment_floor);
            parts.insert(
                format!("floor/{}", self.bases[&t.id]),
                floor.to_be_bytes().to_vec(),
            );
            store_stack(
                &mut parts,
                &format!("step/{}/0", self.bases[&t.id]),
                &h.past,
            )?;
            store_stack(
                &mut parts,
                &format!("step/{}/1", self.bases[&t.id]),
                &h.future,
            )?;
        }
        Ok(parts)
    }
}
pub(super) fn unpack(doc: Document, mut parts: Parts) -> R<(Issue, Vec<History>, Source)> {
    let source = Source::read(doc, &mut parts)?;
    let mut pages = vec![];
    for i in 0..source.slots.len() {
        pages.push(ok(serde_json::from_slice(
            &parts.remove(&format!("page/{i}")).ok_or("Missing page")?,
        ))?)
    }
    let mut assets = BTreeMap::new();
    parts.retain(|k, v| {
        if let Some(key) = k.strip_prefix("asset/") {
            assets.insert(key.to_owned(), STANDARD.encode(v));
            false
        } else {
            true
        }
    });
    let issue = project(&source, 1, pages, assets)?;
    let doc = &source.document;
    let mut history = vec![];
    for r in doc
        .snapshot()
        .rows
        .into_iter()
        .filter(|r| matches!(r.own, Own::Story(_)))
    {
        let base = r.id.value();
        // A discarded branch can have spent identities absent from both
        // stacks and the live story. Only the journal retains that floor.
        let raw = parts
            .remove(&format!("floor/{base}"))
            .ok_or("Missing fragment floor. Keep the journal and open a verified backup.")?;
        let floor = u64::from_be_bytes(raw.try_into().map_err(|_| "Invalid floor")?);
        if floor == 0 {
            return Err("Invalid fragment floor".into());
        }
        history.push(History {
            floor,
            past: read_stack(&mut parts, &format!("step/{base}/0"))?,
            future: read_stack(&mut parts, &format!("step/{base}/1"))?,
        });
    }
    if !parts.is_empty() {
        return Err("Unknown publication records".into());
    }
    Ok((issue, history, source))
}
fn project_story(document: &Document, s: model::Story, page_ids: &[Identity]) -> R<Text> {
    let mut t = Text {
        id: s.key,
        paragraphs: vec![],
        frames: vec![],
    };
    for id in s.paragraphs {
        let Own::Paragraph(p) = &document.row(id).ok_or("Paragraph")?.own else {
            return Err("Paragraph kind".into());
        };
        let runs = p
            .formats
            .iter()
            .map(|f| {
                let [family, size, flags] = f.face;
                Ok((f.end, family, size, flags, palette(&f.color)?, f.tracking))
            })
            .collect::<R<Vec<_>>>()?;
        t.paragraphs.push(ParagraphData {
            rules: p.rules.stored(),
            text: p.text.clone(),
            style: p.style,
            heights: p.heights.clone(),
            advance: p.advances.clone(),
            runs,
            serial: id.value() % STRIDE,
            origins: p.provenance.clone(),
        });
    }
    for id in s.frames {
        let Own::Frame(f) = &document.row(id).ok_or("Frame")?.own else {
            return Err("Frame kind".into());
        };
        t.frames.push(Room {
            id: f.key.clone(),
            rect: f.rect,
            anchor: f.anchor.clone(),
            page: page_ids.iter().position(|p| *p == f.page).ok_or("Page")?,
        });
    }
    Ok(t)
}
fn encode_stack(cap: &Capture, t: &Text, e: &Editor, redo: bool) -> R<Vec<Entry>> {
    e.export_steps(t, redo)?
        .into_iter()
        .map(|(text, loc, growth)| {
            let version = Issue {
                version: 1,
                pages: (0..text
                    .frames
                    .iter()
                    .map(|f| f.page + 1)
                    .max()
                    .unwrap_or(8)
                    .max(8))
                    .map(|_| Page {
                        shared: Default::default(),
                        sequence: None,
                        auto: None,
                        fields: Default::default(),
                        levels: Default::default(),
                        angles: Default::default(),
                        id: String::new(),
                        name: String::new(),
                        paper: 0,
                        objects: vec![],
                    })
                    .collect(),
                stories: vec![text],
                assets: BTreeMap::new(),
            };
            Ok(Entry(
                STANDARD.encode(encode(cap, &version, vec![])?),
                loc,
                growth,
            ))
        })
        .collect::<R<Vec<_>>>()
}
fn decode_stack(
    t: &Text,
    items: &[Entry],
    slots: &[Identity],
) -> R<Vec<crate::editor::history::Saved>> {
    items
        .iter()
        .map(|Entry(text, loc, growth)| {
            let (mut version, nested, _) = decode(&ok(STANDARD.decode(text))?)?;
            if !nested.is_empty() || version.stories.len() != 1 {
                return Err("History shape".into());
            }
            let prior = version.stories.pop().ok_or("History story")?;
            if prior.id != t.id
                || prior.frames.is_empty()
                || prior
                    .frames
                    .iter()
                    .chain(&t.frames)
                    .any(|r| r.page >= slots.len())
                || prior
                    .frames
                    .iter()
                    .skip(t.frames.len())
                    .chain(t.frames.iter().skip(prior.frames.len()))
                    .any(|f| f.anchor.is_some() || f.id != generated_key(&t.id, slots[f.page]))
                || prior
                    .frames
                    .iter()
                    .zip(&t.frames)
                    .any(|(a, b)| a.page != b.page || a.id != b.id)
            {
                return Err("History target".into());
            }
            Ok((prior, *loc, growth.clone()))
        })
        .collect::<R<Vec<_>>>()
}
fn story_bases(rows: Vec<Row>) -> R<BTreeMap<String, u64>> {
    let mut bases = BTreeMap::new();
    for r in rows {
        let Own::Story(s) = r.own else { continue };
        if r.id.value() % STRIDE != 0 || bases.insert(s.key, r.id.value()).is_some() {
            return Err("Invalid story namespace".into());
        }
    }
    Ok(bases)
}
fn story_base(existing: Option<&u64>, next: &mut u64) -> R<u64> {
    if let Some(base) = existing {
        return Ok(*base);
    }
    let base = next.checked_mul(STRIDE).ok_or("Story limit")?;
    *next += 1;
    Ok(base)
}
fn diff_rows(doc: &Document, base: u64, rows: Vec<Row>, edits: &mut Vec<Edit>) -> R<()> {
    let id = local(base, 0)?;
    let mut old = std::collections::BTreeSet::new();
    if let Some(r) = doc.row(id) {
        let Own::Story(s) = &r.own else {
            return Err("Story collision".into());
        };
        old.insert(id);
        old.extend(s.frames.iter().chain(&s.paragraphs).copied());
    }
    for r in rows {
        if !old.remove(&r.id) {
            edits.push(Edit::Made(r));
            continue;
        }
        let earlier = &doc.row(r.id).ok_or("Missing row")?.own;
        if *earlier != r.own {
            edits.push(Edit::Own {
                id: r.id,
                earlier: earlier.clone(),
                new: r.own,
            });
        }
    }
    for id in old {
        edits.push(Edit::Removed(row(
            id,
            doc.row(id).ok_or("Missing row")?.own.clone(),
        )));
    }
    Ok(())
}
