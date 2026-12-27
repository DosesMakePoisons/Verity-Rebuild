use super::*;

#[test]
fn pages_dock_real_input_and_restart() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("pages.v11");
    a.book.as_mut().unwrap().write(&a.editor, &path)?;
    a.preview_screen(&dir.join("dock.png"))?;
    dock_drag(&mut a, (82, 56), (82, 56))?;
    assert_eq!(
        a.book.as_ref().unwrap().work.paging.order,
        [0, 1, 2, 8, 3, 4, 5, 6, 7]
    );
    a.set_mode(Mode::Text);
    type_in(&mut a, "New section")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(
        navigation::headline(&b.work.doc.stories[b.active]),
        "New section"
    );
    b.write(&a.editor, &path)?;
    dock_drag(&mut a, (133, 56), (133, 56))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 2, 8, 9, 3, 4, 5, 6, 7]);
    assert_eq!(
        navigation::headline(&b.work.doc.stories[b.active]),
        "New section"
    );
    move_pointer(&mut a, (102, 345))?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (83, 113))?;
    a.preview_screen(&dir.join("drag.png"))?;
    hold(&mut a, false)?;
    assert_eq!(
        a.book.as_ref().unwrap().work.paging.order,
        [9, 0, 1, 2, 8, 3, 4, 5, 6, 7]
    );
    dock_drag(&mut a, (192, 56), (192, 56))?;
    assert_eq!(
        a.book.as_ref().unwrap().work.paging.order,
        [0, 1, 2, 8, 3, 4, 5, 6, 7]
    );
    shortcut(&mut a, "z")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.paging.order, [9, 0, 1, 2, 8, 3, 4, 5, 6, 7]);
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.page, 9);
    assert_eq!(b.work.paging.order, [9, 0, 1, 2, 8, 3, 4, 5, 6, 7]);
    b.object_history(&mut e, true)?;
    assert_eq!(b.work.paging.order, [0, 1, 2, 8, 3, 4, 5, 6, 7]);
    Ok(())
}
#[test]
fn pages_duplicate_every_sheet() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    for n in 0..8 {
        println!("copy {n}");
        a.visit(n)?;
        a.page_action(pages::Action::Duplicate)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.page, 8 + n);
        assert_eq!(b.work.paging.order[b.work.rank(n) + 1], 8 + n);
    }
    let path = dir.join("copies.v11");
    let b = a.book.as_mut().unwrap();
    b.write(&a.editor, &path)?;
    drop(a);
    let (b, e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.work.total(), 16);
    b.export_pages(&e, &dir)?;
    Ok(())
}

#[test]
fn pages_contents_reorder_delete_undo() -> R<()> {
    use pages::Action::*;
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(Dest(36, None))?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.execute(workspace::Do::Spreads)?;
    a.page_action(Move(5, 2, false))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 8, 5, 2, 3, 4, 6, 7]);
    assert_eq!(b.folio(&a.docks), "4 - 5");
    assert_eq!(b.work.entries(3)[0].0.0, 36);
    assert!(b.partition(&b.work.doc.stories[10])?.0[0].starts_with("04"));
    let mut t = b.work.doc.stories[11].clone();
    b.field(11)?.unwrap().snapshot(&mut t)?;
    assert!(navigation::headline(&t).starts_with("See page 4"));
    a.capture_screen(&dir.join("reordered.png"), a.view)?;
    a.page_action(Delete)?;
    let b = a.book.as_ref().unwrap();
    assert!(!b.work.paging.order.contains(&5));
    assert!(b.field(11).is_err());
    assert!(!b.work.entries(3).iter().any(|(d, _)| d.0 == 36));
    shortcut(&mut a, "z")?;
    assert_eq!(
        a.book.as_ref().unwrap().work.paging.order,
        [0, 1, 8, 5, 2, 3, 4, 6, 7]
    );
    shortcut(&mut a, "y")?;
    assert!(!a.book.as_ref().unwrap().work.paging.order.contains(&5));
    shortcut(&mut a, "z")?;
    a.page_action(Move(1, 7, true))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.work.paging.order.ends_with(&[1, 8]));
    assert_eq!(b.work.number(5), 2);
    b.field(11)?.unwrap().snapshot(&mut t)?;
    assert!(navigation::headline(&t).starts_with("See page 2"));
    a.visit(1)?;
    a.page_action(Delete)?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 7);
    Ok(())
}
#[test]
fn pages_delete_to_one_and_restore() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("one.v11");
    for i in 0..7 {
        a.visit(i)?;
        a.page_action(pages::Action::Delete)?;
    }
    assert!(a.page_action(pages::Action::Delete).is_err());
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.paging.order, [7]);
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.page, 7);
    assert_eq!(b.work.paging.order, [7]);
    b.export_pages(&e, &dir)?;
    for _ in 0..7 {
        b.object_history(&mut e, false)?;
    }
    assert_eq!(b.work.paging.order, (0..8).collect::<Vec<_>>());
    Ok(())
}

