use super::*;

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
    let mut t = b.work.doc.stories[11].clone();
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
    assert_eq!(b.work.total(), 9);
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
    assert_eq!(a.book.as_ref().unwrap().work.total(), 8);
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 9);
    let path = dir.join("auto.v11");
    let b = a.book.as_mut().unwrap();
    b.write(&a.editor, &path)?;
    let folder = b.export_pages(&a.editor, &dir)?;
    assert!(folder.join("page-09.png").is_file());
    drop(a);
    let (b, e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.work.total(), 9);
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
    assert!(a.bar.palette.is_some());
    key(&mut a, N::Escape)?;
    let before = a.book.as_ref().unwrap().work.doc.stories.len();
    studio_press(&mut a, 1001, 106)?;
    assert_eq!(a.book.as_ref().unwrap().work.doc.stories.len(), before + 1);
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
    assert_eq!(b.work.total(), 10);
    let ids = b.work.live.document.pages().collect::<Vec<_>>();
    assert_eq!(ids[2..4], [b.work.live.slots[8], b.work.live.slots[9]]);
    let headings = b.work.entries(3);
    let mut all = b.partition(&b.work.doc.stories[10])?.1;
    for n in 8..b.work.total() {
        all.extend(continued(b, n)?)
    }
    assert!(all.iter().copied().eq(headings.into_iter().map(|e| e.0)));
    a.visit(9)?;
    a.execute(workspace::Do::Spreads)?;
    workspace_pixels(&a)?;
    a.jump_heading(10)?;
    a.enter_select();
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 8);
    shortcut(&mut a, "y")?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 10);
    Ok(())
}
