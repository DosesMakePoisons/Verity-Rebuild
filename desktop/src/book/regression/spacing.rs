use super::*;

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
