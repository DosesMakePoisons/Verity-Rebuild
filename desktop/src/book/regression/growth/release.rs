//! C8b keeps the page, artwork and paragraph destination through frame release.
use super::*;
use verity_document::{Change, Outcome, Own, PageRole};

mod archive;
mod branches;
mod destinations;
mod durable;
mod evidence;
mod handoff;
mod interleaved;
mod interrupted;
mod live;
mod navigation;
mod planning;
mod regrowth;
mod retry;
mod settlement;
mod stories;
mod withdrawal;

fn change_owner(b: &mut Book) -> R<()> {
    let before = &b.work.live;
    let page = b.work.live.slots[1];
    let owner = before.document.page_place(page).unwrap().docket;
    let Some(Own::Docket(mut facts)) = before.document.row(owner).map(|row| row.own.clone()) else {
        return Err("Missing docket".into());
    };
    facts.name = "New owner".into();
    let at = before
        .document
        .dockets()
        .position(|id| id == owner)
        .unwrap()
        + 1;
    let Outcome::Done(expanded, ..) = before
        .document
        .apply(Change::AddDocket(facts, at))
        .map_err(|e| e.sentence())?
    else {
        return Err("Missing new docket".into());
    };
    let peer = expanded.dockets().nth(at).unwrap();
    let mut snapshot = expanded.snapshot();
    let pages = std::mem::take(
        &mut snapshot
            .rows
            .iter_mut()
            .find(|row| row.id == owner)
            .unwrap()
            .order,
    );
    snapshot
        .rows
        .iter_mut()
        .find(|row| row.id == peer)
        .unwrap()
        .order = pages;
    b.work.live.document =
        verity_document::Document::open(snapshot).map_err(|err| format!("{err:?}"))?;
    assert_ne!(b.work.live.document.page_place(page).unwrap().docket, owner);
    Ok(())
}

fn grown(cap: &Capture) -> R<(Book<'_>, Editor<'_>)> {
    let (mut b, mut e) = Book::load(cap, None)?;
    add_story(&mut b, &mut e)?;
    grow(&mut b, &mut e)?;
    Ok((b, e))
}

fn add_story<'a>(b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
    add_story_on(b, e, (0, 1))
}

fn add_story_on<'a>(b: &mut Book<'a>, e: &mut Editor<'a>, (first, page): (usize, usize)) -> R<()> {
    let mut text = overflow::frame(first, [40, 60, 48, 28], "Hello Hello", 14);
    text.frames.push(Room {
        id: uid(),
        page,
        rect: [72, 96, 48, 28],
        anchor: None,
    });
    let editor = b.work.live.editor(b.cap, &text)?;
    b.work.doc.stories.push(text);
    b.editors.push(Some(editor));
    b.focus(e, page, b.editors.len() - 1)?;
    b.publish(e)?;
    automatic(b)
}

fn grow<'a>(b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
    b.prepare_flow(e)?;
    e.place_test_caret(0, 11)?;
    e.edit(Command::Text(" Hello"))?;
    b.publish(e)?;
    b.follow(e)?;
    assert_eq!(b.page, 8);
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 3);
    Ok(())
}

fn propose_shorter<'a>(b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
    b.prepare_flow(e)?;
    e.select_all()?;
    e.paste("Hello")
}

fn shorten<'a>(b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
    propose_shorter(b, e)?;
    b.publish(e)?;
    b.follow(e)
}

fn add_photo(b: &mut Book) -> R<String> {
    place_photo(b, 8)
}

fn place_photo(b: &mut Book, slot: usize) -> R<String> {
    let mut photo = b.work.doc.pages[0].objects[0].clone();
    photo.id = uid();
    photo.rect = [100, 200, 300, 250];
    let asset = photo.asset.clone().ok_or("Missing cover photo")?;
    b.work.doc.pages[slot].objects.push(photo);
    Ok(asset)
}

fn saved(b: &mut Book, e: &Editor, path: &Path) -> R<magazine::Parts> {
    b.write(e, path)?;
    let (doc, parts) = ok(magazine::read(&ok(fs::read(path))?))?;
    assert_eq!(doc, b.work.live.document);
    assert!(!parts.keys().any(|key| key.starts_with("trial-")));
    assert!(!parts.keys().any(|key| key.starts_with("detached")));
    Ok(parts)
}

