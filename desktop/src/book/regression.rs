//! Integration cases for the actual magazine, including both input routes.
mod growth;
mod optional;
use super::*;
pub(super) fn issue(cap: &Capture) -> R<App<'_>> {
    let (mut book, mut editor) = Book::load(cap, None)?;
    let target = book
        .doc
        .stories
        .iter()
        .position(|s| s.frames.len() == 2)
        .unwrap();
    book.focus(&mut editor, 2, target)?;
    Ok(App {
        book: Some(book),
        editor,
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
    })
}
fn current(a: &mut App) -> R<Text> {
    let b = a.book.as_mut().unwrap();
    let mut t = b.doc.stories[b.active].clone();
    a.editor.snapshot(&mut t)?;
    Ok(t)
}
fn bytes(a: &mut App) -> R<Vec<u8>> {
    ok(serde_json::to_vec(&current(a)?))
}
fn key(a: &mut App, k: N) -> R<()> {
    a.press(K::Named(k), None)
}
fn type_in(a: &mut App, s: &str) -> R<()> {
    a.press(K::Character(s.into()), Some(s))
}
fn shortcut(a: &mut App, s: &str) -> R<()> {
    a.mods = ModifiersState::CONTROL;
    let result = type_in(a, s);
    a.mods = ModifiersState::empty();
    result
}
fn visible(a: &App) {
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        b.page,
        b.doc.stories[b.active].frames[a.editor.slot_index()].page,
        "off-page caret"
    )
}
fn focus(a: &mut App, page: usize) -> R<()> {
    let b = a.book.as_mut().unwrap();
    b.focus(&mut a.editor, page, b.active)
}
#[test]
fn toolbar_undo_tracks_linked_selection() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let orig = bytes(&mut a)?;
    shortcut(&mut a, "a")?;
    visible(&a);
    type_in(&mut a, "short")?;
    visible(&a);
    a.tool(Tool::Undo)?;
    visible(&a);
    assert_eq!(bytes(&mut a)?, orig);
    a.tool(Tool::Redo)?;
    visible(&a);
    assert_eq!(current(&mut a)?.paragraphs[0].text, "short");
    Ok(())
}
#[test]
fn empty_continuation_cannot_type_into_another_page() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "a")?;
    type_in(&mut a, "short")?;
    let before = bytes(&mut a)?;
    focus(&mut a, 3)?;
    let _ = type_in(&mut a, "x");
    assert!(bytes(&mut a)? == before, "typed into the hidden frame");
    Ok(())
}
#[test]
fn tab_preserves_single_paragraph_selection() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let orig = current(&mut a)?.paragraphs[0].text.clone();
    a.mods = ModifiersState::SHIFT;
    for _ in 0..3 {
        key(&mut a, N::ArrowRight)?;
    }
    a.mods = ModifiersState::empty();
    key(&mut a, N::Tab)?;
    let p = current(&mut a)?.paragraphs.remove(0);
    assert_eq!(p.text, orig);
    assert_eq!(p.style[6], 48);
    a.mods = ModifiersState::SHIFT;
    key(&mut a, N::Tab)?;
    assert_eq!(current(&mut a)?.paragraphs[0].style[6], 0);
    Ok(())
}
#[test]
fn indent_over_a_link_is_consistent() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let before = bytes(&mut a)?;
    shortcut(&mut a, "a")?;
    key(&mut a, N::Tab)?;
    assert!(current(&mut a)?.paragraphs.iter().all(|p| p.style[6] == 48));
    a.mods = ModifiersState::SHIFT;
    key(&mut a, N::Tab)?;
    assert!(bytes(&mut a)? == before);
    Ok(())
}
#[test]
fn switching_slots_discards_untyped_colour() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.tool(Tool::Set(Format::Color(13)))?;
    focus(&mut a, 3)?;
    assert_ne!(a.editor.state()?.0.color, 13);
    Ok(())
}
use verity_door::story::Composition;
fn modes() -> [Composition; 3] {
    [
        Composition::Greedy,
        Composition::Balanced,
        Composition::KnuthPlass,
    ]
}
fn compose(a: &mut App, mode: Composition) -> R<()> {
    shortcut(a, "a")?;
    a.tool(Tool::Set(Format::Compose(mode)))?;
    focus(a, 2)?;
    a.editor.place_test_caret(0, 0)
}
fn paragraphs(a: &mut App) -> R<Vec<String>> {
    Ok(current(a)?.paragraphs.into_iter().map(|p| p.text).collect())
}
#[test]
fn split_join_and_delete_across_composers() -> R<()> {
    let cap = capture()?;
    for mode in modes() {
        let mut a = issue(&cap)?;
        compose(&mut a, mode)?;
        let original = bytes(&mut a)?;
        let words = paragraphs(&mut a)?;
        let mut expected = words.clone();
        for letter in ["C", "a", "f", "é", " "] {
            type_in(&mut a, letter)?;
            visible(&a);
        }
        expected[0].insert_str(0, "Café ");
        assert_eq!(paragraphs(&mut a)?, expected);
        key(&mut a, N::Enter)?;
        visible(&a);
        let mut split = words.clone();
        split.insert(0, "Café ".into());
        assert_eq!(paragraphs(&mut a)?, split);
        key(&mut a, N::Backspace)?;
        visible(&a);
        assert_eq!(paragraphs(&mut a)?, expected);
        for _ in 0..5 {
            key(&mut a, N::Backspace)?;
        }
        assert!(bytes(&mut a)? == original);
        focus(&mut a, 3)?;
        visible(&a);
        let baseline = bytes(&mut a)?;
        for edit in [N::Backspace, N::Delete, N::Enter] {
            key(&mut a, edit)?;
            visible(&a);
            let changed = bytes(&mut a)?;
            assert!(baseline != changed);
            shortcut(&mut a, "z")?;
            visible(&a);
            assert!(baseline == bytes(&mut a)?);
            a.tool(Tool::Redo)?;
            visible(&a);
            assert!(changed == bytes(&mut a)?);
            a.tool(Tool::Undo)?;
            visible(&a);
            assert!(baseline == bytes(&mut a)?);
        }
        type_in(&mut a, "é")?;
        visible(&a);
        key(&mut a, N::Backspace)?;
        visible(&a);
        assert!(baseline == bytes(&mut a)?);
    }
    Ok(())
}
#[test]
fn resize_reflow_cancel_commit_and_undo() -> R<()> {
    use winit::event::{DeviceId, ElementState};
    let cap = capture()?;
    let mouse = |x: f64, y: f64| Event::CursorMoved {
        device_id: DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(x, y - 188. + f64::from(bar::MAGAZINE_HEIGHT)),
    };
    let button = |state| Event::MouseInput {
        device_id: DeviceId::dummy(),
        state,
        button: MouseButton::Left,
    };
    for mode in modes() {
        let mut a = issue(&cap)?;
        compose(&mut a, mode)?;
        a.view = View {
            size: (1280, 880),
            offset: (320, 20),
            scale: 100,
            paper_size: (640, 840),
        };
        let text = paragraphs(&mut a)?;
        let baseline = bytes(&mut a)?;
        let breaks = a.editor.breaks_by_paragraph(true)?;
        a.input(mouse(914., 856.))?;
        a.input(button(ElementState::Pressed))?;
        assert!(a.editor.active_frame().is_some());
        a.input(mouse(860., 856.))?;
        a.editor.check_geometry()?;
        assert_ne!(breaks, a.editor.breaks_by_paragraph(true)?);
        a.input(Event::Focused(false))?;
        a.editor.check_geometry()?;
        assert!(baseline == bytes(&mut a)?);
        assert_eq!(a.editor.breaks_by_paragraph(true)?, breaks);
        a.input(Event::Focused(true))?;
        a.input(mouse(914., 856.))?;
        a.input(button(ElementState::Pressed))?;
        assert!(a.editor.active_frame().is_some());
        a.input(mouse(860., 856.))?;
        a.editor.check_geometry()?;
        assert_ne!(breaks, a.editor.breaks_by_paragraph(true)?);
        a.input(button(ElementState::Released))?;
        a.editor.check_geometry()?;
        visible(&a);
        let narrowed = bytes(&mut a)?;
        assert!(baseline != narrowed);
        assert_eq!(paragraphs(&mut a)?, text);
        shortcut(&mut a, "z")?;
        a.editor.check_geometry()?;
        assert!(baseline == bytes(&mut a)?);
        shortcut(&mut a, "y")?;
        a.editor.check_geometry()?;
        assert!(narrowed == bytes(&mut a)?);
        assert!(type_in(&mut a, &"overset ".repeat(180)).is_err());
        assert!(narrowed == bytes(&mut a)?);
        a.tool(Tool::Undo)?;
        a.editor.check_geometry()?;
        assert!(baseline == bytes(&mut a)?);
    }
    Ok(())
}
#[test]
fn back_and_forth_over_frame_boundary() -> R<()> {
    let cap = capture()?;
    for mode in modes() {
        let mut a = issue(&cap)?;
        compose(&mut a, mode)?;
        focus(&mut a, 3)?;
        let original = bytes(&mut a)?;
        for _ in 0..4 {
            key(&mut a, N::ArrowLeft)?;
            visible(&a);
            assert_eq!(a.book.as_ref().unwrap().page, 2);
            key(&mut a, N::ArrowRight)?;
            visible(&a);
            assert_eq!(a.book.as_ref().unwrap().page, 3);
            type_in(&mut a, "X")?;
            visible(&a);
            shortcut(&mut a, "z")?;
            visible(&a);
            assert!(bytes(&mut a)? == original);
        }
    }
    Ok(())
}
#[test]
fn shortening_frame_moves_caret_and_undo_restores_it() -> R<()> {
    use winit::event::{DeviceId, ElementState};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.view = View {
        size: (1280, 880),
        offset: (320, 20),
        scale: 100,
        paper_size: (640, 840),
    };
    a.editor.place_test_caret(2, 0)?;
    visible(&a);
    let before = bytes(&mut a)?;
    let mouse = |y: f64| Event::CursorMoved {
        device_id: DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(
            639.,
            y - 188. + f64::from(bar::MAGAZINE_HEIGHT),
        ),
    };
    let button = |state| Event::MouseInput {
        device_id: DeviceId::dummy(),
        state,
        button: MouseButton::Left,
    };
    a.input(mouse(972.))?;
    a.input(button(ElementState::Pressed))?;
    a.input(mouse(932.))?;
    a.input(button(ElementState::Released))?;
    visible(&a);
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    let after = bytes(&mut a)?;
    a.tool(Tool::Undo)?;
    visible(&a);
    assert_eq!(a.book.as_ref().unwrap().page, 2);
    assert!(before == bytes(&mut a)?);
    shortcut(&mut a, "y")?;
    visible(&a);
    assert!(after == bytes(&mut a)?);
    type_in(&mut a, "Next ")?;
    visible(&a);
    assert!(paragraphs(&mut a)?[2].starts_with("Next Above us"));
    Ok(())
}
#[test]
fn reverse_selection_straddles_page_break() -> R<()> {
    let cap = capture()?;
    for mode in modes() {
        let mut a = issue(&cap)?;
        compose(&mut a, mode)?;
        focus(&mut a, 3)?;
        let original = bytes(&mut a)?;
        for _ in 0..3 {
            key(&mut a, N::ArrowRight)?;
        }
        a.mods = ModifiersState::SHIFT;
        for _ in 0..7 {
            key(&mut a, N::ArrowLeft)?;
        }
        a.mods = ModifiersState::empty();
        visible(&a);
        assert_eq!(a.book.as_ref().unwrap().page, 2);
        type_in(&mut a, "é")?;
        visible(&a);
        let replacement = bytes(&mut a)?;
        assert!(replacement != original);
        a.tool(Tool::Undo)?;
        visible(&a);
        assert!(original == bytes(&mut a)?);
        key(&mut a, N::Delete)?;
        visible(&a);
        type_in(&mut a, "é")?;
        assert!(replacement == bytes(&mut a)?);
    }
    Ok(())
}
#[test]
fn stale_trials_and_font_changes() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.editor.place_test_caret(0, 0)?;
    a.editor.check_cache()
}
#[test]
fn incremental_matches_full_real_fonts() -> R<()> {
    let cap = capture()?;
    for mode in modes() {
        let mut hot = issue(&cap)?;
        let mut full = issue(&cap)?;
        full.editor.font.cold = true;
        for a in [&mut hot, &mut full] {
            compose(a, mode)?;
            focus(a, 3)?;
            a.editor.font.calls.set(0);
        }
        for step in 0..24 {
            differential_step(&mut hot, step)?;
            differential_step(&mut full, step)?;
            hot.editor.compare_layout(&full.editor)?;
            assert!(bytes(&mut hot)? == bytes(&mut full)?);
        }
        let n = hot.editor.font.calls.get();
        let m = full.editor.font.calls.get();
        println!("{mode:?}: 24 comparisons, incremental line calls {n}, full {m}");
        assert!(n > 0 && n < m);
    }
    Ok(())
}
#[test]
fn incremental_typing_work() -> R<()> {
    let cap = capture()?;
    for cold in [false, true] {
        let mut a = issue(&cap)?;
        compose(&mut a, Composition::KnuthPlass)?;
        a.editor.font.cold = cold;
        let original = bytes(&mut a)?;
        a.editor.font.calls.set(0);
        let start = std::time::Instant::now();
        for _ in 0..30 {
            type_in(&mut a, "é")?;
            key(&mut a, N::Backspace)?;
        }
        println!(
            "cold={cold} 60 changes {:?}, line calls {}",
            start.elapsed(),
            a.editor.font.calls.get()
        );
        assert!(original == bytes(&mut a)?);
    }
    Ok(())
}
#[test]
fn indent_then_join_preserves_ink_and_undo() -> R<()> {
    let cap = capture()?;
    for mode in modes() {
        let mut a = issue(&cap)?;
        compose(&mut a, mode)?;
        key(&mut a, N::Tab)?;
        key(&mut a, N::Tab)?;
        let original = bytes(&mut a)?;
        a.editor.place_test_caret(0, 6)?;
        key(&mut a, N::Enter)?;
        let split = bytes(&mut a)?;
        for expected in [48, 0] {
            key(&mut a, N::Backspace)?;
            assert_eq!(current(&mut a)?.paragraphs[1].style[6], expected);
            visible(&a);
        }
        let unindented = bytes(&mut a)?;
        key(&mut a, N::Backspace)?;
        assert!(bytes(&mut a)? == original);
        a.tool(Tool::Undo)?;
        assert!(bytes(&mut a)? == unindented);
        a.tool(Tool::Redo)?;
        assert!(bytes(&mut a)? == original);
        a.tool(Tool::Undo)?;
        a.editor.place_test_caret(0, 6)?;
        key(&mut a, N::Delete)?;
        assert!(bytes(&mut a)? == original);
        for _ in 0..3 {
            a.tool(Tool::Undo)?;
        }
        assert!(bytes(&mut a)? == split);
    }
    Ok(())
}
#[test]
fn durable_echo_and_history() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "a")?;
    type_in(&mut a, "alpha echo echo")?;
    let t = current(&mut a)?;
    let original = t.paragraphs[0].origins[0].origin;
    a.editor.place_test_caret(0, 11)?;
    key(&mut a, N::Enter)?;
    let split = current(&mut a)?;
    assert_eq!(split.paragraphs[1].text, "echo");
    assert_eq!(split.paragraphs[1].origins[0].origin, original);
    assert_eq!(split.paragraphs[1].origins[0].offset, 11);
    a.editor.place_test_caret(0, 0)?;
    type_in(&mut a, "é ")?;
    shortcut(&mut a, "a")?;
    a.tool(Tool::Set(Format::Color(13)))?;
    let colored = bytes(&mut a)?;
    a.tool(Tool::Undo)?;
    let prior = bytes(&mut a)?;
    assert_ne!(prior, colored);
    let file = std::env::temp_dir().join(format!("{}.v11", uid()));
    let b = a.book.as_mut().unwrap();
    let active = b.active;
    b.write(&a.editor, &file)?;
    let (mut opened, mut ed) = Book::load(&cap, Some(file.clone()))?;
    opened.focus(&mut ed, 2, active)?;
    let snap = |e: &Editor| -> R<Text> {
        let mut t = opened.doc.stories[active].clone();
        e.snapshot(&mut t)?;
        Ok(t)
    };
    assert_eq!(ok(serde_json::to_vec(&snap(&ed)?))?, prior);
    assert_eq!(snap(&ed)?.paragraphs[1].serial, split.paragraphs[1].serial);
    assert_eq!(
        snap(&ed)?.paragraphs[1].origins,
        split.paragraphs[1].origins
    );
    ed.history(true)?;
    assert_eq!(ok(serde_json::to_vec(&snap(&ed)?))?, colored);
    ed.history(false)?;
    ed.history(false)?;
    assert_eq!(snap(&ed)?.paragraphs[0].text, "alpha echo ");
    ed.history(false)?;
    assert_eq!(snap(&ed)?.paragraphs[0].text, "alpha echo echo");
    ed.history(true)?;
    assert_eq!(snap(&ed)?.paragraphs[1].origins[0].offset, 11);
    ok(fs::remove_file(file))
}
#[test]
fn envelope_version_and_extensions() -> R<()> {
    let cap = capture()?;
    let (mut book, editor) = Book::load(&cap, None)?;
    let body = book.serialize(&editor)?;
    assert!(body.starts_with(b"VPUB\x01\x00"));
    for tag in [128, 255, 3, 0, 1] {
        let mut data = body.clone();
        data[5] = 1;
        data.push(tag);
        data.extend_from_slice(&2u64.to_be_bytes());
        data.extend_from_slice(&[9, 8]);
        assert_eq!(native::decode(&data).is_ok(), tag >= 128);
        data.pop();
        assert!(native::decode(&data).is_err());
    }
    let mut newer = body;
    newer[4] = 2;
    assert!(native::decode(&newer).is_err());
    Ok(())
}
#[test]
fn typed_row_replay_rejects_broken_references_and_bad_utf8_offsets() -> R<()> {
    use verity_document::{Direction, Document, Own, Write};
    let cap = capture()?;
    let (mut book, e) = Book::load(&cap, None)?;
    let bytes = book.serialize(&e)?;
    let (doc, _) = verity_record::publication::decode(&bytes).unwrap();
    let rows = doc.snapshot().rows;
    let frame = rows
        .iter()
        .find(|r| matches!(r.own, Own::Frame(_)))
        .unwrap();
    let paragraph = rows
        .iter()
        .find(|r| matches!(&r.own,Own::Paragraph(p) if !p.formats.is_empty()))
        .unwrap();
    let replace = |r: &verity_document::Row, new: Own| {
        doc.replay(
            &[Write::Own {
                id: r.id,
                earlier: r.own.clone(),
                new,
            }],
            Direction::Forward,
        )
    };
    let Own::Frame(mut f) = frame.own.clone() else {
        unreachable!()
    };
    f.page = paragraph.id;
    assert!(replace(frame, Own::Frame(f)).is_err());
    let Own::Paragraph(mut p) = paragraph.own.clone() else {
        unreachable!()
    };
    p.text = "é".into();
    p.formats.truncate(1);
    p.provenance.truncate(1);
    p.formats[0].end = 1;
    p.provenance[0].end = 2;
    assert!(replace(paragraph, Own::Paragraph(p.clone())).is_err());
    p.formats[0].end = 2;
    p.advances.clear();
    let edited = replace(paragraph, Own::Paragraph(p)).unwrap();
    assert_eq!(Document::open(edited.snapshot()).unwrap(), edited);
    assert!(
        doc.replay(&[Write::Removed(paragraph.clone())], Direction::Forward)
            .is_err()
    );
    Ok(())
}
#[test]
fn live_rows_and_incremental_publication() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let folder = std::env::temp_dir().join(format!("verity-live-{}", uid()));
    ok(fs::create_dir(&folder))?;
    let file = folder.join("issue.v11");
    let save = |a: &mut App| a.book.as_mut().unwrap().write(&a.editor, &file);
    let bytes = || ok(fs::read(&file));
    save(&mut a)?;
    let base = bytes()?;
    let (mut rival, other) = Book::load(&cap, Some(file.clone()))?;
    let original = a.book.as_ref().unwrap().live.document.clone();
    a.editor.place_test_caret(0, 0)?;
    type_in(&mut a, "Écho ")?;
    let b = a.book.as_ref().unwrap();
    assert!(b.dirty);
    assert_ne!(original, b.live.document);
    assert!(b.live.document.snapshot().rows.iter().any(
        |r| matches!(&r.own,verity_document::Own::Paragraph(p) if p.text.starts_with("Écho "))
    ));
    save(&mut a)?;
    let first = bytes()?;
    assert!(first.starts_with(&base));
    assert!(first.len() > base.len() && first.len() < base.len() * 2);
    assert_eq!(ok(fs::read(folder.join("issue.v11.bak")))?, base);
    assert!(rival.write(&other, &file).is_err());
    save(&mut a)?;
    assert_eq!(bytes()?, first);
    key(&mut a, N::Enter)?;
    save(&mut a)?;
    let second = bytes()?;
    assert!(second.starts_with(&first));
    assert_eq!(ok(fs::read(folder.join("issue.v11.bak")))?, first);
    for cut in [first.len() + 1, first.len() + 40, second.len() - 1] {
        assert!(magazine::read(&second[..cut]).is_err());
    }
    let mut damaged = second.clone();
    damaged[base.len() + 44] ^= 1;
    assert!(magazine::read(&damaged).is_err());
    let split = current(&mut a)?;
    a.tool(Tool::Undo)?;
    save(&mut a)?;
    let (mut reopened, mut e) = Book::load(&cap, Some(file.clone()))?;
    reopened.focus(&mut e, 2, a.book.as_ref().unwrap().active)?;
    e.history(true)?;
    reopened.publish(&e)?;
    let t = &reopened.doc.stories[reopened.active];
    assert_eq!(split.paragraphs.len(), t.paragraphs.len());
    assert_eq!(split.paragraphs[1].origins, t.paragraphs[1].origins);
    drop(a);
    assert!(rival.write(&other, &file).is_err());
    reopened.write(&e, &file)?;
    let (doc, _) = ok(magazine::read(&bytes()?))?;
    assert_eq!(doc, reopened.live.document);
    println!(
        "Live saves in bytes: base {}, typing {}, split {}, no-op 0",
        base.len(),
        first.len() - base.len(),
        second.len() - first.len()
    );
    drop(reopened);
    ok(fs::remove_file(&file))?;
    ok(fs::remove_file(folder.join("issue.v11.bak")))?;
    ok(fs::remove_dir(folder))
}
#[test]
fn publishing_panels_route_clicks_and_keep_selection() -> R<()> {
    use winit::event::{DeviceId, ElementState};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let click = |a: &mut App, x: i64, y: i64| -> R<()> {
        a.input(Event::CursorMoved {
            device_id: DeviceId::dummy(),
            position: winit::dpi::PhysicalPosition::new(
                x as f64,
                (y + i64::from(bar::MAGAZINE_HEIGHT)) as f64,
            ),
        })?;
        for state in [ElementState::Pressed, ElementState::Released] {
            a.input(Event::MouseInput {
                device_id: DeviceId::dummy(),
                state,
                button: MouseButton::Left,
            })?;
        }
        Ok(())
    };
    let draw = |a: &App| -> R<()> {
        let mut out = vec![0; 1280 * 740];
        a.book.as_ref().unwrap().studio(&a.editor, a.view, &mut out)
    };
    draw(&a)?;
    shortcut(&mut a, "a")?;
    let old = bytes(&mut a)?;
    click(&mut a, 1140, 347)?;
    assert_ne!(bytes(&mut a)?, old);
    assert_eq!(a.editor.state()?.0.color, 13);
    let cache = a.book.as_ref().unwrap().previews.borrow();
    assert!(cache[0].is_some() && cache[2].is_none() && cache[3].is_none());
    drop(cache);
    a.tool(Tool::Undo)?;
    assert_eq!(bytes(&mut a)?, old);
    click(&mut a, 194, 225)?;
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    click(&mut a, 107, 95)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.page, 0);
    let i = b.doc.pages[0]
        .objects
        .iter()
        .position(|o| o.asset.is_some())
        .ok_or("Cover photo")?;
    b.select_art(Some(i));
    let fit = b.doc.pages[0].objects[i].fit;
    click(&mut a, if fit { 1180 } else { 1070 }, 250)?;
    assert_ne!(a.book.as_ref().unwrap().doc.pages[0].objects[i].fit, fit);
    a.tool(Tool::Undo)?;
    assert_eq!(a.book.as_ref().unwrap().doc.pages[0].objects[i].fit, fit);
    a.view = View::portrait((800, 740));
    a.pointer = Some((45, 220));
    assert!(!a.studio_click()?);
    Ok(())
}
#[test]
#[ignore = "writes and checks all full-resolution PNG proofs"]
fn studio_export_all_pages() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    type_in(&mut a, "Coast ")?;
    let b = a.book.as_mut().unwrap();
    let selected = b.page;
    let dir = b.export_pages(&a.editor, &std::env::temp_dir())?;
    println!("Proof directory {}", dir.display());
    assert_eq!(b.page, selected);
    assert_eq!(ok(fs::read_dir(&dir))?.count(), 8);
    for n in 0..8 {
        b.go(&mut a.editor, n)?;
        let v = View {
            scale: 200,
            size: (1280, 1680),
            offset: (0, 0),
            paper_size: (640, 840),
        };
        let mut out = vec![0; 1280 * 1680];
        b.paint(&a.editor, (v, &mut out), (false, false))?;
        let pic = ok(image::open(dir.join(format!("page-{:02}.png", n + 1))))?.into_rgb8();
        assert_eq!(pic.dimensions(), v.size);
        assert!(
            pic.pixels()
                .zip(out)
                .all(|(p, c)| p.0 == [(c >> 16) as u8, (c >> 8) as u8, c as u8])
        );
    }
    Ok(())
}
#[test]
fn abandoned_split_identity_is_not_reissued_after_reopen() -> R<()> {
    let cap = capture()?;
    let mut app = issue(&cap)?;
    app.editor.place_test_caret(0, 5)?;
    key(&mut app, N::Enter)?;
    let spent = current(&mut app)?.paragraphs[1].serial;
    app.tool(Tool::Undo)?;
    app.tool(Tool::Set(Format::First(17)))?;
    let b = app.book.as_mut().unwrap();
    let path = std::env::temp_dir().join(format!("{}.v11", uid()));
    b.write(&app.editor, &path)?;
    let (mut loaded, mut e) = Book::load(&cap, Some(path.clone()))?;
    loaded.focus(&mut e, 2, b.active)?;
    e.place_test_caret(0, 5)?;
    e.edit(Command::Break)?;
    loaded.publish(&e)?;
    assert!(loaded.doc.stories[b.active].paragraphs[1].serial > spent);
    ok(fs::remove_file(path))
}
#[test]
fn failed_backup_leaves_live_frame_retryable() -> R<()> {
    use winit::event::{DeviceId, ElementState};
    let cap = capture()?;
    let mut app = issue(&cap)?;
    let dir = std::env::temp_dir().join(format!("verity-retry-{}", uid()));
    ok(fs::create_dir(&dir))?;
    let file = dir.join("proof.v11");
    let backup = dir.join("proof.v11.bak");
    app.book.as_mut().unwrap().write(&app.editor, &file)?;
    let before = ok(fs::read(&file))?;
    let original = app.book.as_ref().unwrap().live.document.clone();
    app.view = View {
        size: (1280, 880),
        offset: (320, 20),
        scale: 100,
        paper_size: (640, 840),
    };
    let mouse = |x| Event::CursorMoved {
        device_id: DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(x, 668. + f64::from(bar::MAGAZINE_HEIGHT)),
    };
    let button = |state| Event::MouseInput {
        device_id: DeviceId::dummy(),
        state,
        button: MouseButton::Left,
    };
    app.input(mouse(914.))?;
    app.input(button(ElementState::Pressed))?;
    app.input(mouse(860.))?;
    assert_eq!(app.book.as_ref().unwrap().live.document, original);
    assert!(
        app.book
            .as_mut()
            .unwrap()
            .write(&app.editor, &file)
            .is_err()
    );
    app.input(button(ElementState::Released))?;
    let b = app.book.as_mut().unwrap();
    assert_ne!(b.live.document, original);
    ok(fs::create_dir(&backup))?;
    assert!(b.write(&app.editor, &file).is_err());
    assert!(b.dirty);
    assert_eq!(ok(fs::read(&file))?, before);
    ok(fs::remove_dir(&backup))?;
    b.write(&app.editor, &file)?;
    assert!(!b.dirty);
    let (mut reloaded, mut e) = Book::load(&cap, Some(file.clone()))?;
    reloaded.focus(&mut e, 2, b.active)?;
    assert_eq!(reloaded.live.document, b.live.document);
    e.history(false)?;
    reloaded.publish(&e)?;
    assert_eq!(reloaded.live.document, original);
    e.history(true)?;
    reloaded.publish(&e)?;
    assert_eq!(reloaded.live.document, b.live.document);
    drop(app);
    ok(fs::remove_file(file))?;
    ok(fs::remove_file(backup))?;
    ok(fs::remove_dir(dir))
}
#[test]
fn durable_artwork_and_complete_reads() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    let folder = std::env::temp_dir().join(format!("verity-art-{}", uid()));
    ok(fs::create_dir(&folder))?;
    let file = folder.join("issue.v11");
    let backup = folder.join("issue.v11.bak");
    let start = b.doc.pages[0].clone();
    let asset = start
        .objects
        .iter()
        .find_map(|o| o.asset.as_ref())
        .ok_or("Missing image")?;
    let raw = ok(STANDARD.decode(&b.doc.assets[asset]))?;
    b.import(&raw)?;
    let added = b.doc.pages[0].clone();
    b.write(&e, &file)?;
    b.import(&raw)?;
    let replaced = b.doc.pages[0].clone();
    b.write(&e, &file)?;
    let previous = ok(fs::read(&file))?;
    let i = b.selected().unwrap();
    b.doc.pages[0].objects[i].fit = false;
    b.write(&e, &file)?;
    let fitted = b.doc.pages[0].clone();
    let writer = b.writer.as_ref().unwrap();
    println!(
        "journal {} bytes, read {} including backup and both tails, appended {}",
        previous.len(),
        writer.verified_bytes(),
        b.last_bytes
    );
    // The old backup plus its verified catch-up equals the prior primary.
    // Read both complete prefixes and every byte added by this save.
    assert_eq!(writer.verified_bytes(), 2 * previous.len() as u64 + b.last_bytes as u64);
    assert_eq!(ok(fs::read(&backup))?, previous);
    assert_eq!(b.disk_hash, fingerprint(&ok(fs::read(&file))?));
    b.write(&e, &file)?;
    assert_eq!(b.last_bytes, 0);
    let unchanged = ok(fs::metadata(&file))?.len();
    assert_eq!(b.writer.as_ref().unwrap().verified_bytes(), unchanged);
    assert_eq!(ok(fs::read(&backup))?, previous);
    b.doc.pages[0].paper = 0x334455;
    b.write(&e, &file)?;
    let reads = b.writer.as_ref().unwrap().verified_bytes();
    println!("warm save verified {reads} appended {}", b.last_bytes);
    assert_eq!(reads, 2 * unchanged + b.last_bytes as u64);
    assert_eq!(ok(fs::metadata(&backup))?.len(), unchanged);
    assert_eq!(b.disk_hash, fingerprint(&ok(fs::read(&file))?));
    let painted = b.doc.pages[0].clone();

    b.object_history(&mut e, false)?;
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    assert!(b.doc.pages[0] == fitted);
    b.object_history(&mut e, true)?;
    assert!(b.doc.pages[0] == painted);
    for expected in [&fitted, &replaced, &added, &start] {
        b.object_history(&mut e, false)?;
        assert!(&b.doc.pages[0] == expected);
    }
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    for expected in [&added, &replaced, &fitted, &painted] {
        b.object_history(&mut e, true)?;
        assert!(&b.doc.pages[0] == expected);
    }
    b.object_history(&mut e, false)?;
    b.doc.pages[0].paper = 0xabcdef;
    b.write(&e, &file)?;
    assert!(!b.art.available(true));
    let mut bad = ok(fs::read(&file))?;
    bad[190000] ^= 1;
    assert!(magazine::read(&bad).is_err());
    drop(b);
    ok(fs::remove_file(file))?;
    ok(fs::remove_file(backup))?;
    ok(fs::remove_dir(folder))
}
fn differential_step(a: &mut App, step: usize) -> R<()> {
    match step {
        0 => key(a, N::ArrowLeft)?,
        1 => key(a, N::ArrowRight)?,
        2 => type_in(a, "é")?,
        3 => key(a, N::Backspace)?,
        4 => key(a, N::Tab)?,
        5 | 9 | 12 | 15 | 23 => a.tool(Tool::Undo)?,
        6 => key(a, N::Delete)?,
        7 => shortcut(a, "z")?,
        8 => key(a, N::Enter)?,
        10 => a.tool(Tool::Redo)?,
        11 => key(a, N::Backspace)?,
        13 => focus(a, 2)?,
        14 => type_in(a, "Lantern ")?,
        16 => shortcut(a, "a")?,
        17 => a.tool(Tool::Set(Format::Family(1)))?,
        18 => a.tool(Tool::Set(Format::Flag(1)))?,
        19 => {
            focus(a, 2)?;
            a.editor.place_test_caret(0, 0)?
        }
        20 => type_in(a, "A")?,
        21 => type_in(a, "b")?,
        _ => key(a, N::Delete)?,
    }
    visible(a);
    Ok(())
}

