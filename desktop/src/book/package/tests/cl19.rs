//! CL19 pictures: the import route, retained originals, bounded previews and Duotone.
use super::*;

const SOURCE: [(u32, u32, [u8; 4]); 4] = [
    (0, 0, [255, 255, 255, 80]),
    (2999, 0, [0, 0, 0, 0]),
    (1500, 1, [128, 128, 128, 200]),
    (2999, 1, [200, 40, 90, 255]),
];
// Worked by hand from rgba8-duotone-1 with shadow 10,44,68 and highlight 255,225,169.
const AT_100: [[u8; 4]; 4] = [
    [255, 225, 169, 80],
    [10, 44, 68, 0],
    [133, 135, 119, 200],
    [84, 99, 98, 255],
];
const AT_40: [[u8; 4]; 4] = [
    [255, 243, 221, 80],
    [4, 18, 27, 0],
    [130, 131, 124, 200],
    [154, 64, 93, 255],
];

fn wide(height: u32) -> R<Vec<u8>> {
    let mut src = image::RgbaImage::new(3000, height);
    for (x, y, pixel) in SOURCE {
        src.put_pixel(x, y, image::Rgba(pixel));
    }
    let mut bytes = Cursor::new(Vec::new());
    ok(src.write_to(&mut bytes, image::ImageFormat::Png))?;
    Ok(bytes.into_inner())
}

// Queue the picture chooser's reply for one file. The caller removes the folder.
fn offer(data: &[u8], name: &str) -> R<PathBuf> {
    let dir = std::env::temp_dir().join(format!("cl19-{}", uid()));
    ok(fs::create_dir_all(&dir))?;
    let file = dir.join(name);
    ok(fs::write(&file, data))?;
    let reply = ok(serde_json::to_string(&[
        file.to_str().unwrap(),
        "Long shore",
        "A. Reed",
    ]))?;
    dialogs::replies([("image", reply.as_str())]);
    Ok(dir)
}

// The stored asset is the exact file, the metadata describes it, the preview is reduced.
fn retained(book: &Book, o: &Object, data: &[u8], size: (u32, u32)) -> R<()> {
    let key = o.asset.as_ref().ok_or("Missing asset")?;
    assert!(ok(STANDARD.decode(&book.work.doc.assets[key]))? == data);
    let full = ok(image::load_from_memory(data))?;
    let expected = assets::Info::new(&full, image::ImageFormat::Png, data.len());
    assert_eq!(expected.size, size);
    assert!(book.info(o) == Some(&expected));
    let preview = &book.pictures.images[key];
    assert_eq!(preview.width(), 2400);
    assert!(preview.height() >= 1 && preview.height() <= size.1);
    Ok(())
}

// The stored rendition is full size with the expected pixels. Only its preview is reduced.
fn shown(book: &Book, o: &Object, want: [[u8; 4]; 4]) -> R<()> {
    let key = o.asset.as_ref().ok_or("Missing rendition")?;
    let png = ok(STANDARD.decode(&book.work.doc.assets[key]))?;
    let full = ok(image::load_from_memory(&png))?.to_rgba8();
    assert_eq!(full.dimensions(), (3000, 2));
    for ((x, y, _), want) in SOURCE.into_iter().zip(want) {
        assert_eq!(full.get_pixel(x, y).0, want, "pixel {x},{y}");
    }
    assert_eq!(book.pictures.images[key].width(), 2400);
    assert_eq!(book.info(o).ok_or("Missing metadata")?.size, (3000, 2));
    Ok(())
}

#[test]
fn cl19_large_placement_retains_original_and_bounded_preview() -> R<()> {
    let cap = capture()?;
    let mut app = regression::issue(&cap)?;
    let before = app.book.as_ref().unwrap().work.doc.assets.clone();
    let data = wide(5)?;
    let dir = offer(&data, "Wide.png")?;
    app.asset_action(Action::Place)?;
    ok(fs::remove_dir_all(dir))?;
    let book = app.book.as_mut().unwrap();
    let i = book
        .selected_picture()
        .ok_or("Placed picture is not selected")?;
    let mut placed = book.work.doc.pages[book.page].objects[i].clone();
    assert_eq!(i + 1, book.work.doc.pages[book.page].objects.len());
    assert_eq!((placed.rect, placed.fit), ([110, 260, 420, 320], true));
    assert!(placed.extensions.is_empty());
    assert!(!before.contains_key(placed.asset.as_ref().unwrap()));
    retained(book, &placed, &data, (3000, 5))?;
    assert_eq!(book.work.doc.assets.len(), before.len() + 1);
    assert!(
        before
            .iter()
            .all(|(key, value)| book.work.doc.assets.get(key) == Some(value))
    );
    let info = book.info(&placed).unwrap();
    placed.photo.caption = Caption::Title;
    assert_eq!(placed.caption_text(info), "Long shore   /   A. Reed");
    placed.photo.caption = Caption::File;
    assert_eq!(placed.caption_text(info), "Wide.png");
    placed.photo.caption = Caption::Details;
    assert!(placed.caption_text(info).contains("3000 × 5 px"));
    Ok(())
}

