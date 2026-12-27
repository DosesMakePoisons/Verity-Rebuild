use super::*;

#[test]
fn insert_table_pages_and_history() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("tables.v11");
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let n = b.page;
    let mut m = insert::Model::new("Table");
    let id = uid();
    let original = b.work.total();
    m.rows.resize(52, m.rows[1].clone());
    b.install(&a.editor, m.clone(), id.clone())?;
    let count = b.work.insert_parts(&id).len();
    assert!(count > 1);
    assert_eq!(b.work.total(), original + count - 1);
    let old = b.work.doc.pages[n].clone();
    b.write(&a.editor, &path)?;
    let assets = b.work.doc.assets.len();
    let start = std::time::Instant::now();
    b.edit_group(&a.editor, m.clone(), id.clone())?;
    println!(
        "unchanged apply {:?}, added assets {}",
        start.elapsed(),
        b.work.doc.assets.len() - assets
    );
    assert_eq!(b.work.doc.assets.len(), assets);
    assert!(!b.changes.dirty);
    a.enter_select();
    a.capture_screen(&dir.join("table.png"), a.view)?;
    let b = a.book.as_mut().unwrap();
    m.rows[1][2] = "231".into();
    b.edit_group(&a.editor, m, id.clone())?;
    let updated = b.work.doc.pages[n].clone();
    assert!(updated != old);
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert!(b.work.doc.pages[n] == updated);
    assert_eq!(b.work.insert_parts(&id).len(), count);
    b.object_history(&mut e, false)?;
    assert!(b.work.doc.pages[n] == old);
    b.object_history(&mut e, false)?;
    assert_eq!(b.work.total(), original);
    b.object_history(&mut e, true)?;
    b.object_history(&mut e, true)?;
    assert!(b.work.doc.pages[n] == updated);
    assert_eq!(b.work.insert_parts(&id).len(), count);
    Ok(())
}
#[test]
fn insert_slash_and_literal() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.execute(workspace::Do::AddText)?;
    type_in(&mut a, "1/2 https://verity.test ")?;
    type_in(&mut a, "/")?;
    assert!(a.bar.palette.is_some());
    let dir = transform_dir()?;
    a.capture_screen(&dir.join("insert.png"), a.view)?;
    type_in(&mut a, "text")?;
    let old = a.book.as_ref().unwrap().work.doc.stories.len();
    key(&mut a, N::Enter)?;
    assert_eq!(a.book.as_ref().unwrap().work.doc.stories.len(), old + 1);
    type_in(&mut a, "Local ")?;
    type_in(&mut a, "/")?;
    type_in(&mut a, "etc")?;
    assert_eq!(current(&mut a)?.paragraphs[0].text, "Local /etc");
    Ok(())
}

#[test]
fn insert_shortcuts_and_print() -> R<()> {
    use workspace::Do;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.mods = ModifiersState::CONTROL | ModifiersState::ALT;
    for (k, kind) in [
        ("t", "Table"),
        ("g", "Graph"),
        ("c", "Code"),
        ("b", "Callout"),
    ] {
        assert!(
            matches!(a.insert_key_action(&K::Character(k.into()),None),Some(Do::Insert(name)) if name.name()==kind)
        )
    }
    a.mods = ModifiersState::ALT;
    assert!(matches!(
        a.insert_key_action(&K::Character("m".into()), None),
        Some(Do::Insert(insert::Kind::Equation))
    ));
    a.mods = ModifiersState::empty();
    let path = transform_dir()?.join("print.v11");
    let b = a.book.as_mut().unwrap();
    let before = asset_render(b, &a.editor)?;
    let mut m = insert::Model::new("Table");
    let id = uid();
    b.install(&a.editor, m.clone(), id.clone())?;
    let after = asset_render(b, &a.editor)?;
    assert!(before != after);
    m.rows[1][0] = "=A2".into();
    assert!(b.edit_group(&a.editor, m, id).is_err());
    assert!(after == asset_render(b, &a.editor)?);
    b.write(&a.editor, &path)?;
    drop(a);
    let (b, e) = Book::load(&cap, Some(path))?;
    assert!(asset_render(&b, &e)? == after);
    Ok(())
}
