//! Edit the second part. Stale or broken groups must fail even on unchanged Apply.
use super::*;
mod cl20;

fn prepare(a: &mut App) -> R<String> {
    let group = uid();
    let b = a.book.as_mut().unwrap();
    b.install(&a.editor, table(), group.clone())?;
    assert_eq!(b.work.insert_parts(&group), [(0, 2), (1, 8), (2, 9)]);
    a.visit(8)?;
    a.enter_select();
    a.book.as_mut().unwrap().select_art(Some(0));
    Ok(group)
}

#[test]
fn insert18_unchanged_both_routes_preserve_redo() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    let group = prepare(&mut a)?;
    for redo in [false, true] {
        if redo {
            let b = a.book.as_mut().unwrap();
            b.work.doc.pages[8].objects[0].rect[0] += 5;
            b.publish(&a.editor)?;
            b.object_history(&mut a.editor, false)?;
            assert!(b.work.art.available(true));
            b.select_art(Some(0));
        }
        save(&mut a, &file.path())?;
        let before = Before::read(a.book.as_ref().unwrap(), &a.editor)?;
        script([Apply(table())]);
        let (result, trace) = observe(None, || edit(&mut a));
        result?;
        assert_eq!(seen().len(), 1);
        assert!(trace.is_empty());
        let b = a.book.as_mut().unwrap();
        before.check(b, &a.editor)?;
        let (result, trace) = observe(None, || b.edit_group(&a.editor, table(), group.clone()));
        result?;
        assert!(trace.is_empty());
        assert_eq!(composed(), 0);
        before.check(b, &a.editor)?;
    }
    Ok(())
}

#[test]
fn insert18_broken_groups_before_either_shortcut() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let group = prepare(&mut a)?;
    type Damage = (&'static str, fn(&mut Book));
    let cases: [Damage; 6] = [
        ("hidden", |b| b.work.paging.order.retain(|&n| n != 9)),
        ("duplicate", |b| {
            renumber(&mut b.work.doc.pages[9].objects[0], 1)
        }),
        ("no start", |b| {
            renumber(b.work.doc.pages[2].objects.last_mut().unwrap(), 3)
        }),
        ("same page", |b| {
            let part = b.work.doc.pages[9].objects.pop().unwrap();
            b.work.doc.pages[8].objects.push(part);
        }),
        ("gap", |b| renumber(&mut b.work.doc.pages[9].objects[0], 3)),
        ("mixed", |b| revise(&mut b.work.doc.pages[9].objects[0])),
    ];
    let mut accepted = vec![];
    for (case, damage) in cases {
        let b = a.book.as_mut().unwrap();
        let pages = b.work.doc.pages.clone();
        let order = b.work.paging.order.clone();
        damage(b);
        let broken = b.work.doc.pages.clone();
        let steps = history(b)?;
        script([Apply(table()), Cancel]);
        let ui = edit(&mut a);
        let b = a.book.as_mut().unwrap();
        let direct = b.edit_group(&a.editor, table(), group.clone());
        println!("{case}: dialog {ui:?}, direct {direct:?}");
        if ui.is_ok() || direct.is_ok() {
            accepted.push(case);
        }
        assert!(broken == b.work.doc.pages);
        assert_eq!(history(b)?, steps);
        b.work.paging.order = order;
        b.work.doc.pages = pages;
    }
    assert!(accepted.is_empty(), "{accepted:?}");
    Ok(())
}

#[test]
fn insert18_missing_edit_cannot_create() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let before = Before::read(b, &a.editor)?;
    assert!(b.edit_group(&a.editor, table(), uid()).is_err());
    before.check(b, &a.editor)
}

#[test]
fn insert18_new_key_collision() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let group = prepare(&mut a)?;
    let before = Before::read(a.book.as_ref().unwrap(), &a.editor)?;
    collide(&group);
    script([]);
    assert!(apply(&mut a, Kind::Table).is_err());
    assert_eq!(composed(), 0);
    before.check(a.book.as_ref().unwrap(), &a.editor)
}

fn stale(change: Probe, editing: bool, late: bool) -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    if editing {
        prepare(&mut a)?;
    } else {
        paragraph(&mut a)?;
    }
    let mut next = table();
    next.rows[2][0] = "Overnight delivery".into();
    if late {
        CHANGE.set(Some(change));
    } else {
        INPUT.set(Some(change));
    }
    script([Apply(next.clone()), Apply(next.clone()), Cancel]);
    if editing {
        edit(&mut a)?;
    } else {
        apply(&mut a, Kind::Table)?;
    }
    let calls = seen();
    assert_eq!(calls.len(), 3);
    assert_eq!(composed(), 1);
    for (m, reason) in &calls[1..] {
        assert!(m == &next && reason.contains("Cancel"), "{reason}");
    }
    let c = CHECKPOINT.take().unwrap();
    let b = a.book.as_ref().unwrap();
    assert!(c.pages == b.work.doc.pages && c.assets == b.work.doc.assets);
    assert_eq!(orders(b), c.orders);
    assert_eq!(history(b)?, c.history);
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories))?, c.stories);
    Ok(())
}

