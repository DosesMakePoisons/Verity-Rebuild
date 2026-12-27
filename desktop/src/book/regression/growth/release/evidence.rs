//! Exercise the advisory decision through the same publish path as a text edit.
use super::*;
use verity_document::{Contraction, Identity};
use verity_studio::pagination::contraction::{Decision, HostUse, Keep, Unknown};

fn removable(cap: &Capture) -> R<(Book<'_>, Editor<'_>)> {
    let (mut b, e) = grown(cap)?;
    update_policy(&mut b, |policy| policy.contraction = Contraction::Remove)?;
    Ok((b, e))
}

fn review<'a>(b: &mut Book<'a>, e: &mut Editor<'a>) -> R<Vec<(Identity, Decision)>> {
    let order = b.work.paging.order.clone();
    let slots = b.work.live.slots.clone();
    propose_shorter(b, e)?;
    let result = b.publish_reviewed(e)?;
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 2);
    assert_eq!(b.work.paging.order, order);
    assert_eq!(b.work.live.slots, slots);
    assert_eq!(b.review_release(e), result);
    Ok(result)
}

#[test]
fn release_reviews_only_the_measured_revision() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = removable(&cap)?;
    let page = b.work.live.slots[8];
    let clear = vec![(page, Decision::Eligible)];
    assert_eq!(review(&mut b, &mut e)?, clear);
    let measured = b.work.live.document.clone();
    let stale = vec![(page, Decision::Unresolved(Unknown::Allocation))];
    let mut snapshot = measured.snapshot();
    let paragraph = snapshot
        .rows
        .iter_mut()
        .find_map(|r| match &mut r.own {
            Own::Paragraph(p) if p.text == "Hello" => Some(p),
            _ => None,
        })
        .ok_or("Missing linked paragraph")?;
    paragraph.text = "World".into();
    b.work.live.document =
        verity_document::Document::open(snapshot).map_err(|e| format!("{e:?}"))?;
    assert_eq!(b.review_release(&e), stale);
    b.work.live.document = measured;
    b.work.live.slots.swap(7, 8);
    assert_eq!(b.review_release(&e), stale);
    b.work.live.slots.swap(7, 8);
    let key = std::mem::replace(&mut b.work.doc.pages[8].id, uid());
    assert_eq!(b.review_release(&e), stale);
    b.work.doc.pages[8].id = key;
    assert_eq!(b.review_release(&e), clear);
    Ok(())
}

#[test]
fn release_obeys_policy_and_keeps_the_picture() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    let page = b.work.live.slots[8];
    assert_eq!(
        review(&mut b, &mut e)?,
        [(page, Decision::Retain(Keep::Policy))]
    );
    let (mut b, mut e) = removable(&cap)?;
    let page = b.work.live.slots[8];
    let asset = add_photo(&mut b)?;
    assert_eq!(
        review(&mut b, &mut e)?,
        [(page, Decision::Retain(Keep::Host(HostUse::Artwork)))]
    );
    assert!(b.pictures.images.contains_key(&asset));
    assert_eq!(b.work.doc.pages[8].objects[0].asset.as_ref(), Some(&asset));
    Ok(())
}

#[test]
fn release_follows_paragraphs_and_inline_links_and_refuses_missing_targets() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.editor.place_test_caret(0, 12)?;
    a.insert_link(threads::Dest(32, None))?;
    let mut b = a.book.take().unwrap();
    let mut e = a.editor;
    add_story(&mut b, &mut e)?;
    let (key, serial) = add_reference(&mut b, &e)?;
    b.publish(&e)?;
    grow(&mut b, &mut e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    let page = b.work.live.slots[8];
    let clear = [(page, Decision::Eligible)];
    assert_eq!(review(&mut b, &mut e)?, clear);
    let index = (b.active, serial);
    b.work.paging.positions.insert(index, 2);
    assert_eq!(
        b.review_release(&e),
        [(page, Decision::Unresolved(Unknown::Host))]
    );
    b.refresh_positions(&e)?;
    assert_eq!(b.review_release(&e), clear);
    let source = &b.work.doc.stories[11];
    let dest = b.field_dest(source).ok_or("Paragraph was lost")?;
    assert_eq!(b.work.location(dest).0, 0);
    assert!(b.inline_at(&b.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    let field = source.id.clone();
    let slot = source.frames[0].page;
    let target = b.work.doc.pages[slot].fields.get_mut(&field).unwrap();
    *target = fields::Role::Paragraph(key, serial + 1, false);
    b.publish(&e)?;
    assert_eq!(
        b.review_release(&e),
        [(page, Decision::Unresolved(Unknown::Host))]
    );
    Ok(())
}

#[test]
fn release_keeps_a_page_named_by_artwork_redo() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = removable(&cap)?;
    let page = b.work.live.slots[8];
    add_photo(&mut b)?;
    b.publish(&e)?;
    b.object_history(&mut e, false)?;
    assert!(b.work.doc.pages[8].objects.is_empty());
    assert_eq!(
        review(&mut b, &mut e)?,
        [(page, Decision::Retain(Keep::Host(HostUse::PageTarget)))]
    );
    b.object_history(&mut e, true)?;
    assert_eq!(b.work.doc.pages[8].objects.len(), 1);
    Ok(())
}

#[test]
fn release_keeps_sequence_dependencies_and_unknown_records() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = removable(&cap)?;
    let page = b.work.live.slots[8];
    b.work
        .optional
        .insert("optional/unread".into(), vec![11, 12]);
    let missing = [(page, Decision::Unresolved(Unknown::Host))];
    assert_eq!(review(&mut b, &mut e)?, missing);
    assert_eq!(b.work.optional.remove("optional/unread").unwrap(), [11, 12]);
    assert_eq!(b.review_release(&e), [(page, Decision::Eligible)]);
    b.work.paging.order.swap(1, 2);
    assert_eq!(b.review_release(&e), missing);
    b.work.paging.order.swap(1, 2);
    b.work.doc.pages[0].name.push_str(" proof");
    b.publish(&e)?;
    assert_eq!(
        b.review_release(&e),
        [(page, Decision::Retain(Keep::Host(HostUse::Dependency)))]
    );
    Ok(())
}

