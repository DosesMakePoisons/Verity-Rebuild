//! Rehearse the combined archive without installing a page change in the book.
use super::*;
use verity_document::Contraction;
use verity_studio::pagination::contraction::{Decision, HostUse, Keep};

fn example(cap: &Capture) -> R<(Book<'_>, Editor<'_>, String)> {
    example_with_photo(cap, 8)
}

pub(super) fn example_with_photo(
    cap: &Capture,
    picture: usize,
) -> R<(Book<'_>, Editor<'_>, String)> {
    let mut a = issue(cap)?;
    a.editor.place_test_caret(0, 12)?;
    a.insert_link(threads::Dest(32, None))?;
    let mut b = a.book.take().unwrap();
    let mut e = a.editor;
    add_story(&mut b, &mut e)?;
    add_reference(&mut b, &e)?;
    b.publish(&e)?;
    grow(&mut b, &mut e)?;
    b.prepare_flow(&mut e)?;
    e.edit(Command::Text(" Hello"))?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    assert_eq!(b.page, 9);
    let asset = place_photo(&mut b, picture)?;
    b.publish(&e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    e.select_all()?;
    Ok((b, e, asset))
}

#[test]
fn combined_replays_the_story_and_only_the_eligible_page() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e, asset) = example(&cap)?;
    let before = b.work.live.document.clone();
    let selection = e.locations();
    let slots = b.work.live.slots.clone();
    let pages = b.work.doc.pages.clone();
    let order = b.work.paging.order.clone();
    let (picture, tail) = (slots[8], slots[9]);
    propose_shorter(&mut b, &mut e)?;
    let decisions = b.publish_reviewed(&e)?;
    assert_eq!(
        decisions,
        [
            (picture, Decision::Retain(Keep::Host(HostUse::Artwork))),
            (tail, Decision::Eligible),
        ]
    );
    b.follow(&mut e)?;
    let shorter = b.work.live.document.clone();
    let caret = e.locations();
    let (_, archive) = b.combined_review(&e);
    let archive = archive.ok_or("No combined archive")?;
    let (undo, redo) = archive.replay()?;
    assert_eq!(undo.document, before);
    assert_eq!(undo.selection, selection);
    assert_eq!(undo.order, order);
    assert_eq!(redo.selection, caret);
    assert_eq!(redo.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert!(redo.document.row(tail).is_none());
    assert!(redo.document.row(picture).is_some());
    assert_eq!(b.work.live.document, shorter);
    assert_eq!(b.work.live.slots, slots);
    assert_eq!(b.work.paging.order, order);
    assert!(b.work.doc.pages == pages);
    assert!(b.pictures.images.contains_key(&asset));
    assert!(b.inline_at(&b.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    assert!(b.field_dest(&b.work.doc.stories[11]) == Some(threads::Dest(b.active, Some(0))));
    Ok(())
}

#[test]
fn combined_refuses_each_missing_record_and_retries_both_pages() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    b.prepare_flow(&mut e)?;
    e.edit(Command::Text(" Hello"))?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    let before = b.work.live.document.clone();
    shorten(&mut b, &mut e)?;
    let after = b.work.live.document.clone();
    let slots = b.work.live.slots.clone();
    let (decisions, archive) = b.combined_review(&e);
    assert_eq!(
        decisions,
        [
            (slots[8], Decision::Eligible),
            (slots[9], Decision::Eligible)
        ]
    );
    let archive = archive.ok_or("Missing two-page trial")?;
    let records = archive.records()?;
    assert_eq!(records.len(), 10);
    let mut redirected = records.clone();
    let positions = redirected
        .get_mut("trial-positions")
        .ok_or("Missing placements")?;
    let mut entries: Vec<serde_json::Value> = ok(serde_json::from_slice(positions))?;
    entries.swap(0, 1);
    *positions = ok(serde_json::to_vec(&entries))?;
    assert!(archive.replay_records(redirected).is_err());
    for key in records.keys() {
        let mut incomplete = records.clone();
        incomplete.remove(key);
        assert!(archive.replay_records(incomplete).is_err(), "Missing {key}");
        let mut damaged = records.clone();
        damaged.get_mut(key).unwrap().pop();
        assert!(archive.replay_records(damaged).is_err(), "Truncated {key}");
    }
    let (undo, redo) = archive.replay_records(records)?;
    assert_eq!(undo.document, before);
    assert_eq!(redo.order, (0..8).collect::<Vec<_>>());
    assert_eq!(b.work.live.document, after);
    assert_eq!(b.work.live.slots, slots);
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, before);
    b.story_history(&mut e, true)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, after);
    Ok(())
}

