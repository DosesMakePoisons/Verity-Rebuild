//! CL18 controls for object eligibility and shared definitions, written before any move.
use super::*;
use assets::Action::{Caption, Fit, Jump};
use library::Action::{Bind, Create, Detach, Place, Source};

const ALL: [ObjectAction; 5] = [
    ObjectAction::EditInsert,
    ObjectAction::ToggleFit,
    ObjectAction::Replace,
    ObjectAction::Fill,
    ObjectAction::Remove,
];

fn pages(a: &App) -> Vec<Page> {
    a.book.as_ref().unwrap().work.doc.pages.clone()
}
fn select_all(a: &mut App) -> R<()> {
    a.enter_select();
    a.mods = ModifiersState::CONTROL;
    let result = a.transform_key(&K::Character("a".into()), None);
    a.mods = ModifiersState::empty();
    result?;
    Ok(())
}
fn undo(a: &mut App) -> R<()> {
    let b = a.book.as_mut().unwrap();
    b.object_history(&mut a.editor, false)?;
    Ok(())
}
fn unlinked(a: &App) -> bool {
    let b = a.book.as_ref().unwrap();
    b.work.doc.pages.iter().all(|p| p.shared.is_empty())
}
/// A picture away from page 2 that is unlinked and holds a different asset from the source.
fn other_picture(a: &App) -> R<(usize, usize)> {
    let b = a.book.as_ref().unwrap();
    let src = &b.work.doc.pages[2].objects[1];
    let found = b.work.placements().into_iter().find(|&(n, i)| {
        let o = &b.work.doc.pages[n].objects[i];
        n != 2
            && o.picture()
            && o.asset != src.asset
            && !b.work.doc.pages[n].shared.contains_key(&o.id)
    });
    Ok(found.ok_or("local picture")?)
}
/// Which actions the selected object allows. The menu list, the rule, the target and
/// the dispatcher must agree, and a refused dispatch must change nothing.
fn eligibility(a: &mut App, i: usize) -> Vec<bool> {
    let mut out = vec![];
    for action in ALL {
        let b = a.book.as_ref().unwrap();
        let listed = b.object_actions(i).any(|x| x == action);
        let check = b.check_object(i, action);
        assert_eq!(listed, check.is_ok());
        assert_eq!(b.object_target(action), check.clone().map(|()| i));
        if let Err(why) = check {
            let before = pages(a);
            assert_eq!(a.object_action(action).unwrap_err(), why);
            assert!(pages(a) == before);
        }
        out.push(listed);
    }
    out
}
/// The exact refusal `library::validate` gives one damaged copy of a valid publication.
fn refusal(b: &mut Book, good: &[Page], damage: impl FnOnce(&mut Vec<Page>)) -> String {
    b.work.doc.pages = good.to_vec();
    damage(&mut b.work.doc.pages);
    let why = library::validate(&b.work.doc).unwrap_err();
    b.work.doc.pages = good.to_vec();
    why
}

#[test]
fn cl18_mixed_selection_refuses_without_history_or_effect() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(Jump(2, 1))?;
    a.library_action(Create(true))?;
    select_all(&mut a)?;
    let before = pages(&a);
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        b.object_target(ObjectAction::Remove).unwrap_err(),
        "Select one object"
    );
    for action in ALL {
        assert_eq!(a.object_action(action).unwrap_err(), "Select one object");
        assert!(pages(&a) == before);
    }
    // The newest history entry is still the definition, so one Undo removes it.
    assert!(!unlinked(&a));
    undo(&mut a)?;
    assert!(unlinked(&a));
    Ok(())
}

#[test]
fn cl18_linked_eligibility_agrees_across_real_callers() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let (n, i) = other_picture(&a)?;
    a.asset_action(Jump(n, i))?;
    let local = eligibility(&mut a, i);
    assert_eq!(local, [false, true, true, false, true]);
    a.asset_action(Jump(2, 1))?;
    a.library_action(Create(true))?;
    let source = eligibility(&mut a, 1);
    a.asset_action(Jump(n, i))?;
    a.library_action(Bind(0))?;
    let linked = eligibility(&mut a, i);
    assert_eq!(source, [false, true, true, false, false]);
    assert_eq!(linked, source);
    let before = pages(&a);
    for cmd in [Create(false), Create(true), Bind(0)] {
        assert_eq!(a.library_action(cmd).unwrap_err(), "Detach first");
        assert!(pages(&a) == before);
    }
    a.library_action(Detach)?;
    assert!(
        !a.book.as_ref().unwrap().work.doc.pages[n]
            .shared
            .contains_key(&before[n].objects[i].id)
    );
    assert_eq!(eligibility(&mut a, i), local);
    library::validate(&a.book.as_ref().unwrap().work.doc)
}

