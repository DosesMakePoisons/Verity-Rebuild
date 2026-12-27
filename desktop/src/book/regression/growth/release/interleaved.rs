//! Interleave a linked edit with page moves, artwork history and resizing.
use super::*;
use verity_document::Contraction;
use verity_studio::pagination::contraction::Decision;

#[test]
fn combined_keeps_an_earlier_page_move_through_growth_and_release() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(pages::Action::Move(4, 6, true))?;
    let mut b = a.book.take().unwrap();
    let mut e = a.editor;
    assert_eq!(membership(&b), [0, 1, 2, 3, 5, 6, 4, 7]);
    add_story_on(&mut b, &mut e, (2, 3))?;
    grow(&mut b, &mut e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    shorten(&mut b, &mut e)?;
    let (_, trial) = b.combined_review(&e);
    let (_, redo) = trial.ok_or("Movement blocked the rehearsal")?.replay()?;
    assert_eq!(redo.order, [0, 1, 2, 3, 5, 6, 4, 7]);
    let path = transform_dir()?.join("moved.v11");
    let parts = saved(&mut b, &e, &path)?;
    let after = b.work.live.document.clone();
    let order = b.work.paging.order.clone();
    assert_eq!(order, [0, 1, 2, 3, 8, 5, 6, 4, 7]);
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    b.object_history(&mut e, false)?;
    assert_eq!(membership(&b), [0, 1, 2, 3, 8, 4, 5, 6, 7]);
    assert_eq!(b.work.paging.order, membership(&b));
    let undone = saved(&mut b, &e, &path)?;
    assert!(undone["art/1/0"] == parts["art/0/0"]);
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    b.object_history(&mut e, true)?;
    assert_eq!(b.work.paging.order, order);
    assert_eq!(b.work.live.document, after);
    assert!(saved(&mut b, &e, &path)?["art/0/0"] == parts["art/0/0"]);
    Ok(())
}

#[test]
fn combined_resize_matches_live_and_reopened_history() -> R<()> {
    let cap = capture()?;
    check_resize(&cap, false)?;
    check_resize(&cap, true)
}

fn check_resize(cap: &Capture, reverse: bool) -> R<()> {
    let (mut b, mut e) = grown(cap)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    let before = b.work.live.document.clone();
    let order = b.work.paging.order.clone();
    b.prepare_flow(&mut e)?;
    e.check_linked_resize(reverse, false)?;
    b.publish(&e)?;
    let endpoints = e.locations();
    assert_eq!(b.work.live.document, before);
    b.prepare_flow(&mut e)?;
    e.check_linked_resize(reverse, true)?;
    let decisions = b.publish_reviewed(&e)?;
    assert_eq!(decisions, [(b.work.live.slots[8], Decision::Eligible)]);
    let short = b.work.live.document.clone();
    let caret = e.locations();
    let (_, trial) = b.combined_review(&e);
    let (undo, redo) = trial.ok_or("Missing resize rehearsal")?.replay()?;
    assert_eq!(undo.document, before);
    assert_eq!(undo.selection, endpoints);
    assert_eq!(redo.selection, caret);
    assert_eq!(redo.order, (0..8).collect::<Vec<_>>());
    let path = transform_dir()?.join("resize.v11");
    for reopen in [false, true] {
        if reopen {
            saved(&mut b, &e, &path)?;
            drop(b);
            (b, e) = Book::load(cap, Some(path.clone()))?;
        }
        for (redo, expected, selection) in [(false, &before, endpoints), (true, &short, caret)] {
            b.story_history(&mut e, redo)?;
            b.publish(&e)?;
            b.follow(&mut e)?;
            assert_eq!(&b.work.live.document, expected);
            assert_eq!(e.locations(), selection);
            assert_eq!(b.work.paging.order, order);
        }
    }
    Ok(())
}

#[test]
fn combined_reopens_when_the_earlier_move_includes_the_insertion_point() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(pages::Action::Move(3, 5, true))?;
    let mut b = a.book.take().unwrap();
    let mut e = a.editor;
    assert_eq!(membership(&b), [0, 1, 2, 4, 5, 3, 6, 7]);
    add_story_on(&mut b, &mut e, (2, 3))?;
    grow(&mut b, &mut e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    shorten(&mut b, &mut e)?;
    let path = transform_dir()?.join("overlap.v11");
    saved(&mut b, &e, &path)?;
    let order = b.work.paging.order.clone();
    let after = b.work.live.document.clone();
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.work.paging.order, order);
    assert_eq!(b.work.live.document, after);
    // Moving the insertion point would separate this page from its owner.
    assert!(b.object_history(&mut e, false).is_err());
    assert_eq!(b.work.live.document, after);
    assert_eq!(b.work.paging.order, order);
    for _ in 0..2 {
        b.story_history(&mut e, false)?;
        b.publish(&e)?;
    }
    b.object_history(&mut e, false)?;
    assert_eq!(b.work.paging.order, (0..8).collect::<Vec<_>>());
    assert_eq!(membership(&b), b.work.paging.order);
    Ok(())
}

#[test]
fn combined_preserves_cover_history_when_undo_reaches_growth() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    add_reference(&mut b, &e)?;
    b.publish(&e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    let before = b.work.live.document.clone();
    shorten(&mut b, &mut e)?;
    let short = b.work.live.document.clone();
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, before);
    let blocked = b.story_history(&mut e, false);
    let path = transform_dir()?.join("linked-cover.v11");
    b.write(&e, &path)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert_eq!(
        blocked.unwrap_err(),
        "Artwork history still needs this page order"
    );
    assert_eq!(b.work.live.document, before);
    b.story_history(&mut e, true)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, short);
    b.object_history(&mut e, false)?;
    b.object_history(&mut e, true)?;
    assert!(b.field_dest(&b.work.doc.stories[11]).is_some());
    Ok(())
}

#[test]
#[ignore = "time repeated native frame release in a release build"]
fn combined_publish_timing() -> R<()> {
    let cap = capture()?;
    for rehearse in [false, true] {
        let (mut b, mut e) = grown(&cap)?;
        if rehearse {
            update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
        }
        let before = b.work.live.document.clone();
        let mut elapsed = vec![];
        for _ in 0..40 {
            propose_shorter(&mut b, &mut e)?;
            let start = std::time::Instant::now();
            let decisions = b.publish_reviewed(&e)?;
            elapsed.push(start.elapsed());
            assert_eq!(decisions.len(), 1);
            assert_eq!(decisions[0].1 == Decision::Eligible, rehearse);
            b.story_history(&mut e, false)?;
            b.publish(&e)?;
            assert_eq!(b.work.live.document, before);
        }
        elapsed.sort();
        eprintln!(
            "Rehearsal {rehearse}, median {:?}, p95 {:?}, maximum {:?}",
            elapsed[19], elapsed[37], elapsed[39]
        );
    }
    Ok(())
}