#[test]
fn release_checks_both_pages_in_story_order_and_preserves_history() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = removable(&cap)?;
    b.prepare_flow(&mut e)?;
    e.edit(Command::Text(" Hello"))?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    assert_eq!(b.page, 9);
    let (first, last) = (b.work.live.slots[8], b.work.live.slots[9]);
    add_photo(&mut b)?;
    b.publish(&e)?;
    let before = b.work.live.document.clone();
    let pages = b.work.doc.pages.clone();
    assert_eq!(
        review(&mut b, &mut e)?,
        [
            (first, Decision::Retain(Keep::Host(HostUse::Artwork))),
            (last, Decision::Eligible),
        ]
    );
    let shorter = b.work.live.document.clone();
    for (redo, expected) in [(false, before), (true, shorter)] {
        b.story_history(&mut e, redo)?;
        b.publish(&e)?;
        assert_eq!(b.work.live.document, expected);
        assert!(b.work.doc.pages == pages);
        assert!(b.review_release(&e).is_empty());
    }
    Ok(())
}

#[test]
fn release_refuses_a_changed_owner_or_page_key_before_publication() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = removable(&cap)?;
    propose_shorter(&mut b, &mut e)?;
    let before = b.work.live.document.clone();
    let page = b.work.live.slots[8];
    let owner = before
        .snapshot()
        .rows
        .into_iter()
        .find(|r| matches!(&r.own, Own::Story(s) if s.key != b.work.doc.stories[b.active].id))
        .unwrap()
        .id;
    let Outcome::Done(other, ..) = before
        .apply(Change::SetPageRole(page, PageRole::Continuation { owner }))
        .map_err(|e| e.sentence())?
    else {
        return Err("No ownership change".into());
    };
    b.work.live.document = other.clone();
    assert!(b.publish_reviewed(&e).is_err());
    assert_eq!(b.work.live.document, other);
    b.work.live.document = before.clone();
    let original = std::mem::replace(&mut b.work.doc.pages[8].id, uid());
    assert!(b.publish_reviewed(&e).is_err());
    assert_eq!(b.work.live.document, before);
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 3);
    assert!(b.retry_edit(&mut e).is_err());
    b.work.doc.pages[8].id = original;
    b.retry_edit(&mut e)?;
    assert_eq!(b.review_release(&e), [(page, Decision::Eligible)]);
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, before);
    Ok(())
}

#[test]
fn release_retains_an_assigned_reservation_across_reopen() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = removable(&cap)?;
    let page = b.work.live.slots[8];
    let doc = &b.work.live.document;
    let PageRole::Continuation { owner } = doc.page_facts(page).map_err(|e| e.sentence())?.role
    else {
        return Err("Missing continuation".into());
    };
    let role = PageRole::Reserved {
        purpose: Some("Letters".into()),
        allowed_owner: Some(owner),
    };
    let Outcome::Done(before, ..) = doc
        .apply(Change::SetPageRole(page, role))
        .map_err(|e| e.sentence())?
    else {
        return Err("Reservation unchanged".into());
    };
    b.work.live.document = before.clone();
    assert_eq!(
        review(&mut b, &mut e)?,
        [(page, Decision::Retain(Keep::Reserved))]
    );
    b.follow(&mut e)?;
    let shorter = b.work.live.document.clone();
    let path = transform_dir()?.join("reserved.v11");
    b.write(&e, &path)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.work.live.document, shorter);
    for (redo, expected) in [(false, before), (true, shorter)] {
        b.story_history(&mut e, redo)?;
        b.publish(&e)?;
        assert_eq!(b.work.live.document, expected);
    }
    Ok(())
}

#[test]
fn release_refuses_incomplete_artwork_and_stale_frame_geometry() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = removable(&cap)?;
    let page = b.work.live.slots[8];
    let clear = [(page, Decision::Eligible)];
    let missing = [(page, Decision::Unresolved(Unknown::Host))];
    assert_eq!(review(&mut b, &mut e)?, clear);
    let key = b.work.doc.pages[0].objects[0].asset.clone().unwrap();
    let image = b.pictures.images.remove(&key).unwrap();
    assert_eq!(b.review_release(&e), missing);
    b.pictures.images.insert(key, image);
    b.work.doc.stories[b.active].frames[0].rect[0] += 1;
    assert_eq!(b.review_release(&e), missing);
    b.work.doc.stories[b.active].frames[0].rect[0] -= 1;
    assert_eq!(b.review_release(&e), clear);
    assert!(b.publish_reviewed(&e)?.is_empty());
    Ok(())
}

#[test]
fn release_distinguishes_unknown_paper_from_artwork() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = removable(&cap)?;
    let page = b.work.live.slots[8];
    // Simulate a file with no saved explanation for the paper difference.
    b.work.doc.pages[0].paper ^= 1;
    b.work.art.observed[0].paper ^= 1;
    assert_eq!(
        review(&mut b, &mut e)?,
        [(page, Decision::Unresolved(Unknown::Host))]
    );
    b.work.doc.pages[0].paper ^= 1;
    b.publish(&e)?;
    assert_eq!(
        b.review_release(&e),
        [(page, Decision::Retain(Keep::Host(HostUse::Dependency)))]
    );
    Ok(())
}
