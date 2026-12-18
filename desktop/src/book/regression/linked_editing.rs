use super::*;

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