fn studio_press(a: &mut App, x: i64, y: i64) -> R<()> {
    use winit::event::{DeviceId, ElementState};
    a.input(Event::CursorMoved {
        device_id: DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(x as f64, y as f64),
    })?;
    for state in [ElementState::Pressed, ElementState::Released] {
        a.input(Event::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Left,
        })?;
    }
    Ok(())
}
fn workspace_pixels(a: &App) -> R<Vec<u32>> {
    let (w, h) = a.view.size;
    let mut out = vec![0; (w * (h + bar::MAGAZINE_HEIGHT + bar::FOOT)) as usize];
    a.book.as_ref().unwrap().workspace(
        (&a.editor, &a.bar),
        (a.view, &mut out),
        (true, true, None),
    )?;
    Ok(out)
}
#[test]
fn studio_proof_has_no_edit_overlays_and_preserves_active_story() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "a")?;
    let before = bytes(&mut a)?;
    let origin = a.book.as_ref().unwrap().page;
    let range = workspace_pixels(&a)?;
    studio_press(&mut a, 1020, 20)?;
    assert_eq!(a.bar.proof, Some(origin));
    a.press(K::Character("x".into()), Some("x"))?;
    a.press(K::Named(N::Delete), None)?;
    studio_press(&mut a, 600, 560)?;
    studio_press(&mut a, 420, 18)?;
    assert_eq!(a.bar.proof, Some(origin + 1));
    let pixels = workspace_pixels(&a)?;
    let v = View::portrait((1280, 824));
    let mut clean = vec![0; 1280 * 824];
    a.book
        .as_ref()
        .unwrap()
        .render_page(&a.editor, (v, &mut clean), (origin + 1, None))?;
    assert!(clean == pixels[1280 * 40..1280 * 864]);
    a.press(K::Named(N::PageUp), None)?;
    assert_eq!(a.bar.proof, Some(origin));
    a.press(K::Named(N::Escape), None)?;
    assert!(a.bar.proof.is_none());
    assert_eq!(a.book.as_ref().unwrap().page, origin);
    a.bar.hover = None;
    assert!(range == workspace_pixels(&a)?);
    assert!(before == bytes(&mut a)?);
    Ok(())
}
#[test]
fn studio_controls_dispatch_at_native_coordinates() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    studio_press(&mut a, 30, 235)?;
    assert!(a.editor.tools.mode == Mode::Grab);
    studio_press(&mut a, 30, 175)?;
    assert!(a.editor.tools.mode == Mode::Text);
    let snap = a.editor.tools.enabled(1);
    studio_press(&mut a, 182, 883)?;
    assert_ne!(snap, a.editor.tools.enabled(1));
    studio_press(&mut a, 1100, 18)?;
    assert!(a.book.as_ref().unwrap().panels_hidden);
    studio_press(&mut a, 1100, 18)?;
    assert!(!a.book.as_ref().unwrap().panels_hidden);
    studio_press(&mut a, 127, 885)?;
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    shortcut(&mut a, "a")?;
    let old = bytes(&mut a)?;
    studio_press(&mut a, 581, 63)?;
    assert!(old != bytes(&mut a)?);
    studio_press(&mut a, 120, 66)?;
    assert!(old == bytes(&mut a)?);
    studio_press(&mut a, 295, 62)?;
    assert_eq!(a.bar.menu, Some(bar::Menu::Font));
    studio_press(&mut a, 250, 101)?;
    assert_eq!(a.bar.menu, None);
    assert_eq!(a.editor.state()?.0.family, 0);
    Ok(())
}
#[test]
fn studio_compact_navigation_and_zoom() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    for size in [(1090, 432), (1280, 740), (1440, 1080), (1920, 834)] {
        a.view = View::portrait(size);
        assert!(a.view.offset.0 >= 270);
        workspace_pixels(&a)?;
        for _ in 0..9 {
            a.tool(Tool::Zoom(-1))?;
        }
        workspace_pixels(&a)?;
        a.tool(Tool::Zoom(0))?;
    }
    a.view = View::portrait((1090, 432));
    studio_press(&mut a, 195, 520)?;
    assert_eq!(a.book.as_ref().unwrap().page, 7);
    Ok(())
}

