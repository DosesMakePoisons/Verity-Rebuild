use super::*;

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
    assert!(a.book.as_ref().unwrap().docks.panels_hidden);
    key(&mut a, N::Tab)?;
    assert!(!a.book.as_ref().unwrap().docks.panels_hidden);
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
