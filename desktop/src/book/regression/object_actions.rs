//! Object eligibility must follow the same target after switching tools.
use super::*;
use ObjectAction::{EditInsert, Remove};

#[test]
fn object_actions_follow_selection_and_reopen() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(0)?;
    let b = a.book.as_mut().unwrap();
    let n = b.page;
    let picture = b.work.doc.pages[n]
        .objects
        .iter()
        .position(Object::picture)
        .ok_or("photo")?;
    let shape = b.work.doc.pages[n]
        .objects
        .iter()
        .position(|o| o.asset.is_none())
        .ok_or("shape")?;
    for i in [picture, shape] {
        b.select_art(Some(i));
        assert!(b.object_target(EditInsert).is_err());
        assert_eq!(b.object_target(Remove)?, i);
    }
    b.select_art(None);
    assert!(b.object_target(Remove).is_err());
    b.install(&a.editor, insert::Model::new("Table"), uid())?;
    let i = b.object_target(EditInsert)?;
    let id = b.work.doc.pages[n].objects[i].id.clone();
    assert!(b.selected_picture().is_none());
    a.enter_select();
    assert!(matches!(
        a.insert_key_action(&K::Named(N::F2), None),
        Some(workspace::Do::Object(EditInsert))
    ));
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.object_target(Remove)?, i);
    assert_eq!(b.object_target(EditInsert)?, i);
    let before = b.work.doc.pages[n].clone();
    assert!(b.remove_object(&a.editor, "obsolete").is_err());
    assert!(b.work.doc.pages[n] == before);
    b.remove_object(&a.editor, &id)?;
    assert!(b.object_target(Remove).is_err());
    let after = b.work.doc.pages[n].clone();
    assert_eq!(after.objects.len() + 1, before.objects.len());
    let path = transform_dir()?.join("remove.v11");
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    b.object_history(&mut e, false)?;
    assert!(b.work.doc.pages[n] == before);
    b.object_history(&mut e, true)?;
    assert!(b.work.doc.pages[n] == after);
    Ok(())
}

#[test]
fn object_actions_reject_mixed_and_text_selection() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.enter_select();
    let b = a.book.as_ref().unwrap();
    assert!(b.object_target(Remove).is_err());
    a.mods = ModifiersState::CONTROL;
    a.transform_key(&K::Character("a".into()), None)?;
    let b = a.book.as_ref().unwrap();
    assert!(b.object_target(Remove).is_err());
    assert!(b.object_target(EditInsert).is_err());
    Ok(())
}

#[test]
fn insert_aliases_and_keys_agree() -> R<()> {
    use insert::Kind::*;
    use workspace::Do;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let commands = insert::commands(a.book.as_ref().unwrap());
    let ctrl_alt = ModifiersState::CONTROL | ModifiersState::ALT;
    for (alias, kind, mods, key) in [
        ("/table", Table, ctrl_alt, "T"),
        ("/graph", Graph, ctrl_alt, "G"),
        ("/code", Code, ctrl_alt, "C"),
        ("/callout", Callout, ctrl_alt, "B"),
        ("/math", Equation, ModifiersState::ALT, "M"),
        (
            "/eq",
            Equation,
            ModifiersState::CONTROL | ModifiersState::SHIFT,
            "M",
        ),
    ] {
        a.mods = mods;
        let matched = commands
            .iter()
            .filter(|(label, _)| label.split_whitespace().next() == Some(alias))
            .collect::<Vec<_>>();
        assert!(matches!(matched.as_slice(), [(_,Do::Insert(k))] if *k==kind));
        assert!(
            matches!(a.insert_key_action(&K::Character(key.into()),None),Some(Do::Insert(k)) if k==kind)
        );
    }
    for (_, action) in insert::TOOLS {
        if let Do::Insert(kind) = action {
            assert!(
                commands
                    .iter()
                    .any(|(_, action)| matches!(action, Do::Insert(k) if *k==kind))
            );
        }
    }
    Ok(())
}

#[test]
fn object_target_survives_reorder_and_cannot_retarget() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(0)?;
    let b = a.book.as_mut().unwrap();
    let objects = &b.work.doc.pages[0].objects;
    let i = objects.iter().position(Object::picture).ok_or("photo")?;
    let j = objects
        .iter()
        .position(|o| o.asset.is_none())
        .ok_or("shape")?;
    b.select_art(Some(i));
    b.work.doc.pages[0].objects.swap(i, j);
    assert_eq!(b.selected_picture(), Some(j));
    a.enter_select();
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.selected_picture(), Some(j));
    assert!(b.object_target(ObjectAction::Fill).is_err());
    assert_eq!(b.object_target(ObjectAction::ToggleFit)?, j);
    b.work.doc.pages[0].objects.remove(j);
    assert!(b.object_target(Remove).is_err());
    Ok(())
}

#[test]
fn photo_action_in_select_mode_matches_ribbon() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(0)?;
    let b = a.book.as_mut().unwrap();
    let i = b.work.doc.pages[0]
        .objects
        .iter()
        .position(Object::picture)
        .ok_or("photo")?;
    let old = b.work.doc.pages[0].objects[i].fit;
    b.select_art(Some(i));
    a.enter_select();
    a.execute(workspace::Do::Palette(workspace::Picker::File))?;
    type_in(&mut a, "toggle fit")?;
    key(&mut a, N::Enter)?;
    assert_ne!(
        a.book.as_ref().unwrap().work.doc.pages[0].objects[i].fit,
        old
    );
    a.history(false)?;
    assert_eq!(
        a.book.as_ref().unwrap().work.doc.pages[0].objects[i].fit,
        old
    );
    Ok(())
}

#[test]
fn context_menu_refuses_a_different_target() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    context_at(&mut a, 320, 350)?;
    let b = a.book.as_mut().unwrap();
    b.work.doc.pages[2].objects[1].id = uid();
    assert_eq!(
        menu_click(&mut a, "Rotate 90 clockwise").unwrap_err(),
        "Menu target changed"
    );
    assert_eq!(art_angle(&a), 0);
    Ok(())
}
