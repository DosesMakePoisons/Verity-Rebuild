use super::*;

#[test]
fn front_journal_and_edit_protection() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let file = dir.join("edited.v11");
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(
        b.step_from(&a.docks, 1, verity_studio::pages::commands::Step::Next),
        8
    );
    assert_eq!(
        b.step_from(&a.docks, 2, verity_studio::pages::commands::Step::Previous),
        8
    );
    b.write(&a.editor, &file)?;
    a.visit(8)?;
    a.editor.select_all()?;
    type_in(&mut a, "More in this issue")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(
        navigation::headline(&b.work.doc.stories[b.active]),
        "More in this issue"
    );
    b.write(&a.editor, &file)?;
    a.execute(workspace::Do::Spreads)?;
    assert_eq!(a.book.as_ref().unwrap().folio(&a.docks), "2 - 3");
    a.capture_screen(&dir.join("spread.png"), a.view)?;
    a.execute(workspace::Do::Spreads)?;
    a.jump_heading(10)?;
    a.enter_select();
    number(&mut a, 3, "145")?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.total(), 9);
    assert!(continued(b, 8)?.is_empty());
    b.write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    assert_eq!(b.work.paging.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    b.go(&mut e, 8)?;
    assert_eq!(
        navigation::headline(&b.work.doc.stories[b.active]),
        "More in this issue"
    );
    Ok(())
}
#[test]
fn front_two_digit_links() -> R<()> {
    use threads::Dest;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(7)?;
    a.execute(workspace::Do::AddText)?;
    type_in(&mut a, "Final section")?;
    let d = Dest(a.book.as_ref().unwrap().active, None);
    a.assign(fields::Action::Heading(2))?;
    a.visit(2)?;
    a.execute(workspace::Do::AddText)?;
    type_in(&mut a, "Read ")?;
    a.insert_link(d)?;
    type_in(&mut a, " then ")?;
    a.insert_link(d)?;
    let i = a.book.as_ref().unwrap().active;
    for j in 0..36 {
        a.execute(workspace::Do::AddText)?;
        type_in(&mut a, &format!("Section {j}"))?;
        a.assign(fields::Action::Heading(2))?;
    }
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
    let mut t = b.work.doc.stories[i].clone();
    b.field(i)?.unwrap().snapshot(&mut t)?;
    assert_eq!(
        navigation::headline(&t),
        "Read See page 10 then See page 10"
    );
    assert_eq!(
        b.source_byte(&b.work.doc.stories[i], (0, 33)),
        Some((0, 31))
    );
    a.jump_heading(i)?;
    a.editor.place_test_caret(0, 31)?;
    a.insert_link(d)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Plain)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), 8);
    b.field(i)?.unwrap().snapshot(&mut t)?;
    assert_eq!(
        navigation::headline(&t),
        "Read See page 8 then See page 8See page 8"
    );
    Ok(())
}

#[test]
fn front_hidden_reuse_and_folios() -> R<()> {
    use fields::{Action, Role};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let file = transform_dir()?.join("reuse.v11");
    a.jump_heading(11)?;
    a.assign(Action::Reference(23, false))?;
    a.jump_heading(10)?;
    a.assign(Action::Contents(3))?;
    let b = a.book.as_ref().unwrap();
    let id = b.work.doc.pages[8].id.clone();
    assert_eq!(
        b.resolve(&b.work.doc.stories[23], &Role::Number(true))?,
        ["Page 4 of 9"]
    );
    assert_eq!(
        b.resolve(
            &b.work.doc.stories[11],
            &Role::Reference(b.work.doc.stories[23].id.clone(), false)
        )?,
        ["See page 4"]
    );
    a.assign(Action::Plain)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(
        b.resolve(&b.work.doc.stories[23], &Role::Number(true))?,
        ["Page 3 of 8"]
    );
    b.write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    assert_eq!(b.work.total(), 8);
    b.object_history(&mut e, false)?;
    assert_eq!(b.work.paging.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(b.work.doc.pages[8].id, id);
    assert_eq!(b.work.doc.pages.len(), 9);
    b.write(&e, &file)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    b.object_history(&mut e, true)?;
    assert_eq!(b.work.paging.order, (0..8).collect::<Vec<_>>());
    Ok(())
}
