//! Integration cases for the actual magazine, including both input routes.
use super::*;
fn issue(cap: &Capture) -> R<App<'_>> {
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
        position: winit::dpi::PhysicalPosition::new(x, y),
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
        for cancel in [true, false] {
            a.input(mouse(914., 856.))?;
            a.input(button(ElementState::Pressed))?;
            assert!(a.editor.active_frame().is_some());
            a.input(mouse(860., 856.))?;
            a.editor.check_geometry()?;
            assert_ne!(breaks, a.editor.breaks_by_paragraph(true)?);
            if cancel {
                a.input(Event::Focused(false))?;
                a.editor.check_geometry()?;
                assert!(baseline == bytes(&mut a)?);
                assert_eq!(a.editor.breaks_by_paragraph(true)?, breaks);
                a.input(Event::Focused(true))?;
            } else {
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
        }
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
        position: winit::dpi::PhysicalPosition::new(639., y),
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
            for a in [&mut hot, &mut full] {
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
            }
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