#[test]
fn studio_picture_controls_return_to_text() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(0)?;
    let book = a.book.as_mut().unwrap();
    let i = book.doc.pages[0]
        .objects
        .iter()
        .position(|o| o.asset.is_some())
        .ok_or("Cover photo")?;
    book.select_art(Some(i));
    let old = book.doc.pages[0].objects[i].fit;
    workspace_pixels(&a)?;
    studio_press(&mut a, 405, 112)?;
    assert!(a.book.as_ref().unwrap().doc.pages[0].objects[i].fit != old);
    studio_press(&mut a, 54, 112)?;
    assert!(a.book.as_ref().unwrap().doc.pages[0].objects[i].fit == old);
    studio_press(&mut a, 178, 112)?;
    assert!(a.book.as_ref().unwrap().doc.pages[0].objects[i].fit != old);
    studio_press(&mut a, 634, 112)?;
    assert!(a.book.as_ref().unwrap().selected().is_none());
    Ok(())
}

fn pick(a: &mut App, x: i64, y: i64, extend: bool) -> R<()> {
    let (l, t) = a.view.screen(x, y);
    if extend {
        a.mods = ModifiersState::SHIFT;
    }
    let result = studio_press(a, l, t + i64::from(bar::MAGAZINE_HEIGHT));
    a.mods = ModifiersState::empty();
    result
}
fn number(a: &mut App, i: i64, value: &str) -> R<()> {
    studio_press(a, 210 + 128 * i, 66)?;
    type_in(a, value)?;
    key(a, N::Enter)
}
fn page_art<'a>(a: &'a App) -> &'a Object {
    &a.book.as_ref().unwrap().doc.pages[2].objects[1]
}
fn caption<'a>(a: &'a App) -> &'a Room {
    a.book
        .as_ref()
        .unwrap()
        .doc
        .stories
        .iter()
        .flat_map(|t| &t.frames)
        .find(|r| r.page == 2 && r.anchor.is_some())
        .unwrap()
}
fn transform_dir() -> R<PathBuf> {
    let folder = std::env::temp_dir().join(format!("verity-selection-{}", uid()));
    ok(fs::create_dir(&folder))?;
    println!("Studio evidence {}", folder.display());
    Ok(folder)
}
#[test]
fn studio_transform_mixed_reopen_and_reverse() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let file = dir.join("test.v11");
    let initial = caption(&a).rect;
    studio_press(&mut a, 30, 476)?;
    assert!(a.transforming());
    pick(&mut a, 250, 300, false)?;
    pick(&mut a, 100, 501, true)?;
    number(&mut a, 0, "52")?;
    assert_eq!(page_art(&a).rect[0], 52);
    assert_eq!(caption(&a).rect[0], 52);
    shortcut(&mut a, "z")?;
    assert_eq!(caption(&a).rect, initial);
    assert_eq!(page_art(&a).rect[0], 44);
    shortcut(&mut a, "y")?;
    number(&mut a, 4, "5.5")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.doc.pages[2].angles.len(), 2);
    let turned = caption(&a).rect;
    a.preview_screen(&dir.join("group.png"))?;
    let pixels = workspace_pixels(&a)?;
    let before = full_page(&a, 2)?;
    let exported = a.book.as_ref().unwrap().export_pages(&a.editor, &dir)?;
    let image = ok(image::open(exported.join("page-03.png")))?.to_rgb8();
    assert!(
        image
            .pixels()
            .zip(&before)
            .all(|(p, n)| p.0 == n.to_be_bytes()[1..])
    );
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    b.go(&mut e, 2)?;
    let mut restored = issue(&cap)?;
    restored.book = Some(b);
    restored.editor = e;
    assert!(before == full_page(&restored, 2)?);
    restored.bar.proof = Some(2);
    restored.preview_screen(&dir.join("proof.png"))?;
    assert!(pixels != workspace_pixels(&restored)?);
    restored.bar.proof = None;
    let mut b = restored.book.take().unwrap();
    let mut e = restored.editor;
    let saved = b.serialize(&e)?;
    assert_eq!(b.doc.pages[2].angles.len(), 2);
    b.object_history(&mut e, false)?;
    assert!(b.doc.pages[2].angles.is_empty());
    b.object_history(&mut e, false)?;
    assert_eq!(b.doc.pages[2].objects[1].rect[0], 44);
    b.object_history(&mut e, true)?;
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    b.object_history(&mut e, true)?;
    assert_eq!(
        b.doc
            .stories
            .iter()
            .flat_map(|s| &s.frames)
            .find(|f| f.page == 2 && f.anchor.is_some())
            .unwrap()
            .rect,
        turned
    );
    assert!(saved == b.serialize(&e)?);
    Ok(())
}
#[test]
fn studio_transform_text_resize_align_and_refuse() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.enter_select();
    number(&mut a, 2, "557")?;
    number(&mut a, 3, "236")?;
    let current = |a: &App| {
        a.book.as_ref().unwrap().doc.stories[a.book.as_ref().unwrap().active].frames[0].rect
    };
    assert_eq!(current(&a), [44, 532, 557, 236]);
    studio_press(&mut a, 255, 101)?;
    assert_eq!(current(&a), [41, 532, 557, 236]);
    let saved = bytes(&mut a)?;
    assert!(number(&mut a, 2, "48").is_err());
    assert!(bytes(&mut a)? == saved);
    assert!(number(&mut a, 0, "650").is_err());
    assert!(bytes(&mut a)? == saved);
    shortcut(&mut a, "z")?;
    assert_eq!(current(&a), [44, 532, 557, 236]);
    number(&mut a, 4, "-3.5")?;
    key(&mut a, N::Escape)?;
    assert!(!a.transforming());
    pick(&mut a, 110, 600, false)?;
    let before = bytes(&mut a)?;
    type_in(&mut a, "a")?;
    assert!(bytes(&mut a)? != before);
    shortcut(&mut a, "z")?;
    assert!(bytes(&mut a)? == before);
    Ok(())
}
#[test]
fn studio_transform_group_alignment_and_edit_cancel() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.enter_select();
    pick(&mut a, 240, 350, false)?;
    pick(&mut a, 70, 501, true)?;
    studio_press(&mut a, 350, 101)?;
    assert_eq!(caption(&a).rect[0], 46);
    assert_eq!(page_art(&a).rect[0], 44);
    studio_press(&mut a, 217, 66)?;
    type_in(&mut a, "20")?;
    key(&mut a, N::Escape)?;
    assert_eq!(page_art(&a).rect[0], 44);
    key(&mut a, N::ArrowDown)?;
    assert_eq!(page_art(&a).rect[1], 232);
    assert_eq!(caption(&a).rect[1], 488);
    Ok(())
}

fn full_page(a: &App, n: usize) -> R<Vec<u32>> {
    let v = View {
        size: (1280, 1680),
        offset: (0, 0),
        paper_size: (640, 840),
        scale: 200,
    };
    let mut out = vec![0; 1280 * 1680];
    a.book
        .as_ref()
        .unwrap()
        .render_page(&a.editor, (v, &mut out), (n, None))?;
    Ok(out)
}
fn move_pointer(a: &mut App, (x, y): (i64, i64)) -> R<()> {
    a.input(Event::CursorMoved {
        device_id: winit::event::DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(
            x as f64,
            (y + i64::from(bar::MAGAZINE_HEIGHT)) as f64,
        ),
    })
}
fn hold(a: &mut App, down: bool) -> R<()> {
    use winit::event::ElementState;
    a.input(Event::MouseInput {
        device_id: winit::event::DeviceId::dummy(),
        state: if down {
            ElementState::Pressed
        } else {
            ElementState::Released
        },
        button: MouseButton::Left,
    })
}
#[test]
fn studio_transform_drag_origin_cancel_rotate_and_undo() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.enter_select();
    pick(&mut a, 230, 300, false)?;
    let start = a.view.screen(230, 300);
    let orig = page_art(&a).rect;
    move_pointer(&mut a, start)?;
    hold(&mut a, true)?;
    for i in 1..30 {
        move_pointer(&mut a, (start.0 + i, start.1))?;
    }
    move_pointer(&mut a, start)?;
    hold(&mut a, false)?;
    assert_eq!(page_art(&a).rect, orig);
    hold(&mut a, true)?;
    move_pointer(&mut a, (start.0 + 13, start.1 + 6))?;
    a.input(Event::Focused(false))?;
    assert_eq!(page_art(&a).rect, orig);
    let (x, y) = a.view.screen(320, 231);
    move_pointer(&mut a, (x, y - 19))?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (x + 35, y - 19))?;
    hold(&mut a, false)?;
    assert_eq!(a.book.as_ref().unwrap().doc.pages[2].angles.len(), 1);
    shortcut(&mut a, "z")?;
    assert!(a.book.as_ref().unwrap().doc.pages[2].angles.is_empty());
    let (x, y) = a.view.screen(596, 479);
    move_pointer(&mut a, (x, y))?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (x - 10, y - 12))?;
    hold(&mut a, false)?;
    assert_eq!(page_art(&a).rect, [44, 231, 540, 234]);
    shortcut(&mut a, "z")?;
    assert_eq!(page_art(&a).rect, orig);
    Ok(())
}
#[test]
fn studio_transform_inspector_tab_and_multi_refusal() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    studio_press(&mut a, 1100, 200)?;
    type_in(&mut a, "47")?;
    key(&mut a, N::Tab)?;
    type_in(&mut a, "530")?;
    key(&mut a, N::Enter)?;
    let live = current(&mut a)?;
    assert_eq!(live.frames[0].rect, [47, 530, 550, 232]);
    pick(&mut a, 260, 305, true)?;
    let old = page_art(&a).rect;
    let before = bytes(&mut a)?;
    assert!(number(&mut a, 2, "120").is_err());
    assert!(before == bytes(&mut a)?);
    assert_eq!(page_art(&a).rect, old);
    Ok(())
}

