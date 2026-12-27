//! Slice 11. Change just one fact after settlement or at the last live boundary.
use super::*;
use pages::Action::Duplicate;
use verity_document::{Change, Outcome};

fn expect_refusal(cmd: Action, late: bool, probe: Probe, reason: &str) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    let disk = ok(fs::read(trial.path()))?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let stamp = a.editor.draft_stamp();
    let active = a.book.as_ref().unwrap().active;
    if late {
        CHANGE.set(Some(probe));
    } else {
        INPUT.set(Some(probe));
    }
    let result = pending::without_storage(|| a.execute(Do::Page(cmd)));
    let c = CHECKPOINT.take().ok_or("command did not reach the probe")?;
    let b = a.book.as_ref().unwrap();
    assert!(
        result.as_ref().is_err_and(|s| s.contains(reason)),
        "{cmd:?} late={late}: {result:?}"
    );
    assert_eq!(orders(b), c.orders);
    assert_eq!(b.visible_page(), c.source);
    assert_eq!(b.work.live.slots, c.slots);
    assert_eq!(history(b)?, c.history);
    assert!(b.work.doc.pages == c.pages && b.work.doc.assets == c.assets);
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories))?, c.stories);
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[active]))?, text);
    assert!(a.editor.matches_draft(&stamp) && !a.transforming());
    assert_eq!(b.save_status(&a.editor).label(), "Unsaved changes");
    assert!(!b.recovery_active() && ok(fs::read(trial.path()))? == disk);
    Ok(())
}

#[test]
fn r1_04_late_manual_change_must_not_overwrite_the_new_sequence() -> R<()> {
    expect_refusal(
        Add,
        true,
        |b, e| {
            let mut seq = b.work.sequence();
            seq.pages.swap(5, 6);
            b.work.doc.pages[0].sequence = Some(seq);
            b.reset_order()?;
            b.publish(e)?;
            checkpoint(b, e)
        },
        "Choose the target again",
    )
}

#[test]
fn r1_04_docket_changes_at_same_displayed_rank() -> R<()> {
    for late in [false, true] {
        expect_refusal(
            Move(6, 1, false),
            late,
            |b, e| {
                let id = b.work.live.slots[6];
                let owner = b.work.live.document.page_place(id).unwrap().docket;
                ownership::prepare(b)?;
                assert_ne!(b.work.live.document.page_place(id).unwrap().docket, owner);
                assert_eq!(b.work.rank(6), 6);
                checkpoint(b, e)
            },
            "Choose the target again",
        )?;
    }
    Ok(())
}

#[test]
fn r1_04_native_reorder_with_unchanged_display() -> R<()> {
    for late in [false, true] {
        expect_refusal(Duplicate, late, move_visible, "Choose the target again")?;
    }
    Ok(())
}

#[test]
fn r1_04_move_source_native_identity_changed() -> R<()> {
    for late in [false, true] {
        expect_refusal(
            Move(0, 1, true),
            late,
            |b, e| {
                b.work.live.slots.swap(0, 5);
                checkpoint(b, e)
            },
            "Choose the target again",
        )?;
    }
    Ok(())
}

#[test]
fn r1_04_late_library_source_refuses_delete_without_losing_typing() -> R<()> {
    expect_refusal(
        Delete,
        true,
        |b, e| {
            let page = &mut b.work.doc.pages[2];
            let id = page.objects[1].id.clone();
            let link = ok(serde_json::from_value(serde_json::json!({
                "source":id,"style":false,"name":"Newly protected"
            })))?;
            page.shared.insert(id, link);
            library::validate(&b.work.doc)?;
            b.publish(e)?;
            checkpoint(b, e)
        },
        "Unlink library sources",
    )
}

#[test]
fn r1_04_late_focus_never_redirects_duplicate_or_delete() -> R<()> {
    for cmd in [Duplicate, Delete] {
        interrupted(cmd, true, switch_focus)?;
    }
    Ok(())
}

#[test]
fn r1_04_late_last_manual_page_stays_in_the_issue() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(0)?;
    CHANGE.set(Some(last_manual));
    let result = a.page_action(Delete);
    let c = CHECKPOINT.take().ok_or("missed last page")?;
    assert_eq!(result.unwrap_err(), "Keep at least one page");
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b), c.orders);
    assert_eq!(history(b)?, c.history);
    assert!(b.work.doc.pages == c.pages);
    Ok(())
}

