//! Compare a private sequence with native story history after each reopen.
use super::*;
use archive::example_with_photo;
use durable::{advance, append, refuse, reopen, write_trial};
use native::combined::resume;
use verity_document::Document;

type Snapshot = (Document, magazine::Parts);

pub(super) fn read(path: &Path) -> R<Snapshot> {
    ok(magazine::read(&ok(fs::read(path))?))
}

pub(super) fn replace<'a>(b: &mut Book<'a>, e: &mut Editor<'a>, words: usize) -> R<()> {
    b.prepare_flow(e)?;
    e.select_all()?;
    e.paste(&vec!["Hello"; words].join(" "))?;
    b.publish(e)?;
    b.follow(e)?;
    assert_eq!(b.work.doc.stories[b.active].frames.len(), words.max(2));
    Ok(())
}

pub(super) fn start(cap: &Capture, path: &Path) -> R<()> {
    let (mut b, mut e, _) = example_with_photo(cap, 8)?;
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 23)?;
    e.edit(Command::Text(" Hello Hello"))?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 6);
    replace(&mut b, &mut e, 5)?;
    write_trial(&mut b, &e, path)?;
    Ok(())
}

pub(super) fn extend(cap: &Capture, path: &Path, words: usize) -> R<()> {
    let prior = ok(fs::read(path))?;
    let (mut b, mut e) = resume(cap, &prior)?;
    replace(&mut b, &mut e, words)?;
    let (doc, records) = b.next_trial(&e, &prior)?;
    append(path, &prior, &doc, records)?;
    control(cap, path, Edit::Replace(words))
}

pub(super) enum Edit {
    Replace(usize),
    Undo,
    Redo,
}

// Follow the same gestures independently in an ordinary magazine. It
// keeps every page and has no knowledge of the private command.
pub(super) fn control(cap: &Capture, path: &Path, action: Edit) -> R<()> {
    let live = path.with_extension("live.v11");
    let (mut b, mut e) = Book::load(cap, Some(live.clone()))?;
    if let Edit::Replace(n) = action {
        replace(&mut b, &mut e, n)?;
    } else {
        let redo = matches!(action, Edit::Redo);
        b.story_history(&mut e, redo)?;
        b.publish(&e)?;
        b.follow(&mut e)?;
    }
    saved(&mut b, &e, &live)?;
    Ok(())
}

pub(super) fn compare(cap: &Capture, path: &Path, pages: usize) -> R<Snapshot> {
    let live = path.with_extension("live.v11");
    let (ordinary, editor) = Book::load(cap, Some(live.clone()))?;
    let (mut full, restored) = resume(cap, &ok(fs::read(path))?)?;
    assert_eq!(ordinary.work.paging.order.len(), 12);
    assert_eq!(full.work.live.document, ordinary.work.live.document);
    assert_eq!(full.work.paging.order, ordinary.work.paging.order);
    assert_eq!(full.work.live.slots, ordinary.work.live.slots);
    assert_eq!(restored.locations(), editor.locations());
    assert_eq!(restored.fragment_floor(), editor.fragment_floor());
    assert!(full.magazine_parts(&restored)? == read(&live)?.1);
    let (b, e) = reopen(cap, path)?;
    let actual = read(path)?;
    let mut order = vec![0, 1];
    order.extend(8..pages);
    order.extend(2..8);
    assert_eq!(b.work.paging.order, order);
    assert_eq!(b.work.live.document, actual.0);
    assert_eq!(b.work.live.slots, full.work.live.slots);
    assert_eq!(e.locations(), editor.locations());
    assert!(b.inline_at(&b.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    assert!(b.field_dest(&b.work.doc.stories[11]) == Some(threads::Dest(b.active, Some(0))));
    assert!(b.work.doc.pages[8] == ordinary.work.doc.pages[8]);
    let photo = b.work.doc.pages[8].objects[0]
        .asset
        .as_ref()
        .ok_or("Missing photo")?;
    assert!(b.pictures.images.contains_key(photo));
    Ok(actual)
}

pub(super) fn walk(cap: &Capture, path: &Path, redo: bool, pages: usize) -> R<Snapshot> {
    advance(cap, path, redo)?;
    control(cap, path, if redo { Edit::Redo } else { Edit::Undo })?;
    compare(cap, path, pages)
}

pub(super) fn boundary(cap: &Capture, path: &Path, redo: bool) -> R<()> {
    let before = ok(fs::read(path))?;
    let backup = path.with_extension("v11.bak");
    let earlier = ok(fs::read(&backup))?;
    assert!(advance(cap, path, redo).is_err());
    assert_eq!(ok(fs::read(path))?, before);
    assert_eq!(ok(fs::read(backup))?, earlier);
    Ok(())
}

pub(super) fn three(cap: &Capture, path: &Path) -> R<Snapshot> {
    start(cap, path)?;
    compare(cap, path, 11)?;
    extend(cap, path, 4)?;
    compare(cap, path, 10)?;
    extend(cap, path, 2)?;
    compare(cap, path, 9)
}

#[test]
fn branches_reopen_consecutive_releases() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("consecutive.v11");
    let last = three(&cap, &path)?;
    boundary(&cap, &path, true)?;
    let second = walk(&cap, &path, false, 10)?;
    let first = walk(&cap, &path, false, 11)?;
    let initial = walk(&cap, &path, false, 12)?;
    boundary(&cap, &path, false)?;
    assert!(walk(&cap, &path, true, 11)? == first);
    assert!(walk(&cap, &path, false, 12)? == initial);
    assert!(walk(&cap, &path, true, 11)? == first);
    assert!(walk(&cap, &path, true, 10)? == second);
    assert!(walk(&cap, &path, true, 9)? == last);
    boundary(&cap, &path, true)
}

#[test]
fn branches_new_edit_after_two_undos_keeps_the_common_history() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("branch.v11");
    let old = three(&cap, &path)?;
    let old_second = walk(&cap, &path, false, 10)?;
    walk(&cap, &path, false, 11)?;
    let prior = ok(fs::read(&path))?;
    extend(&cap, &path, 3)?;
    let new = compare(&cap, &path, 9)?;
    assert_ne!(new.0, old.0);
    assert!(
        new.1
            .keys()
            .all(|k| !k.starts_with("step/") || !k.ends_with("/1/0"))
    );
    boundary(&cap, &path, true)?;
    // The backup can still replay both abandoned steps independently.
    let backup = ok(fs::read(path.with_extension("v11.bak")))?;
    assert_eq!(backup, prior);
    let previous = path.with_file_name("previous.v11");
    ok(fs::write(&previous, backup))?;
    advance(&cap, &previous, true)?;
    assert!(read(&previous)? == old_second);
    advance(&cap, &previous, true)?;
    assert!(read(&previous)? == old);
    let first = walk(&cap, &path, false, 11)?;
    walk(&cap, &path, false, 12)?;
    boundary(&cap, &path, false)?;
    assert!(walk(&cap, &path, true, 11)? == first);
    assert!(walk(&cap, &path, true, 9)? == new);
    boundary(&cap, &path, true)
}