#[test]
fn studio_transform_quarter_turn_image_at_left_edge() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(3)?;
    a.enter_select();
    pick(&mut a, 200, 560, false)?;
    number(&mut a, 1, "300")?;
    number(&mut a, 4, "90")?;
    studio_press(&mut a, 170, 101)?;
    let b = a.book.as_mut().unwrap();
    let image = &b.doc.pages[3].objects[1];
    assert_eq!(image.rect[0], -153);
    let path = transform_dir()?.join("edge.v11");
    b.write(&a.editor, &path)?;
    let expected = full_page(&a, 3)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    b.go(&mut e, 3)?;
    let mut a = issue(&cap)?;
    a.book = Some(b);
    a.editor = e;
    assert!(full_page(&a, 3)? == expected);
    a.book
        .as_mut()
        .unwrap()
        .object_history(&mut a.editor, false)?;
    assert_eq!(a.book.as_ref().unwrap().doc.pages[3].objects[1].rect[0], 44);
    Ok(())
}

fn context_at(a: &mut App, x: i64, y: i64) -> R<(i64, i64)> {
    use winit::event::{DeviceId, ElementState};
    let p = a.view.screen(x, y);
    move_pointer(a, p)?;
    for state in [ElementState::Pressed, ElementState::Released] {
        a.input(Event::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Right,
        })?;
    }
    Ok(p)
}
fn start_box(a: &mut App, from: (i64, i64), to: (i64, i64)) -> R<()> {
    move_pointer(a, a.view.screen(from.0, from.1))?;
    hold(a, true)?;
    move_pointer(a, a.view.screen(to.0, to.1))
}
#[test]
fn studio_fix_marquee_menu_and_rotate() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    studio_press(&mut a, 30, 456)?;
    start_box(&mut a, (26, 227), (610, 522))?;
    a.preview_screen(&dir.join("drag.png"))?;
    hold(&mut a, false)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.selection_count(), 2);
    let old = page_art(&a).rect;
    key(&mut a, N::ArrowRight)?;
    assert_eq!(page_art(&a).rect[0], old[0] + 1);
    assert_eq!(caption(&a).rect[0], old[0] + 1);
    shortcut(&mut a, "z")?;
    pick(&mut a, 100, 501, true)?;
    assert_eq!(a.book.as_ref().unwrap().selection_count(), 1);
    pick(&mut a, 100, 501, true)?;
    assert_eq!(a.book.as_ref().unwrap().selection_count(), 2);
    let (x, y) = context_at(&mut a, 170, 300)?;
    a.preview_screen(&dir.join("menu.png"))?;
    studio_press(
        &mut a,
        x + 58,
        y + i64::from(bar::MAGAZINE_HEIGHT) + 5 + 3 * 30 + 12,
    )?;
    type_in(&mut a, "6")?;
    key(&mut a, N::Enter)?;
    assert_eq!(a.book.as_ref().unwrap().doc.pages[2].angles.len(), 2);
    a.preview_screen(&dir.join("turn.png"))?;
    shortcut(&mut a, "z")?;
    studio_press(&mut a, 30, 494)?;
    start_box(&mut a, (265, 323), (277, 514))?;
    hold(&mut a, false)?;
    assert_eq!(a.book.as_ref().unwrap().selection_count(), 2);
    studio_press(&mut a, 30, 530)?;
    start_box(&mut a, (550, 365), (550, 390))?;
    hold(&mut a, false)?;
    assert_eq!(a.book.as_ref().unwrap().doc.pages[2].angles.len(), 2);
    Ok(())
}
#[test]
fn studio_fix_cover_background_cancel_and_reverse_drag() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(0)?;
    studio_press(&mut a, 30, 494)?;
    start_box(&mut a, (610, 832), (36, 666))?;
    hold(&mut a, false)?;
    assert_eq!(a.book.as_ref().unwrap().selection_count(), 3);
    start_box(&mut a, (3, 4), (620, 370))?;
    a.input(Event::Focused(false))?;
    assert_eq!(a.book.as_ref().unwrap().selection_count(), 3);
    Ok(())
}
#[test]
fn studio_fix_tab_at_interior_caret_does_not_insert_or_remove_text() -> R<()> {
    let cap = capture()?;
    for mode in modes() {
        let mut a = issue(&cap)?;
        compose(&mut a, mode)?;
        a.editor.place_test_caret(0, 7)?;
        let baseline = bytes(&mut a)?;
        let text = paragraphs(&mut a)?;
        key(&mut a, N::Tab)?;
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), 48);
        assert_eq!(paragraphs(&mut a)?, text);
        a.mods = ModifiersState::SHIFT;
        key(&mut a, N::Tab)?;
        assert!(bytes(&mut a)? == baseline);
        a.mods = ModifiersState::CONTROL;
        key(&mut a, N::Tab)?;
        assert!(paragraphs(&mut a)?[0].contains('\t'));
        a.mods = ModifiersState::empty();
        key(&mut a, N::Backspace)?;
        assert!(bytes(&mut a)? == baseline);
    }
    Ok(())
}

#[test]
fn studio_fix_default_blank_drag_and_text_popup() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start_box(&mut a, (17, 226), (490, 516))?;
    hold(&mut a, false)?;
    assert!(a.transforming());
    assert_eq!(a.book.as_ref().unwrap().selection_count(), 2);
    key(&mut a, N::Escape)?;
    let before = paragraphs(&mut a)?;
    context_at(&mut a, 159, 552)?;
    menu_click(&mut a, "Indent first line")?;
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 48);
    assert!(paragraphs(&mut a)? == before);
    a.mods = ModifiersState::SHIFT;
    key(&mut a, N::Tab)?;
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
    assert!(paragraphs(&mut a)? == before);
    Ok(())
}
#[test]
fn studio_fix_tab_limit_round_trip() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.editor.place_test_caret(0, 4)?;
    let orig = bytes(&mut a)?;
    for _ in 0..3 {
        key(&mut a, N::Tab)?;
    }
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 120);
    a.mods = ModifiersState::SHIFT;
    for n in [96, 48, 0] {
        key(&mut a, N::Tab)?;
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), n);
    }
    assert!(orig == bytes(&mut a)?);
    Ok(())
}

fn menu_click(a: &mut App, name: &str) -> R<()> {
    let section = match name {
        "Reset rotation" | "Move horizontally    G X" => Some("Move and rotate    >"),
        "Indent first line" => Some("Paragraph options    >"),
        _ => None,
    };
    if let Some(header) = section {
        let (x, y) = a.book.as_ref().unwrap().menu_point(header);
        studio_press(a, x, y)?;
    }
    let (x, y) = a.book.as_ref().unwrap().menu_point(name);
    studio_press(a, x, y)
}
fn art_angle(a: &App) -> i32 {
    transform::angle(
        &a.book.as_ref().unwrap().doc.pages[2],
        &page_art(a).id,
        false,
    )
}
#[test]
fn studio_fix_rotation_actions() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    for (cmd, angle) in [
        ("Rotate 90 clockwise", 900),
        ("Rotate 90 counterclockwise", 0),
        ("Rotate 90 counterclockwise", -900),
        ("Reset rotation", 0),
    ] {
        context_at(&mut a, 320, 350)?;
        menu_click(&mut a, cmd)?;
        assert_eq!(art_angle(&a), angle);
    }
    context_at(&mut a, 320, 350)?;
    menu_click(&mut a, "Rotate...")?;
    type_in(&mut a, "-12.5")?;
    a.preview_screen(&dir.join("angle.png"))?;
    assert_eq!(art_angle(&a), 0);
    studio_press(&mut a, 752, 536)?;
    assert_eq!(art_angle(&a), -125);
    context_at(&mut a, 320, 350)?;
    menu_click(&mut a, "Rotate...")?;
    type_in(&mut a, "14")?;
    key(&mut a, N::Escape)?;
    assert_eq!(art_angle(&a), -125);
    shortcut(&mut a, "z")?;
    assert_eq!(art_angle(&a), 0);
    Ok(())
}
#[test]
fn studio_fix_move_locks() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    context_at(&mut a, 320, 350)?;
    menu_click(&mut a, "Move horizontally    G X")?;
    let old = page_art(&a).rect;
    let (x, y) = a.pointer.unwrap();
    move_pointer(&mut a, (x + 12, y + 17))?;
    key(&mut a, N::Enter)?;
    let horizontal = page_art(&a).rect;
    assert_eq!(horizontal[1], old[1]);
    assert!(horizontal[0] > old[0]);
    type_in(&mut a, "g")?;
    move_pointer(&mut a, (x + 24, y + 34))?;
    type_in(&mut a, "y")?;
    key(&mut a, N::Enter)?;
    let vertical = page_art(&a).rect;
    assert_eq!(vertical[0], horizontal[0]);
    assert!(vertical[1] > old[1]);
    type_in(&mut a, "g")?;
    move_pointer(&mut a, (x, y))?;
    key(&mut a, N::Escape)?;
    assert_eq!(page_art(&a).rect, vertical);
    Ok(())
}
fn divider_drag(a: &mut App, i: usize, dy: i64) -> R<()> {
    let (x, y, _) = a.editor.divider(a.view, i)?;
    move_pointer(a, (x, y))?;
    hold(a, true)?;
    assert!(a.editor.tools.adjusting());
    move_pointer(a, (x, y + dy))?;
    hold(a, false)
}
#[test]
fn studio_fix_menu_spacing() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    context_at(&mut a, 159, 552)?;
    a.preview_screen(&dir.join("type-menu.png"))?;
    menu_click(&mut a, "Line gap and height")?;
    assert_eq!(a.editor.tools.mode, Mode::Gap);
    a.preview_screen(&dir.join("gap.png"))?;
    let base = a.editor.divider(a.view, 1)?.2;
    divider_drag(&mut a, 0, 6)?;
    let gap = a.editor.divider(a.view, 0)?.2;
    assert!(gap > base);
    assert_eq!(a.editor.divider(a.view, 1)?.2, base);
    context_at(&mut a, 159, 552)?;
    menu_click(&mut a, "Paragraph leading")?;
    assert_eq!(a.editor.tools.mode, Mode::Paragraph);
    divider_drag(&mut a, 1, 3)?;
    let lead = a.editor.divider(a.view, 1)?.2;
    assert!(lead > base && lead < gap);
    assert_eq!(a.editor.divider(a.view, 0)?.2, lead);
    shortcut(&mut a, "z")?;
    assert_eq!(a.editor.divider(a.view, 0)?.2, gap);
    Ok(())
}

#[test]
fn dual_line_height_and_gap() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let file = dir.join("height.v11");
    context_at(&mut a, 159, 552)?;
    menu_click(&mut a, "Line gap and height")?;
    let initial = full_page(&a, 2)?;
    let stops = a.editor.first_stops()?;
    let top = a.editor.line_handle(a.view, 0)?;
    let bottom = a.editor.line_handle(a.view, 1)?;
    let original = bytes(&mut a)?;
    move_pointer(&mut a, bottom)?;
    hold(&mut a, true)?;
    assert!(a.editor.tools.adjusting());
    move_pointer(&mut a, (bottom.0, bottom.1 + 8))?;
    a.preview_screen(&dir.join("preview.png"))?;
    hold(&mut a, false)?;
    let stretched = full_page(&a, 2)?;
    assert!(initial != stretched);
    assert_eq!(a.editor.first_stops()?, stops);
    assert_eq!(a.editor.line_handle(a.view, 0)?, top);
    assert!(a.editor.line_handle(a.view, 1)?.1 > bottom.1 + 5);
    let tall = current(&mut a)?.paragraphs[0].clone();
    assert!(tall.heights[0].1 > 100);
    assert!(tall.advance.is_empty());
    a.preview_screen(&dir.join("stretch.png"))?;
    shortcut(&mut a, "z")?;
    assert!(bytes(&mut a)? == original);
    shortcut(&mut a, "y")?;
    assert!(full_page(&a, 2)? == stretched);
    let lower = a.editor.line_handle(a.view, 1)?;
    move_pointer(&mut a, lower)?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (lower.0, bottom.1 - 4))?;
    hold(&mut a, false)?;
    assert!(current(&mut a)?.paragraphs[0].heights[0].1 < 100);
    assert_eq!(a.editor.first_stops()?, stops);
    shortcut(&mut a, "z")?;
    let second = a.editor.line_handle(a.view, 2)?;
    move_pointer(&mut a, second)?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (second.0, second.1 + 4))?;
    hold(&mut a, false)?;
    let both = current(&mut a)?.paragraphs[0].clone();
    assert_eq!(tall.heights, both.heights);
    assert_eq!(both.advance.len(), 1);
    let after = full_page(&a, 2)?;
    assert!(after != stretched);
    a.preview_screen(&dir.join("both.png"))?;
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    b.go(&mut e, 2)?;
    let mut a = issue(&cap)?;
    a.book = Some(b);
    a.editor = e;
    assert!(full_page(&a, 2)? == after);
    Ok(())
}

#[test]
fn dual_line_rotated() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    context_at(&mut a, 320, 650)?;
    menu_click(&mut a, "Rotate...")?;
    type_in(&mut a, "5")?;
    key(&mut a, N::Enter)?;
    context_at(&mut a, 320, 650)?;
    menu_click(&mut a, "Line gap and height")?;
    let b = a.book.as_ref().unwrap();
    let (x, y) = a.editor.line_handle(a.view, 1)?;
    let start = b.guide_point(a.view, (x, y), false);
    assert_ne!(start, (x, y));
    let end = b.guide_point(a.view, (x, y + 6), false);
    move_pointer(&mut a, start)?;
    hold(&mut a, true)?;
    assert!(a.editor.tools.adjusting());
    move_pointer(&mut a, end)?;
    hold(&mut a, false)?;
    assert!(current(&mut a)?.paragraphs[0].heights[0].1 > 100);
    a.preview_screen(&dir.join("rotated.png"))?;
    Ok(())
}

fn scroll_by(a: &mut App, dy: f64) -> R<()> {
    a.input(Event::MouseWheel {
        device_id: winit::event::DeviceId::dummy(),
        delta: MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition::new(0., dy)),
        phase: winit::event::TouchPhase::Moved,
    })
}
#[test]
fn continuous_scroll_turn_and_edit() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let start = a.view.offset;
    let pitch = a.view.sheet_height() + 36;
    move_pointer(&mut a, (620, 380))?;
    let before = bytes(&mut a)?;
    let initial = workspace_pixels(&a)?;
    scroll_by(&mut a, -340.)?;
    a.capture_screen(&dir.join("between.png"), a.view)?;
    let point = a.view.screen(135, 285);
    let p = (point.0, point.1 + pitch);
    assert!((240..740).contains(&p.1));
    scroll_by(&mut a, -240.)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 3);
    assert_eq!(a.book.as_ref().unwrap().page, 2);
    assert!(!a.book.as_ref().unwrap().dirty);
    scroll_by(&mut a, 580.)?;
    assert_eq!(a.view.offset, start);
    assert!(bytes(&mut a)? == before);
    assert!(initial == workspace_pixels(&a)?);
    scroll_by(&mut a, -580.)?;
    studio_press(&mut a, p.0, p.1 - 240 + i64::from(bar::MAGAZINE_HEIGHT))?;
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    assert_eq!(a.view.offset.1, start.1 + pitch - 580);
    type_in(&mut a, "Z")?;
    assert!(bytes(&mut a)? != before);
    shortcut(&mut a, "z")?;
    assert!(bytes(&mut a)? == before);
    Ok(())
}
#[test]
fn continuous_scroll_extremes_and_zoom() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let old = a.view.offset;
    move_pointer(&mut a, (640, 350))?;
    scroll_by(&mut a, -1e9)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 7);
    let last = a.view.offset;
    scroll_by(&mut a, -100.)?;
    assert_eq!(a.view.offset, last);
    a.capture_screen(&dir.join("last.png"), a.view)?;
    a.mods = ModifiersState::CONTROL;
    scroll_by(&mut a, 36.)?;
    assert_eq!(a.view.scale, 93);
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 7);
    a.mods = ModifiersState::empty();
    scroll_by(&mut a, 1e9)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 0);
    key(&mut a, N::PageDown)?;
    assert_eq!(a.book.as_ref().unwrap().page, 1);
    assert_eq!(a.view.offset.1, 0);
    a.fit_page()?;
    assert_eq!(a.view.offset, old);
    scroll_by(&mut a, -0.5)?;
    scroll_by(&mut a, -0.5)?;
    assert_eq!(a.view.offset.1, old.1 - 1);
    Ok(())
}

