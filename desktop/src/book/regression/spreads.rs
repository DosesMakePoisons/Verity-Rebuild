use super::*;

#[test]
fn facing_spreads_switch_scroll_and_edit() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let before = full_page(&a, 2)?;
    studio_press(&mut a, 527, 883)?;
    assert!(a.docks.facing);
    assert_eq!(a.book.as_ref().unwrap().folio(&a.docks), "2 - 3");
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
    assert!(!a.book.as_ref().unwrap().changes.dirty);
    type_in(&mut a, "Q")?;
    assert!(before != full_page(&a, 2)?);
    shortcut(&mut a, "z")?;
    assert!(before == full_page(&a, 2)?);
    key(&mut a, N::PageDown)?;
    assert_eq!(a.book.as_ref().unwrap().folio(&a.docks), "4 - 5");
    let pitch = a.view.sheet_height() + 36;
    scroll_by(&mut a, -(pitch as f64))?;
    assert_eq!(a.book.as_ref().unwrap().folio(&a.docks), "6 - 7");
    a.capture_screen(&dir.join("six-seven.png"), a.view)?;
    scroll_by(&mut a, -1e6)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 7);
    a.capture_screen(&dir.join("back.png"), a.view)?;
    scroll_by(&mut a, 1e6)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 0);
    a.capture_screen(&dir.join("cover.png"), a.view)?;
    studio_press(&mut a, 527, 883)?;
    assert!(!a.docks.facing);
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
    assert!(a.docks.facing);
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
        .proof_origin(&a.docks, View::portrait((1280, 824)), 2);
    let (x, y) = v.screen(200, 530);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(4));
    let (x, y) = v.screen(640 + 405, 803);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(1));
    key(&mut a, N::Escape)?;
    assert_eq!(bytes(&mut a)?, before);
    let (x, y) = a
        .book
        .as_ref()
        .unwrap()
        .shift(&a.docks, a.view, 1)
        .screen(199, 609);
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
    assert!(!a.book.as_ref().unwrap().changes.dirty);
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
        assert_eq!(b.value(&b.work.doc.stories[10]).as_deref(), Some("Café"));
        assert!(b.value(&b.work.doc.stories[27]).unwrap().ends_with("CAFÉ"));
    };
    check(&a);
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert!(b.value(&b.work.doc.stories[10]).is_none());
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
    assert_eq!(b.work.doc.stories[10].paragraphs[0].text, "The last light");
    b.work.doc.stories[10].paragraphs[0].text = "Custom".into();
    assert_eq!(b.value(&b.work.doc.stories[10]), None);
    b.work.doc.stories[23].frames[0].page = 6;
    assert_eq!(b.value(&b.work.doc.stories[9]).as_deref(), Some("07"));
    b.work.doc.stories[22].frames[0].page = 5;
    assert!(b.value(&b.work.doc.stories[22]).unwrap().ends_with("06"));
    b.work.doc.stories.remove(23);
    assert!(b.value(&b.work.doc.stories[9]).is_none());
    Ok(())
}

#[test]
fn nav_default_labels_and_overset() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    assert!(b.work.doc.stories.iter().all(|t| b.value(t).is_none()));
    b.work.doc.stories[23].paragraphs[0].text = "The long way back ".repeat(10);
    assert!(
        matches!(b.field(10),Err(ref err) if err.contains("Overset")),
        "Overset must block publication"
    );
    Ok(())
}
