use super::*;

#[test]
fn publishing_panels_route_clicks_and_keep_selection() -> R<()> {
    use winit::event::{DeviceId, ElementState};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let click = |a: &mut App, x: i64, y: i64| -> R<()> {
        a.input(Event::CursorMoved {
            device_id: DeviceId::dummy(),
            position: winit::dpi::PhysicalPosition::new(
                x as f64,
                (y + i64::from(bar::MAGAZINE_HEIGHT)) as f64,
            ),
        })?;
        for state in [ElementState::Pressed, ElementState::Released] {
            a.input(Event::MouseInput {
                device_id: DeviceId::dummy(),
                state,
                button: MouseButton::Left,
            })?;
        }
        Ok(())
    };
    let draw = |a: &App| -> R<()> {
        let mut out = vec![0; 1280 * 740];
        a.book
            .as_ref()
            .unwrap()
            .studio((&a.editor, &a.docks), a.view, &mut out)
    };
    draw(&a)?;
    shortcut(&mut a, "a")?;
    let old = bytes(&mut a)?;
    click(&mut a, 1140, 347)?;
    assert_ne!(bytes(&mut a)?, old);
    assert_eq!(a.editor.state()?.0.color, 13);
    let cache = a.book.as_ref().unwrap().viewing.previews.borrow();
    assert!(cache[0].is_some() && cache[2].is_none() && cache[3].is_none());
    drop(cache);
    a.tool(Tool::Undo)?;
    assert_eq!(bytes(&mut a)?, old);
    click(&mut a, 194, 225)?;
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    click(&mut a, 107, 95)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.page, 0);
    let i = b.work.doc.pages[0]
        .objects
        .iter()
        .position(|o| o.asset.is_some())
        .ok_or("Cover photo")?;
    b.select_art(Some(i));
    let fit = b.work.doc.pages[0].objects[i].fit;
    click(&mut a, if fit { 1180 } else { 1070 }, 250)?;
    assert_ne!(
        a.book.as_ref().unwrap().work.doc.pages[0].objects[i].fit,
        fit
    );
    a.tool(Tool::Undo)?;
    assert_eq!(
        a.book.as_ref().unwrap().work.doc.pages[0].objects[i].fit,
        fit
    );
    a.view = View::portrait((800, 740));
    a.pointer = Some((45, 220));
    assert!(!a.studio_click()?);
    Ok(())
}
#[test]
#[ignore = "writes and checks all full-resolution PNG proofs"]
fn studio_export_all_pages() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    type_in(&mut a, "Coast ")?;
    let b = a.book.as_mut().unwrap();
    let selected = b.page;
    let dir = b.export_pages(&a.editor, &std::env::temp_dir())?;
    println!("Proof directory {}", dir.display());
    assert_eq!(b.page, selected);
    assert_eq!(ok(fs::read_dir(&dir))?.count(), 8);
    for n in 0..8 {
        b.go(&mut a.editor, n)?;
        let v = View {
            scale: 200,
            size: (1280, 1680),
            offset: (0, 0),
            paper_size: (640, 840),
        };
        let mut out = vec![0; 1280 * 1680];
        b.paint(&a.editor, (v, &mut out), (false, false))?;
        let pic = ok(image::open(dir.join(format!("page-{:02}.png", n + 1))))?.into_rgb8();
        assert_eq!(pic.dimensions(), v.size);
        assert!(
            pic.pixels()
                .zip(out)
                .all(|(p, c)| p.0 == [(c >> 16) as u8, (c >> 8) as u8, c as u8])
        );
    }
    Ok(())
}
#[test]
fn abandoned_split_identity_is_not_reissued_after_reopen() -> R<()> {
    let cap = capture()?;
    let mut app = issue(&cap)?;
    app.editor.place_test_caret(0, 5)?;
    key(&mut app, N::Enter)?;
    let spent = current(&mut app)?.paragraphs[1].serial;
    app.tool(Tool::Undo)?;
    app.tool(Tool::Set(Format::First(17)))?;
    let b = app.book.as_mut().unwrap();
    let path = std::env::temp_dir().join(format!("{}.v11", uid()));
    b.write(&app.editor, &path)?;
    let (mut loaded, mut e) = Book::load(&cap, Some(path.clone()))?;
    loaded.focus(&mut e, 2, b.active)?;
    e.place_test_caret(0, 5)?;
    e.edit(Command::Break)?;
    loaded.publish(&e)?;
    assert!(loaded.work.doc.stories[b.active].paragraphs[1].serial > spent);
    drop((app, loaded));
    ok(fs::remove_file(path))
}
#[test]
fn failed_backup_leaves_live_frame_retryable() -> R<()> {
    use winit::event::{DeviceId, ElementState};
    let cap = capture()?;
    let mut app = issue(&cap)?;
    let dir = std::env::temp_dir().join(format!("verity-retry-{}", uid()));
    ok(fs::create_dir(&dir))?;
    let file = dir.join("proof.v11");
    let backup = dir.join("proof.v11.bak");
    app.book.as_mut().unwrap().write(&app.editor, &file)?;
    let before = ok(fs::read(&file))?;
    let original = app.book.as_ref().unwrap().work.live.document.clone();
    app.view = View {
        size: (1280, 880),
        offset: (320, 20),
        scale: 100,
        paper_size: (640, 840),
    };
    let mouse = |x| Event::CursorMoved {
        device_id: DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(x, 668. + f64::from(bar::MAGAZINE_HEIGHT)),
    };
    let button = |state| Event::MouseInput {
        device_id: DeviceId::dummy(),
        state,
        button: MouseButton::Left,
    };
    app.input(mouse(914.))?;
    app.input(button(ElementState::Pressed))?;
    app.input(mouse(860.))?;
    assert_eq!(app.book.as_ref().unwrap().work.live.document, original);
    assert!(
        app.book
            .as_mut()
            .unwrap()
            .write(&app.editor, &file)
            .is_err()
    );
    app.input(button(ElementState::Released))?;
    let b = app.book.as_mut().unwrap();
    assert_ne!(b.work.live.document, original);
    ok(fs::create_dir(&backup))?;
    assert!(b.write(&app.editor, &file).is_err());
    assert!(b.changes.dirty);
    assert_eq!(ok(fs::read(&file))?, before);
    ok(fs::remove_dir(&backup))?;
    b.write(&app.editor, &file)?;
    assert!(!b.changes.dirty);
    let (mut reloaded, mut e) = Book::load(&cap, Some(file.clone()))?;
    reloaded.focus(&mut e, 2, b.active)?;
    assert_eq!(reloaded.work.live.document, b.work.live.document);
    e.history(false)?;
    reloaded.publish(&e)?;
    assert_eq!(reloaded.work.live.document, original);
    e.history(true)?;
    reloaded.publish(&e)?;
    assert_eq!(reloaded.work.live.document, b.work.live.document);
    drop((app, reloaded));
    ok(fs::remove_file(file))?;
    ok(fs::remove_file(backup))?;
    ok(fs::remove_dir(dir))
}
#[test]
fn durable_artwork_and_complete_reads() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    let folder = std::env::temp_dir().join(format!("verity-art-{}", uid()));
    ok(fs::create_dir(&folder))?;
    let file = folder.join("issue.v11");
    let backup = folder.join("issue.v11.bak");
    let start = b.work.doc.pages[0].clone();
    let asset = start
        .objects
        .iter()
        .find_map(|o| o.asset.as_ref())
        .ok_or("Missing image")?;
    let raw = ok(STANDARD.decode(&b.work.doc.assets[asset]))?;
    b.import(&raw)?;
    let added = b.work.doc.pages[0].clone();
    b.write(&e, &file)?;
    b.import(&raw)?;
    let replaced = b.work.doc.pages[0].clone();
    b.write(&e, &file)?;
    let previous = ok(fs::read(&file))?;
    let i = b.selected().unwrap();
    b.work.doc.pages[0].objects[i].fit = false;
    b.write(&e, &file)?;
    let fitted = b.work.doc.pages[0].clone();
    let writer = b.disk.writer.as_ref().unwrap();
    println!(
        "journal {} bytes, read {} including backup and both tails, appended {}",
        previous.len(),
        writer.verified_bytes(),
        b.disk.last_bytes
    );
    // The old backup plus its verified catch-up equals the prior primary.
    // Read both complete prefixes and every byte added by this save.
    assert_eq!(
        writer.verified_bytes(),
        2 * previous.len() as u64 + b.disk.last_bytes as u64
    );
    assert_eq!(ok(fs::read(&backup))?, previous);
    assert_eq!(b.disk.hash, fingerprint(&ok(fs::read(&file))?));
    b.write(&e, &file)?;
    assert_eq!(b.disk.last_bytes, 0);
    let unchanged = ok(fs::metadata(&file))?.len();
    assert_eq!(b.disk.writer.as_ref().unwrap().verified_bytes(), unchanged);
    assert_eq!(ok(fs::read(&backup))?, previous);
    b.work.doc.pages[0].paper = 0x334455;
    b.write(&e, &file)?;
    let reads = b.disk.writer.as_ref().unwrap().verified_bytes();
    println!("warm save verified {reads} appended {}", b.disk.last_bytes);
    assert_eq!(reads, 2 * unchanged + b.disk.last_bytes as u64);
    assert_eq!(ok(fs::metadata(&backup))?.len(), unchanged);
    assert_eq!(b.disk.hash, fingerprint(&ok(fs::read(&file))?));
    let painted = b.work.doc.pages[0].clone();

    b.object_history(&mut e, false)?;
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    assert!(b.work.doc.pages[0] == fitted);
    b.object_history(&mut e, true)?;
    assert!(b.work.doc.pages[0] == painted);
    for expected in [&fitted, &replaced, &added, &start] {
        b.object_history(&mut e, false)?;
        assert!(&b.work.doc.pages[0] == expected);
    }
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    for expected in [&added, &replaced, &fitted, &painted] {
        b.object_history(&mut e, true)?;
        assert!(&b.work.doc.pages[0] == expected);
    }
    b.object_history(&mut e, false)?;
    b.work.doc.pages[0].paper = 0xabcdef;
    b.write(&e, &file)?;
    assert!(!b.work.art.available(true));
    let mut bad = ok(fs::read(&file))?;
    bad[190000] ^= 1;
    assert!(magazine::read(&bad).is_err());
    drop(b);
    ok(fs::remove_file(file))?;
    ok(fs::remove_file(backup))?;
    ok(fs::remove_dir(folder))
}

mod cl22;