#[test]
fn branches_identical_rows_do_not_authorize_a_different_redo_stack() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("same.v11");
    start(&cap, &path)?;
    let earlier = ok(fs::read(&path))?;
    extend(&cap, &path, 4)?;
    walk(&cap, &path, false, 11)?;
    let latest = ok(fs::read(&path))?;
    assert_eq!(
        ok(magazine::read(&earlier))?.0,
        ok(magazine::read(&latest))?.0
    );
    let (mut b, mut e) = resume(&cap, &latest)?;
    replace(&mut b, &mut e, 3)?;
    assert!(b.next_trial(&e, &earlier).is_err());
    let (doc, parts) = b.next_trial(&e, &latest)?;
    assert!(append(&path, &earlier, &doc, parts.clone()).is_err());
    assert_eq!(ok(fs::read(&path))?, latest);
    append(&path, &latest, &doc, parts)?;
    control(&cap, &path, Edit::Replace(3))?;
    compare(&cap, &path, 9)?;
    boundary(&cap, &path, true)
}

#[test]
fn branches_can_replace_the_first_release_and_extend_again() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("restart.v11");
    start(&cap, &path)?;
    extend(&cap, &path, 4)?;
    walk(&cap, &path, false, 11)?;
    walk(&cap, &path, false, 12)?;
    extend(&cap, &path, 4)?;
    compare(&cap, &path, 10)?;
    boundary(&cap, &path, true)?;
    extend(&cap, &path, 3)?;
    let tip = compare(&cap, &path, 9)?;
    let middle = walk(&cap, &path, false, 10)?;
    walk(&cap, &path, false, 12)?;
    boundary(&cap, &path, false)?;
    assert!(walk(&cap, &path, true, 10)? == middle);
    assert!(walk(&cap, &path, true, 9)? == tip);
    boundary(&cap, &path, true)
}

#[test]
fn branches_refuse_swapped_redo_steps_or_a_missing_later_step() -> R<()> {
    let cap = capture()?;
    let dir = transform_dir()?;
    let path = dir.join("sequence.v11");
    let damaged = dir.join("damaged.v11");
    let last = three(&cap, &path)?;
    let second = walk(&cap, &path, false, 10)?;
    let (doc, parts) = walk(&cap, &path, false, 11)?;
    let keys: Vec<_> = parts
        .keys()
        .filter(|k| k.starts_with("step/") && (k.ends_with("/1/0") || k.ends_with("/1/1")))
        .collect();
    assert_eq!(keys.len(), 2);
    let mut missing = parts.clone();
    missing.remove(keys[0]);
    let mut swapped = parts.clone();
    swapped.insert(keys[0].clone(), parts[keys[1]].clone());
    swapped.insert(keys[1].clone(), parts[keys[0]].clone());
    for redo in [false, true] {
        refuse(&cap, &damaged, &doc, (missing.clone(), redo))?;
        refuse(&cap, &damaged, &doc, (swapped.clone(), redo))?;
    }
    assert!(walk(&cap, &path, true, 10)? == second);
    assert!(walk(&cap, &path, true, 9)? == last);
    Ok(())
}