#[test]
fn combined_leaves_saved_links_picture_and_both_histories_intact() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e, asset) = example(&cap)?;
    let before = b.work.live.document.clone();
    let selection = e.locations();
    let path = transform_dir()?.join("combined.v11");
    let initial = saved(&mut b, &e, &path)?;
    shorten(&mut b, &mut e)?;
    let short = b.work.live.document.clone();
    let caret = e.locations();
    let final_parts = saved(&mut b, &e, &path)?;
    let original = ok(fs::read(&path))?;
    let (_, archive) = b.combined_review(&e);
    let archive = archive.ok_or("Missing archive after caching Undo")?;
    let records = archive.records()?;
    for (key, bytes) in &records {
        if !key.starts_with("detached") && !key.starts_with("trial-") {
            assert!(final_parts.get(key) == Some(bytes), "Different saved {key}");
        }
    }
    archive.replay_records(records)?;
    assert_eq!(ok(fs::read(&path))?, original);
    assert!(!b.changes.dirty);
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    for (redo, doc, endpoints) in [(false, before, selection), (true, short, caret)] {
        b.story_history(&mut e, redo)?;
        b.publish(&e)?;
        b.follow(&mut e)?;
        assert_eq!(b.work.live.document, doc);
        assert_eq!(e.locations(), endpoints);
        let parts = saved(&mut b, &e, &path)?;
        check_resources(&initial, &parts);
        drop(b);
        (b, e) = Book::load(&cap, Some(path.clone()))?;
        assert_eq!(b.work.live.document, doc);
        assert_eq!(e.locations(), endpoints);
    }
    assert!(b.pictures.images.contains_key(&asset));
    b.object_history(&mut e, false)?;
    assert!(b.work.doc.pages[8].objects.is_empty());
    assert!(b.pictures.images.contains_key(&asset));
    b.object_history(&mut e, true)?;
    assert_eq!(b.work.doc.pages[8].objects[0].asset.as_ref(), Some(&asset));
    Ok(())
}

pub(super) fn check_resources(initial: &magazine::Parts, current: &magazine::Parts) {
    for prefix in ["page/", "art/", "inline/", "asset/", "step/"] {
        let records: Vec<_> = initial
            .iter()
            .filter(|(k, _)| k.starts_with(prefix))
            .collect();
        assert!(!records.is_empty(), "Missing fixture {prefix}");
        for (key, bytes) in records {
            assert!(current.get(key) == Some(bytes), "Changed record {key}");
        }
    }
}

#[test]
fn combined_replays_the_earlier_heading_step_without_losing_later_pages() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e, _) = example(&cap)?;
    shorten(&mut b, &mut e)?;
    let order = b.work.paging.order.clone();
    let pages = b.work.doc.pages.clone();
    let slots = b.work.live.slots.clone();
    let headings = b.work.paging.positions.clone();
    let link = &b.work.doc.stories[11];
    assert!(b.field_dest(link).is_some());
    let mut history = magazine::Parts::new();
    b.work.art.store(&mut history)?;
    // Undo the picture and then the reference. The heading on the cover
    // was a peer of the second step, taken before either continuation existed.
    for redo in [false, false, true, true] {
        b.object_history(&mut e, redo)?;
        assert_eq!(b.work.paging.order, order);
        assert_eq!(b.work.live.slots, slots);
        assert_eq!(membership(&b), order);
        assert_eq!(b.work.sequence().pages, order);
    }
    assert!(b.work.doc.pages == pages);
    assert_eq!(b.work.paging.positions, headings);
    assert!(b.field_dest(&b.work.doc.stories[11]).is_some());
    let mut replayed = magazine::Parts::new();
    b.work.art.store(&mut replayed)?;
    assert!(history == replayed);
    Ok(())
}

#[test]
fn combined_rejects_an_unexplained_order_without_consuming_artwork_history() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e, _) = example(&cap)?;
    shorten(&mut b, &mut e)?;
    b.object_history(&mut e, false)?;
    let mut stored = magazine::Parts::new();
    b.work.art.store(&mut stored)?;
    let valid = b.work.sequence();
    let mut changed = valid.clone();
    changed.pages.swap(2, 3);
    b.work.doc.pages[0].sequence = Some(changed);
    b.work.art.observed[0] = b.work.doc.pages[0].clone();
    assert!(b.object_history(&mut e, false).is_err());
    let mut after = magazine::Parts::new();
    b.work.art.store(&mut after)?;
    assert!(after == stored);
    b.work.doc.pages[0].sequence = Some(valid);
    b.work.art.observed[0] = b.work.doc.pages[0].clone();
    b.object_history(&mut e, false)?;
    b.object_history(&mut e, true)?;
    assert!(b.field_dest(&b.work.doc.stories[11]).is_some());
    Ok(())
}