#[test]
fn insert18_replaced_or_moved_target_after_typing() -> R<()> {
    stale(
        |b, e| {
            b.work.doc.pages[b.page].id = uid();
            checkpoint(b, e)
        },
        false,
        false,
    )?;
    Ok(())
}
#[test]
fn insert18_rank_changed_during_settlement() -> R<()> {
    stale(
        |b, e| {
            b.work.paging.order.swap(2, 3);
            checkpoint(b, e)
        },
        false,
        false,
    )
}
#[test]
fn insert18_recheck_late_members_and_selection() -> R<()> {
    stale(
        |b, e| {
            b.work.doc.pages[9].objects[0].rect[0] += 5;
            b.publish(e)?;
            checkpoint(b, e)
        },
        true,
        true,
    )?;
    Ok(())
}
#[test]
fn insert18_selection_changed() -> R<()> {
    stale(
        |b, e| {
            b.select_art(None);
            checkpoint(b, e)
        },
        true,
        true,
    )?;
    Ok(())
}
#[test]
fn insert18_late_asset_change() -> R<()> {
    stale(
        |b, e| {
            b.work.doc.pages[9].objects[0].asset = Some(uid());
            checkpoint(b, e)
        },
        true,
        true,
    )?;
    Ok(())
}
#[test]
fn insert18_removed_continuation() -> R<()> {
    stale(
        |b, e| {
            b.work.doc.pages[9].objects.clear();
            checkpoint(b, e)
        },
        true,
        false,
    )
}

#[test]
fn insert18_recheck_rotation() -> R<()> {
    stale(
        |b, e| {
            let p = &mut b.work.doc.pages[9];
            p.angles.insert(transform::key(&p.objects[0].id, false), 35);
            checkpoint(b, e)
        },
        true,
        true,
    )
}
#[test]
fn insert18_index_order_after_manual_reorder() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let group = prepare(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let mut seq = b.work.sequence();
    let offset = seq.pages.iter().position(|&p| p == 2).unwrap();
    seq.pages.swap(offset, offset + 2);
    b.work.doc.pages[0].sequence = Some(seq);
    b.reset_order()?;
    let p = &mut b.work.doc.pages[9];
    p.angles.insert(transform::key(&p.objects[0].id, false), 35);
    p.objects[0].rect[0] += 5;
    b.publish(&a.editor)?;
    assert_eq!(b.work.insert_parts(&group), [(0, 2), (1, 8), (2, 9)]);
    assert!(b.work.rank(9) < b.work.rank(2));
    let before = Before::read(b, &a.editor)?;
    script([Apply(table())]);
    edit(&mut a)?;
    assert_eq!(seen().len(), 1);
    assert_eq!(composed(), 0);
    before.check(a.book.as_ref().unwrap(), &a.editor)
}

// A zoom can centre the active page and still set the browse marker.
#[test]
fn insert18_zoom_then_edit_selected_part() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let group = prepare(&mut a)?;
    a.tool(Tool::Zoom(1))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!((b.page, b.viewing.browse), (8, Some(8)));
    let before = Before::read(b, &a.editor)?;
    script([Apply(table())]);
    edit(&mut a)?;
    assert_eq!(seen().len(), 1);
    assert_eq!(composed(), 0);
    before.check(a.book.as_ref().unwrap(), &a.editor)?;
    let mut corrected = table();
    corrected.rows[1][0] = "Press estimate".into();
    script([Apply(corrected.clone())]);
    edit(&mut a)?;
    assert_eq!(seen().len(), 1);
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.visible_page(), 8);
    assert_eq!(b.work.insert_parts(&group), [(0, 2), (1, 8), (2, 9)]);
    assert!(matches(&b.work.doc.pages[8].objects[0], &corrected));
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.doc.pages == before.pages);
    Ok(())
}

#[test]
fn insert18_zoom_then_cancel_keeps_typing_pending() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.tool(Tool::Zoom(-1))?;
    paragraph(&mut a)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.viewing.browse, Some(b.page));
    let before = Before::read(b, &a.editor)?;
    script([Cancel]);
    let (result, trace) = observe(None, || apply(&mut a, Kind::Table));
    result?;
    assert!(trace.is_empty(), "{trace:?}");
    assert_eq!(seen().len(), 1);
    before.check(a.book.as_ref().unwrap(), &a.editor)
}

#[test]
fn insert18_edit_behind_another_page_refuses() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    prepare(&mut a)?;
    let b = a.book.as_mut().unwrap();
    b.viewing.browse = Some(9);
    let before = Before::read(b, &a.editor)?;
    script([]);
    let reason = edit(&mut a).unwrap_err();
    assert!(!reason.contains("text frame"), "{reason}");
    assert!(seen().is_empty());
    before.check(a.book.as_ref().unwrap(), &a.editor)
}