#[test]
fn continuous_scroll_sweep() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(0)?;
    move_pointer(&mut a, (640, 360))?;
    let pitch = a.view.sheet_height() + 36;
    let first = workspace_pixels(&a)?;
    let start = Instant::now();
    for i in 1..=7 {
        scroll_by(&mut a, -(pitch as f64) / 2.)?;
        let pixels = workspace_pixels(&a)?;
        assert!(pixels != first);
        scroll_by(&mut a, -(pitch as f64) / 2.)?;
        assert_eq!(a.book.as_ref().unwrap().visible_page(), i);
        let _ = workspace_pixels(&a)?;
    }
    println!("14 magazine views in {:?}", start.elapsed());
    scroll_by(&mut a, 7. * pitch as f64)?;
    assert!(first == workspace_pixels(&a)?);
    assert!(!a.book.as_ref().unwrap().dirty);
    a.input(Event::MouseWheel {
        device_id: winit::event::DeviceId::dummy(),
        delta: MouseScrollDelta::LineDelta(0., -1.),
        phase: winit::event::TouchPhase::Moved,
    })?;
    assert_eq!(a.view.offset.1, View::portrait(a.view.size).offset.1 - 36);
    scroll_by(&mut a, -(pitch as f64))?;
    a.mods = ModifiersState::SHIFT;
    let old = a.view.offset.1;
    scroll_by(&mut a, -75.)?;
    assert_eq!(a.view.offset.1, old);
    a.mods = ModifiersState::empty();
    a.canvas_resize((1360, 810));
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 1);
    a.fit_page()?;
    assert_eq!(a.book.as_ref().unwrap().page, 1);
    Ok(())
}

#[test]
fn continuous_scroll_preserves_selection_and_scopes_menu() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "a")?;
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    let saved = workspace_pixels(&a)?;
    let pitch = a.view.sheet_height() + 36;
    scroll_by(&mut a, pitch as f64)?;
    assert!(!a.editor.collapsed());
    scroll_by(&mut a, -(pitch as f64))?;
    assert!(workspace_pixels(&a)? == saved);
    scroll_by(&mut a, pitch as f64)?;
    let at = a.view.screen(160, 552);
    move_pointer(&mut a, (at.0, at.1 - pitch))?;
    a.input(Event::MouseInput {
        device_id: winit::event::DeviceId::dummy(),
        button: MouseButton::Right,
        state: winit::event::ElementState::Pressed,
    })?;
    assert_eq!(a.book.as_ref().unwrap().page, 2);
    menu_click(&mut a, "Line gap and height")?;
    assert_eq!(a.editor.tools.mode, Mode::Gap);
    Ok(())
}

fn dock_drag(a: &mut App, from: (i64, i64), to: (i64, i64)) -> R<()> {
    move_pointer(a, from)?;
    hold(a, true)?;
    move_pointer(a, to)?;
    hold(a, false)
}
#[test]
fn dock_workspace_rearrange_and_persist() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let prefs = dir.join("workspace.json");
    a.book.as_mut().unwrap().docks.load(prefs.clone())?;
    let initial = bytes(&mut a)?;
    a.preview_screen(&dir.join("general.png"))?;
    let start = workspace_pixels(&a)?;
    dock_drag(&mut a, (103, 18), (518, 185))?;
    assert!(prefs.exists());
    a.preview_screen(&dir.join("float.png"))?;
    let float = workspace_pixels(&a)?;
    assert!(start != float);
    let mut b = issue(&cap)?;
    b.book.as_mut().unwrap().docks.load(prefs.clone())?;
    assert!(float == workspace_pixels(&b)?);
    a.execute(workspace::Do::Lock)?;
    dock_drag(&mut a, (518, 185), (625, 698))?;
    b.execute(workspace::Do::Lock)?;
    b.bar.report.clear();
    assert!(workspace_pixels(&a)? == workspace_pixels(&b)?);
    a.execute(workspace::Do::Lock)?;
    dock_drag(&mut a, (518, 185), (625, 698))?;
    a.capture_screen(&dir.join("bottom.png"), a.view)?;
    let bottom = workspace_pixels(&a)?;
    assert!(bottom != float);
    a.execute(workspace::Do::SaveLayout)?;
    a.execute(workspace::Do::Preset(0))?;
    a.execute(workspace::Do::Reset)?;
    a.bar.report.clear();
    assert!(start == workspace_pixels(&a)?);
    a.execute(workspace::Do::Preset(5))?;
    assert!(workspace_pixels(&a)? != start);
    assert!(bytes(&mut a)? == initial);
    assert!(!a.book.as_ref().unwrap().dirty);
    Ok(())
}
#[test]
fn dock_search_and_typing() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let before = bytes(&mut a)?;
    shortcut(&mut a, "k")?;
    type_in(&mut a, "workspace")?;
    a.preview_screen(&dir.join("palette.png"))?;
    key(&mut a, N::Escape)?;
    assert!(before == bytes(&mut a)?);
    key(&mut a, N::F3)?;
    type_in(&mut a, "workspace design")?;
    key(&mut a, N::Enter)?;
    assert_eq!(a.book.as_ref().unwrap().docks.active(), 2);
    a.preview_screen(&dir.join("design.png"))?;
    shortcut(&mut a, "k")?;
    type_in(&mut a, "line gap")?;
    key(&mut a, N::Enter)?;
    assert_eq!(a.editor.tools.mode, Mode::Gap);
    a.set_mode(Mode::Text);
    type_in(&mut a, "w")?;
    assert!(before != bytes(&mut a)?);
    shortcut(&mut a, "z")?;
    assert!(before == bytes(&mut a)?);
    a.enter_select();
    type_in(&mut a, "w")?;
    assert_eq!(a.bar.proof, Some(2));
    type_in(&mut a, "w")?;
    assert_eq!(a.bar.proof, None);
    key(&mut a, N::Tab)?;
    assert!(a.book.as_ref().unwrap().panels_hidden);
    key(&mut a, N::Tab)?;
    assert!(!a.book.as_ref().unwrap().panels_hidden);
    Ok(())
}

#[test]
fn dock_tabs_search_and_commands_share_one_document() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let original = bytes(&mut a)?;
    for n in 0..6 {
        a.execute(workspace::Do::Preset(n))?;
        a.capture_screen(&dir.join(format!("layout-{n}.png")), a.view)?;
        a.view = View::portrait((1090, 432));
        workspace_pixels(&a)?;
        a.view = View::portrait((1280, 740));
    }
    a.execute(workspace::Do::Preset(0))?;
    studio_press(&mut a, 1212, 136)?;
    studio_press(&mut a, 1100, 213)?;
    assert_eq!(a.editor.tools.mode, Mode::Gap);
    a.set_mode(Mode::Text);
    dock_drag(&mut a, (1212, 12), (94, 15))?;
    a.preview_screen(&dir.join("moved-type.png"))?;
    studio_press(&mut a, 120, 213)?;
    assert_eq!(a.editor.tools.mode, Mode::Gap);
    a.set_mode(Mode::Text);
    studio_press(&mut a, 120, 142)?;
    studio_press(&mut a, 120, 142)?;
    a.preview_screen(&dir.join("expanded.png"))?;
    assert!(bytes(&mut a)? == original);
    studio_press(&mut a, 240, 18)?;
    type_in(&mut a, "indent first")?;
    studio_press(&mut a, 545, 140)?;
    assert!(bytes(&mut a)? != original);
    shortcut(&mut a, "z")?;
    assert!(bytes(&mut a)? == original);
    key(&mut a, N::F3)?;
    type_in(&mut a, "workspace preflight")?;
    key(&mut a, N::Enter)?;
    assert_eq!(a.book.as_ref().unwrap().docks.active(), 4);
    let old = a.view.offset;
    move_pointer(&mut a, (570, 670))?;
    scroll_by(&mut a, -45.)?;
    assert_eq!(a.view.offset, old);
    move_pointer(&mut a, (538, 225))?;
    scroll_by(&mut a, -208.)?;
    scroll_by(&mut a, -1e6)?;
    let book = a.book.as_ref().unwrap();
    assert_eq!(book.visible_page(), 7);
    let last_bottom = a.view.offset.1 + 5 * (a.view.sheet_height() + 36) + a.view.sheet_height();
    assert!(last_bottom <= i64::from(book.canvas_height(a.view)));
    a.capture_screen(&dir.join("preflight-proof.png"), a.view)?;
    a.capture_screen(&dir.join("last-page.png"), a.view)?;
    assert_ne!(a.view.offset, old);
    Ok(())
}

#[test]
fn facing_spreads_switch_scroll_and_edit() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let before = full_page(&a, 2)?;
    studio_press(&mut a, 527, 883)?;
    assert!(a.book.as_ref().unwrap().facing);
    assert_eq!(a.book.as_ref().unwrap().folio(), "2 - 3");
    assert_eq!(a.view.offset.0, 640);
    a.execute(workspace::Do::Preview)?;
    a.capture_screen(&dir.join("proof.png"), a.view)?;
    key(&mut a, N::ArrowRight)?;
    assert_eq!(a.bar.proof, Some(3));
    key(&mut a, N::ArrowLeft)?;
    assert_eq!(a.bar.proof, Some(1));
    key(&mut a, N::Escape)?;
    assert_eq!(a.book.as_ref().unwrap().page, 2);
    a.capture_screen(&dir.join("spread.png"), a.view)?;
    let width = a.view.screen(640, 0).0 - a.view.offset.0;
    let point = a.view.screen(130, 115);
    studio_press(
        &mut a,
        point.0 - width,
        point.1 + i64::from(bar::MAGAZINE_HEIGHT),
    )?;
    assert_eq!(a.book.as_ref().unwrap().page, 1);
    assert_eq!(a.view.screen(640, 0).0, 640);
    let point = a.view.screen(150, 554);
    studio_press(
        &mut a,
        point.0 + width,
        point.1 + i64::from(bar::MAGAZINE_HEIGHT),
    )?;
    assert_eq!(a.book.as_ref().unwrap().page, 2);
    assert_eq!(a.view.offset.0, 640);
    assert!(!a.book.as_ref().unwrap().dirty);
    type_in(&mut a, "Q")?;
    assert!(before != full_page(&a, 2)?);
    shortcut(&mut a, "z")?;
    assert!(before == full_page(&a, 2)?);
    key(&mut a, N::PageDown)?;
    assert_eq!(a.book.as_ref().unwrap().folio(), "4 - 5");
    let pitch = a.view.sheet_height() + 36;
    scroll_by(&mut a, -(pitch as f64))?;
    assert_eq!(a.book.as_ref().unwrap().folio(), "6 - 7");
    a.capture_screen(&dir.join("six-seven.png"), a.view)?;
    scroll_by(&mut a, -1e6)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 7);
    a.capture_screen(&dir.join("back.png"), a.view)?;
    scroll_by(&mut a, 1e6)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 0);
    a.capture_screen(&dir.join("cover.png"), a.view)?;
    studio_press(&mut a, 527, 883)?;
    assert!(!a.book.as_ref().unwrap().facing);
    assert_eq!(a.book.as_ref().unwrap().page, 0);
    Ok(())
}

#[test]
fn facing_spreads_zoom_pan_resize_and_docks() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "k")?;
    type_in(&mut a, "facing")?;
    key(&mut a, N::Enter)?;
    assert!(a.book.as_ref().unwrap().facing);
    let initial = workspace_pixels(&a)?;
    let page = a.view.screen(164, 165);
    let p = (page.0 - (a.view.screen(640, 0).0 - a.view.offset.0), page.1);
    move_pointer(&mut a, p)?;
    a.mods = ModifiersState::CONTROL;
    scroll_by(&mut a, 108.)?;
    a.mods = ModifiersState::empty();
    assert!(a.view.scale > 70);
    assert!(a.on_sheet(p));
    let x = a.view.offset.0;
    a.canvas_pan((-55, 0));
    assert_eq!(a.view.offset.0, x - 55);
    a.fit_page()?;
    assert!(workspace_pixels(&a)? == initial);
    a.execute(workspace::Do::Preset(1))?;
    a.canvas_resize((1090, 432));
    assert!(workspace_pixels(&a)?.len() > 1000);
    a.canvas_resize((1280, 740));
    a.visit(1)?;
    assert_eq!(a.view.screen(640, 0).0, 640);
    let before = full_page(&a, 1)?;
    let p = a.view.screen(110, 115);
    studio_press(&mut a, p.0, p.1 + i64::from(bar::MAGAZINE_HEIGHT))?;
    type_in(&mut a, "A")?;
    assert!(full_page(&a, 1)? != before);
    shortcut(&mut a, "z")?;
    assert!(full_page(&a, 1)? == before);
    Ok(())
}

#[test]
fn nav_click_spread_and_outline() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let before = bytes(&mut a)?;
    a.execute(workspace::Do::Spreads)?;
    a.execute(workspace::Do::Preview)?;
    let (v, _, _) = a
        .book
        .as_ref()
        .unwrap()
        .proof_origin(View::portrait((1280, 824)), 2);
    let (x, y) = v.screen(200, 530);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(4));
    let (x, y) = v.screen(640 + 405, 803);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(1));
    key(&mut a, N::Escape)?;
    assert_eq!(bytes(&mut a)?, before);
    let (x, y) = a.book.as_ref().unwrap().shift(a.view, 1).screen(199, 609);
    a.mods = ModifiersState::CONTROL;
    studio_press(&mut a, x, y + i64::from(bar::MAGAZINE_HEIGHT))?;
    a.mods = ModifiersState::empty();
    assert_eq!(a.book.as_ref().unwrap().active, 36);
    shortcut(&mut a, "k")?;
    type_in(&mut a, "outline")?;
    a.capture_screen(&dir.join("outline.png"), a.view)?;
    key(&mut a, N::ArrowDown)?;
    key(&mut a, N::Enter)?;
    assert_eq!(a.book.as_ref().unwrap().active, 23);
    assert!(!a.book.as_ref().unwrap().dirty);
    Ok(())
}