#[test]
fn cl19_large_replacement_keeps_slot_and_survives_reopen() -> R<()> {
    let cap = capture()?;
    let mut app = regression::issue(&cap)?;
    app.asset_action(Action::Jump(2, 1))?;
    app.asset_action(Action::Caption(Caption::Title))?;
    let book = app.book.as_ref().unwrap();
    let old = book.work.doc.pages[2].objects[1].clone();
    let prior = book.work.doc.assets[old.asset.as_ref().unwrap()].clone();
    let data = wide(5)?;
    let dir = offer(&data, "Wide.png")?;
    app.asset_action(Action::Replace)?;
    let book = app.book.as_mut().unwrap();
    let new = book.work.doc.pages[2].objects[1].clone();
    assert_eq!((&new.id, new.rect, new.fit), (&old.id, old.rect, old.fit));
    assert_ne!(new.asset, old.asset);
    assert!(new.photo.caption == Caption::Title);
    assert_eq!(
        new.caption_text(book.info(&new).unwrap()),
        "Long shore   /   A. Reed"
    );
    retained(book, &new, &data, (3000, 5))?;
    assert!(book.work.doc.assets[old.asset.as_ref().unwrap()] == prior);
    let path = dir.join("replaced.v11");
    book.write(&app.editor, &path)?;
    drop(app);
    let (back, editor) = Book::load(&cap, Some(path))?;
    assert!(back.work.doc.pages[2].objects[1] == new);
    retained(&back, &new, &data, (3000, 5))?;
    drop((back, editor));
    ok(fs::remove_dir_all(dir))
}

#[test]
fn cl19_failed_decode_leaves_placement_preview_and_original() -> R<()> {
    let cap = capture()?;
    let mut app = regression::issue(&cap)?;
    app.asset_action(Action::Jump(2, 1))?;
    let book = app.book.as_mut().unwrap();
    let mut cut = wide(2)?;
    cut.truncate(60);
    for (bad, target) in [(b"not a picture".to_vec(), None), (cut, Some(1))] {
        let pages = book.work.doc.pages.clone();
        let originals = book.work.doc.assets.clone();
        let metadata = book.pictures.metadata.clone();
        let previews = book.pictures.images.clone();
        let selected = book.selected_picture();
        let (art, dirty) = (book.work.art.clone(), book.changes.history_dirty);
        let dir = offer(&bad, "Broken.png")?;
        assert!(import_dialog(book, target).is_err());
        ok(fs::remove_dir_all(dir))?;
        assert!(book.work.doc.pages == pages);
        assert!(book.work.doc.assets == originals);
        assert!(book.pictures.metadata == metadata);
        assert!(book.pictures.images == previews);
        assert_eq!(book.selected_picture(), selected);
        assert!(book.work.art.same_history(&art));
        assert_eq!(book.changes.history_dirty, dirty);
    }
    // Control: the same route accepts a sound picture.
    let count = book.work.doc.assets.len();
    let dir = offer(&wide(2)?, "Wide.png")?;
    import_dialog(book, Some(1))?;
    ok(fs::remove_dir_all(dir))?;
    assert_eq!(book.work.doc.assets.len(), count + 1);
    assert!(
        book.pictures
            .metadata
            .keys()
            .eq(book.pictures.images.keys())
    );
    Ok(())
}

#[test]
fn cl19_duotone_renders_the_retained_original_at_full_size() -> R<()> {
    let cap = capture()?;
    let mut app = regression::issue(&cap)?;
    let m: Manifest = ok(serde_json::from_str(SAMPLE))?;
    assert_eq!((m.shadow, m.highlight), ([10, 44, 68], [255, 225, 169]));
    app.asset_action(Action::Jump(2, 1))?;
    let data = wide(2)?;
    let dir = offer(&data, "Wide.png")?;
    app.asset_action(Action::Replace)?;
    ok(fs::remove_dir_all(dir))?;
    let book = app.book.as_mut().unwrap();
    let source = book.work.doc.pages[2].objects[1].asset.clone().unwrap();
    let raw = book.work.doc.assets[&source].clone();
    book.apply_duotone(&app.editor, &m, 100)?;
    let first = book.work.doc.pages[2].objects[1].clone();
    assert_ne!(first.asset.as_ref(), Some(&source));
    shown(book, &first, AT_100)?;
    // A second strength starts again from the original, never from the first rendition.
    book.apply_duotone(&app.editor, &m, 40)?;
    let second = book.work.doc.pages[2].objects[1].clone();
    assert_ne!(second.asset, first.asset);
    shown(book, &second, AT_40)?;
    let state = settings(&second)?.ok_or("Missing Duotone settings")?;
    assert_eq!(state.source, source);
    assert_eq!(state.strength, 40);
    assert_eq!(state.original, fingerprint(raw.as_bytes()));
    assert!(book.work.doc.assets[&source] == raw);
    assert!(ok(STANDARD.decode(&raw))? == data);
    assert_eq!(book.pictures.metadata[&source].size, (3000, 2));
    Ok(())
}
