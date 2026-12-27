use super::*;
mod cl17;
mod numbering;

#[test]
fn author_fields_roundtrip() -> R<()> {
    use fields::Role;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.visit(5)?;
    a.jump_heading(37)?;
    studio_press(&mut a, 602, 882)?;
    a.capture_screen(&dir.join("fields.png"), a.view)?;
    studio_press(&mut a, 533, 175)?;
    let b = a.book.as_ref().unwrap();
    assert!(matches!(
        b.work.role(&b.work.doc.stories[37]),
        Some(Role::Heading(2))
    ));
    shortcut(&mut a, "z")?;
    assert!(a.book.as_ref().unwrap().work.doc.pages[5].fields.is_empty());
    shortcut(&mut a, "y")?;
    a.visit(7)?;
    a.execute(workspace::Do::AddText)?;
    a.tool(Tool::Set(Format::Color(11)))?;
    let toc = a.book.as_ref().unwrap().active;
    field_menu(&mut a, "contents")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.headings(3), vec![23, 32, 36, 37, 45]);
    assert!(matches!(
        b.work.role(&b.work.doc.stories[toc]),
        Some(Role::Contents(3))
    ));
    for (i, n) in [(0, "42"), (1, "582"), (2, "205")] {
        a.choose_field(i);
        type_in(&mut a, n)?;
        key(&mut a, N::Enter)?;
    }
    a.capture_screen(&dir.join("contents.png"), a.view)?;
    a.execute(workspace::Do::Preview)?;
    let (x, y) = View::portrait((1280, 824)).screen(76, 662);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(5));
    key(&mut a, N::Escape)?;
    a.jump_heading(11)?;
    studio_press(&mut a, 602, 882)?;
    studio_press(&mut a, 530, 386)?;
    a.capture_screen(&dir.join("target.png"), a.view)?;
    type_in(&mut a, "sea glass")?;
    key(&mut a, N::Enter)?;
    a.execute(workspace::Do::Preview)?;
    let (x, y) = View::portrait((1280, 824)).screen(154, 480);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(5));
    key(&mut a, N::Escape)?;
    a.jump_heading(21)?;
    field_menu(&mut a, "running latest")?;
    a.jump_heading(22)?;
    field_menu(&mut a, "page number of")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.target(&b.work.doc.stories[11]), Some(37));
    assert_eq!(b.target(&b.work.doc.stories[21]), Some(23));
    let file = dir.join("fields.v11");
    b.write(&a.editor, &file)?;
    let first = b.export_pages(&a.editor, &dir)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    let again = b.export_pages(&e, &dir)?;
    for i in 1..=8 {
        let name = format!("page-{i:02}.png");
        assert!(ok(fs::read(first.join(&name)))? == ok(fs::read(again.join(&name)))?);
    }
    assert_eq!(b.work.doc.stories[toc].paragraphs[0].text, "Type here");
    assert!(matches!(
        b.work.role(&b.work.doc.stories[22]),
        Some(Role::Number(true))
    ));
    b.object_history(&mut e, false)?;
    assert!(b.work.role(&b.work.doc.stories[22]).is_none());
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    b.object_history(&mut e, true)?;
    assert!(matches!(
        b.work.role(&b.work.doc.stories[22]),
        Some(Role::Number(true))
    ));
    Ok(())
}

#[test]
fn author_roles_depth_overflow_and_missing_reference() -> R<()> {
    use fields::{Action, Role};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    assert!(a.assign(Action::Heading(2)).is_err());
    a.jump_heading(37)?;
    a.assign(Action::Heading(3))?;
    a.jump_heading(21)?;
    a.assign(Action::Reference(37, true))?;
    a.jump_heading(22)?;
    a.assign(Action::Number(false))?;
    a.assign(Action::Contents(3))?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 9);
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 8);
    let b = a.book.as_ref().unwrap();
    assert!(matches!(
        b.work.role(&b.work.doc.stories[22]),
        Some(Role::Number(false))
    ));
    assert_eq!(b.work.headings(2), vec![23, 32, 36, 45]);
    assert_eq!(b.work.headings(3), vec![23, 32, 36, 37, 45]);
    a.jump_heading(37)?;
    shortcut(&mut a, "a")?;
    type_in(&mut a, "Pebbles")?;
    let b = a.book.as_ref().unwrap();
    let t = &b.work.doc.stories[21];
    assert_eq!(b.resolve(t, b.work.role(t).unwrap())?, vec!["Pebbles"]);
    a.assign(Action::Plain)?;
    let b = a.book.as_ref().unwrap();
    assert!(b.field(21).is_err());
    let dir = transform_dir()?;
    assert!(b.export_pages(&a.editor, &dir).is_err());
    assert!(ok(fs::read_dir(&dir))?.next().is_none());
    shortcut(&mut a, "z")?;
    assert!(a.book.as_ref().unwrap().field(21)?.is_some());
    a.jump_heading(22)?;
    a.assign(Action::Default)?;
    assert!(a.book.as_ref().unwrap().work.doc.pages[2].fields.len() == 1);
    Ok(())
}

