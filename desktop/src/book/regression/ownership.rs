//! Physical slots survive a different docket order and persisted page history.
use super::*;
use verity_document::{Change, DocketFacts, Document, Facing, Identity, Outcome, PageFormat};
use verity_numbers::length::Length;

fn apply(doc: &Document, change: Change) -> R<Document> {
    let Outcome::Done(next, _, _) = doc.apply(change).map_err(|e| format!("{e:?}"))? else {
        return Err("Fixture change refused".into());
    };
    Ok(next)
}

pub(super) fn prepare(b: &mut Book) -> R<Identity> {
    let facts = DocketFacts {
        name: "Appendix".into(),
        pagination: verity_document::DocketPagination::legacy(Facing::FirstRight, 37),
    };
    let doc = apply(
        &b.work.live.document,
        Change::AddDocket(facts, b.work.live.document.dockets().count()),
    )?;
    let other = doc.dockets().last().unwrap();
    let first = doc.page_place(doc.pages().last().unwrap()).unwrap().docket;
    let mut snap = doc.snapshot();
    let tail = snap
        .rows
        .iter_mut()
        .find(|r| r.id == first)
        .unwrap()
        .order
        .split_off(3);
    snap.rows.iter_mut().find(|r| r.id == other).unwrap().order = tail;
    let doc = Document::open(snap).map_err(|e| format!("{e:?}"))?;
    let doc = apply(
        &doc,
        Change::MakeFormat(PageFormat {
            border_width: Length::new(9).unwrap(),
        }),
    )?;
    let format = Identity::new(doc.snapshot().counter).unwrap();
    b.work.live.document = apply(
        &doc,
        Change::LinkFormat(doc.pages().collect(), Some(format)),
    )?;
    Ok(format)
}

#[test]
fn ownership_survives_duplicate_undo_save_and_redo() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let path = transform_dir()?.join("ownership.v11");
    let b = a.book.as_mut().unwrap();
    let format = prepare(b)?;
    b.write(&a.editor, &path)?;
    let original = b.work.live.document.pages().collect::<Vec<_>>();
    let appendix = b.work.live.document.dockets().last().unwrap();
    a.page_action(pages::Action::Duplicate)?;
    let b = a.book.as_mut().unwrap();
    let artwork = b.work.doc.pages[8].id.clone();
    let doc = &b.work.live.document;
    let added = doc.pages().nth(3).unwrap();
    assert_eq!(doc.page_format(added).unwrap(), Some(format));
    assert_eq!(
        doc.pages().filter(|&p| p != added).collect::<Vec<_>>(),
        original
    );
    assert_eq!(
        doc.row(appendix).unwrap().order().collect::<Vec<_>>(),
        original[5..]
    );
    let expected = doc.snapshot();
    b.object_history(&mut a.editor, false)?;
    assert!(!b.work.paging.order.contains(&8));
    assert_eq!(b.work.live.document.pages().collect::<Vec<_>>(), original);
    assert!(b.work.live.document.row(added).is_none());
    b.write(&a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    assert!(!b.work.paging.order.contains(&8));
    assert_eq!(b.work.live.document.pages().collect::<Vec<_>>(), original);
    assert!(b.work.live.document.row(added).is_none());
    b.object_history(&mut e, true)?;
    assert_eq!(b.work.paging.order[3], 8);
    assert_eq!(b.work.doc.pages[8].id, artwork);
    b.write(&e, &path)?;
    assert_eq!(b.work.live.document.snapshot(), expected);
    drop(b);
    let (mut b, e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.work.live.document.snapshot(), expected);
    let slot = b.create_page(&e, 6, false)?;
    assert_eq!(slot, 9);
    let page = b
        .work
        .live
        .document
        .row(appendix)
        .unwrap()
        .order()
        .nth(2)
        .unwrap();
    assert_eq!(
        b.work.live.document.page_format(page).unwrap(),
        Some(format)
    );
    assert!(!original.contains(&page));
    Ok(())
}

#[test]
fn ownership_rejects_malformed_slots_and_failed_growth() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = Book::load(&cap, None)?;
    for bytes in ["[]", "[0]", "[1]", "[3,3]"] {
        let mut parts = b.work.live.parts(&cap, &b.work.doc, (&b.editors, &e))?;
        parts.insert("page-slots".into(), bytes.as_bytes().to_vec());
        assert!(native::unpack(b.work.live.document.clone(), parts).is_err());
    }
    let before = b.work.live.document.snapshot();
    assert!(b.work.live.grow(99, 8).is_err());
    assert!(b.work.live.grow(2, 7).is_err());
    assert_eq!(b.work.live.document.snapshot(), before);
    assert_eq!(b.create_page(&e, 2, false)?, 8);
    Ok(())
}

