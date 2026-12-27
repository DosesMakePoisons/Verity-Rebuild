use super::*;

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
    assert_eq!(a.book.as_ref().unwrap().work.doc.pages[2].angles.len(), 2);
    a.preview_screen(&dir.join("turn.png"))?;
    shortcut(&mut a, "z")?;
    studio_press(&mut a, 30, 494)?;
    start_box(&mut a, (265, 323), (277, 514))?;
    hold(&mut a, false)?;
    assert_eq!(a.book.as_ref().unwrap().selection_count(), 2);
    studio_press(&mut a, 30, 530)?;
    start_box(&mut a, (550, 365), (550, 390))?;
    hold(&mut a, false)?;
    assert_eq!(a.book.as_ref().unwrap().work.doc.pages[2].angles.len(), 2);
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
