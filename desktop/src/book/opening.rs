//! Open the magazine, restore its editors and validate the saved state.
use super::*;

impl<'a> Book<'a> {
    pub fn load(cap: &'a Capture, file: Option<PathBuf>) -> R<(Self, Editor<'a>)> {
        let bytes;
        let mut source = None;
        let recovering = file
            .as_deref()
            .map(recovery::backup)
            .transpose()?
            .unwrap_or(false);
        let body = if let Some(path) = &file {
            bytes = ok(fs::read(path))?;
            file_body(&bytes)?
        } else {
            include_bytes!("../../tideline.json").as_slice()
        };
        let mut optional = magazine::Parts::new();
        let mut extension_required = false;
        let mut selection = None;
        let mut inline = vec![];
        let mut art = art::History::default();
        let journal = body.starts_with(magazine::MAGIC);
        let (mut doc, history) = if journal {
            let (document, mut parts) = ok(magazine::read(body))?;
            // Keep opaque bytes outside editable state. Native decoding must
            // still reject unknown required records and incomplete stacks.
            optional.extend(parts.extract_if(.., |key, _| optional_record(key)));
            extension_required = ok(verity_door::extensions::present(&parts))?;
            parts.remove(package::FEATURE);
            selection = parts.remove("linked-selection");
            inline = read_stack(&mut parts, "inline")?;
            art.extract(&mut parts)?;
            let (issue, history, stored) = native::unpack(document, parts)?;
            source = Some(stored);
            (issue, history)
        } else if body.starts_with(b"VPUB") {
            let (issue, history, stored) = native::decode(body)?;
            source = Some(stored);
            (issue, history)
        } else {
            (ok(serde_json::from_slice(body))?, vec![])
        };
        if doc.version != 1 || doc.pages.len() < 8 || doc.stories.is_empty() {
            return Err("Invalid magazine".into());
        }
        // Legacy imports have no feature records. Keep the marker even across undo.
        extension_required |= doc
            .pages
            .iter()
            .flat_map(|p| &p.objects)
            .any(|o| !o.extensions.is_empty());
        let mut images = BTreeMap::new();
        let mut metadata = BTreeMap::new();
        for (k, v) in &doc.assets {
            let (im, info) = decode(&ok(STANDARD.decode(v))?)?;
            images.insert(k.clone(), im);
            metadata.insert(k.clone(), info);
        }
        if !history.is_empty() && history.len() != doc.stories.len() {
            return Err("History count".into());
        }
        let legacy;
        let projection = if let Some(stored) = &source {
            stored
        } else {
            legacy = native::Source::legacy(cap, doc.pages.len())?;
            &legacy
        };
        let mut editors = load_editors(cap, &mut doc, &history, projection)?;
        validate_pages(&doc, &images, projection)?;
        library::validate(&doc)?;
        let order = pages::initial(&doc)?;
        let first = order[0];
        let active = doc
            .stories
            .iter()
            .position(|s| s.frames.iter().any(|f| f.page == first))
            .ok_or("Cover")?;
        let live = native::Live::new(cap, &doc, source, history)?;
        art.start(&doc, &live.slots)?;
        let mut editor = editors[active].take().ok_or("Story")?;
        let mut book = Self {
            cap,
            history_dirty: false,
            saved_pages: doc.pages.clone(),
            optional,
            extension_required,
            order,
            previews: vec![None; doc.pages.len()].into(),
            doc,
            pagination: None,

            overflow_error: None,
            positions: Default::default(),
            inline,
            live,
            writer: None,
            journal,
            recovering,
            dirty: false,
            last_bytes: 0,
            panels_hidden: false,
            facing: false,
            browse: None,
            docks: Default::default(),

            editors,
            metadata,
            images,
            prints: Default::default(),
            active,
            page: first,
            disk_hash: fingerprint(body),
            file,
            gesture: None,
            art,
            transform: Default::default(),
            docket: Default::default(),
        };
        book.focus(&mut editor, first, active)?;
        book.refresh_positions(&editor)?;

        book.publish(&editor)?;
        if journal && book.dirty {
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
fn optional_record(key: &str) -> bool {
    key.strip_prefix("optional/")
        .is_some_and(|name| !name.is_empty())
}

fn file_body(bytes: &[u8]) -> R<&[u8]> {
    if bytes.starts_with(magazine::MAGIC) {
        return Ok(bytes);
    }
    let (seal, data) = bytes
        .strip_prefix(MAGIC)
        .or_else(|| bytes.strip_prefix(OLD_MAGIC))
        .and_then(|v| v.split_at_checked(32))
        .ok_or("Choose a C11 magazine file")?;
    if fingerprint(data) != seal {
        return Err("Damaged publication. Try the backup.".into());
    }
    if bytes.starts_with(MAGIC) != data.starts_with(b"VPUB") {
        return Err("Mismatched file version".into());
    }
    Ok(data)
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
            && !source.continuation(i)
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