#[test]
fn pages_spread_drag_cancel_and_insert() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.execute(workspace::Do::Spreads)?;
    let before = bytes(&mut a)?;
    dock_drag(&mut a, (178, 230), (420, 270))?;
    assert!(bytes(&mut a)? == before);
    dock_drag(&mut a, (178, 230), (193, 345))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 3, 4, 2, 5, 6, 7]);
    assert_eq!(b.folio(&a.docks), "4 - 5");
    a.preview_screen(&dir.join("spreads.png"))?;
    shortcut(&mut a, "z")?;
    assert_eq!(
        a.book.as_ref().unwrap().work.paging.order,
        (0..8).collect::<Vec<_>>()
    );
    shortcut(&mut a, "y")?;
    assert_eq!(
        a.book.as_ref().unwrap().work.paging.order,
        [0, 1, 3, 4, 2, 5, 6, 7]
    );
    Ok(())
}
#[test]
fn pages_automatic_replacement_copy_and_undo() -> R<()> {
    use pages::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.visit(8)?;
    a.page_action(Delete)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 9, 2, 3, 4, 5, 6, 7]);
    assert_eq!(continued(b, 9)?.len(), 2);
    shortcut(&mut a, "z")?;
    assert_eq!(
        a.book.as_ref().unwrap().work.paging.order,
        [0, 1, 8, 2, 3, 4, 5, 6, 7]
    );
    a.visit(8)?;
    a.page_action(Duplicate)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), 10);
    assert_eq!(b.work.paging.order[3], 10);
    Ok(())
}

#[test]
fn pages_duplicate_thread_heading_and_inline() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.editor.place_test_caret(0, 0)?;
    a.mark_paragraph(2)?;
    a.jump_heading(26)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(threads::Dest(36, None))?;
    a.page_action(pages::Action::Duplicate)?;
    let b = a.book.as_ref().unwrap();
    let (d, _) = b
        .work
        .entries(3)
        .into_iter()
        .find(|(d, _)| d.1 == Some(0) && b.work.location(*d).0 == 8)
        .ok_or("Missing copied heading")?;
    let t = &b.work.doc.stories[d.0];
    assert!(b.inline_at(t, (0, 4)) == Some(threads::Dest(36, None)));
    assert_ne!(t.id, b.work.doc.stories[26].id);
    let original = navigation::headline(&b.work.doc.stories[26]);
    a.jump_dest(d)?;
    a.set_mode(Mode::Text);
    key(&mut a, N::Delete)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(navigation::headline(&b.work.doc.stories[26]), original);
    let path = transform_dir()?.join("linked.v11");
    b.write(&a.editor, &path)?;
    drop(a);
    let (b, _) = Book::load(&cap, Some(path))?;
    assert!(
        b.work
            .entries(3)
            .iter()
            .any(|(d, _)| d.1 == Some(0) && b.work.location(*d).0 == 8)
    );
    Ok(())
}
