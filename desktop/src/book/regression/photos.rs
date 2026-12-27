use super::*;

#[test]
fn assets_dock_jump_reuse_fit_caption() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    dock_drag(&mut a, (194, 17), (194, 17))?;
    a.capture_screen(&dir.join("images.png"), a.view)?;
    dock_drag(&mut a, (140, 493), (140, 493))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.placements().len(), 7);
    assert_eq!(b.page, 2);
    assert_eq!(b.selected(), Some(1));
    let orig = b.work.doc.pages[2].clone();
    let before = workspace_pixels(&a)?;
    dock_drag(&mut a, (133, 301), (133, 301))?;
    assert!(workspace_pixels(&a)? != before);
    a.capture_screen(&dir.join("caption.png"), a.view)?;
    dock_drag(&mut a, (110, 242), (110, 242))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.work.doc.pages[2].objects[1].fit);
    assert!(b.work.doc.pages[2] != orig);
    dock_drag(&mut a, (253, 383), (253, 383))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.placements().len(), 8);
    let new = &b.work.doc.pages[2].objects[b.selected().unwrap()];
    assert_eq!(new.asset, b.work.doc.pages[0].objects[0].asset);
    assert_ne!(new.id, b.work.doc.pages[0].objects[0].id);
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().work.placements().len(), 7);
    Ok(())
}
#[test]
fn assets_metadata_resolution_history() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let file = dir.join("assets.v11");
    a.asset_action(assets::Action::Jump(2, 1))?;
    let b = a.book.as_mut().unwrap();
    let original = b.work.doc.pages[2].clone();
    let cover = b.work.doc.pages[0].clone();
    b.write(&a.editor, &file)?;
    assert!(b.import_named(b"invalid", "broken.png".into()).is_err());
    assert!(original == b.work.doc.pages[2]);
    let mut data = std::io::Cursor::new(Vec::new());
    let img = image::RgbImage::from_pixel(3000, 1000, image::Rgb([28, 76, 110]));
    ok(img.write_to(&mut data, image::ImageFormat::Png))?;
    b.import_named(data.get_ref(), "north_shore.png".into())?;
    let o = &b.work.doc.pages[2].objects[1];
    assert_eq!(o.id, original.objects[1].id);
    assert_eq!(o.rect, original.objects[1].rect);
    assert_eq!(b.pictures.images[o.asset.as_ref().unwrap()].width(), 2400);
    assert_eq!(b.info(o).unwrap().size, (3000, 1000));
    assert!((b.info(o).unwrap().ppi(o) - 72000. / 248.).abs() < 0.01);
    assert!(cover == b.work.doc.pages[0]);
    b.write(&a.editor, &file)?;
    a.asset_action(assets::Action::Fit(true))?;
    a.asset_action(assets::Action::Caption(assets::Caption::Details))?;
    let b = a.book.as_mut().unwrap();
    let o = &b.work.doc.pages[2].objects[1];
    assert!((b.info(o).unwrap().ppi(o) - 216000. / 552.).abs() < 0.01);
    b.write(&a.editor, &file)?;
    let edited = b.work.doc.pages[2].clone();
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    assert!(edited == b.work.doc.pages[2]);
    for _ in 0..3 {
        b.object_history(&mut e, false)?;
    }
    assert!(original == b.work.doc.pages[2]);
    for _ in 0..3 {
        b.object_history(&mut e, true)?;
    }
    assert!(edited == b.work.doc.pages[2]);
    b.write(&e, &file)?;
    Ok(())
}

#[test]
fn assets_caption_export_copy_and_replacement() -> R<()> {
    use assets::{Action, Caption};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("captions.v11");
    let image = dir.join("Coast.png");
    a.asset_action(Action::Jump(2, 1))?;
    let b = a.book.as_mut().unwrap();
    let other = b.work.doc.pages[0].clone();
    let old = b.work.doc.pages[2].objects[1].clone();
    let bytes = ok(STANDARD.decode(&b.work.doc.assets["2"]))?;
    ok(fs::write(&image, bytes))?;
    let reply = ok(serde_json::to_string(&[
        image.to_str().unwrap(),
        "Côte at dawn",
        "Jane Lee",
    ]))?;
    b.import_reply(&reply)?;
    assert!(b.work.doc.pages[0] == other);
    assert_eq!(b.work.doc.pages[2].objects[1].id, old.id);
    assert_eq!(b.work.doc.pages[2].objects[1].rect, old.rect);
    let raw = asset_render(b, &a.editor)?;
    a.asset_action(Action::Caption(Caption::Title))?;
    a.execute(workspace::Do::Show(docks::Panel::Assets))?;
    a.capture_screen(&dir.join("metadata.png"), a.view)?;
    let b = a.book.as_mut().unwrap();
    let captioned = asset_render(b, &a.editor)?;
    assert!(raw != captioned);
    b.write(&a.editor, &path)?;
    a.page_action(pages::Action::Duplicate)?;
    let b = a.book.as_mut().unwrap();
    assert!(b.work.doc.pages[8].objects[1].photo == b.work.doc.pages[2].objects[1].photo);
    assert_eq!(b.work.placements().len(), 8);
    b.write(&a.editor, &path)?;
    drop(a);
    ok(fs::rename(&image, dir.join("original.png")))?;
    let (b, e) = Book::load(&cap, Some(path))?;
    assert!(captioned != raw);
    let mut pixels = vec![0; 640 * 840];
    let v = View {
        size: (640, 840),
        scale: 100,
        offset: (0, 0),
        paper_size: (640, 840),
    };
    paint_page(&b, &e, (v, &mut pixels), (2, None, true))?;
    assert!(pixels[460 * 640..478 * 640] == captioned[460 * 640..478 * 640]);
    Ok(())
}
