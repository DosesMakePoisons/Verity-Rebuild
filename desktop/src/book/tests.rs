//! Magazine rendering, continuity and round trip checks.
use super::*;
mod cl14;

// Older regression fixtures use None for Tideline. Production has no optional-path loader.
impl<'a> Book<'a> {
    pub(super) fn load(cap: &'a Capture, file: Option<PathBuf>) -> R<(Self, Editor<'a>)> {
        match file {
            Some(path) => Self::open_file(cap, path),
            None => Self::tideline(cap),
        }
    }
}

#[test]
fn legacy_paper_preserves_raw_counts_on_reopen_and_at_the_page_edge() -> R<()> {
    let cap = capture()?;
    let base = cap.publication_base();
    let doc = native::foundation(&cap, base.pages().count() + 1)?;
    let page = doc
        .pages()
        .find(|&page| base.row(page).is_none())
        .ok_or("Missing added page")?;
    let bytes = ok(magazine::base(&doc, &magazine::Parts::new()))?;
    let (opened, _) = ok(magazine::read(&bytes))?;
    let size = opened.page_facts(page).map_err(|e| e.sentence())?.size;
    assert_eq!((size.width.count(), size.height.count()), (640, 840));
    assert_eq!(opened, doc);
    assert_eq!(View::portrait((1280, 740)).paper_size, (640, 840));
    let frame = paper::text_frame(1, page, [592, 812, 48, 28])?;
    assert_eq!((frame.origin.x.count(), frame.origin.y.count()), (592, 812));
    assert_eq!(
        (frame.size.width().count(), frame.size.height().count()),
        (48, 28)
    );
    for outside in [[593, 812, 48, 28], [592, 813, 48, 28], [0, 0, i64::MAX, 28]] {
        assert!(paper::text_frame(1, page, outside).is_err());
        assert!(transform::valid_item(outside, true, 0).is_err());
    }
    Ok(())
}

