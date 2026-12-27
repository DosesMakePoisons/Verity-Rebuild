use super::*;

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
    assert_eq!(a.book.as_ref().unwrap().work.doc.pages[2].angles.len(), 1);
    shortcut(&mut a, "z")?;
    assert!(a.book.as_ref().unwrap().work.doc.pages[2].angles.is_empty());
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
    let image = &b.work.doc.pages[3].objects[1];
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
    assert_eq!(
        a.book.as_ref().unwrap().work.doc.pages[3].objects[1].rect[0],
        44
    );
    Ok(())
}