fn check_backup(
    path: &Path,
    prior: &[u8],
    before: &verity_document::Document,
    (asset, image): (&str, &str),
) -> R<()> {
    let backup = ok(fs::read(path.with_extension("v11.bak")))?;
    assert_eq!(backup, prior);
    let (recovered, parts) = ok(magazine::recover(
        &[],
        &backup,
        prior.len(),
        fingerprint(prior),
    ))?;
    assert_eq!(&recovered, before);
    assert_eq!(
        parts[&format!("asset/{asset}")],
        ok(STANDARD.decode(image))?
    );
    assert!(ok(fs::read(path))?.starts_with(prior));
    Ok(())
}

fn add_reference(b: &mut Book, e: &Editor) -> R<(String, u64)> {
    let text = &b.work.doc.stories[b.active];
    let key = text.id.clone();
    let serial = text.paragraphs[0].serial;
    b.work.doc.pages[0]
        .levels
        .insert(key.clone(), BTreeMap::from([(serial, 1)]));
    let reference = &b.work.doc.stories[11];
    let host = reference.frames[0].page;
    b.work.doc.pages[host].fields.insert(
        reference.id.clone(),
        fields::Role::Paragraph(key.clone(), serial, false),
    );
    b.refresh_positions(e)?;
    Ok((key, serial))
}

fn thumbnail(b: &Book, e: &Editor) -> R<Vec<u32>> {
    let v = View {
        offset: (0, 0),
        ..View::portrait((1280, 740))
    };
    studio::navigator(b, (e, &Workspace::default()), (v, &mut vec![0; 1280 * 740]))?;
    Ok(b.viewing.previews.borrow()[8].as_ref().unwrap().1.clone())
}

#[test]
fn release_replays_the_same_frame_picture_and_destination() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    let asset = add_photo(&mut b)?;
    add_reference(&mut b, &e)?;
    e.select_all()?;
    let selection = e.locations();
    let path = transform_dir()?.join("release.v11");
    b.write(&e, &path)?;
    let prior = ok(fs::read(&path))?;
    let before = b.work.live.document.clone();
    let pages = b.work.doc.pages.clone();
    let assets = b.work.doc.assets.clone();
    let order = b.work.paging.order.clone();
    let slots = b.work.live.slots.clone();
    let occupied = thumbnail(&b, &e)?;
    shorten(&mut b, &mut e)?;
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 2);
    let short = b.work.live.document.clone();
    let caret = e.locations();
    let released = thumbnail(&b, &e)?;
    assert!(occupied != released);
    b.write(&e, &path)?;
    drop(b);
    check_backup(&path, &prior, &before, (&asset, &assets[&asset]))?;
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    let versions = [(&before, &occupied, selection), (&short, &released, caret)];
    for redo in [false, true] {
        let (initial, preview, _) = versions[usize::from(!redo)];
        let (expected, image, endpoints) = versions[usize::from(redo)];
        assert_eq!(&b.work.live.document, initial);
        assert!(&thumbnail(&b, &e)? == preview);
        b.story_history(&mut e, redo)?;
        b.publish(&e)?;
        b.follow(&mut e)?;
        assert_eq!(&b.work.live.document, expected);
        assert_eq!(e.locations(), endpoints);
        assert_eq!(b.work.paging.order, order);
        assert_eq!(b.work.live.slots, slots);
        assert!(b.work.doc.pages == pages && b.work.doc.assets == assets);
        assert!(b.pictures.images.contains_key(&asset));
        let dest = b
            .field_dest(&b.work.doc.stories[11])
            .ok_or("Missing reference")?;
        assert_eq!(dest.0, b.active);
        assert_eq!(dest.1, Some(0));
        assert!(&thumbnail(&b, &e)? == image);
        b.write(&e, &path)?;
        drop(b);
        (b, e) = Book::load(&cap, Some(path.clone()))?;
    }
    assert_eq!(b.work.live.document, short);
    Ok(())
}