fn tile(a: &App, rank: usize) -> R<(i64, i64)> {
    let (_, p) = a.book.as_ref().unwrap().sheet_at(&a.docks, a.view, rank)?;
    Ok((p.0 + 10, p.1 - 24))
}

#[test]
fn r1_04_thumbnail_drag_checks_original_native_endpoints() -> R<()> {
    let cap = capture()?;
    for changed in [None, Some(0), Some(1)] {
        let mut a = issue(&cap)?;
        let from = tile(&a, 1)?;
        let to = tile(&a, 0)?;
        move_pointer(&mut a, from)?;
        hold(&mut a, true)?;
        move_pointer(&mut a, to)?;
        let b = a.book.as_mut().unwrap();
        assert!(a.docks.sheet.is_some());
        let prior = history(b)?;
        if let Some(slot) = changed {
            b.work.live.slots.swap(slot, 6);
        }
        let order = orders(b);
        let result = hold(&mut a, false);
        let b = a.book.as_ref().unwrap();
        if changed.is_some() {
            assert!(result.unwrap_err().contains("Choose the target again"));
            assert_eq!(orders(b), order);
            assert_eq!(history(b)?, prior);
        } else {
            result?;
            assert_eq!(&b.work.paging.order[..2], &[1, 0]);
            assert_eq!(history(b)?, [prior[0] + 1, 0]);
        }
    }
    Ok(())
}

#[test]
fn r1_04_thumbnail_drag_keeps_original_focus() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let from = tile(&a, 1)?;
    let to = tile(&a, 0)?;
    move_pointer(&mut a, from)?;
    hold(&mut a, true)?;
    move_pointer(&mut a, to)?;
    let b = a.book.as_mut().unwrap();
    assert_ne!(b.visible_page(), 3);
    b.viewing.browse = Some(3);
    let prior = history(b)?;
    let order = orders(b);
    let result = hold(&mut a, false);
    let b = a.book.as_ref().unwrap();
    assert!(result.unwrap_err().contains("Choose the target again"));
    assert_eq!(b.visible_page(), 3);
    assert_eq!(orders(b), order);
    assert_eq!(history(b)?, prior);
    Ok(())
}

#[test]
fn r1_04_late_native_reorder_inside_move() -> R<()> {
    expect_refusal(
        Move(3, 6, true),
        true,
        |b, e| {
            let id = b.work.live.slots[4];
            let Outcome::Done(doc, ..) =
                b.work.live.document.apply(Change::MovePage(id, 3)).unwrap()
            else {
                return Err("fixture did not move".into());
            };
            for slot in [2, 3, 6] {
                let other = b.work.live.slots[slot];
                assert_eq!(
                    doc.page_place(other).unwrap(),
                    b.work.live.document.page_place(other).unwrap()
                );
            }
            b.work.live.document = doc;
            checkpoint(b, e)
        },
        "Choose the target again",
    )
}

#[test]
fn r1_04_search_refuses_same_thumbnail_with_new_native_page() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "k")?;
    type_in(&mut a, "delete page")?;
    let b = a.book.as_mut().unwrap();
    b.work.live.slots.swap(2, 6);
    let order = orders(b);
    let prior = history(b)?;
    assert_eq!(
        key(&mut a, N::Enter).unwrap_err(),
        "Search target changed. Reopen search."
    );
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.visible_page(), 2);
    assert_eq!(orders(b), order);
    assert_eq!(history(b)?, prior);
    Ok(())
}

fn move_visible(b: &mut Book, e: &Editor) -> R<()> {
    let id = b.work.live.slots[b.visible_page()];
    let Outcome::Done(doc, ..) = b.work.live.document.apply(Change::MovePage(id, 1)).unwrap()
    else {
        return Err("fixture did not move".into());
    };
    assert_ne!(
        doc.page_place(id).unwrap(),
        b.work.live.document.page_place(id).unwrap()
    );
    b.work.live.document = doc;
    assert_eq!(b.work.rank(b.visible_page()), 2);
    checkpoint(b, e)
}
