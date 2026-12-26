//! Open a magazine file, bind its session and editors, and validate the restored state.
use super::{
    Book, Issue, Page, R, art, assets, fields, journal, library, native, ok, page_order, recovery,
    threads, transform,
};
use crate::editor::Editor;
use std::{collections::BTreeMap, fs, path::PathBuf};
use verity_door::Capture;
use verity_record::{fingerprint, magazine};

pub(super) mod reader;
use reader::file_body;

impl<'a> Book<'a> {
    pub(crate) fn open_file(cap: &'a Capture, path: PathBuf) -> R<(Self, Editor<'a>)> {
        use std::io::Read;
        use std::os::windows::fs::OpenOptionsExt;
        let recovering = recovery::backup(&path)?;
        let mut opened = ok(fs::File::options().read(true).share_mode(3).open(&path))?;
        let file_identity = Some(recovery::identity(&opened)?);
        let mut data = Vec::new();
        ok(opened.read_to_end(&mut data))?;
        let body = file_body(&data)?;
        let (mut book, editor) = Self::open_body(cap, body, Some(path), recovering)?;
        book.file_identity = file_identity;
        if book.journal
            && !recovering
            && let Some(path) = &book.file
        {
            book.storage = journal::Storage::open(path, opened, body.len())?;
        }
        Ok((book, editor))
    }

    // Exercise exactly the same editor and artwork checks for an in-memory
    // record as for a magazine opened from disk.
    pub(super) fn open_body(
        cap: &'a Capture,
        body: &[u8],
        file: Option<PathBuf>,
        recovering: bool,
    ) -> R<(Self, Editor<'a>)> {
        let mut stored = Stored::read(body)?;
        let selection = stored.selection.take();
        let (mut book, mut editor) = stored.bind(cap, fingerprint(body), (file, recovering))?;
        book.focus(&mut editor, book.page, book.active)?;
        book.refresh_positions(&editor)?;
        book.publish(&editor)?;
        if book.journal && book.dirty {
            return Err("Stored rows do not match the editor projection".into());
        }
        book.paginate();
        book.live.sync(&mut book.doc, &book.editors, &editor)?;
        if let Some(bytes) = selection {
            book.restore_linked_selection(&mut editor, &bytes)?;
        }
        book.mark_saved();
        Ok((book, editor))
    }
}

struct Stored {
    doc: Issue,
    history: Vec<native::History>,
    source: Option<native::Source>,
    journal: bool,
    optional: magazine::Parts,
    extension_required: bool,
    selection: Option<Vec<u8>>,
    inline: Vec<threads::Inline>,
    art: art::History,
    images: BTreeMap<String, image::RgbaImage>,
    metadata: BTreeMap<String, assets::Info>,
}

impl Stored {
    fn editors<'a>(&mut self, cap: &'a Capture) -> R<Vec<Option<Editor<'a>>>> {
        let legacy;
        let projection = if let Some(stored) = &self.source {
            stored
        } else {
            legacy = native::Source::legacy(cap, self.doc.pages.len())?;
            &legacy
        };
        let editors = load_editors(cap, &mut self.doc, &self.history, projection)?;
        validate_pages(&self.doc, &self.images, projection)?;
        library::validate(&self.doc)?;
        Ok(editors)
    }

    fn bind<'a>(
        mut self,
        cap: &'a Capture,
        disk_hash: [u8; 32],
        (file, recovering): (Option<PathBuf>, bool),
    ) -> R<(Book<'a>, Editor<'a>)> {
        let mut editors = self.editors(cap)?;
        let doc = self.doc;
        let order = page_order::initial(&doc)?;
        let first = order[0];
        let active = doc
            .stories
            .iter()
            .position(|s| s.frames.iter().any(|f| f.page == first))
            .ok_or("Cover")?;
        let live = native::Live::new(cap, &doc, self.source, self.history)?;
        self.art.start(&doc, &live, &editors)?;
        let editor = editors[active].take().ok_or("Story")?;
        let book = Book {
            session: std::sync::Arc::new(()),
            cap,
            history_dirty: false,
            saved_pages: doc.pages.clone(),
            optional: self.optional,
            extension_required: self.extension_required,
            order,
            previews: vec![None; doc.pages.len()].into(),
            doc,
            pagination: None,

            overflow_error: None,
            positions: Default::default(),
            destinations: Default::default(),
            inline: self.inline,
            live,
            writer: None,
            storage: journal::Storage::default(),
            journal: self.journal,
            recovering,
            dirty: false,
            resume: None,
            warned_close: false,
            failed_input: None,
            #[cfg(test)]
            interrupted: None,
            last_bytes: 0,
            panels_hidden: false,
            facing: false,
            browse: None,
            docks: Default::default(),

            editors,
            metadata: self.metadata,
            images: self.images,
            prints: Default::default(),
            active,
            page: first,
            disk_hash,
            file_identity: None,
            untitled: "Untitled",
            file,
            gesture: None,
            art: self.art,
            missed_visit: None,
            frame_display: None,
            insert_display: None,
            transform: Default::default(),
            docket: Default::default(),
        };
        Ok((book, editor))
    }
}
fn load_editors<'a>(
    cap: &'a Capture,
    doc: &mut Issue,
    history: &[native::History],
    source: &native::Source,
) -> R<Vec<Option<Editor<'a>>>> {
    let mut editors = Vec::new();
    for (i, t) in doc.stories.iter().enumerate() {
        if t.frames.is_empty()
            || t.frames.iter().any(|f| f.page >= doc.pages.len())
            || t.paragraphs.is_empty()
        {
            return Err("Invalid story".into());
        }
        let binding = source.binding(t)?;
        let mut e = Editor::restore_bound(cap, t, &binding).map_err(|err| {
            format!(
                "Story {i} on {} {:?}: {err}",
                doc.pages[t.frames[0].page].name,
                t.paragraphs[0].text.chars().take(30).collect::<String>()
            )
        })?;
        if let Some(saved) = history.get(i) {
            saved.restore((cap, &binding), t, &mut e)?;
        }
        editors.push(Some(e));
    }
    for (i, t) in doc.stories.iter_mut().enumerate() {
        let editor = editors[i].as_ref().ok_or("Missing editor")?;
        editor.snapshot(t)?;
        if let Some(saved) = history.get(i) {
            saved.mark_cached(editor);
        }
    }
    Ok(editors)
}
fn validate_pages(
    doc: &Issue,
    images: &BTreeMap<String, image::RgbaImage>,
    source: &native::Source,
) -> R<()> {
    for (i, p) in doc.pages.iter().enumerate() {
        if !doc
            .stories
            .iter()
            .any(|s| s.frames.iter().any(|r| r.page == i))
            && !source.assigned_page(i)
        {
            return Err("Missing page content".into());
        }
        fields::validate(doc, p)?;
        validate_objects(p, images)?;
        transform::check_angles(p)?;
    }
    Ok(())
}
fn validate_objects(p: &Page, images: &BTreeMap<String, image::RgbaImage>) -> R<()> {
    for o in &p.objects {
        transform::valid_item(o.rect, false, transform::angle(p, &o.id, false))?;
        transform::docket::validate(o, transform::angle(p, &o.id, false))?;
        if o.asset.as_ref().is_some_and(|k| !images.contains_key(k)) {
            return Err("Invalid object".into());
        }
    }
    Ok(())
}
