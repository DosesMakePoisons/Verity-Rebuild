//! Open a magazine file, bind its session and editors, and validate the restored state.
use super::{
    Book, Issue, Page, R, art, assets, fields, journal, library, native, ok, overflow, page_order,
    recovery, saving::Changes, threads, transform, viewing::Viewing, work::Publication,
};
use crate::{
    editor::Editor,
    publication_format::{IndentSteps, PublicationFormat},
};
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
        book.disk.identity = file_identity;
        if book.disk.journal
            && !recovering
            && let Some(path) = &book.disk.path
        {
            book.disk.storage = journal::Storage::open(path, opened, body.len())?;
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
        if book.disk.journal && book.changes.dirty {
            return Err("Stored rows do not match the editor projection".into());
        }
        book.paginate();
        book.work
            .live
            .sync(&mut book.work.doc, &book.editors, &editor)?;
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
    fn editors<'a>(&mut self, cap: &'a Capture, indent: IndentSteps) -> R<Vec<Option<Editor<'a>>>> {
        let legacy;
        let projection = if let Some(stored) = &self.source {
            stored
        } else {
            legacy = native::Source::legacy(cap, self.doc.pages.len())?;
            &legacy
        };
        let editors = load_editors(cap, &mut self.doc, (&self.history, projection), indent)?;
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
        let format = PublicationFormat::BUILT_IN;
        let mut editors = self.editors(cap, format.indent)?;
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
            changes: Changes::none(&doc.pages),
            viewing: Viewing::new(&doc.pages),
            work: Publication {
                format,
                doc,
                live,
                inline: self.inline,
                art: self.art,
                paging: overflow::Paging::new(order),
                optional: self.optional,
                extension_required: self.extension_required,
            },
            disk: journal::IssueFile {
                journal: self.journal,
                recovering,
                ..journal::IssueFile::new(file, disk_hash)
            },
            refused: Default::default(),
            editors,
            pictures: assets::Pictures {
                metadata: self.metadata,
                images: self.images,
                prints: Default::default(),
            },
            active,
            page: first,
            gesture: None,
            transform: Default::default(),
            docket: Default::default(),
        };
        Ok((book, editor))
    }
}
/// Says why a story's lines could not be placed in words an author can act on, and keeps the
/// program's own words after them for whoever mends the file. Other refusals pass unchanged.
fn plain_refusal(err: &str) -> String {
    let words = if err.contains("Band(Outside)") {
        "A paragraph's first line starts outside its frame. Its indents put it there."
    } else if err.contains("Band(NoRoom)") {
        "A paragraph's indents leave its lines no room in the frame."
    } else {
        return err.into();
    };
    format!("{words} ({err})")
}
fn load_editors<'a>(
    cap: &'a Capture,
    doc: &mut Issue,
    (history, source): (&[native::History], &native::Source),
    indent: IndentSteps,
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
        let mut e = Editor::restore_bound(cap, t, &binding, indent).map_err(|err| {
            format!(
                "Story {i} on {} {:?}: {}",
                doc.pages[t.frames[0].page].name,
                t.paragraphs[0].text.chars().take(30).collect::<String>(),
                plain_refusal(&err)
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
