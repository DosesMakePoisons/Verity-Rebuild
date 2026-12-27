//! CL08. A missed visit is one numbered offer, and planning shows nothing.
use super::*;

type Settled = (
    Orders,
    [usize; 2],
    verity_document::Document,
    magazine::Parts,
    Vec<u8>,
    bool,
);
fn settled(a: &App, path: &Path) -> R<Settled> {
    let b = a.book.as_ref().unwrap();
    let (doc, disk) = (b.work.live.document.clone(), ok(fs::read(path))?);
    let unsaved = b.changes.dirty || b.changes.history_dirty;
    Ok((
        orders(b),
        history(b)?,
        doc,
        parts(b, &a.editor)?,
        disk,
        unsaved,
    ))
}
type Shown = (
    (usize, usize, Option<usize>, (i64, i64)),
    Vec<Option<usize>>,
    usize,
);
fn shown(a: &App) -> Shown {
    let b = a.book.as_ref().unwrap();
    let slots = b.editors.iter().map(|e| e.as_ref().map(|e| e.slot_index()));
    (view(a), slots.collect(), a.editor.slot_index())
}

#[test]
fn cl08_replaced_offer_refuses_the_old_number() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let mut a = issue(&cap)?;
    fail_add(&mut a, BeforeVisit)?;
    let stale = [button_action(&a, AGAIN)?, button_action(&a, UNDO)?];
    let b = a.book.as_ref().unwrap();
    let ids = (b.work.live.slots[8], b.work.doc.pages[8].id.clone());
    let prior = view(&a);
    // Move misses the same page. Its offer replaces the one Add left.
    let reason = failure(VisitLookup, || a.execute(Do::Page(Move(8, 5, true))));
    assert!(
        reason.contains("command finished") && reason.contains("VisitLookup"),
        "{reason}"
    );
    assert!(button_x(&a, UNDO).is_err());
    save(&mut a, &path)?;
    let fresh = button_action(&a, AGAIN)?;
    let accepted = settled(&a, &path)?;
    assert_eq!((accepted.1, accepted.5), ([2, 0], false));
    for old in stale {
        assert!(a.execute(old).unwrap_err().contains("visit changed"));
    }
    let late = failure(VisitFrames, || a.execute(fresh));
    assert!(late.contains("VisitFrames"), "{late}");
    assert_eq!(prior, view(&a));
    assert!(accepted == settled(&a, &path)?);
    assert!(a.execute(stale[0]).is_err());
    let (result, trace) = observe(None, || click(&mut a, AGAIN));
    result?;
    assert!(trace.is_empty(), "{trace:?}");
    let seen = view(&a);
    assert_eq!((seen.1, seen.2), (8, None));
    // Every number is now spent, the accepted one and the replaced ones.
    for used in [fresh, stale[0], stale[1]] {
        a.execute(used)?;
    }
    assert_eq!(seen, view(&a));
    assert!(button_x(&a, AGAIN).is_err());
    assert!(accepted == settled(&a, &path)?);
    let b = a.book.as_ref().unwrap();
    assert_eq!(ids, (b.work.live.slots[8], b.work.doc.pages[8].id.clone()));
    assert_eq!((b.work.total(), b.visible_page()), (9, 8));
    Ok(())
}

#[test]
fn cl08_planning_shows_nothing_until_display() -> R<()> {
    let cap = capture()?;
    for route in [1, 2] {
        let mut a = issue(&cap)?;
        let page = destination(&mut a, route)?;
        a.view.offset = (29, 36);
        let before = shown(&a);
        let (selection, stamp) = (a.editor.locations(), a.editor.draft_stamp());
        let b = a.book.as_ref().unwrap();
        let (steps, doc) = (history(b)?, b.work.live.document.clone());
        let late = failure(VisitFrames, || b.plan_visit(&a.editor, page));
        assert!(late.contains("VisitFrames"), "{late}");
        let planned = b.plan_visit(&a.editor, page)?;
        assert_eq!(before, shown(&a), "route {route}");
        assert_eq!(selection, a.editor.locations());
        assert!(a.editor.matches_draft(&stamp));
        a.book
            .as_mut()
            .unwrap()
            .display_visit(&mut a.editor, planned);
        let after = shown(&a);
        let b = a.book.as_ref().unwrap();
        assert_eq!(
            (b.visible_page(), b.viewing.browse),
            (page, (route == 2).then_some(page))
        );
        assert_eq!(b.page, if route == 2 { before.0.1 } else { page });
        assert_eq!(after.0.3, (29, 36));
        if route == 2 {
            assert_eq!((&before.1, before.2), (&after.1, after.2));
        }
        assert_eq!((steps, doc), (history(b)?, b.work.live.document.clone()));
    }
    Ok(())
}
