use super::*;

#[test]
fn studio_transform_mixed_reopen_and_reverse() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let file = dir.join("test.v11");
    let initial = caption(&a).rect;
    studio_press(&mut a, 30, 476)?;
    assert!(a.transforming());
    pick(&mut a, 250, 300, false)?;
    pick(&mut a, 100, 501, true)?;
    number(&mut a, 0, "52")?;
    assert_eq!(page_art(&a).rect[0], 52);
    assert_eq!(caption(&a).rect[0], 52);
    shortcut(&mut a, "z")?;
    assert_eq!(caption(&a).rect, initial);
    assert_eq!(page_art(&a).rect[0], 44);
    shortcut(&mut a, "y")?;
    number(&mut a, 4, "5.5")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.doc.pages[2].angles.len(), 2);
    let turned = caption(&a).rect;
    a.preview_screen(&dir.join("group.png"))?;
    let pixels = workspace_pixels(&a)?;
    let before = full_page(&a, 2)?;
    let exported = a.book.as_ref().unwrap().export_pages(&a.editor, &dir)?;
    let image = ok(image::open(exported.join("page-03.png")))?.to_rgb8();
    assert!(
        image
            .pixels()
            .zip(&before)
            .all(|(p, n)| p.0 == n.to_be_bytes()[1..])
    );
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    b.go(&mut e, 2)?;
    let mut restored = issue(&cap)?;
    restored.book = Some(b);
    restored.editor = e;
    assert!(before == full_page(&restored, 2)?);
    restored.bar.proof = Some(2);
    restored.preview_screen(&dir.join("proof.png"))?;
    assert!(pixels != workspace_pixels(&restored)?);
    restored.bar.proof = None;
    let mut b = restored.book.take().unwrap();
    let mut e = restored.editor;
    let saved = b.serialize(&e)?;
    assert_eq!(b.work.doc.pages[2].angles.len(), 2);
    b.object_history(&mut e, false)?;
    assert!(b.work.doc.pages[2].angles.is_empty());
    b.object_history(&mut e, false)?;
    assert_eq!(b.work.doc.pages[2].objects[1].rect[0], 44);
    b.object_history(&mut e, true)?;
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    b.object_history(&mut e, true)?;
    assert_eq!(
        b.work
            .doc
            .stories
            .iter()
            .flat_map(|s| &s.frames)
            .find(|f| f.page == 2 && f.anchor.is_some())
            .unwrap()
            .rect,
        turned
    );
    assert!(saved == b.serialize(&e)?);
    Ok(())
}
#[test]
fn studio_transform_text_resize_align_and_refuse() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.enter_select();
    number(&mut a, 2, "557")?;
    number(&mut a, 3, "236")?;
    let current = |a: &App| {
        a.book.as_ref().unwrap().work.doc.stories[a.book.as_ref().unwrap().active].frames[0].rect
    };
    assert_eq!(current(&a), [44, 532, 557, 236]);
    studio_press(&mut a, 255, 101)?;
    assert_eq!(current(&a), [41, 532, 557, 236]);
    let saved = bytes(&mut a)?;
    assert!(number(&mut a, 2, "48").is_err());
    assert!(bytes(&mut a)? == saved);
    assert!(number(&mut a, 0, "650").is_err());
    assert!(bytes(&mut a)? == saved);
    shortcut(&mut a, "z")?;
    assert_eq!(current(&a), [44, 532, 557, 236]);
    number(&mut a, 4, "-3.5")?;
    key(&mut a, N::Escape)?;
    assert!(!a.transforming());
    pick(&mut a, 110, 600, false)?;
    let before = bytes(&mut a)?;
    type_in(&mut a, "a")?;
    assert!(bytes(&mut a)? != before);
    shortcut(&mut a, "z")?;
    assert!(bytes(&mut a)? == before);
    Ok(())
}
#[test]
fn studio_transform_group_alignment_and_edit_cancel() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.enter_select();
    pick(&mut a, 240, 350, false)?;
    pick(&mut a, 70, 501, true)?;
    studio_press(&mut a, 350, 101)?;
    assert_eq!(caption(&a).rect[0], 46);
    assert_eq!(page_art(&a).rect[0], 44);
    studio_press(&mut a, 217, 66)?;
    type_in(&mut a, "20")?;
    key(&mut a, N::Escape)?;
    assert_eq!(page_art(&a).rect[0], 44);
    key(&mut a, N::ArrowDown)?;
    assert_eq!(page_art(&a).rect[1], 232);
    assert_eq!(caption(&a).rect[1], 488);
    Ok(())
}