#[test]
fn load_issue() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    for i in 0..8 {
        let mut out = vec![0; 640 * 840];
        b.go(&mut e, i)?;
        {
            b.paint(
                &e,
                (
                    View {
                        paper_size: (640, 840),
                        size: (640, 840),
                        offset: (0, 0),
                        scale: 100,
                    },
                    &mut out,
                ),
                (false, false),
            )?;
        }
    }
    Ok(())
}
#[test]
fn measured_type() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    let target = b
        .work
        .doc
        .stories
        .iter()
        .position(|s| s.frames.len() == 2)
        .unwrap();
    b.focus(&mut e, 2, target)?;
    e.select_all()?;
    e.format(Format::First(48))?;
    let view = View {
        scale: 134,
        size: (858, 1126),
        offset: (0, 0),
        paper_size: (640, 840),
    };
    for (mode, name) in [
        (verity_door::story::Alignment::Start, "ragged"),
        (verity_door::story::Alignment::Justified, "filled"),
    ] {
        if name == "ragged" {
            e.format(Format::Align(mode))?
        } else {
            e.justify_story()?
        }
        let mut buf = vec![0; 858 * 1126];
        b.paint(&e, (view, &mut buf), (false, false))?;
        let crop: Vec<u8> = buf
            .chunks(858)
            .skip(713)
            .take(311)
            .flat_map(|row| {
                row[59..796]
                    .iter()
                    .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
            })
            .collect();
        if let Ok(dir) = std::env::var("TYPE_PROOF") {
            ok(image::save_buffer(
                Path::new(&dir).join(format!("{name}.png")),
                &crop,
                737,
                311,
                image::ColorType::Rgb8,
            ))?;
        }
        e.check_edges(name == "filled")?;
    }
    let temp = std::env::temp_dir().join(format!("type-{}.v11", uid()));
    let mast = b
        .work
        .doc
        .stories
        .iter()
        .position(|t| t.paragraphs[0].text == "Tideline")
        .unwrap();
    b.focus(&mut e, 0, mast)?;
    e.format(Format::Size(148))?;
    assert_eq!(e.state()?.1.size.unwrap().count(), 148);
    e.history(false)?;
    assert_eq!(e.state()?.1.size.unwrap().count(), 149);
    let n = e.title_size(None)?;
    println!("Masthead fit {n}");
    assert!(n >= 149);
    assert!(e.title_size(Some(n + 1)).is_err());
    e.history(false)?;
    assert_eq!(e.state()?.1.size.unwrap().count(), 149);
    e.history(true)?;
    assert_eq!(e.state()?.1.size.unwrap().count(), n);
    b.write(&e, &temp)?;
    let (mut other, ed) = Book::load(&cap, Some(temp.clone()))?;
    assert_eq!(b.serialize(&e)?, other.serialize(&ed)?);
    drop((b, other));
    ok(fs::remove_file(temp))?;
    Ok(())
}
#[test]
fn boundary_trace() -> R<()> {
    let cap = capture()?;
    for cmd in [Command::Backspace, Command::Delete] {
        let (mut b, mut e) = Book::load(&cap, None)?;
        let target = b
            .work
            .doc
            .stories
            .iter()
            .position(|s| s.frames.len() == 2)
            .unwrap();
        b.focus(&mut e, 2, target)?;
        for i in 0..2 {
            e.place_test_caret(i, 0)?;
            e.tab(false)?;
        }
        b.focus(&mut e, 3, target)?;
        e.trace()?;
        e.tab(false)?;
        b.follow(&mut e)?;
        e.trace()?;
        e.edit(cmd)?;
        b.follow(&mut e)?;
        e.trace()?;
    }
    Ok(())
}
#[cfg(test)]
#[test]
fn page_four_keys() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    let target = b
        .work
        .doc
        .stories
        .iter()
        .position(|s| s.frames.len() == 2)
        .unwrap();
    b.focus(&mut e, 2, target)?;
    let mut a = App {
        book: Some(b),
        docks: Default::default(),
        editor: e,
        display: None,
        view: View::portrait((1280, 740)),
        bar: Bar::default(),
        mods: ModifiersState::empty(),
        pointer: None,
        minimized: false,
        drag: false,
        feedback: Feedback::default(),
        error: None,
        original: None,
        smoke: None,
    };
    let snapshot = |app: &mut App| app.book.as_mut().unwrap().serialize(&app.editor);
    let key = |app: &mut App, k| app.press(K::Named(k), None);
    let on_four = |app: &App| {
        assert_eq!(app.book.as_ref().unwrap().page, 3);
        assert_eq!(app.editor.slot_index(), 1);
    };
    for i in 0..2 {
        a.editor.place_test_caret(i, 0)?;
        key(&mut a, N::Tab)?;
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), 48);
    }
    a.book.as_mut().unwrap().focus(&mut a.editor, 3, target)?;
    on_four(&a);
    assert!(a.editor.at_continuation()?);
    let baseline = snapshot(&mut a)?;
    let shot = |app: &App, name: &str| -> R<()> {
        if let Ok(dir) = std::env::var("TYPE_PROOF") {
            app.preview_screen(&Path::new(&dir).join(name))?;
        }
        Ok(())
    };
    shot(&a, "initial.png")?;
    for mods in [ModifiersState::empty(), ModifiersState::SHIFT] {
        a.mods = mods;
        key(&mut a, N::Tab)?;
        on_four(&a);
        assert_eq!(snapshot(&mut a)?, baseline);
    }
    shot(&a, "tab.png")?;
    for forward in [false, true] {
        a.mods = ModifiersState::CONTROL;
        key(&mut a, N::Tab)?;
        a.mods = ModifiersState::empty();
        on_four(&a);
        assert_ne!(snapshot(&mut a)?, baseline);
        if forward {
            key(&mut a, N::ArrowLeft)?;
            key(&mut a, N::Delete)?
        } else {
            key(&mut a, N::Backspace)?
        }
        on_four(&a);
        assert!(a.editor.at_continuation()?);
        assert_eq!(snapshot(&mut a)?, baseline);
        a.history(false)?;
        on_four(&a);
        a.history(true)?;
        on_four(&a);
        assert_eq!(snapshot(&mut a)?, baseline);
    }
    shot(&a, "restored.png")?;
    key(&mut a, N::Delete)?;
    a.editor.trace()?;
    on_four(&a);
    a.history(false)?;
    assert_eq!(snapshot(&mut a)?, baseline);
    key(&mut a, N::ArrowLeft)?;
    assert_eq!(a.book.as_ref().unwrap().page, 2);
    key(&mut a, N::ArrowRight)?;
    on_four(&a);
    Ok(())
}

#[test]
fn docket_drafts_leave_live_publication_and_history_untouched() -> R<()> {
    use verity_studio::code::{format_docket, plan_docket_edit};
    let cap = capture()?;
    let (mut book, mut editor) = Book::load(&cap, None)?;
    editor.edit(Command::Text("Code trial"))?;
    let file = std::env::temp_dir().join(format!("docket-code-{}.v11", uid()));
    book.write(&editor, &file)?;
    let saved = ok(fs::read(&file))?;
    let history = |b: &mut Book| -> R<magazine::Parts> {
        let mut parts = b
            .work
            .live
            .parts(&cap, &b.work.doc, (&b.editors, &editor))?;
        b.work.art.store(&mut parts)?;
        Ok(parts)
    };
    let before = history(&mut book)?;
    let doc = &book.work.live.document;
    let snapshot = doc.snapshot();
    let docket = doc.dockets().next().ok_or("No docket")?;
    let text = format_docket(doc, docket)?;
    assert!(
        plan_docket_edit(doc, docket, &text)
            .map_err(|e| e.reason)?
            .changes()
            .is_empty()
    );
    let prefix = text.trim_end().strip_suffix('}').ok_or("No end")?;
    let added = format!("{prefix} page {{ size: 1in x 2in, format: none }}\n}}");
    let plan = plan_docket_edit(doc, docket, &added).map_err(|e| e.reason)?;
    assert_eq!(plan.changes().len(), 1);
    assert!(plan_docket_edit(doc, docket, &format!("{added} extra")).is_err());
    assert_eq!(doc.snapshot(), snapshot);
    assert!(history(&mut book)? == before);
    assert!(!book.changes.dirty && !book.changes.history_dirty);
    assert!(ok(fs::read(&file))? == saved);
    drop(book);
    ok(fs::remove_file(file))
}
