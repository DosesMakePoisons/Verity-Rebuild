use super::*;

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
    assert!(a.book.as_ref().unwrap().docks.panels_hidden);
    studio_press(&mut a, 1100, 18)?;
    assert!(!a.book.as_ref().unwrap().docks.panels_hidden);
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
