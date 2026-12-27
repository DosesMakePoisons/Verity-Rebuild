use super::*;
#[test]
fn equation_target_is_durable() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let path = dir.join("reference.v11");
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let group = uid();
    b.install(&a.editor, insert::Model::new("Equation"), group.clone())?;
    let page = b.page;
    let target = b.work.doc.pages[page].objects.last().unwrap().id.clone();
    let key = fingerprint(target.as_bytes());
    a.execute(workspace::Do::AddText)?;
    let index = a.book.as_ref().unwrap().active;

    let entry = a
        .book
        .as_ref()
        .unwrap()
        .field_commands()
        .into_iter()
        .find(|(name, _)| name.ends_with("Equation 1"))
        .ok_or("missing equation command")?;
    assert!(matches!(entry.1, workspace::Do::Assign(fields::Action::Equation(d)) if d==key));
    a.execute(entry.1)?;
    assert!(a.assign(fields::Action::Equation([0; 32])).is_err());
    let b = a.book.as_mut().unwrap();
    let check = |b: &Book, n: usize| -> R<()> {
        let t = &b.work.doc.stories[index];
        let role = b.work.role(t).ok_or("lost binding")?;
        assert!(matches!(role,fields::Role::Equation(id) if *id==target));
        assert_eq!(b.resolve(t, role)?, [format!("Equation {n}")]);
        assert!(b.field(index)?.is_some());
        Ok(())
    };
    check(b, 1)?;
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, e) = Book::load(&cap, Some(path.clone()))?;
    check(&b, 1)?;
    b.edit_group(&e, insert::Model::new("Equation"), group)?;
    check(&b, 1)?;
    b.install(&e, insert::Model::new("Equation"), uid())?;
    let earlier = b.page;
    assert!(b.work.rank(earlier) < b.work.rank(page));
    let first = b.work.doc.pages[earlier].objects.len() - 1;
    let second = b.work.doc.pages[page]
        .objects
        .iter()
        .position(|o| o.id == target)
        .unwrap();
    check(&b, 2)?;
    b.write(&e, &path)?;
    drop(b);
    let (mut b, e) = Book::load(&cap, Some(path))?;
    check(&b, 2)?;
    let valid = b.export_pages(&e, &dir)?;
    assert!(valid.join("page-01.png").is_file());
    let other = b.work.doc.pages[earlier].objects[first].id.clone();
    b.work.doc.pages[earlier].objects[first].id = target.clone();
    assert_eq!(
        b.field(index).err().as_deref(),
        Some("Ambiguous equation target")
    );
    b.work.doc.pages[earlier].objects[first].id = other;
    let removed = b.work.doc.pages[page].objects.remove(second);
    assert_eq!(
        b.field(index).err().as_deref(),
        Some("Missing equation target")
    );
    let blocked = transform_dir()?;
    assert_eq!(
        b.export_pages(&e, &blocked).err().as_deref(),
        Some("Missing equation target")
    );
    assert_eq!(ok(fs::read_dir(&blocked))?.count(), 0);
    b.work.doc.pages[page].objects.insert(second, removed);
    check(&b, 2)?;
    Ok(())
}

fn thumbnail(a: &App, page: usize) -> R<Vec<u32>> {
    let b = a.book.as_ref().unwrap();
    let mut out = vec![0; 1280 * 740];
    studio::navigator(
        b,
        (&a.editor, &a.docks),
        (
            View {
                offset: (0, 0),
                ..a.view
            },
            &mut out,
        ),
    )?;
    Ok(b.viewing.previews.borrow()[page]
        .as_ref()
        .unwrap()
        .1
        .clone())
}

#[test]
fn equation_preview_follows_object_history() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    b.install(&a.editor, insert::Model::new("Equation"), uid())?;
    let target_page = b.page;
    let target = b.work.doc.pages[target_page]
        .objects
        .last()
        .unwrap()
        .id
        .clone();
    a.page_action(pages::Action::Add)?;
    a.execute(workspace::Do::AddText)?;
    a.assign(fields::Action::Equation(fingerprint(target.as_bytes())))?;
    let b = a.book.as_ref().unwrap();
    let page = b.page;
    let index = b.active;
    a.visit(target_page)?;
    let original = thumbnail(&a, page)?;
    let b = a.book.as_mut().unwrap();
    b.select_art(
        b.work.doc.pages[target_page]
            .objects
            .iter()
            .position(|o| o.id == target),
    );
    b.remove_object(&a.editor, &target)?;
    let broken = thumbnail(&a, page)?;
    a.book.as_ref().unwrap().viewing.previews.borrow_mut()[page] = None;
    let fresh = thumbnail(&a, page)?;
    assert!(fresh != original, "deletion did not change rendered text");
    assert!(broken == fresh, "stale after delete");
    let b = a.book.as_mut().unwrap();
    assert_eq!(
        b.field(index).err().as_deref(),
        Some("Missing equation target")
    );
    let warned = |b: &Book| {
        docks::rows::page_warnings(b).iter().any(|(label, cmd)| {
            label.starts_with("Check reference")
                && matches!(cmd, Some(workspace::Do::Visit(n)) if *n == page)
        })
    };
    assert!(warned(b), "missing Output warning");
    b.object_history(&mut a.editor, false)?;
    assert!(b.field(index)?.is_some() && !warned(b));
    assert!(
        thumbnail(&a, page)? == original,
        "stale thumbnail after Undo"
    );
    a.book
        .as_mut()
        .unwrap()
        .object_history(&mut a.editor, true)?;
    assert!(thumbnail(&a, page)? == broken, "stale thumbnail after Redo");

    Ok(())
}

#[test]
fn equation_copy_tracks_its_own_target_in_reading_order() -> R<()> {
    use pages::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(Add)?;
    let b = a.book.as_mut().unwrap();
    b.install(&a.editor, insert::Model::new("Equation"), uid())?;
    let source = b.page;
    let target = b.work.doc.pages[source].objects.last().unwrap().id.clone();
    a.execute(workspace::Do::AddText)?;
    a.assign(fields::Action::Equation(fingerprint(target.as_bytes())))?;
    a.page_action(Duplicate)?;
    let b = a.book.as_ref().unwrap();
    let copy = b.page;
    assert_ne!(target, b.work.doc.pages[copy].objects.last().unwrap().id);
    let check = |b: &Book, n: usize, number: usize| -> R<()> {
        let p = &b.work.doc.pages[n];
        let (key, role) = p
            .fields
            .iter()
            .find(|(_, role)| matches!(role, fields::Role::Equation(_)))
            .ok_or("lost reference")?;
        assert!(matches!(role, fields::Role::Equation(id) if *id == p.objects.last().unwrap().id));
        let text = &b.work.doc.stories[b.work.destination(key).ok_or("lost frame")?];
        assert_eq!(b.resolve(text, role)?, [format!("Equation {number}")]);
        Ok(())
    };
    check(b, source, 1)?;
    check(b, copy, 2)?;
    a.page_action(Move(copy, source, false))?;
    let b = a.book.as_ref().unwrap();
    check(b, source, 2)?;
    check(b, copy, 1)?;
    a.page_action(Delete)?;
    check(a.book.as_ref().unwrap(), source, 1)?;
    shortcut(&mut a, "z")?;
    check(a.book.as_ref().unwrap(), source, 2)?;
    check(a.book.as_ref().unwrap(), copy, 1)
}