#[test]
fn nav_live_rename_reopen_and_override() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.jump_heading(23)?;
    shortcut(&mut a, "a")?;
    type_in(&mut a, "Café")?;
    let check = |a: &App| {
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.value(&b.doc.stories[10]).as_deref(), Some("Café"));
        assert!(b.value(&b.doc.stories[27]).unwrap().ends_with("CAFÉ"));
    };
    check(&a);
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert!(b.value(&b.doc.stories[10]).is_none());
    shortcut(&mut a, "y")?;
    check(&a);
    a.execute(workspace::Do::Spreads)?;
    a.execute(workspace::Do::Preview)?;
    a.capture_screen(&dir.join("live.png"), a.view)?;
    key(&mut a, N::Escape)?;
    let b = a.book.as_mut().unwrap();
    let export = b.export_pages(&a.editor, &dir)?;
    let path = dir.join("live.verity");
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, e) = Book::load(&cap, Some(path))?;
    let again = b.export_pages(&e, &dir)?;
    for name in ["page-02.png", "page-03.png", "page-04.png"] {
        assert!(ok(fs::read(export.join(name)))? == ok(fs::read(again.join(name)))?);
    }
    assert_eq!(b.doc.stories[10].paragraphs[0].text, "The last light");
    b.doc.stories[10].paragraphs[0].text = "Custom".into();
    assert_eq!(b.value(&b.doc.stories[10]), None);
    b.doc.stories[23].frames[0].page = 6;
    assert_eq!(b.value(&b.doc.stories[9]).as_deref(), Some("07"));
    b.doc.stories[22].frames[0].page = 5;
    assert!(b.value(&b.doc.stories[22]).unwrap().ends_with("06"));
    b.doc.stories.remove(23);
    assert!(b.value(&b.doc.stories[9]).is_none());
    Ok(())
}

#[test]
fn nav_default_labels_and_overset() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    assert!(b.doc.stories.iter().all(|t| b.value(t).is_none()));
    b.doc.stories[23].paragraphs[0].text = "The long way back ".repeat(10);
    assert!(
        matches!(b.field(10),Err(ref err) if err.contains("Overset")),
        "Overset must block publication"
    );
    Ok(())
}

fn field_menu(a: &mut App, query: &str) -> R<()> {
    studio_press(a, 602, 882)?;
    assert!(a.book.as_ref().unwrap().docks.palette.is_some());
    type_in(a, query)?;
    key(a, N::Enter)?;
    assert!(a.book.as_ref().unwrap().docks.palette.is_none());
    Ok(())
}
#[test]
fn author_fields_roundtrip() -> R<()> {
    use fields::Role;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.visit(5)?;
    a.jump_heading(37)?;
    studio_press(&mut a, 602, 882)?;
    a.capture_screen(&dir.join("fields.png"), a.view)?;
    studio_press(&mut a, 533, 175)?;
    let b = a.book.as_ref().unwrap();
    assert!(matches!(b.role(&b.doc.stories[37]), Some(Role::Heading(2))));
    shortcut(&mut a, "z")?;
    assert!(a.book.as_ref().unwrap().doc.pages[5].fields.is_empty());
    shortcut(&mut a, "y")?;
    a.visit(7)?;
    a.execute(workspace::Do::AddText)?;
    a.tool(Tool::Set(Format::Color(11)))?;
    let toc = a.book.as_ref().unwrap().active;
    field_menu(&mut a, "contents")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.headings(3), vec![23, 32, 36, 37, 45]);
    assert!(matches!(
        b.role(&b.doc.stories[toc]),
        Some(Role::Contents(3))
    ));
    for (i, n) in [(0, "42"), (1, "582"), (2, "205")] {
        a.choose_field(i);
        type_in(&mut a, n)?;
        key(&mut a, N::Enter)?;
    }
    a.capture_screen(&dir.join("contents.png"), a.view)?;
    a.execute(workspace::Do::Preview)?;
    let (x, y) = View::portrait((1280, 824)).screen(76, 662);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(5));
    key(&mut a, N::Escape)?;
    a.jump_heading(11)?;
    studio_press(&mut a, 602, 882)?;
    studio_press(&mut a, 530, 386)?;
    a.capture_screen(&dir.join("target.png"), a.view)?;
    type_in(&mut a, "sea glass")?;
    key(&mut a, N::Enter)?;
    a.execute(workspace::Do::Preview)?;
    let (x, y) = View::portrait((1280, 824)).screen(154, 480);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(5));
    key(&mut a, N::Escape)?;
    a.jump_heading(21)?;
    field_menu(&mut a, "running latest")?;
    a.jump_heading(22)?;
    field_menu(&mut a, "page number of")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.target(&b.doc.stories[11]), Some(37));
    assert_eq!(b.target(&b.doc.stories[21]), Some(23));
    let file = dir.join("fields.v11");
    b.write(&a.editor, &file)?;
    let first = b.export_pages(&a.editor, &dir)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    let again = b.export_pages(&e, &dir)?;
    for i in 1..=8 {
        let name = format!("page-{i:02}.png");
        assert!(ok(fs::read(first.join(&name)))? == ok(fs::read(again.join(&name)))?);
    }
    assert_eq!(b.doc.stories[toc].paragraphs[0].text, "Type here");
    assert!(matches!(
        b.role(&b.doc.stories[22]),
        Some(Role::Number(true))
    ));
    b.object_history(&mut e, false)?;
    assert!(b.role(&b.doc.stories[22]).is_none());
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    b.object_history(&mut e, true)?;
    assert!(matches!(
        b.role(&b.doc.stories[22]),
        Some(Role::Number(true))
    ));
    Ok(())
}

#[test]
fn author_roles_depth_overflow_and_missing_reference() -> R<()> {
    use fields::{Action, Role};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    assert!(a.assign(Action::Heading(2)).is_err());
    a.jump_heading(37)?;
    a.assign(Action::Heading(3))?;
    a.jump_heading(21)?;
    a.assign(Action::Reference(37, true))?;
    a.jump_heading(22)?;
    a.assign(Action::Number(false))?;
    a.assign(Action::Contents(3))?;
    assert_eq!(a.book.as_ref().unwrap().total(), 9);
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().total(), 8);
    let b = a.book.as_ref().unwrap();
    assert!(matches!(
        b.role(&b.doc.stories[22]),
        Some(Role::Number(false))
    ));
    assert_eq!(b.headings(2), vec![23, 32, 36, 45]);
    assert_eq!(b.headings(3), vec![23, 32, 36, 37, 45]);
    a.jump_heading(37)?;
    shortcut(&mut a, "a")?;
    type_in(&mut a, "Pebbles")?;
    let b = a.book.as_ref().unwrap();
    let t = &b.doc.stories[21];
    assert_eq!(b.resolve(t, b.role(t).unwrap())?, vec!["Pebbles"]);
    a.assign(Action::Plain)?;
    let b = a.book.as_ref().unwrap();
    assert!(b.field(21).is_err());
    let dir = transform_dir()?;
    assert!(b.export_pages(&a.editor, &dir).is_err());
    assert!(ok(fs::read_dir(&dir))?.next().is_none());
    shortcut(&mut a, "z")?;
    assert!(a.book.as_ref().unwrap().field(21)?.is_some());
    a.jump_heading(22)?;
    a.assign(Action::Default)?;
    assert!(a.book.as_ref().unwrap().doc.pages[2].fields.len() == 1);
    Ok(())
}

#[test]
fn threads_heading_inline_origin_and_restart() -> R<()> {
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.editor.place_test_caret(3, 0)?;
    a.book.as_mut().unwrap().follow(&mut a.editor)?;
    field_menu(&mut a, "paragraph heading 2")?;
    let dest = Dest(26, Some(3));
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.location(dest).0, 3);
    assert!(b.entries(2).contains(&(dest, 2)));
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    field_menu(&mut a, "inline we find")?;
    let check = |a: &App, offset| {
        let b = a.book.as_ref().unwrap();
        assert!(b.inline_at(&b.doc.stories[11], (0, offset)) == Some(dest));
    };
    check(&a, 2);
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert!(b.inline_at(&b.doc.stories[11], (0, 2)).is_none());
    shortcut(&mut a, "y")?;
    check(&a, 2);
    a.editor.place_test_caret(0, 0)?;
    type_in(&mut a, "é ")?;
    check(&a, 5);
    let file = dir.join("linked.v11");
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    a.execute(workspace::Do::Preview)?;
    a.capture_screen(&dir.join("inline.png"), a.view)?;
    let (x, y) = View::portrait((1280, 824)).screen(184, 477);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(3));
    key(&mut a, N::Escape)?;
    a.jump_dest(dest)?;
    assert_eq!(a.editor.cursor_source(), (3, 0));
    drop(a);
    let (b, _e) = Book::load(&cap, Some(file))?;
    assert!(b.inline_at(&b.doc.stories[11], (0, 5)) == Some(dest));
    assert_eq!(b.location(dest).0, 3);
    Ok(())
}
#[test]
fn threads_contents_continues_and_refills() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.jump_heading(10)?;
    field_menu(&mut a, "start flowing")?;
    assert_eq!(a.book.as_ref().unwrap().total(), 9);
    a.visit(3)?;
    a.execute(workspace::Do::AddText)?;
    let next = a.book.as_ref().unwrap().active;
    field_menu(&mut a, "continue contents")?;
    assert_eq!(a.book.as_ref().unwrap().total(), 8);
    let b = a.book.as_ref().unwrap();
    let (_, first) = b.partition(&b.doc.stories[10])?;
    let (_, second) = b.partition(&b.doc.stories[next])?;
    assert_eq!(first.len(), 2);
    assert_eq!(second.len(), 2);
    assert!(
        first
            .iter()
            .chain(&second)
            .copied()
            .eq(b.entries(3).into_iter().map(|e| e.0))
    );
    a.execute(workspace::Do::Preview)?;
    let (x, y) = View::portrait((1280, 824)).screen(125, 316);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(5));
    key(&mut a, N::Escape)?;
    a.jump_heading(10)?;
    a.enter_select();
    number(&mut a, 3, "40")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.partition(&b.doc.stories[next])?.1.len(), 3);
    let path = dir.join("chain.v11");
    b.write(&a.editor, &path)?;
    drop(a);
    let (b, _e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.partition(&b.doc.stories[next])?.1.len(), 3);
    Ok(())
}

#[test]
fn threads_reflow_updates_reference_and_undo() -> R<()> {
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let d = Dest(26, Some(2));
    a.editor.place_test_caret(2, 0)?;
    a.mark_paragraph(2)?;
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(d)?;
    let verify = |a: &App, num: usize| -> R<()> {
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.location(d).0 + 1, num);
        let mut t = b.doc.stories[11].clone();
        b.field(11)?.unwrap().snapshot(&mut t)?;
        assert!(t.paragraphs[0].text.starts_with(&format!("See page {num}")));
        Ok(())
    };
    verify(&a, 3)?;
    a.jump_dest(d)?;
    a.enter_select();
    number(&mut a, 3, "192")?;
    verify(&a, 4)?;
    shortcut(&mut a, "z")?;
    verify(&a, 3)?;
    shortcut(&mut a, "y")?;
    verify(&a, 4)?;
    a.jump_dest(d)?;
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    assert_eq!(a.editor.cursor_source(), (2, 0));
    Ok(())
}
#[test]
fn threads_inline_in_linked_story_survives_split() -> R<()> {
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let d = Dest(32, None);
    a.editor.place_test_caret(0, 12)?;
    a.insert_link(d)?;
    let linked = |a: &App, j, byte| {
        let b = a.book.as_ref().unwrap();
        b.inline_at(&b.doc.stories[26], (j, byte)) == Some(d)
    };
    assert!(linked(&a, 0, 13));
    a.editor.place_test_caret(0, 12)?;
    key(&mut a, N::Enter)?;
    assert!(linked(&a, 1, 1));
    key(&mut a, N::Backspace)?;
    assert!(linked(&a, 0, 13));
    a.editor.place_test_caret(0, 12)?;
    type_in(&mut a, "See page 5")?;
    assert!(!linked(&a, 0, 13));
    assert!(linked(&a, 0, 23));
    key(&mut a, N::Delete)?;
    assert!(!linked(&a, 0, 23));
    shortcut(&mut a, "z")?;
    assert!(linked(&a, 0, 23));
    Ok(())
}

#[test]
fn threads_compact_workspace_and_blank_continuation() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.view = View::portrait((1280, 764));
    a.capture_screen(&dir.join("compact.png"), a.view)?;
    a.jump_heading(23)?;
    a.assign(fields::Action::Start(3))?;
    a.visit(3)?;
    a.execute(workspace::Do::AddText)?;
    let next = a.book.as_ref().unwrap().active;
    a.assign(fields::Action::Continue(23))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.partition(&b.doc.stories[next])?.1.is_empty());
    assert!(b.field(next)?.is_some());
    Ok(())
}

#[test]
fn overflow_live_typing_matches_resolved_page() -> R<()> {
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let d = Dest(26, Some(2));
    a.editor.place_test_caret(2, 0)?;
    a.mark_paragraph(2)?;
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(d)?;
    a.jump_dest(d)?;
    a.enter_select();
    number(&mut a, 3, "192")?;
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    type_in(&mut a, "é ")?;
    let b = a.book.as_ref().unwrap();
    let ed = b.live_inline(11, &a.editor)?.unwrap();
    assert_eq!(ed.cursor_source(), a.editor.cursor_source());
    let mut t = b.doc.stories[11].clone();
    ed.snapshot(&mut t)?;
    assert!(t.paragraphs[0].text.starts_with("é See page 4"));
    let v = View::portrait((1280, 824));
    let mut actual = vec![0; 1280 * 824];
    b.paint(&a.editor, (v, &mut actual), (true, false))?;
    let mut expected = actual.clone();
    paint_page(b, &a.editor, (v, &mut expected), (1, None, true))?;
    assert!(actual == expected);
    a.capture_screen(&dir.join("live.png"), a.view)?;
    shortcut(&mut a, "z")?;
    assert_eq!(a.editor.cursor_source(), (0, 0));
    shortcut(&mut a, "y")?;
    assert_eq!(a.editor.cursor_source(), (0, 3));
    Ok(())
}

#[test]
fn overflow_automatic_pages_and_navigation() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.jump_heading(10)?;
    field_menu(&mut a, "contents frame")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.total(), 9);
    assert_eq!(continued(b, 8)?[0].0, 36);
    a.visit(8)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 8);
    a.capture_screen(&dir.join("continuation.png"), a.view)?;
    let before = bytes(&mut a)?;
    a.editor.select_all()?;
    type_in(&mut a, "Edited")?;
    assert!(before != bytes(&mut a)?);
    shortcut(&mut a, "z")?;
    a.execute(workspace::Do::Spreads)?;
    workspace_pixels(&a)?;
    a.execute(workspace::Do::Spreads)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 8);
    a.execute(workspace::Do::Preview)?;
    let (x, y) = View::portrait((1280, 824)).screen(88, 110);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(5));
    key(&mut a, N::Escape)?;
    a.jump_heading(10)?;
    a.enter_select();
    assert_eq!(a.book.as_ref().unwrap().active, 10);
    assert_eq!(a.book.as_ref().unwrap().page, 1);
    number(&mut a, 3, "145")?;
    assert_eq!(a.book.as_ref().unwrap().total(), 8);
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().total(), 9);
    let path = dir.join("auto.v11");
    let b = a.book.as_mut().unwrap();
    b.write(&a.editor, &path)?;
    let folder = b.export_pages(&a.editor, &dir)?;
    assert!(folder.join("page-09.png").is_file());
    drop(a);
    let (b, e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.total(), 9);
    let again = b.export_pages(&e, &dir)?;
    assert!(ok(fs::read(folder.join("page-09.png")))? == ok(fs::read(again.join("page-09.png")))?);
    Ok(())
}

#[test]
fn overflow_wide_commands() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    for width in [1090, 1280, 1440, 1920, 2552] {
        a.view = View::portrait((width, 764));
        a.capture_screen(&dir.join(format!("width-{width}.png")), a.view)?;
    }
    studio_press(&mut a, 1001, 58)?;
    assert!(a.book.as_ref().unwrap().docks.palette.is_some());
    key(&mut a, N::Escape)?;
    let before = a.book.as_ref().unwrap().doc.stories.len();
    studio_press(&mut a, 1001, 106)?;
    assert_eq!(a.book.as_ref().unwrap().doc.stories.len(), before + 1);
    Ok(())
}