#[test]
fn release_rejects_a_frame_on_another_owners_page() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    shorten(&mut b, &mut e)?;
    let path = transform_dir()?.join("changed.v11");
    b.write(&e, &path)?;
    let (doc, parts) = ok(magazine::read(&ok(fs::read(&path))?))?;
    let page = b.work.live.slots[8];
    let owner = doc
        .snapshot()
        .rows
        .into_iter()
        .find(|r| matches!(r.own, Own::Story(_)))
        .unwrap()
        .id;
    let change = Change::SetPageRole(page, PageRole::Continuation { owner });
    let Outcome::Done(other, ..) = doc.apply(change).map_err(|e| e.sentence())? else {
        return Err("Missing owner change".into());
    };
    b.work.live.document = other.clone();
    let caret = e.locations();
    assert!(b.story_history(&mut e, false).is_err());
    assert_eq!(e.locations(), caret);
    assert!(!b.changes.dirty);
    assert_eq!(b.work.live.document, other);
    b.work.live.document = doc;
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 3);
    let changed = ok(magazine::base(&other, &parts))?;
    let altered = path.with_extension("other.v11");
    ok(fs::write(&altered, &changed))?;
    assert!(Book::load(&cap, Some(altered.clone())).is_err());
    assert_eq!(ok(fs::read(altered))?, changed);
    Ok(())
}

#[test]
fn release_keeps_a_rotated_frame_and_its_artwork_history() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    let key = transform::key(&b.work.doc.stories[b.active].frames[2].id, true);
    b.work.doc.pages[8].angles.insert(key.clone(), 300);
    b.publish(&e)?;
    shorten(&mut b, &mut e)?;
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 3);
    assert_eq!(b.work.doc.pages[8].angles[&key], 300);
    b.object_history(&mut e, false)?;
    assert!(!b.work.doc.pages[8].angles.contains_key(&key));
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    shorten(&mut b, &mut e)?;
    assert_eq!(
        b.work.doc.stories[b.active].frames.len(),
        3,
        "pending artwork Redo"
    );
    b.object_history(&mut e, true)?;
    assert_eq!(b.work.doc.pages[8].angles[&key], 300);
    Ok(())
}

#[test]
fn e06_linked_growth_and_review_are_consumed_once() -> R<()> {
    use super::super::page_baseline::acceptance::{Step, TEXT, observe, unchanged};
    use verity_document::Contraction;
    use verity_studio::pagination::contraction::Decision;
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    add_story(&mut b, &mut e)?;
    let prior = b.work.paging.order.clone();
    let (result, trace) = observe(None, || grow(&mut b, &mut e));
    result?;
    let mut expected = TEXT.to_vec();
    expected.push(Step::Review);
    assert_eq!(trace, expected);
    assert_eq!(b.work.paging.order.len(), prior.len() + 1);
    assert_eq!(b.work.paging.order, membership(&b));
    unchanged(&mut b, &e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    propose_shorter(&mut b, &mut e)?;
    let (result, trace) = observe(None, || b.publish_reviewed(&e));
    assert_eq!(trace, expected);
    assert_eq!(result?, [(b.work.live.slots[8], Decision::Eligible)]);
    unchanged(&mut b, &e)
}

#[test]
fn e06_linked_error_stops_before_first_sync() -> R<()> {
    use super::super::page_baseline::acceptance::{Step, observe};
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    propose_shorter(&mut b, &mut e)?;
    let prior = b.work.live.document.clone();
    let selection = e.locations();
    let stamp = e.draft_stamp();
    b.work.live.slots.swap(0, 1);
    let (result, steps) = observe(None, || b.publish_reviewed(&e));
    b.work.live.slots.swap(0, 1);
    assert_eq!(result.unwrap_err(), "Linked story changed during preview");
    assert!(!steps.contains(&Step::First));
    assert!(b.retry_available() && e.matches_draft(&stamp));
    assert_eq!(prior, b.work.live.document);
    assert_eq!(selection, e.locations());
    Ok(())
}

#[test]
fn a05_private_rehearsal_cannot_clone_an_interruption() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = settlement::example(&cap, verity_document::Opening::Right, 1)?;
    shorten(&mut b, &mut e)?;
    let before = b.work.live.clone();
    let stamp = e.draft_stamp();
    let plan = b.plan_removals(&e).unwrap();
    assert!(plan.rehearse(&b).is_ok());
    b.simulate_interruption(crate::editing::pending::Scope::Partial, &e);
    assert_eq!(plan.rehearse(&b).err(), Some(b.pending_error()));
    assert!(before == b.work.live && e.matches_draft(&stamp));
    Ok(())
}

mod cancel;
