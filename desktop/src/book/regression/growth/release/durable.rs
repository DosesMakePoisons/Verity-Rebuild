//! Start from a real save. Close the entire book before each direction.
//! Only a separate test journal ever holds the proposed page order.
use super::*;
use archive::{check_resources, example_with_photo};
use native::combined::{CONTROL, POSITIONS, replay};
use verity_document::{Contraction, Document};

pub(super) fn write_trial(b: &mut Book, e: &Editor, path: &Path) -> R<Vec<u8>> {
    let live = path.with_extension("live.v11");
    saved(b, e, &live)?;
    let bytes = ok(fs::read(&live))?;
    let (_, archive) = b.combined_review(e);
    let archive = archive.ok_or("Missing linked history")?;
    let trial = archive.private_magazine(&bytes)?;
    ok(fs::write(path, trial))?;
    assert_eq!(ok(fs::read(live))?, bytes);
    Ok(bytes)
}

pub(super) fn advance(cap: &Capture, path: &Path, redo: bool) -> R<()> {
    let bytes = ok(fs::read(path))?;
    let (doc, parts) = ok(magazine::read(&bytes))?;
    let (next, records) = replay(cap, (&doc, None), parts, redo)?;
    append(path, &bytes, &next.document, records)
}

pub(super) fn append(path: &Path, bytes: &[u8], doc: &Document, records: magazine::Parts) -> R<()> {
    let mut journal = ok(RecordSession::open_magazine(path, fingerprint(bytes)))?;
    let (hash, added) = ok(journal.replace_magazine_parts(doc, records))?;
    drop(journal);
    let latest = ok(fs::read(path))?;
    assert_eq!(latest.len(), bytes.len() + added);
    assert!(added > 0 && latest.starts_with(bytes));
    assert_eq!(fingerprint(&latest), hash);
    assert_eq!(ok(fs::read(path.with_extension("v11.bak")))?, bytes);
    Ok(())
}

pub(super) fn reopen<'a>(cap: &'a Capture, path: &Path) -> R<(Book<'a>, Editor<'a>)> {
    native::combined::open_trial(cap, &ok(fs::read(path))?)
}

#[test]
fn durable_reopens_both_directions_with_a_shared_picture() -> R<()> {
    let cap = capture()?;
    for picture in [8, 9] {
        check_picture(&cap, picture)?;
    }
    Ok(())
}