#[test]
fn overflow_multiple_generated_frames_preserve_order() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    for i in 0..36 {
        a.execute(workspace::Do::AddText)?;
        type_in(&mut a, &format!("Section {i:02}"))?;
        a.assign(fields::Action::Heading(2))?;
    }
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.total(), 10);
    let ids = b.live.document.pages().collect::<Vec<_>>();
    assert_eq!(ids[2..4], [b.live.slots[8], b.live.slots[9]]);
    let headings = b.entries(3);
    let mut all = b.partition(&b.doc.stories[10])?.1;
    for n in 8..b.total() {
        all.extend(continued(b, n)?)
    }
    assert!(all.iter().copied().eq(headings.into_iter().map(|e| e.0)));
    a.visit(9)?;
    a.execute(workspace::Do::Spreads)?;
    workspace_pixels(&a)?;
    a.jump_heading(10)?;
    a.enter_select();
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().total(), 8);
    shortcut(&mut a, "y")?;
    assert_eq!(a.book.as_ref().unwrap().total(), 10);
    Ok(())
}

fn continued(b: &Book, n: usize) -> R<Vec<threads::Dest>> {
    let t = b
        .doc
        .stories
        .iter()
        .find(|t| t.frames[0].page == n && matches!(b.role(t), Some(fields::Role::Continue(_))))
        .ok_or("Missing continuation")?;
    Ok(b.partition(t)?.1)
}

#[test]
fn front_journal_and_edit_protection() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let file = dir.join("edited.v11");
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(
        b.step_from(1, verity_studio::pages::commands::Step::Next),
        8
    );
    assert_eq!(
        b.step_from(2, verity_studio::pages::commands::Step::Previous),
        8
    );
    b.write(&a.editor, &file)?;
    a.visit(8)?;
    a.editor.select_all()?;
    type_in(&mut a, "More in this issue")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(
        navigation::headline(&b.doc.stories[b.active]),
        "More in this issue"
    );
    b.write(&a.editor, &file)?;
    a.execute(workspace::Do::Spreads)?;
    assert_eq!(a.book.as_ref().unwrap().folio(), "2 - 3");
    a.capture_screen(&dir.join("spread.png"), a.view)?;
    a.execute(workspace::Do::Spreads)?;
    a.jump_heading(10)?;
    a.enter_select();
    number(&mut a, 3, "145")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.total(), 9);
    assert!(continued(b, 8)?.is_empty());
    b.write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    assert_eq!(b.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    b.go(&mut e, 8)?;
    assert_eq!(
        navigation::headline(&b.doc.stories[b.active]),
        "More in this issue"
    );
    Ok(())
}
#[test]
fn front_two_digit_links() -> R<()> {
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(7)?;
    a.execute(workspace::Do::AddText)?;
    type_in(&mut a, "Final section")?;
    let d = Dest(a.book.as_ref().unwrap().active, None);
    a.assign(fields::Action::Heading(2))?;
    a.visit(2)?;
    a.execute(workspace::Do::AddText)?;
    type_in(&mut a, "Read ")?;
    a.insert_link(d)?;
    type_in(&mut a, " then ")?;
    a.insert_link(d)?;
    let i = a.book.as_ref().unwrap().active;
    for j in 0..36 {
        a.execute(workspace::Do::AddText)?;
        type_in(&mut a, &format!("Section {j}"))?;
        a.assign(fields::Action::Heading(2))?;
    }
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.order, [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
    let mut t = b.doc.stories[i].clone();
    b.field(i)?.unwrap().snapshot(&mut t)?;
    assert_eq!(
        navigation::headline(&t),
        "Read See page 10 then See page 10"
    );
    assert_eq!(b.source_byte(&b.doc.stories[i], (0, 33)), Some((0, 31)));
    a.jump_heading(i)?;
    a.editor.place_test_caret(0, 31)?;
    a.insert_link(d)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Plain)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.total(), 8);
    b.field(i)?.unwrap().snapshot(&mut t)?;
    assert_eq!(
        navigation::headline(&t),
        "Read See page 8 then See page 8See page 8"
    );
    Ok(())
}

#[test]
fn front_hidden_reuse_and_folios() -> R<()> {
    use fields::{Action, Role};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let file = transform_dir()?.join("reuse.v11");
    a.jump_heading(11)?;
    a.assign(Action::Reference(23, false))?;
    a.jump_heading(10)?;
    a.assign(Action::Contents(3))?;
    let b = a.book.as_ref().unwrap();
    let id = b.doc.pages[8].id.clone();
    assert_eq!(
        b.resolve(&b.doc.stories[23], &Role::Number(true))?,
        ["Page 4 of 9"]
    );
    assert_eq!(
        b.resolve(
            &b.doc.stories[11],
            &Role::Reference(b.doc.stories[23].id.clone(), false)
        )?,
        ["See page 4"]
    );
    a.assign(Action::Plain)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(
        b.resolve(&b.doc.stories[23], &Role::Number(true))?,
        ["Page 3 of 8"]
    );
    b.write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    assert_eq!(b.total(), 8);
    b.object_history(&mut e, false)?;
    assert_eq!(b.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(b.doc.pages[8].id, id);
    assert_eq!(b.doc.pages.len(), 9);
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    b.object_history(&mut e, true)?;
    assert_eq!(b.order, (0..8).collect::<Vec<_>>());
    Ok(())
}

#[test]
fn pages_dock_real_input_and_restart() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("pages.v11");
    a.book.as_mut().unwrap().write(&a.editor, &path)?;
    a.preview_screen(&dir.join("dock.png"))?;
    dock_drag(&mut a, (82, 56), (82, 56))?;
    assert_eq!(a.book.as_ref().unwrap().order, [0, 1, 2, 8, 3, 4, 5, 6, 7]);
    a.set_mode(Mode::Text);
    type_in(&mut a, "New section")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(
        navigation::headline(&b.doc.stories[b.active]),
        "New section"
    );
    b.write(&a.editor, &path)?;
    dock_drag(&mut a, (133, 56), (133, 56))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.order, [0, 1, 2, 8, 9, 3, 4, 5, 6, 7]);
    assert_eq!(
        navigation::headline(&b.doc.stories[b.active]),
        "New section"
    );
    move_pointer(&mut a, (102, 345))?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (83, 113))?;
    a.preview_screen(&dir.join("drag.png"))?;
    hold(&mut a, false)?;
    assert_eq!(
        a.book.as_ref().unwrap().order,
        [9, 0, 1, 2, 8, 3, 4, 5, 6, 7]
    );
    dock_drag(&mut a, (192, 56), (192, 56))?;
    assert_eq!(a.book.as_ref().unwrap().order, [0, 1, 2, 8, 3, 4, 5, 6, 7]);
    shortcut(&mut a, "z")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.order, [9, 0, 1, 2, 8, 3, 4, 5, 6, 7]);
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.page, 9);
    assert_eq!(b.order, [9, 0, 1, 2, 8, 3, 4, 5, 6, 7]);
    b.object_history(&mut e, true)?;
    assert_eq!(b.order, [0, 1, 2, 8, 3, 4, 5, 6, 7]);
    Ok(())
}
#[test]
fn pages_duplicate_every_sheet() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    for n in 0..8 {
        println!("copy {n}");
        a.visit(n)?;
        a.page_action(pages::Action::Duplicate)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.page, 8 + n);
        assert_eq!(b.order[b.rank(n) + 1], 8 + n);
    }
    let path = dir.join("copies.v11");
    let b = a.book.as_mut().unwrap();
    b.write(&a.editor, &path)?;
    drop(a);
    let (b, e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.total(), 16);
    b.export_pages(&e, &dir)?;
    Ok(())
}

#[test]
fn pages_contents_reorder_delete_undo() -> R<()> {
    use pages::Action::*;
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(Dest(36, None))?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.execute(workspace::Do::Spreads)?;
    a.page_action(Move(5, 2, false))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.order, [0, 1, 8, 5, 2, 3, 4, 6, 7]);
    assert_eq!(b.folio(), "4 - 5");
    assert_eq!(b.entries(3)[0].0.0, 36);
    assert!(b.partition(&b.doc.stories[10])?.0[0].starts_with("04"));
    let mut t = b.doc.stories[11].clone();
    b.field(11)?.unwrap().snapshot(&mut t)?;
    assert!(navigation::headline(&t).starts_with("See page 4"));
    a.capture_screen(&dir.join("reordered.png"), a.view)?;
    a.page_action(Delete)?;
    let b = a.book.as_ref().unwrap();
    assert!(!b.order.contains(&5));
    assert!(b.field(11).is_err());
    assert!(!b.entries(3).iter().any(|(d, _)| d.0 == 36));
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().order, [0, 1, 8, 5, 2, 3, 4, 6, 7]);
    shortcut(&mut a, "y")?;
    assert!(!a.book.as_ref().unwrap().order.contains(&5));
    shortcut(&mut a, "z")?;
    a.page_action(Move(1, 7, true))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.order.ends_with(&[1, 8]));
    assert_eq!(b.number(5), 2);
    b.field(11)?.unwrap().snapshot(&mut t)?;
    assert!(navigation::headline(&t).starts_with("See page 2"));
    a.visit(1)?;
    a.page_action(Delete)?;
    assert_eq!(a.book.as_ref().unwrap().total(), 7);
    Ok(())
}
#[test]
fn pages_delete_to_one_and_restore() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("one.v11");
    for i in 0..7 {
        a.visit(i)?;
        a.page_action(pages::Action::Delete)?;
    }
    assert!(a.page_action(pages::Action::Delete).is_err());
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.order, [7]);
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.page, 7);
    assert_eq!(b.order, [7]);
    b.export_pages(&e, &dir)?;
    for _ in 0..7 {
        b.object_history(&mut e, false)?;
    }
    assert_eq!(b.order, (0..8).collect::<Vec<_>>());
    Ok(())
}

#[test]
fn pages_spread_drag_cancel_and_insert() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.execute(workspace::Do::Spreads)?;
    let before = bytes(&mut a)?;
    dock_drag(&mut a, (178, 230), (420, 270))?;
    assert!(bytes(&mut a)? == before);
    dock_drag(&mut a, (178, 230), (193, 345))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.order, [0, 1, 3, 4, 2, 5, 6, 7]);
    assert_eq!(b.folio(), "4 - 5");
    a.preview_screen(&dir.join("spreads.png"))?;
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().order, (0..8).collect::<Vec<_>>());
    shortcut(&mut a, "y")?;
    assert_eq!(a.book.as_ref().unwrap().order, [0, 1, 3, 4, 2, 5, 6, 7]);
    Ok(())
}
#[test]
fn pages_automatic_replacement_copy_and_undo() -> R<()> {
    use pages::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.visit(8)?;
    a.page_action(Delete)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.order, [0, 1, 9, 2, 3, 4, 5, 6, 7]);
    assert_eq!(continued(b, 9)?.len(), 2);
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    a.visit(8)?;
    a.page_action(Duplicate)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.total(), 10);
    assert_eq!(b.order[3], 10);
    Ok(())
}

#[test]
fn pages_duplicate_thread_heading_and_inline() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.editor.place_test_caret(0, 0)?;
    a.mark_paragraph(2)?;
    a.jump_heading(26)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(threads::Dest(36, None))?;
    a.page_action(pages::Action::Duplicate)?;
    let b = a.book.as_ref().unwrap();
    let (d, _) = b
        .entries(3)
        .into_iter()
        .find(|(d, _)| d.1 == Some(0) && b.location(*d).0 == 8)
        .ok_or("Missing copied heading")?;
    let t = &b.doc.stories[d.0];
    assert!(b.inline_at(t, (0, 4)) == Some(threads::Dest(36, None)));
    assert_ne!(t.id, b.doc.stories[26].id);
    let original = navigation::headline(&b.doc.stories[26]);
    a.jump_dest(d)?;
    a.set_mode(Mode::Text);
    key(&mut a, N::Delete)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(navigation::headline(&b.doc.stories[26]), original);
    let path = transform_dir()?.join("linked.v11");
    b.write(&a.editor, &path)?;
    drop(a);
    let (b, _) = Book::load(&cap, Some(path))?;
    assert!(
        b.entries(3)
            .iter()
            .any(|(d, _)| d.1 == Some(0) && b.location(*d).0 == 8)
    );
    Ok(())
}

#[test]
fn assets_dock_jump_reuse_fit_caption() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    dock_drag(&mut a, (194, 17), (194, 17))?;
    a.capture_screen(&dir.join("images.png"), a.view)?;
    dock_drag(&mut a, (140, 493), (140, 493))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.placements().len(), 7);
    assert_eq!(b.page, 2);
    assert_eq!(b.selected(), Some(1));
    let orig = b.doc.pages[2].clone();
    let before = workspace_pixels(&a)?;
    dock_drag(&mut a, (133, 301), (133, 301))?;
    assert!(workspace_pixels(&a)? != before);
    a.capture_screen(&dir.join("caption.png"), a.view)?;
    dock_drag(&mut a, (110, 242), (110, 242))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.doc.pages[2].objects[1].fit);
    assert!(b.doc.pages[2] != orig);
    dock_drag(&mut a, (253, 383), (253, 383))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.placements().len(), 8);
    let new = &b.doc.pages[2].objects[b.selected().unwrap()];
    assert_eq!(new.asset, b.doc.pages[0].objects[0].asset);
    assert_ne!(new.id, b.doc.pages[0].objects[0].id);
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().placements().len(), 7);
    Ok(())
}
#[test]
fn assets_metadata_resolution_history() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let file = dir.join("assets.v11");
    a.asset_action(assets::Action::Jump(2, 1))?;
    let b = a.book.as_mut().unwrap();
    let original = b.doc.pages[2].clone();
    let cover = b.doc.pages[0].clone();
    b.write(&a.editor, &file)?;
    assert!(b.import_named(b"invalid", "broken.png".into()).is_err());
    assert!(original == b.doc.pages[2]);
    let mut data = std::io::Cursor::new(Vec::new());
    let img = image::RgbImage::from_pixel(3000, 1000, image::Rgb([28, 76, 110]));
    ok(img.write_to(&mut data, image::ImageFormat::Png))?;
    b.import_named(data.get_ref(), "north_shore.png".into())?;
    let o = &b.doc.pages[2].objects[1];
    assert_eq!(o.id, original.objects[1].id);
    assert_eq!(o.rect, original.objects[1].rect);
    assert_eq!(b.images[o.asset.as_ref().unwrap()].width(), 2400);
    assert_eq!(b.info(o).unwrap().size, (3000, 1000));
    assert!((b.info(o).unwrap().ppi(o) - 72000. / 248.).abs() < 0.01);
    assert!(cover == b.doc.pages[0]);
    b.write(&a.editor, &file)?;
    a.asset_action(assets::Action::Fit(true))?;
    a.asset_action(assets::Action::Caption(assets::Caption::Details))?;
    let b = a.book.as_mut().unwrap();
    let o = &b.doc.pages[2].objects[1];
    assert!((b.info(o).unwrap().ppi(o) - 216000. / 552.).abs() < 0.01);
    b.write(&a.editor, &file)?;
    let edited = b.doc.pages[2].clone();
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    assert!(edited == b.doc.pages[2]);
    for _ in 0..3 {
        b.object_history(&mut e, false)?;
    }
    assert!(original == b.doc.pages[2]);
    for _ in 0..3 {
        b.object_history(&mut e, true)?;
    }
    assert!(edited == b.doc.pages[2]);
    b.write(&e, &file)?;
    Ok(())
}

