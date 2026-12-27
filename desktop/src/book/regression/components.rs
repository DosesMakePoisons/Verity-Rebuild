use super::*;
mod cl18;

#[test]
fn library_components_dock_history() -> R<()> {
    use library::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("linked.v11");
    for pos in [(194, 17), (140, 493), (155, 61), (145, 91)] {
        dock_drag(&mut a, pos, pos)?
    }
    assert!(a.book.as_ref().unwrap().work.doc.pages[2].defines());
    a.visit(4)?;
    a.library_action(Place(0))?;
    a.capture_screen(&dir.join("library.png"), a.view)?;
    let b = a.book.as_mut().unwrap();
    let j = b.work.doc.pages[4].objects.len() - 1;
    let local = &mut b.work.doc.pages[4].objects[j];
    local.rect[0] += 2;
    let rect = local.rect;
    b.write(&a.editor, &path)?;
    a.library_action(Source(0))?;
    let b = a.book.as_mut().unwrap();
    let old = b.work.doc.pages[4].objects[j].clone();
    let bytes = ok(STANDARD.decode(&b.work.doc.assets["2"]))?;
    b.import_named(&bytes, "Signal.png".into())?;
    let new = b.work.doc.pages[4].objects[j].clone();
    assert_eq!(new.rect, rect);
    assert_eq!(new.id, old.id);
    assert_ne!(new.asset, old.asset);
    assert_eq!(new.asset, b.work.doc.pages[2].objects[1].asset);
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert!(b.work.doc.pages[4].objects[j] == new);
    b.object_history(&mut e, false)?;
    assert!(b.work.doc.pages[4].objects[j] == old);
    assert_eq!(b.work.doc.pages[2].objects[1].asset, old.asset);
    b.object_history(&mut e, true)?;
    assert!(b.work.doc.pages[4].objects[j] == new);
    Ok(())
}
#[test]
fn library_duplicate_detach() -> R<()> {
    use library::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(assets::Action::Jump(2, 1))?;
    a.library_action(Create(false))?;
    assert!(a.page_action(pages::Action::Delete).is_err());
    a.page_action(pages::Action::Duplicate)?;
    a.asset_action(assets::Action::Jump(8, 1))?;
    a.asset_action(assets::Action::Caption(assets::Caption::Title))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.work.doc.pages[8].objects[1].photo == b.work.doc.pages[2].objects[1].photo);
    a.library_action(Detach)?;
    a.asset_action(assets::Action::Caption(assets::Caption::Off))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.work.doc.pages[8].objects[1].photo != b.work.doc.pages[2].objects[1].photo);
    library::validate(&b.work.doc)
}
fn projection(b: &Book, i: usize) -> R<ParagraphData> {
    let mut t = b.work.doc.stories[i].clone();
    b.field(i)?.ok_or("Missing link")?.snapshot(&mut t)?;
    Ok(t.paragraphs.remove(0))
}
#[test]
fn library_type_and_style() -> R<()> {
    use library::Action::*;
    let cap = capture()?;
    for style in [false, true] {
        let mut a = issue(&cap)?;
        let path = transform_dir()?.join("type.v11");
        a.execute(workspace::Do::AddText)?;
        type_in(&mut a, "Source")?;
        a.library_action(Create(style))?;
        a.visit(4)?;
        a.execute(workspace::Do::AddText)?;
        type_in(&mut a, "Local")?;
        let i = a.book.as_ref().unwrap().active;
        a.library_action(Bind(0))?;
        a.library_action(Source(0))?;
        a.set_mode(Mode::Text);
        shortcut(&mut a, "a")?;
        type_in(&mut a, "Café")?;
        shortcut(&mut a, "a")?;
        a.tool(Tool::Set(Format::Color(11)))?;
        let b = a.book.as_mut().unwrap();
        b.publish(&a.editor)?;
        let p = projection(b, i)?;
        assert_eq!(p.text, if style { "Local" } else { "Café" });
        assert_eq!(p.runs[0].4, 11);
        b.write(&a.editor, &path)?;
        drop(a);
        let (b, _e) = Book::load(&cap, Some(path))?;
        assert_eq!(projection(&b, i)?.text, p.text);
        assert_eq!(b.work.doc.stories[i].paragraphs[0].text, "Local");
    }
    Ok(())
}

#[test]
fn library_image_style_keeps_local_asset() -> R<()> {
    use assets::Action;
    use library::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(Action::Jump(2, 1))?;
    a.library_action(Create(true))?;
    let b = a.book.as_ref().unwrap();
    let (n, i) = b
        .work
        .placements()
        .into_iter()
        .find(|&(n, i)| {
            n != 2 && b.work.doc.pages[n].objects[i].asset != b.work.doc.pages[2].objects[1].asset
        })
        .unwrap();
    let old = b.work.doc.pages[n].objects[i].clone();
    a.asset_action(Action::Jump(n, i))?;
    a.library_action(Bind(0))?;
    assert!(a.library_action(Create(false)).is_err());
    a.library_action(Source(0))?;
    a.asset_action(Action::Fit(false))?;
    a.asset_action(Action::Fit(true))?;
    a.asset_action(Action::Caption(assets::Caption::Details))?;
    let b = a.book.as_ref().unwrap();
    let obj = &b.work.doc.pages[n].objects[i];
    assert_eq!(obj.asset, old.asset);
    assert_eq!(obj.rect, old.rect);
    assert!(obj.fit && obj.photo.caption == assets::Caption::Details);
    a.library_action(Detach)?;
    assert!(
        a.book
            .as_ref()
            .unwrap()
            .work
            .doc
            .pages
            .iter()
            .all(|p| p.shared.is_empty())
    );
    Ok(())
}
#[test]
fn library_page_undo_redo_and_reopen() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let path = transform_dir()?.join("page.v11");
    a.asset_action(assets::Action::Jump(2, 1))?;
    a.library_action(library::Action::Create(false))?;
    a.page_action(pages::Action::Duplicate)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.total(), 9);
    b.object_history(&mut a.editor, false)?;
    assert_eq!(b.work.total(), 8);
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.doc.pages.iter().all(|p| p.shared.is_empty()));
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    b.object_history(&mut e, true)?;
    b.object_history(&mut e, true)?;
    assert_eq!(b.work.total(), 9);
    assert_eq!(b.work.doc.pages[8].shared.len(), 1);
    library::validate(&b.work.doc)
}