#[test]
fn combined_opens_the_private_record_with_links_assets_and_earlier_steps() -> R<()> {
    let cap = capture()?;
    let kept = Decision::Retain(Keep::Host(HostUse::Artwork));
    let clear = Decision::Eligible;
    check_private_record(&cap, 8, [kept, clear])?;
    check_private_record(&cap, 9, [clear, kept])
}

fn check_private_record(cap: &Capture, picture: usize, order: [Decision; 2]) -> R<()> {
    let (mut b, mut e, asset) = example_with_photo(cap, picture)?;
    let before = b.work.live.document.clone();
    shorten(&mut b, &mut e)?;
    let path = transform_dir()?.join("retained.v11");
    let mut parts = saved(&mut b, &e, &path)?;
    let live = ok(fs::read(&path))?;
    let (decisions, archive) = b.combined_review(&e);
    assert_eq!(
        decisions,
        [
            (b.work.live.slots[8], order[0]),
            (b.work.live.slots[9], order[1])
        ]
    );
    let archive = archive.ok_or("Missing rehearsal")?;
    let records = archive.records()?;
    let (undo, redo) = archive.replay_records(records.clone())?;
    assert_eq!(undo.document, before);
    assert_eq!(undo.order, b.work.paging.order);
    assert_eq!(redo.order, [0, 1, picture, 2, 3, 4, 5, 6, 7]);
    let mut cover = b.work.doc.pages[0].clone();
    cover
        .sequence
        .as_mut()
        .unwrap()
        .pages
        .clone_from(&redo.order);
    parts.insert("page/0".into(), ok(serde_json::to_vec(&cover))?);
    parts.extend(
        records
            .into_iter()
            .filter(|(key, _)| !key.starts_with("trial-")),
    );
    // Never write the hypothetical page order to disk.
    let bytes = ok(magazine::base(&redo.document, &parts))?;
    let (mut trial, mut editor) = Book::open_body(cap, &bytes, None, false)?;
    assert_eq!(trial.work.live.document, redo.document);
    assert_eq!(trial.work.paging.order, redo.order);
    assert_eq!(trial.work.live.slots, b.work.live.slots);
    assert_eq!(editor.locations(), e.locations());
    assert_eq!(editor.fragment_floor(), e.fragment_floor());
    assert_eq!(trial.work.doc.assets, b.work.doc.assets);
    assert!(trial.work.doc.pages[1..] == b.work.doc.pages[1..]);
    assert!(trial.inline_at(&trial.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    assert!(
        trial.field_dest(&trial.work.doc.stories[11]) == Some(threads::Dest(trial.active, Some(0)))
    );
    // The saved story step alone cannot restore a privately detached page.
    let refusal = trial.story_history(&mut editor, false).unwrap_err();
    assert_eq!(refusal, "The saved frame no longer belongs to this story");
    assert_eq!(trial.work.live.document, redo.document);
    assert_eq!(editor.locations(), e.locations());
    trial.object_history(&mut editor, false)?;
    assert!(trial.pictures.images.contains_key(&asset));
    trial.object_history(&mut editor, true)?;
    assert!(trial.work.doc.pages[picture] == b.work.doc.pages[picture]);
    assert_eq!(trial.work.paging.order, redo.order);
    assert_eq!(ok(fs::read(path))?, live);
    assert_eq!(b.work.live.document.pages().count(), 10);
    Ok(())
}

#[test]
fn combined_restores_the_counter_after_an_unrelated_story_was_added() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    let caption = overflow::frame(2, [80, 100, 160, 30], "River", 14);
    b.editors.push(Some(b.work.live.editor(&cap, &caption)?));
    b.work.doc.stories.push(caption);
    b.publish(&e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    let before = b.work.live.document.clone();
    shorten(&mut b, &mut e)?;
    let (_, trial) = b.combined_review(&e);
    let (undo, _) = trial.ok_or("Missing counter proof")?.replay()?;
    assert_eq!(undo.document.snapshot().counter, before.snapshot().counter);
    assert_eq!(undo.document, before);
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, before);
    Ok(())
}