#[test]
fn assets_caption_export_copy_and_replacement() -> R<()> {
    use assets::{Action, Caption};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("captions.v11");
    let image = dir.join("Coast.png");
    a.asset_action(Action::Jump(2, 1))?;
    let b = a.book.as_mut().unwrap();
    let other = b.doc.pages[0].clone();
    let old = b.doc.pages[2].objects[1].clone();
    let bytes = ok(STANDARD.decode(&b.doc.assets["2"]))?;
    ok(fs::write(&image, bytes))?;
    let reply = ok(serde_json::to_string(&[
        image.to_str().unwrap(),
        "Côte at dawn",
        "Jane Lee",
    ]))?;
    b.import_reply(&reply)?;
    assert!(b.doc.pages[0] == other);
    assert_eq!(b.doc.pages[2].objects[1].id, old.id);
    assert_eq!(b.doc.pages[2].objects[1].rect, old.rect);
    let raw = asset_render(b, &a.editor)?;
    a.asset_action(Action::Caption(Caption::Title))?;
    a.execute(workspace::Do::Show(docks::Panel::Assets))?;
    a.capture_screen(&dir.join("metadata.png"), a.view)?;
    let b = a.book.as_mut().unwrap();
    let captioned = asset_render(b, &a.editor)?;
    assert!(raw != captioned);
    b.write(&a.editor, &path)?;
    a.page_action(pages::Action::Duplicate)?;
    let b = a.book.as_mut().unwrap();
    assert!(b.doc.pages[8].objects[1].photo == b.doc.pages[2].objects[1].photo);
    assert_eq!(b.placements().len(), 8);
    b.write(&a.editor, &path)?;
    drop(a);
    ok(fs::rename(&image, dir.join("original.png")))?;
    let (b, e) = Book::load(&cap, Some(path))?;
    assert!(captioned != raw);
    let mut pixels = vec![0; 640 * 840];
    let v = View {
        size: (640, 840),
        scale: 100,
        offset: (0, 0),
        paper_size: (640, 840),
    };
    paint_page(&b, &e, (v, &mut pixels), (2, None, true))?;
    assert!(pixels[460 * 640..478 * 640] == captioned[460 * 640..478 * 640]);
    Ok(())
}
fn asset_render(b: &Book, e: &Editor) -> R<Vec<u32>> {
    let mut pixels = vec![0; 640 * 840];
    let v = View {
        size: (640, 840),
        scale: 100,
        offset: (0, 0),
        paper_size: (640, 840),
    };
    paint_page(b, e, (v, &mut pixels), (2, None, true))?;
    Ok(pixels)
}

#[test]
fn library_components_dock_history() -> R<()> {
    use library::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("linked.v11");
    for pos in [(194, 17), (140, 493), (155, 61), (145, 91)] {
        dock_drag(&mut a, pos, pos)?
    }
    assert!(a.book.as_ref().unwrap().doc.pages[2].defines());
    a.visit(4)?;
    a.library_action(Place(0))?;
    a.capture_screen(&dir.join("library.png"), a.view)?;
    let b = a.book.as_mut().unwrap();
    let j = b.doc.pages[4].objects.len() - 1;
    let local = &mut b.doc.pages[4].objects[j];
    local.rect[0] += 2;
    let rect = local.rect;
    b.write(&a.editor, &path)?;
    a.library_action(Source(0))?;
    let b = a.book.as_mut().unwrap();
    let old = b.doc.pages[4].objects[j].clone();
    let bytes = ok(STANDARD.decode(&b.doc.assets["2"]))?;
    b.import_named(&bytes, "Signal.png".into())?;
    let new = b.doc.pages[4].objects[j].clone();
    assert_eq!(new.rect, rect);
    assert_eq!(new.id, old.id);
    assert_ne!(new.asset, old.asset);
    assert_eq!(new.asset, b.doc.pages[2].objects[1].asset);
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert!(b.doc.pages[4].objects[j] == new);
    b.object_history(&mut e, false)?;
    assert!(b.doc.pages[4].objects[j] == old);
    assert_eq!(b.doc.pages[2].objects[1].asset, old.asset);
    b.object_history(&mut e, true)?;
    assert!(b.doc.pages[4].objects[j] == new);
    Ok(())
}
#[test]
fn library_duplicate_detach() -> R<()> {
    use library::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(assets::Action::Jump(2, 1))?;
    a.library_action(Create(false))?;
    assert!(a.page_action(pages::Action::Delete).is_err());
    a.page_action(pages::Action::Duplicate)?;
    a.asset_action(assets::Action::Jump(8, 1))?;
    a.asset_action(assets::Action::Caption(assets::Caption::Title))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.doc.pages[8].objects[1].photo == b.doc.pages[2].objects[1].photo);
    a.library_action(Detach)?;
    a.asset_action(assets::Action::Caption(assets::Caption::Off))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.doc.pages[8].objects[1].photo != b.doc.pages[2].objects[1].photo);
    library::validate(&b.doc)
}
fn projection(b: &Book, i: usize) -> R<ParagraphData> {
    let mut t = b.doc.stories[i].clone();
    b.field(i)?.ok_or("Missing link")?.snapshot(&mut t)?;
    Ok(t.paragraphs.remove(0))
}
#[test]
fn library_type_and_style() -> R<()> {
    use library::Action::*;
    let cap = capture()?;
    for style in [false, true] {
        let mut a = issue(&cap)?;
        let path = transform_dir()?.join("type.v11");
        a.execute(workspace::Do::AddText)?;
        type_in(&mut a, "Source")?;
        a.library_action(Create(style))?;
        a.visit(4)?;
        a.execute(workspace::Do::AddText)?;
        type_in(&mut a, "Local")?;
        let i = a.book.as_ref().unwrap().active;
        a.library_action(Bind(0))?;
        a.library_action(Source(0))?;
        a.set_mode(Mode::Text);
        shortcut(&mut a, "a")?;
        type_in(&mut a, "Café")?;
        shortcut(&mut a, "a")?;
        a.tool(Tool::Set(Format::Color(11)))?;
        let b = a.book.as_mut().unwrap();
        b.publish(&a.editor)?;
        let p = projection(b, i)?;
        assert_eq!(p.text, if style { "Local" } else { "Café" });
        assert_eq!(p.runs[0].4, 11);
        b.write(&a.editor, &path)?;
        drop(a);
        let (b, _e) = Book::load(&cap, Some(path))?;
        assert_eq!(projection(&b, i)?.text, p.text);
        assert_eq!(b.doc.stories[i].paragraphs[0].text, "Local");
    }
    Ok(())
}

#[test]
fn library_image_style_keeps_local_asset() -> R<()> {
    use assets::Action;
    use library::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(Action::Jump(2, 1))?;
    a.library_action(Create(true))?;
    let b = a.book.as_ref().unwrap();
    let (n, i) = b
        .placements()
        .into_iter()
        .find(|&(n, i)| {
            n != 2 && b.doc.pages[n].objects[i].asset != b.doc.pages[2].objects[1].asset
        })
        .unwrap();
    let old = b.doc.pages[n].objects[i].clone();
    a.asset_action(Action::Jump(n, i))?;
    a.library_action(Bind(0))?;
    assert!(a.library_action(Create(false)).is_err());
    a.library_action(Source(0))?;
    a.asset_action(Action::Fit(false))?;
    a.asset_action(Action::Fit(true))?;
    a.asset_action(Action::Caption(assets::Caption::Details))?;
    let b = a.book.as_ref().unwrap();
    let obj = &b.doc.pages[n].objects[i];
    assert_eq!(obj.asset, old.asset);
    assert_eq!(obj.rect, old.rect);
    assert!(obj.fit && obj.photo.caption == assets::Caption::Details);
    a.library_action(Detach)?;
    assert!(
        a.book
            .as_ref()
            .unwrap()
            .doc
            .pages
            .iter()
            .all(|p| p.shared.is_empty())
    );
    Ok(())
}
#[test]
fn library_page_undo_redo_and_reopen() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let path = transform_dir()?.join("page.v11");
    a.asset_action(assets::Action::Jump(2, 1))?;
    a.library_action(library::Action::Create(false))?;
    a.page_action(pages::Action::Duplicate)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.total(), 9);
    b.object_history(&mut a.editor, false)?;
    assert_eq!(b.total(), 8);
    b.object_history(&mut a.editor, false)?;
    assert!(b.doc.pages.iter().all(|p| p.shared.is_empty()));
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    b.object_history(&mut e, true)?;
    b.object_history(&mut e, true)?;
    assert_eq!(b.total(), 9);
    assert_eq!(b.doc.pages[8].shared.len(), 1);
    library::validate(&b.doc)
}

#[test]
fn insert_table_pages_and_history() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("tables.v11");
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let n = b.page;
    let mut m = insert::Model::new("Table");
    let id = uid();
    let original = b.total();
    m.rows.resize(52, m.rows[1].clone());
    b.install(&a.editor, m.clone(), id.clone())?;
    let count = b.insert_parts(&id).len();
    assert!(count > 1);
    assert_eq!(b.total(), original + count - 1);
    let old = b.doc.pages[n].clone();
    b.write(&a.editor, &path)?;
    let assets = b.doc.assets.len();
    let start = std::time::Instant::now();
    b.install(&a.editor, m.clone(), id.clone())?;
    println!(
        "unchanged apply {:?}, added assets {}",
        start.elapsed(),
        b.doc.assets.len() - assets
    );
    assert_eq!(b.doc.assets.len(), assets);
    assert!(!b.dirty);
    a.enter_select();
    a.capture_screen(&dir.join("table.png"), a.view)?;
    let b = a.book.as_mut().unwrap();
    m.rows[1][2] = "231".into();
    b.install(&a.editor, m, id.clone())?;
    let updated = b.doc.pages[n].clone();
    assert!(updated != old);
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert!(b.doc.pages[n] == updated);
    assert_eq!(b.insert_parts(&id).len(), count);
    b.object_history(&mut e, false)?;
    assert!(b.doc.pages[n] == old);
    b.object_history(&mut e, false)?;
    assert_eq!(b.total(), original);
    b.object_history(&mut e, true)?;
    b.object_history(&mut e, true)?;
    assert!(b.doc.pages[n] == updated);
    assert_eq!(b.insert_parts(&id).len(), count);
    Ok(())
}
#[test]
fn insert_slash_and_literal() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.execute(workspace::Do::AddText)?;
    type_in(&mut a, "1/2 https://verity.test ")?;
    type_in(&mut a, "/")?;
    assert!(a.book.as_ref().unwrap().docks.palette.is_some());
    let dir = transform_dir()?;
    a.capture_screen(&dir.join("insert.png"), a.view)?;
    type_in(&mut a, "text")?;
    let old = a.book.as_ref().unwrap().doc.stories.len();
    key(&mut a, N::Enter)?;
    assert_eq!(a.book.as_ref().unwrap().doc.stories.len(), old + 1);
    type_in(&mut a, "Local ")?;
    type_in(&mut a, "/")?;
    type_in(&mut a, "etc")?;
    assert_eq!(current(&mut a)?.paragraphs[0].text, "Local /etc");
    Ok(())
}

#[test]
fn insert_shortcuts_and_print() -> R<()> {
    use workspace::Do;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.mods = ModifiersState::CONTROL | ModifiersState::ALT;
    for (k, kind) in [
        ("t", "Table"),
        ("g", "Graph"),
        ("c", "Code"),
        ("b", "Callout"),
    ] {
        assert!(
            matches!(a.insert_key_action(&K::Character(k.into()),None),Some(Do::Insert(name)) if name.name()==kind)
        )
    }
    a.mods = ModifiersState::ALT;
    assert!(matches!(
        a.insert_key_action(&K::Character("m".into()), None),
        Some(Do::Insert(insert::Kind::Equation))
    ));
    a.mods = ModifiersState::empty();
    let path = transform_dir()?.join("print.v11");
    let b = a.book.as_mut().unwrap();
    let before = asset_render(b, &a.editor)?;
    let mut m = insert::Model::new("Table");
    let id = uid();
    b.install(&a.editor, m.clone(), id.clone())?;
    let after = asset_render(b, &a.editor)?;
    assert!(before != after);
    m.rows[1][0] = "=A2".into();
    assert!(b.install(&a.editor, m, id).is_err());
    assert!(after == asset_render(b, &a.editor)?);
    b.write(&a.editor, &path)?;
    drop(a);
    let (b, e) = Book::load(&cap, Some(path))?;
    assert!(asset_render(&b, &e)? == after);
    Ok(())
}

mod dock_rows;
mod keyboard;
mod object_actions;
mod ownership;

mod equation;
mod lengths;
mod persisted;
mod docket;

#[test]
fn warm_artwork_save_latency() -> R<()> {
    let cap = capture()?;
    let (mut book, editor) = Book::load(&cap, None)?;
    let folder = std::env::temp_dir().join(format!("verity-latency-{}", uid()));
    ok(fs::create_dir(&folder))?;
    let file = folder.join("issue.v11");
    let backup = folder.join("issue.v11.bak");
    book.write(&editor, &file)?;
    book.doc.pages[0].paper = 0x113355;
    book.write(&editor, &file)?;
    let mut samples = Vec::new();
    for n in 1..=20 {
        let previous = ok(fs::metadata(&file))?.len();
        book.doc.pages[0].paper = 0x113355 + n;
        let start = std::time::Instant::now();
        book.write(&editor, &file)?;
        samples.push(start.elapsed().as_micros());
        assert!(book.last_bytes > 0);
        assert_eq!(ok(fs::metadata(&backup))?.len(), previous);
        assert_eq!(
            ok(fs::metadata(&file))?.len(),
            previous + book.last_bytes as u64
        );
    }
    let current = ok(fs::read(&file))?;
    assert_eq!(book.disk_hash, fingerprint(&current));
    assert!(current.starts_with(&ok(fs::read(&backup))?));
    drop(book);
    let (after, _) = Book::load(&cap, Some(file.clone()))?;
    assert_eq!(after.doc.pages[0].paper, 0x113355 + 20);
    drop(after);
    ok(fs::remove_file(file))?;
    ok(fs::remove_file(backup))?;
    ok(fs::remove_dir(folder))?;
    samples.sort_unstable();
    println!("artwork save microseconds {samples:?}");
    // Debug desktop smoke limits. Release distributions are measured separately.
    assert!(samples[18] < 250_000, "p95 exceeded 250 ms");
    assert!(samples[19] < 1_000_000, "one save exceeded one second");
    Ok(())
}

#[test]
fn missing_fragment_floor_never_reissues_spent_identity() -> R<()> {
    let cap = capture()?;
    let mut app = issue(&cap)?;
    app.editor.place_test_caret(0, 5)?;
    key(&mut app, N::Enter)?;
    let spent = current(&mut app)?.paragraphs[1].serial;
    app.tool(Tool::Undo)?;
    app.tool(Tool::Set(Format::First(17)))?;
    let b = app.book.as_mut().unwrap();
    let path = std::env::temp_dir().join(format!("{}.v11", uid()));
    b.write(&app.editor, &path)?;
    let (doc, mut parts) = ok(magazine::read(&ok(fs::read(&path))?))?;
    let keys = parts
        .keys()
        .filter_map(|k| k.strip_prefix("step/")?.split('/').next())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys.len(), 1);
    let base = keys.first().unwrap().to_string();
    let floor = parts.remove(&format!("floor/{base}")).unwrap();
    assert!(u64::from_be_bytes(floor.try_into().unwrap()) > spent);
    let altered = path.with_extension("missing.v11");
    let bytes = ok(magazine::base(&doc, &parts))?;
    ok(fs::write(&altered, &bytes))?;
    let error = Book::load(&cap, Some(altered.clone()))
        .err()
        .ok_or("missing floor accepted")?;
    assert!(error.contains("Missing fragment floor"));
    assert_eq!(ok(fs::read(&altered))?, bytes);
    assert!(!altered.with_extension("v11.bak").exists());
    parts.insert(format!("floor/{base}"), 0_u64.to_be_bytes().to_vec());
    let zero = ok(magazine::base(&doc, &parts))?;
    ok(fs::write(&altered, &zero))?;
    assert!(Book::load(&cap, Some(altered.clone())).is_err());
    assert_eq!(ok(fs::read(&altered))?, zero);
    drop(app);
    ok(fs::remove_file(altered))?;
    ok(fs::remove_file(path))
}
