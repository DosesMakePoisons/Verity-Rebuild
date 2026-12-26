//! Live publication rows and compatibility with earlier magazine files.
use super::*;
use crate::font::COLORS;
use verity_document::{Change, Document, Identity, Outcome, Own, Row, publication as model};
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
pub(super) fn foundation(cap: &Capture, count: usize) -> R<Document> {
    let mut doc = cap.publication_base();
    let owner = Identity::STARTING_DOCKET;
    let size = crate::paper::page_size()?;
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
const CONTINUATION_NAME: &str = "Story continued";
pub(super) type PageReview = Vec<(Identity, verity_studio::pagination::contraction::Decision)>;

pub(super) mod combined;
use combined::Combined;
mod evidence;
mod gestures;
pub(crate) use gestures::{FlowHost, generated_key};
mod history;
#[cfg(test)]
mod linked;
mod ownership;
mod reflow_history;
mod release;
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
        stories,
        assets,
    })
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Entry(
    String,
    [crate::editor::history::Location; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")] Vec<(usize, usize)>,
);
#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Eq)]
pub(super) struct History {
    #[serde(default)]
    floor: u64,
    past: Vec<Entry>,
    future: Vec<Entry>,
}
use verity_document::{Direction, Write as Edit};
use verity_record::magazine::Parts;
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Live {
    archive: Archive,
    pub(super) document: Document,
    pub(super) slots: Vec<Identity>,
    bases: BTreeMap<String, u64>,
    versions: BTreeMap<String, u64>,
    rescan: bool,
    history: BTreeMap<String, History>,
    next: u64,
    pub(super) invalidated: Vec<usize>,
}
// One sync's prepared rows and index updates. It holds no editor, camera or
// view, and nothing in it is accepted until `Live::sync` adopts it.
struct SyncBatch {
    revised: Option<Document>,
    include_archive: bool,
    removed: Vec<String>,
    changes: Vec<(usize, Text, u64, u64)>,
    next: u64,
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
        } = if let Some(source) = source {
            source
        } else {
            let document = build(cap, issue)?;
            let slots = document.pages().collect();
            Source {
                document,
                slots,
                archive: Archive::default(),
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
        if page_order::initial(issue)?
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
            rescan: false,
            history,
            next,
            invalidated: vec![],
        })
    }
    // Read the editors and check one candidate revision. Nothing accepted
    // changes here, so a refusal leaves the publication as it was.
    fn prepare_sync(
        &self,
        issue: &Issue,
        editors: &[Option<Editor>],
        active: &Editor,
    ) -> R<Option<SyncBatch>> {
        let changed_stories = issue.stories.iter().enumerate().filter(|(i, t)| {
            self.rescan
                || self.versions.get(&t.id)
                    != Some(&editors[*i].as_ref().map_or(active.revision, |e| e.revision))
        });
        let count_changed = self.bases.len() != issue.stories.len();
        if !count_changed && changed_stories.clone().next().is_none() {
            return Ok(None);
        }
        // Ordinary typing never rebuilds the detached history projection.
        let include_archive = !self.archive.is_empty()
            && (count_changed
                || changed_stories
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
        for (i, t) in changed_stories {
            let rev = editors[i].as_ref().map_or(active.revision, |e| e.revision);

            let mut text = Text {
                id: t.id.clone(),
                frames: t.frames.clone(),
                paragraphs: vec![],
            };
            match &editors[i] {
                Some(e) => e.snapshot(&mut text)?,
                None => active.snapshot_committed(&mut text)?,
            }
            let base = story_base(self.bases.get(&t.id), &mut next)?;
            diff_rows(&full, base, story_rows(&text, base, pages)?, &mut edits)?;
            changes.push((i, text, rev, base));
        }
        let revised = if edits.is_empty() {
            None
        } else {
            Some(
                full.replay(&edits, Direction::Forward)
                    .map_err(|err| format!("Publication refused {err:?}"))?,
            )
        };
        Ok(Some(SyncBatch {
            revised,
            include_archive,
            removed,
            changes,
            next,
        }))
    }
    // Publish all affected stories in one checked transition. Frame previews
    // never enter this path until the drag commits.
    pub(super) fn sync(
        &mut self,
        issue: &mut Issue,
        editors: &[Option<Editor>],
        active: &Editor,
    ) -> R<bool> {
        let Some(batch) = self.prepare_sync(issue, editors, active)? else {
            return Ok(false);
        };
        // Adopt the revision first. A refusal leaves every index untouched.
        let published = batch.revised.is_some();
        if let Some(revised) = batch.revised {
            self.accept_revision(revised, batch.include_archive)?;
        }
        if !batch.removed.is_empty() {
            self.invalidated.extend(0..issue.pages.len());
        }
        for key in batch.removed {
            self.bases.remove(&key);
            self.versions.remove(&key);
            self.history.remove(&key);
        }
        let mut history_changed = false;
        for (i, text, version, base) in batch.changes {
            self.invalidated.extend(
                issue.stories[i]
                    .frames
                    .iter()
                    .skip(text.frames.len())
                    .map(|f| f.page),
            );
            self.invalidated.extend(text.frames.iter().map(|f| f.page));
            self.bases.insert(text.id.clone(), base);
            // Undo can leave the same rows with a different Redo branch.
            // Initialising an editor on load does not count as editing it.
            history_changed |= self
                .versions
                .insert(text.id.clone(), version)
                .is_some_and(|prior| prior != version);
            issue.stories[i] = text;
        }
        self.next = batch.next;
        self.rescan = false;
        Ok(history_changed || published)
    }
    pub(super) fn invalidate(&mut self) {
        self.rescan = true;
    }
    // An invalidated cache needs a rescan. It is not itself an editor change.
    pub(super) fn edited(&self, id: &str, current: u64) -> bool {
        self.versions
            .get(id)
            .is_some_and(|&revision| revision != current)
            || !self.bases.contains_key(id)
    }
    pub(super) fn story_count(&self) -> usize {
        self.bases.len()
    }
    pub(super) fn parts(
        &mut self,
        cap: &Capture,
        issue: &Issue,
        (editors, active): (&[Option<Editor>], &Editor),
    ) -> R<Parts> {
        let mut parts = Parts::new();
        self.store_slots(&mut parts)?;
        self.archive.store(&mut parts)?;
        for (i, page) in issue.pages.iter().enumerate() {
            parts.insert(format!("page/{i}"), ok(serde_json::to_vec(page))?);
        }
        for (key, value) in &issue.assets {
            parts.insert(format!("asset/{key}"), ok(STANDARD.decode(value))?);
        }
        for (i, t) in issue.stories.iter().enumerate() {
            let base = self.bases.get(&t.id).ok_or("Missing story identity")?;
            let h = self.history.entry(t.id.clone()).or_default();
            match &editors[i] {
                Some(e) => h.update(cap, t, e)?,
                None => h.update(cap, t, active)?,
            }
            let floor = editors[i]
                .as_ref()
                .map_or_else(|| active.fragment_floor(), Editor::fragment_floor);
            parts.insert(format!("floor/{base}"), floor.to_be_bytes().to_vec());
            store_stack(&mut parts, &format!("step/{base}/0"), &h.past)?;
            store_stack(&mut parts, &format!("step/{base}/1"), &h.future)?;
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
    let issue = project(&source, crate::paper::VERSION, pages, assets)?;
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

mod rows;
use rows::{build, diff_rows, project_story, story_base, story_bases, story_rows};
mod stacks;