#[test]
fn cl18_linked_style_edit_keeps_local_pictures_through_undo_and_reopen() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let path = transform_dir()?.join("cl18-style.v11");
    a.asset_action(Jump(2, 1))?;
    a.library_action(Create(true))?;
    let (n, i) = other_picture(&a)?;
    let start = pages(&a);
    a.asset_action(Jump(n, i))?;
    a.library_action(Bind(0))?;
    a.library_action(Source(0))?;
    let fit = !page_art(&a).fit;
    a.asset_action(Fit(fit))?;
    let mid = pages(&a);
    let details = mid[2].objects[1].photo.caption == assets::Caption::Details;
    let want = if details {
        assets::Caption::Title
    } else {
        assets::Caption::Details
    };
    a.asset_action(Caption(want))?;
    let new = pages(&a);
    let (old, local, src) = (&start[n].objects[i], &new[n].objects[i], &new[2].objects[1]);
    assert!(local.fit == fit && local.photo.caption == want);
    assert!(src.fit == fit && src.photo.caption == want);
    assert_eq!(local.id, old.id);
    assert_eq!(local.asset, old.asset);
    assert_ne!(local.asset, src.asset);
    assert_eq!(local.rect, old.rect);
    assert!(local.kind == old.kind);
    assert_eq!(
        transform::angle(&new[n], &old.id, false),
        transform::angle(&start[n], &old.id, false)
    );
    for (p, q) in start.iter().zip(&new) {
        assert_eq!(p.objects.len(), q.objects.len());
        for (o, r) in p.objects.iter().zip(&q.objects) {
            assert!(q.shared.contains_key(&r.id) || o == r);
        }
    }
    let b = a.book.as_mut().unwrap();
    library::validate(&b.work.doc)?;
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert!(b.work.doc.pages == new);
    b.object_history(&mut e, false)?;
    assert!(b.work.doc.pages[n].objects[i] == mid[n].objects[i]);
    assert!(b.work.doc.pages[2].objects[1] == mid[2].objects[1]);
    b.object_history(&mut e, true)?;
    assert!(b.work.doc.pages == new);
    library::validate(&b.work.doc)
}

#[test]
fn cl18_full_link_shares_content_but_not_identity_or_geometry() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(Jump(2, 1))?;
    a.library_action(Create(false))?;
    let (n, i) = other_picture(&a)?;
    let old = pages(&a)[n].objects[i].clone();
    a.asset_action(Jump(n, i))?;
    a.library_action(Bind(0))?;
    a.library_action(Source(0))?;
    let details = page_art(&a).photo.caption == assets::Caption::Details;
    let want = if details {
        assets::Caption::Title
    } else {
        assets::Caption::Details
    };
    a.asset_action(Caption(want))?;
    let linked = pages(&a);
    let (copy, src) = (&linked[n].objects[i], &linked[2].objects[1]);
    assert_eq!(copy.asset, src.asset);
    assert_ne!(copy.asset, old.asset);
    assert!(copy.photo == src.photo && copy.kind == src.kind && copy.fit == src.fit);
    assert!(copy.photo.caption == want);
    assert_eq!(copy.id, old.id);
    assert_eq!(copy.rect, old.rect);
    a.asset_action(Jump(n, i))?;
    a.library_action(Detach)?;
    let b = a.book.as_ref().unwrap();
    assert!(!b.work.doc.pages[n].shared.contains_key(&old.id));
    assert!(b.work.doc.pages[2].defines());
    assert!(b.work.doc.pages[n].objects[i] == linked[n].objects[i]);
    a.asset_action(Jump(2, 1))?;
    a.asset_action(Caption(assets::Caption::Off))?;
    let b = a.book.as_ref().unwrap();
    assert!(b.work.doc.pages[2].objects[1].photo.caption == assets::Caption::Off);
    assert!(b.work.doc.pages[n].objects[i] == linked[n].objects[i]);
    library::validate(&b.work.doc)
}

#[test]
fn cl18_validate_refuses_duplicate_and_incompatible_definitions() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(Jump(2, 1))?;
    a.library_action(Create(false))?;
    a.visit(4)?;
    a.library_action(Place(0))?;
    let b = a.book.as_mut().unwrap();
    library::validate(&b.work.doc)?;
    let good = b.work.doc.pages.clone();
    let src = good[2].objects[1].clone();
    let link = good[2].shared[&src.id].clone();
    let copy = good[4].objects.last().ok_or("copy")?.id.clone();
    assert!(copy != src.id && good[4].shared[&copy] == link);
    let shapes = &good[0].objects;
    let shape = shapes
        .iter()
        .find(|o| o.asset.is_none())
        .ok_or("shape")?
        .id
        .clone();
    let (id, l) = (src.id.clone(), link.clone());
    let twice = refusal(b, &good, |p| {
        p[4].objects.push(src.clone());
        p[4].shared.insert(id, l);
    });
    assert_eq!(twice, "Duplicate definition");
    let l = link.clone();
    let ghost = refusal(b, &good, |p| {
        p[4].shared.insert("cl18-ghost".into(), l);
    });
    assert_eq!(ghost, "Missing library item");
    let l = link.clone();
    let wrong_kind = refusal(b, &good, |p| {
        p[0].shared.insert(shape, l);
    });
    assert_eq!(wrong_kind, "Broken library link");
    let orphan = refusal(b, &good, |p| {
        p[2].shared.remove(&src.id);
    });
    assert_eq!(orphan, "Broken library link");
    let hollow = refusal(b, &good, |p| {
        p[2].objects.remove(1);
    });
    assert_eq!(hollow, "Missing library item");
    assert!(b.work.doc.pages == good);
    library::validate(&b.work.doc)
}

#[test]
fn cl18_incompatible_bind_is_refused_without_history_or_effect() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(Jump(2, 1))?;
    a.library_action(Create(false))?;
    a.visit(0)?;
    let b = a.book.as_mut().unwrap();
    let objects = &b.work.doc.pages[0].objects;
    let shape = objects
        .iter()
        .position(|o| o.asset.is_none())
        .ok_or("shape")?;
    b.select_art(Some(shape));
    let before = pages(&a);
    assert_eq!(
        a.library_action(Bind(0)).unwrap_err(),
        "Choose the same type of frame"
    );
    assert!(pages(&a) == before);
    assert!(a.library_action(Bind(1)).is_err());
    assert!(pages(&a) == before);
    library::validate(&a.book.as_ref().unwrap().work.doc)?;
    assert!(!unlinked(&a));
    undo(&mut a)?;
    assert!(unlinked(&a));
    Ok(())
}