#[test]
fn threads_heading_inline_origin_and_restart() -> R<()> {
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.editor.place_test_caret(3, 0)?;
    a.book.as_mut().unwrap().follow(&mut a.editor)?;
    field_menu(&mut a, "paragraph heading 2")?;
    let dest = Dest(26, Some(3));
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.location(dest).0, 3);
    assert!(b.work.entries(2).contains(&(dest, 2)));
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    field_menu(&mut a, "inline we find")?;
    let check = |a: &App, offset| {
        let b = a.book.as_ref().unwrap();
        assert!(b.inline_at(&b.work.doc.stories[11], (0, offset)) == Some(dest));
    };
    check(&a, 2);
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert!(b.inline_at(&b.work.doc.stories[11], (0, 2)).is_none());
    shortcut(&mut a, "y")?;
    check(&a, 2);
    a.editor.place_test_caret(0, 0)?;
    type_in(&mut a, "é ")?;
    check(&a, 5);
    let file = dir.join("linked.v11");
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    a.execute(workspace::Do::Preview)?;
    a.capture_screen(&dir.join("inline.png"), a.view)?;
    let (x, y) = View::portrait((1280, 824)).screen(184, 477);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(3));
    key(&mut a, N::Escape)?;
    a.jump_dest(dest)?;
    assert_eq!(a.editor.cursor_source(), (3, 0));
    drop(a);
    let (b, _e) = Book::load(&cap, Some(file))?;
    assert!(b.inline_at(&b.work.doc.stories[11], (0, 5)) == Some(dest));
    assert_eq!(b.work.location(dest).0, 3);
    Ok(())
}
#[test]
fn threads_contents_continues_and_refills() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.jump_heading(10)?;
    field_menu(&mut a, "start flowing")?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 9);
    a.visit(3)?;
    a.execute(workspace::Do::AddText)?;
    let next = a.book.as_ref().unwrap().active;
    field_menu(&mut a, "continue contents")?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 8);
    let b = a.book.as_ref().unwrap();
    let (_, first) = b.partition(&b.work.doc.stories[10])?;
    let (_, second) = b.partition(&b.work.doc.stories[next])?;
    assert_eq!(first.len(), 2);
    assert_eq!(second.len(), 2);
    assert!(
        first
            .iter()
            .chain(&second)
            .copied()
            .eq(b.work.entries(3).into_iter().map(|e| e.0))
    );
    a.execute(workspace::Do::Preview)?;
    let (x, y) = View::portrait((1280, 824)).screen(125, 316);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(5));
    key(&mut a, N::Escape)?;
    a.jump_heading(10)?;
    a.enter_select();
    number(&mut a, 3, "40")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.partition(&b.work.doc.stories[next])?.1.len(), 3);
    let path = dir.join("chain.v11");
    b.write(&a.editor, &path)?;
    drop(a);
    let (b, _e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.partition(&b.work.doc.stories[next])?.1.len(), 3);
    Ok(())
}

#[test]
fn threads_reflow_updates_reference_and_undo() -> R<()> {
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let d = Dest(26, Some(2));
    a.editor.place_test_caret(2, 0)?;
    a.mark_paragraph(2)?;
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(d)?;
    let verify = |a: &App, num: usize| -> R<()> {
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.work.location(d).0 + 1, num);
        let mut t = b.work.doc.stories[11].clone();
        b.field(11)?.unwrap().snapshot(&mut t)?;
        assert!(t.paragraphs[0].text.starts_with(&format!("See page {num}")));
        Ok(())
    };
    verify(&a, 3)?;
    a.jump_dest(d)?;
    a.enter_select();
    number(&mut a, 3, "192")?;
    verify(&a, 4)?;
    shortcut(&mut a, "z")?;
    verify(&a, 3)?;
    shortcut(&mut a, "y")?;
    verify(&a, 4)?;
    a.jump_dest(d)?;
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    assert_eq!(a.editor.cursor_source(), (2, 0));
    Ok(())
}
#[test]
fn threads_inline_in_linked_story_survives_split() -> R<()> {
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let d = Dest(32, None);
    a.editor.place_test_caret(0, 12)?;
    a.insert_link(d)?;
    let linked = |a: &App, j, byte| {
        let b = a.book.as_ref().unwrap();
        b.inline_at(&b.work.doc.stories[26], (j, byte)) == Some(d)
    };
    assert!(linked(&a, 0, 13));
    a.editor.place_test_caret(0, 12)?;
    key(&mut a, N::Enter)?;
    assert!(linked(&a, 1, 1));
    key(&mut a, N::Backspace)?;
    assert!(linked(&a, 0, 13));
    a.editor.place_test_caret(0, 12)?;
    type_in(&mut a, "See page 5")?;
    assert!(!linked(&a, 0, 13));
    assert!(linked(&a, 0, 23));
    key(&mut a, N::Delete)?;
    assert!(!linked(&a, 0, 23));
    shortcut(&mut a, "z")?;
    assert!(linked(&a, 0, 23));
    Ok(())
}

#[test]
fn threads_compact_workspace_and_blank_continuation() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    a.view = View::portrait((1280, 764));
    a.capture_screen(&dir.join("compact.png"), a.view)?;
    a.jump_heading(23)?;
    a.assign(fields::Action::Start(3))?;
    a.visit(3)?;
    a.execute(workspace::Do::AddText)?;
    let next = a.book.as_ref().unwrap().active;
    a.assign(fields::Action::Continue(23))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.partition(&b.work.doc.stories[next])?.1.is_empty());
    assert!(b.field(next)?.is_some());
    Ok(())
}