fn check_picture(cap: &Capture, picture: usize) -> R<()> {
    let path = transform_dir()?.join("history.v11");
    let (mut b, mut e, asset) = example_with_photo(cap, picture)?;
    let initial = saved(&mut b, &e, &path.with_extension("live.v11"))?;
    let before = b.work.live.document.clone();
    let original = (
        b.work.paging.order.clone(),
        e.locations(),
        e.fragment_floor(),
    );
    let slots = b.work.live.slots.clone();
    let pages = b.work.doc.pages.clone();
    shorten(&mut b, &mut e)?;
    let after = (e.locations(), e.fragment_floor());
    let live = write_trial(&mut b, &e, &path)?;
    // A text edit spends identities. The ordinary Undo keeps them reserved.
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, before);
    assert!(after.1 > original.2);
    assert_eq!(e.fragment_floor(), after.1);
    let expected_undo = b.magazine_parts(&e)?;
    drop((b, e));
    assert!(Book::load(cap, Some(path.clone())).is_err());
    let short = ok(magazine::read(&ok(fs::read(&path))?))?;
    assert_eq!(short.0.pages().count(), 9);
    for redo in [false, true, false, true] {
        advance(cap, &path, redo)?;
        let (doc, parts) = ok(magazine::read(&ok(fs::read(&path))?))?;
        let (mut b, mut e) = reopen(cap, &path)?;
        assert_eq!(b.work.live.document, doc);
        assert_eq!(b.work.live.slots, slots);
        if redo {
            assert_eq!(doc, short.0);
            assert!(parts == short.1);
            assert_eq!(b.work.paging.order, [0, 1, picture, 2, 3, 4, 5, 6, 7]);
            assert_eq!((e.locations(), e.fragment_floor()), after);
        } else {
            assert_eq!(doc, before);
            assert_eq!(
                (&b.work.paging.order, e.locations(), e.fragment_floor()),
                (&original.0, original.1, after.1)
            );
            assert!(b.work.doc.pages == pages);
            check_resources(&initial, &parts);
            let mut native = parts;
            native.retain(|k, _| !k.starts_with("trial-"));
            assert!(native == expected_undo);
        }
        assert!(b.pictures.images.contains_key(&asset));
        assert!(b.inline_at(&b.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
        assert!(b.field_dest(&b.work.doc.stories[11]) == Some(threads::Dest(b.active, Some(0))));
        b.object_history(&mut e, false)?;
        assert!(b.pictures.images.contains_key(&asset));
        b.object_history(&mut e, true)?;
        assert!(b.work.doc.pages[picture] == pages[picture]);
    }
    assert_eq!(ok(fs::read(path.with_extension("live.v11")))?, live);
    Ok(())
}

fn pair(cap: &Capture, path: &Path) -> R<Document> {
    let (mut b, mut e) = grown(cap)?;
    b.prepare_flow(&mut e)?;
    e.edit(Command::Text(" Hello"))?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    let original = b.work.live.document.clone();
    shorten(&mut b, &mut e)?;
    write_trial(&mut b, &e, path)?;
    Ok(original)
}

#[test]
fn durable_reopens_two_archived_pages_in_their_original_order() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("pair.v11");
    let before = pair(&cap, &path)?;
    let short = ok(magazine::read(&ok(fs::read(&path))?))?;
    assert_eq!(short.0.pages().count(), 8);
    advance(&cap, &path, false)?;
    let (mut b, mut e) = reopen(&cap, &path)?;
    assert_eq!(b.work.live.document, before);
    assert_eq!(b.work.paging.order, [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
    // The older story steps remain real, usable steps.
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document.pages().count(), 9);
    b.story_history(&mut e, true)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, before);
    drop((b, e));
    advance(&cap, &path, true)?;
    assert!(ok(magazine::read(&ok(fs::read(path))?))? == short);
    Ok(())
}

#[test]
fn durable_refuses_damaged_records_on_both_stacks_before_writing() -> R<()> {
    let cap = capture()?;
    let dir = transform_dir()?;
    let path = dir.join("valid.v11");
    let damaged = dir.join("damaged.v11");
    let (mut b, mut e, _) = example_with_photo(&cap, 9)?;
    shorten(&mut b, &mut e)?;
    write_trial(&mut b, &e, &path)?;
    drop((b, e));
    for redo in [false, true] {
        let current = ok(fs::read(&path))?;
        let (doc, parts) = ok(magazine::read(&current))?;
        assert!(advance(&cap, &path, !redo).is_err());
        assert_eq!(ok(fs::read(&path))?, current);
        let mut records = vec![
            CONTROL,
            POSITIONS,
            "page-slots",
            "linked-selection",
            "floor/",
            "page/0",
            "inline/",
            "art/",
            "asset/",
        ];
        if redo {
            assert!(
                parts
                    .keys()
                    .any(|k| k.starts_with("step/") && k.ends_with("/1/0"))
            );
        } else {
            records.extend(["detached/", "detached-owner/"]);
        }
        let mut keys = records
            .into_iter()
            .map(|prefix| {
                parts
                    .keys()
                    .find(|k| k.starts_with(prefix))
                    .ok_or("Missing fixture part")
            })
            .collect::<Result<Vec<_>, _>>()?;
        // Check both the active command and every older story step individually.
        keys.extend(parts.keys().filter(|k| k.starts_with("step/")));
        for key in keys {
            let mut missing = parts.clone();
            missing.remove(key);
            refuse(&cap, &damaged, &doc, (missing, redo))?;
            let mut cut = parts.clone();
            assert!(cut.get_mut(key).unwrap().pop().is_some());
            refuse(&cap, &damaged, &doc, (cut, redo))?;
        }
        assert_eq!(ok(fs::read(&path))?, current);
        advance(&cap, &path, redo)?;
    }
    Ok(())
}

