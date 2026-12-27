use super::*;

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
    assert!(!a.book.as_ref().unwrap().changes.dirty);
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
    assert!(!a.book.as_ref().unwrap().changes.dirty);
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