#[test]
fn ownership_branch_retry_and_backup() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let file = dir.join("branch.v11");
    let backup = dir.join("branch.v11.bak");
    a.page_action(pages::Action::Add)?;
    a.page_action(pages::Action::Duplicate)?;
    let b = a.book.as_mut().unwrap();
    b.write(&a.editor, &file)?;
    let saved = ok(fs::read(&file))?;
    let spent = b.work.live.document.snapshot().counter;
    let former = b.work.live.slots.clone();
    b.object_history(&mut a.editor, false)?;
    b.object_history(&mut a.editor, false)?;
    assert_eq!(b.work.live.document.pages().count(), 8);
    assert_eq!(b.work.live.document.snapshot().counter, spent);
    ok(fs::create_dir(&backup))?;
    assert!(b.write(&a.editor, &file).is_err());
    assert!(b.changes.dirty && b.work.art.available(true));
    assert_eq!(ok(fs::read(&file))?, saved);
    ok(fs::remove_dir(&backup))?;
    b.write(&a.editor, &file)?;
    assert_eq!(ok(fs::read(&backup))?, saved);
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    b.object_history(&mut e, true)?;
    assert!(b.work.live.document.row(former[8]).is_some());
    assert!(b.work.live.document.row(former[9]).is_none());
    a = issue(&cap)?;
    a.book = Some(b);
    a.editor = e;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    assert!(!b.work.art.available(true));
    assert!(b.work.live.slots[10].value() > spent);
    let expected = b.work.live.document.snapshot();
    b.write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file))?;
    assert!(!b.work.art.available(true));
    assert_eq!(b.work.live.document.snapshot(), expected);
    b.object_history(&mut e, false)?;
    b.object_history(&mut e, false)?;
    assert_eq!(b.work.live.document.pages().count(), 8);
    Ok(())
}

#[test]
fn ownership_stale_undo_and_bad_archive_fail_closed() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let original = b.work.live.document.clone();
    b.work.live.document = apply(&original, Change::MovePage(b.work.live.slots[8], 0))?;
    let order = b.work.paging.order.clone();
    let before = b.work.live.document.clone();
    assert!(b.object_history(&mut a.editor, false).is_err());
    assert_eq!(b.work.live.document, before);
    assert_eq!(b.work.paging.order, order);
    assert!(!b.work.art.available(true));
    b.work.live.document = original;
    b.object_history(&mut a.editor, false)?;
    let mut parts = b
        .work
        .live
        .parts(&cap, &b.work.doc, (&b.editors, &a.editor))?;
    let key = format!("detached/{}", b.work.live.slots[8].value());
    parts.get_mut(&key).ok_or("Missing redo rows")?.pop();
    assert!(native::unpack(b.work.live.document.clone(), parts).is_err());
    Ok(())
}

fn assert_order(b: &Book, slots: &[usize]) {
    assert_eq!(b.work.paging.order, slots);
    assert!(
        b.work
            .live
            .document
            .pages()
            .eq(slots.iter().map(|&i| b.work.live.slots[i]))
    );
}

#[test]
fn ownership_move_round_trip_in_both_directions() -> R<()> {
    use pages::Action::Move;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    let file = dir.join("moves.v11");
    let b = a.book.as_mut().unwrap();
    let format = prepare(b)?;
    b.write(&a.editor, &file)?;
    let original = b.work.live.document.snapshot();
    let slots = b.work.live.slots.clone();
    let before = ok(fs::read(&file))?;
    a.page_action(Move(2, 4, true))?;
    let b = a.book.as_mut().unwrap();
    assert_order(b, &[0, 1, 3, 4, 2, 5, 6, 7]);
    assert_eq!(
        b.work.live.document.page_format(slots[2]).unwrap(),
        Some(format)
    );
    assert_eq!(b.work.live.slots, slots);
    let moved = b.work.live.document.snapshot();
    assert_eq!(moved.counter, original.counter);
    b.write(&a.editor, &file)?;
    assert_eq!(ok(fs::read(dir.join("moves.v11.bak")))?, before);
    a.page_action(Move(7, 5, false))?;
    let b = a.book.as_mut().unwrap();
    assert_order(b, &[0, 1, 3, 4, 2, 7, 5, 6]);
    let both = b.work.live.document.snapshot();
    b.object_history(&mut a.editor, false)?;
    assert_eq!(b.work.live.document.snapshot(), moved);
    b.write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    assert_order(&b, &[0, 1, 3, 4, 2, 5, 6, 7]);
    b.object_history(&mut e, false)?;
    assert_eq!(b.work.live.document.snapshot(), original);
    assert_order(&b, &[0, 1, 2, 3, 4, 5, 6, 7]);
    b.object_history(&mut e, true)?;
    b.object_history(&mut e, true)?;
    assert_eq!(b.work.live.document.snapshot(), both);
    b.write(&e, &file)?;
    drop(b);
    let (b, _) = Book::load(&cap, Some(file))?;
    assert_order(&b, &[0, 1, 3, 4, 2, 7, 5, 6]);
    assert_eq!(b.work.live.document.snapshot(), both);
    assert_eq!(b.work.live.slots, slots);
    Ok(())
}