pub(super) fn refuse(
    cap: &Capture,
    path: &Path,
    doc: &Document,
    (parts, redo): (magazine::Parts, bool),
) -> R<()> {
    // Build a valid outer journal so the combined history reader must
    // detect the problem even though Record accepts this file.
    let bytes = ok(magazine::base(doc, &parts))?;
    ok(fs::write(path, &bytes))?;
    assert!(advance(cap, path, redo).is_err());
    assert_eq!(ok(fs::read(path))?, bytes);
    assert!(!path.with_extension("v11.bak").exists());
    Ok(())
}

#[test]
fn durable_refuses_a_different_revision_and_retries_the_verified_one() -> R<()> {
    let cap = capture()?;
    let dir = transform_dir()?;
    let path = dir.join("pair.v11");
    pair(&cap, &path)?;
    let bytes = ok(fs::read(&path))?;
    let (doc, parts) = ok(magazine::read(&bytes))?;
    let mut snapshot = doc.snapshot();
    let paragraph = snapshot
        .rows
        .iter_mut()
        .find_map(|r| match &mut r.own {
            Own::Paragraph(p) if p.text == "Hello" => Some(p),
            _ => None,
        })
        .ok_or("Missing story text")?;
    paragraph.text = "World".into();
    let other = Document::open(snapshot).map_err(|e| format!("{e:?}"))?;
    refuse(&cap, &dir.join("stale.v11"), &other, (parts, false))?;
    advance(&cap, &path, false)?;
    let backup = ok(fs::read(path.with_extension("v11.bak")))?;
    assert_eq!(backup, bytes);
    let (doc, records) = ok(magazine::recover(
        &[],
        &backup,
        bytes.len(),
        fingerprint(&bytes),
    ))?;
    let (restored, inverse) = replay(&cap, (&doc, None), records, false)?;
    let actual = ok(magazine::read(&ok(fs::read(&path))?))?;
    assert_eq!(restored.document, actual.0);
    assert!(inverse == actual.1);
    Ok(())
}

#[test]
fn durable_requires_the_exact_saved_edit_before_creating_a_trial() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("original.v11");
    let (mut b, mut e, _) = example_with_photo(&cap, 8)?;
    b.write(&e, &path)?;
    let earlier = ok(fs::read(&path))?;
    shorten(&mut b, &mut e)?;
    let (_, trial) = b.combined_review(&e);
    let trial = trial.ok_or("Missing unsaved trial")?;
    assert!(trial.private_magazine(&earlier).is_err());
    b.write(&e, &path)?;
    let current = ok(fs::read(&path))?;
    let (_, trial) = b.combined_review(&e);
    let trial = trial.ok_or("Missing saved trial")?;
    assert!(trial.private_magazine(&earlier).is_err());
    trial.private_magazine(&current)?;
    assert_eq!(ok(fs::read(path))?, current);
    Ok(())
}

#[test]
fn durable_resize_restores_the_selection_in_either_direction() -> R<()> {
    let cap = capture()?;
    for reverse in [false, true] {
        let path = transform_dir()?.join("resize.v11");
        let (mut b, mut e) = grown(&cap)?;
        update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
        let before = b.work.live.document.clone();
        b.prepare_flow(&mut e)?;
        e.check_linked_resize(reverse, false)?;
        let selection = e.locations();
        b.prepare_flow(&mut e)?;
        e.check_linked_resize(reverse, true)?;
        b.publish(&e)?;
        b.follow(&mut e)?;
        let end = e.locations();
        write_trial(&mut b, &e, &path)?;
        drop((b, e));
        let short = ok(magazine::read(&ok(fs::read(&path))?))?;
        advance(&cap, &path, false)?;
        let (b, e) = reopen(&cap, &path)?;
        assert_eq!(b.work.live.document, before);
        assert_eq!(e.locations(), selection);
        assert_eq!(b.visible_page(), 8);
        assert_eq!(b.page, if reverse { 0 } else { 8 });
        drop((b, e));
        advance(&cap, &path, true)?;
        let (b, e) = reopen(&cap, &path)?;
        assert_eq!(b.work.paging.order.len(), 8);
        assert_eq!(e.locations(), end);
        assert_eq!((b.visible_page(), b.page), (0, 0));
        assert!(ok(magazine::read(&ok(fs::read(&path))?))? == short);
    }
    Ok(())
}