#[test]
fn ownership_move_new_page_branch_and_noop() -> R<()> {
    use pages::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    prepare(a.book.as_mut().unwrap())?;
    a.page_action(Add)?;
    let page = a.book.as_ref().unwrap().work.live.slots[8];
    a.page_action(Move(8, 4, true))?;
    let b = a.book.as_mut().unwrap();
    assert_order(b, &[0, 1, 2, 3, 4, 8, 5, 6, 7]);
    b.object_history(&mut a.editor, false)?;
    assert_order(b, &[0, 1, 2, 8, 3, 4, 5, 6, 7]);
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.live.document.row(page).is_none());
    b.object_history(&mut a.editor, true)?;
    assert_eq!(b.work.live.slots[8], page);
    a.page_action(Move(8, 2, true))?;
    assert!(a.book.as_ref().unwrap().work.art.available(true));
    a.page_action(Move(8, 2, false))?;
    let b = a.book.as_mut().unwrap();
    assert!(!b.work.art.available(true));
    assert_order(b, &[0, 1, 8, 2, 3, 4, 5, 6, 7]);
    b.object_history(&mut a.editor, false)?;
    assert_order(b, &[0, 1, 2, 8, 3, 4, 5, 6, 7]);
    Ok(())
}

#[test]
fn ownership_move_stale_interval_refuses_without_consuming_history() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    prepare(a.book.as_mut().unwrap())?;
    a.page_action(pages::Action::Move(2, 4, true))?;
    let b = a.book.as_mut().unwrap();
    let moved = b.work.live.document.clone();
    b.work.live.document = apply(&moved, Change::MovePage(b.work.live.slots[3], 1))?;
    let stale = b.work.live.document.clone();
    let pages = b.work.doc.pages.clone();
    let order = b.work.paging.order.clone();
    assert!(b.object_history(&mut a.editor, false).is_err());
    assert_eq!(b.work.live.document, stale);
    assert!(b.work.doc.pages == pages);
    assert_eq!(b.work.paging.order, order);
    assert!(!b.work.art.available(true));
    b.work.live.document = moved;
    b.object_history(&mut a.editor, false)?;
    assert_order(b, &[0, 1, 2, 3, 4, 5, 6, 7]);
    Ok(())
}

#[test]
fn ownership_move_across_dockets_preserves_legacy_sequence() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    prepare(a.book.as_mut().unwrap())?;
    let original = a.book.as_ref().unwrap().work.live.document.clone();
    a.page_action(pages::Action::Move(2, 6, true))?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 3, 4, 5, 6, 2, 7]);
    assert_eq!(b.work.live.document, original);
    b.object_history(&mut a.editor, false)?;
    assert_order(b, &[0, 1, 2, 3, 4, 5, 6, 7]);
    Ok(())
}

#[test]
fn ownership_move_rejects_redirected_saved_step() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let file = transform_dir()?.join("redirect.v11");
    prepare(a.book.as_mut().unwrap())?;
    a.page_action(pages::Action::Move(2, 4, false))?;
    let b = a.book.as_mut().unwrap();
    assert_order(b, &[0, 1, 3, 2, 4, 5, 6, 7]);
    b.write(&a.editor, &file)?;
    drop(a);
    let (doc, mut parts) = ok(magazine::read(&ok(fs::read(&file))?))?;
    let bytes = parts.get_mut("art/0/0").ok_or("Missing movement")?;
    let mut step: serde_json::Value = ok(serde_json::from_slice(bytes))?;
    step["movement"]["page"] = step["movement"]["anchor"].clone();
    *bytes = ok(serde_json::to_vec(&step))?;
    ok(fs::write(&file, ok(magazine::base(&doc, &parts))?))?;
    assert!(
        matches!(Book::load(&cap,Some(file)),Err(e) if e.contains("Invalid page move identities"))
    );
    Ok(())
}
