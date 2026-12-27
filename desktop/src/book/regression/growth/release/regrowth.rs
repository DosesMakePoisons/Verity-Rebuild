//! Reopen both a trial and an ordinary copy of its visible issue.
//! Independently run native history and compare every saved record.
mod views;
use super::*;
use durable::{advance, append, refuse, reopen, write_trial};
use native::combined::{CONTROL, POSITIONS, resume};
use verity_document::Document;

type Snapshot = (Document, magazine::Parts);

pub(super) fn start(cap: &Capture, path: &Path) -> R<()> {
    let (mut b, mut e, _) = archive::example_with_photo(cap, 8)?;
    place_photo(&mut b, 2)?;
    b.publish(&e)?;
    b.prepare_flow(&mut e)?;
    e.select_all()?;
    e.paste("Hello Hello Hello")?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    write_trial(&mut b, &e, path)?;
    let (short, _) = reopen(cap, path)?;
    assert_eq!(short.work.paging.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) enum Addition {
    Story,
    Table,
    Blank,
}

pub(super) fn table<'a>(b: &mut Book<'a>, e: &Editor<'a>, group: &str) -> R<()> {
    let mut model = insert::Model::new("Table");
    model.rows.resize(85, model.rows[1].clone());
    b.install(e, model, group.into())?;
    assert!(b.work.insert_parts(group).len() >= 3);
    Ok(())
}

pub(super) fn grow_again(cap: &Capture, path: &Path, edit: Addition) -> R<String> {
    grow_with_control(cap, path, edit, "control.v11")
}

// Multiple branches in one trial must keep separate ordinary copies.
fn grow_with_control(cap: &Capture, path: &Path, edit: Addition, control: &str) -> R<String> {
    let group = uid();
    let prior = ok(fs::read(path))?;
    let (mut b, mut e) = reopen(cap, path)?;
    let first = b.work.live.slots.len();
    match edit {
        Addition::Blank => {
            let mut app = issue(cap)?;
            let focus = b.linked_selection(&e)?.unwrap();
            b.focus(&mut e, 0, b.active)?;
            app.book = Some(b);
            app.editor = e;
            app.page_action(pages::Action::Add)?;
            b = app.book.take().unwrap();
            e = app.editor;
            b.restore_linked_selection(&mut e, &focus)?;
            assert_eq!(b.work.paging.order, [0, 10, 1, 8, 2, 3, 4, 5, 6, 7]);
        }
        Addition::Table => table(&mut b, &e, &group)?,
        Addition::Story => {
            branches::replace(&mut b, &mut e, 5)?;
        }
    }
    let min = if matches!(edit, Addition::Blank) {
        1
    } else {
        2
    };
    assert!(b.work.live.slots.len() >= first + min);
    assert!(!b.work.paging.order.contains(&9));
    let (doc, parts) = b.next_trial(&e, &prior)?;
    append(path, &prior, &doc, parts)?;
    b.write(&e, &path.with_extension(control))?;
    Ok(group)
}

fn snapshot(path: &Path) -> R<Snapshot> {
    ok(magazine::read(&ok(fs::read(path))?))
}

fn compare(cap: &Capture, path: &Path) -> R<Snapshot> {
    let (b, e) = reopen(cap, path)?;
    let (doc, mut parts) = snapshot(path)?;
    let (expected, native) = snapshot(&path.with_extension("control.v11"))?;
    assert_eq!(doc, expected);
    assert_eq!(doc, b.work.live.document);
    parts.remove(CONTROL).unwrap();
    parts.remove(POSITIONS).unwrap();
    assert_eq!(parts.len(), native.len());
    for (key, data) in native {
        assert!(parts.get(&key) == Some(&data), "Changed {key}");
    }
    let picture = b.work.doc.pages[8].objects[0].asset.as_ref().unwrap();
    assert!(b.pictures.images.contains_key(picture));
    assert!(b.inline_at(&b.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    assert!(b.field_dest(&b.work.doc.stories[11]) == Some(threads::Dest(b.active, Some(0))));
    assert!(b.linked_selection(&e)?.is_some());
    snapshot(path)
}

fn walk(cap: &Capture, path: &Path, artwork: bool, redo: bool) -> R<Snapshot> {
    advance(cap, path, redo)?;
    let live = path.with_extension("control.v11");
    let (mut b, mut e) = Book::load(cap, Some(live.clone()))?;
    if artwork {
        let focus = b.linked_selection(&e)?.unwrap();
        b.object_history(&mut e, redo)?;
        b.restore_linked_selection(&mut e, &focus)?;
    } else {
        b.story_history(&mut e, redo)?;
        b.publish(&e)?;
        b.follow(&mut e)?;
    }
    b.write(&e, &live)?;
    compare(cap, path)
}

fn round_trip(edit: Addition) -> R<()> {
    let artwork = !matches!(edit, Addition::Story);
    let cap = capture()?;
    let path = transform_dir()?.join("growth.v11");
    start(&cap, &path)?;
    grow_again(&cap, &path, edit)?;
    let tip = compare(&cap, &path)?;
    let middle = walk(&cap, &path, artwork, false)?;
    advance(&cap, &path, false)?;
    let (b, _) = reopen(&cap, &path)?;
    assert_eq!(b.work.paging.order, [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
    assert!(b.work.live.slots.len() >= 11);
    drop(b);
    advance(&cap, &path, true)?;
    assert!(compare(&cap, &path)? == middle);
    assert!(walk(&cap, &path, artwork, true)? == tip);
    Ok(())
}

#[test]
fn linked_growth_after_release_reopens_in_both_directions() -> R<()> {
    round_trip(Addition::Story)
}

#[test]
fn grouped_table_after_release_reopens_in_both_directions() -> R<()> {
    round_trip(Addition::Table)
}

pub(super) fn move_pair(b: &mut Book, e: &Editor) -> R<()> {
    b.work.doc.pages[8].objects[0].rect[0] += 12;
    b.work.doc.pages[2].objects.last_mut().unwrap().rect[1] += 14;
    b.publish(e)
}

pub(super) fn extend(cap: &Capture, path: &Path, photo: bool) -> R<()> {
    let prior = ok(fs::read(path))?;
    let (mut b, mut e) = resume(cap, &prior)?;
    if photo {
        move_pair(&mut b, &e)?;
    } else {
        shorten(&mut b, &mut e)?;
    }
    let (doc, parts) = b.next_trial(&e, &prior)?;
    append(path, &prior, &doc, parts)
}

#[test]
fn grouped_photos_between_growth_and_another_release() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("group.v11");
    start(&cap, &path)?;
    grow_again(&cap, &path, Addition::Story)?;
    extend(&cap, &path, true)?;
    let (b, _) = reopen(&cap, &path)?;
    assert_eq!(b.work.doc.pages[8].objects[0].rect[0], 112);
    assert_eq!(b.work.doc.pages[2].objects.last().unwrap().rect[1], 214);
    drop(b);
    extend(&cap, &path, false)?;
    let orders: &[&[usize]] = &[
        &[0, 1, 8, 9, 2, 3, 4, 5, 6, 7],
        &[0, 1, 8, 2, 3, 4, 5, 6, 7],
        &[0, 1, 8, 10, 11, 2, 3, 4, 5, 6, 7],
        &[0, 1, 8, 10, 11, 2, 3, 4, 5, 6, 7],
        &[0, 1, 8, 2, 3, 4, 5, 6, 7],
    ];
    let mut states = vec![snapshot(&path)?];
    assert_eq!(reopen(&cap, &path)?.0.work.paging.order, orders[4]);
    for index in (0..4).rev() {
        advance(&cap, &path, false).map_err(|s| format!("Undo to {index}: {s}"))?;
        let (b, _) = reopen(&cap, &path)?;
        assert_eq!(b.work.paging.order, orders[index]);
        let (x, y) = if index >= 3 { (112, 214) } else { (100, 200) };
        assert_eq!(b.work.doc.pages[8].objects[0].rect[0], x);
        assert_eq!(b.work.doc.pages[2].objects.last().unwrap().rect[1], y);
        states.push(snapshot(&path)?);
    }
    states.pop();
    while let Some(expected) = states.pop() {
        advance(&cap, &path, true)?;
        assert!(snapshot(&path)? == expected);
    }
    Ok(())
}

#[test]
fn adding_a_blank_page_before_a_release_shifts_the_saved_position() -> R<()> {
    round_trip(Addition::Blank)
}

#[test]
fn branch_after_growth_undo_keeps_spent_page_ids() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("branch.v11");
    start(&cap, &path)?;
    grow_with_control(&cap, &path, Addition::Story, "initial.v11")?;
    let slots = reopen(&cap, &path)?.0.work.live.slots;
    advance(&cap, &path, false)?;
    grow_again(&cap, &path, Addition::Story)?;
    let tip = compare(&cap, &path)?;
    let (b, _) = reopen(&cap, &path)?;
    assert!(b.work.live.slots.starts_with(&slots));
    assert_eq!(b.work.paging.order, [0, 1, 8, 12, 13, 2, 3, 4, 5, 6, 7]);
    for page in &slots[9..] {
        assert!(tip.1.contains_key(&format!("detached/{}", page.value())));
    }
    drop(b);
    assert!(advance(&cap, &path, true).is_err());
    advance(&cap, &path, false)?;
    advance(&cap, &path, false)?;
    advance(&cap, &path, true)?;
    advance(&cap, &path, true)?;
    assert!(snapshot(&path)? == tip);
    Ok(())
}

#[test]
fn refuse_damaged_group_and_growth_records_before_writing() -> R<()> {
    let cap = capture()?;
    let dir = transform_dir()?;
    let path = dir.join("table.v11");
    let bad = dir.join("partial.v11");
    start(&cap, &path)?;
    grow_again(&cap, &path, Addition::Table)?;
    let (doc, parts) = snapshot(&path)?;
    let (b, _) = reopen(&cap, &path)?;
    let page = b.work.live.slots[10].value();
    let asset = b.work.doc.pages[10].objects[0].asset.as_ref().unwrap();
    let art = parts.keys().rfind(|k| k.starts_with("art/0/")).unwrap();
    for key in [
        art.clone(),
        format!("asset/{asset}"),
        "page/10".into(),
        "page/11".into(),
    ] {
        let mut broken = parts.clone();
        broken.remove(&key).unwrap();
        refuse(&cap, &bad, &doc, (broken, false))?;
    }
    drop(b);
    advance(&cap, &path, false)?;
    let (before, undo) = snapshot(&path)?;
    for key in [
        format!("detached/{page}"),
        format!("detached-owner/{page}"),
        "art/1/0".into(),
    ] {
        let mut broken = undo.clone();
        broken.remove(&key).unwrap();
        refuse(&cap, &bad, &before, (broken, true))?;
    }
    let mut changed = before.snapshot();
    changed.counter += 1;
    let wrong = Document::open(changed).map_err(|e| format!("{e:?}"))?;
    refuse(&cap, &bad, &wrong, (undo, true))?;
    advance(&cap, &path, true)?;
    assert!(snapshot(&path)? == (doc, parts));
    Ok(())
}

#[test]
fn refuse_unrecorded_edits_beside_a_group() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("mixed.v11");
    start(&cap, &path)?;
    let prior = ok(fs::read(&path))?;
    let (mut b, e) = resume(&cap, &prior)?;
    b.work.doc.pages[2].paper ^= 1;
    move_pair(&mut b, &e)?;
    assert!(b.next_trial(&e, &prior).is_err());
    let (mut b, mut e) = reopen(&cap, &path)?;
    move_pair(&mut b, &e)?;
    b.prepare_flow(&mut e)?;
    e.select_all()?;
    e.paste("Hello Hello Hello Hello Hello")?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    assert!(b.next_trial(&e, &prior).is_err());
    assert!(ok(fs::read(&path))? == prior);
    Ok(())
}

#[test]
fn grouped_table_then_linked_growth_and_release_reopen_each_step() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("intervening.v11");
    start(&cap, &path)?;
    let mut panel = views::open(&cap, &path, true)?;
    let group = grow_with_control(&cap, &path, Addition::Table, "initial.v11")?;
    views::check(&mut panel, &path, (8, 8))?;
    let (b, _) = panel.current();
    let members = b.work.insert_parts(&group);
    let assets = b.work.doc.assets.clone();
    let order = b.work.paging.order.clone();
    let tail = b.work.live.slots.len() + 1;
    grow_again(&cap, &path, Addition::Story)?;
    views::check(&mut panel, &path, (tail, tail))?;
    extend(&cap, &path, true)?;
    views::check(&mut panel, &path, (tail, tail))?;
    extend(&cap, &path, false)?;
    let focus = [9, 8, 8, tail, tail, 0];
    views::check(&mut panel, &path, (0, 0))?;
    let mut states = vec![snapshot(&path)?];
    assert_eq!(reopen(&cap, &path)?.0.work.paging.order, order);
    for index in (0..5).rev() {
        advance(&cap, &path, false).map_err(|s| format!("Undo to {index}: {s}"))?;
        let page = focus[index];
        views::check(&mut panel, &path, (page, page))?;
        let (b, _) = panel.current();
        if index >= 2 {
            assert_eq!(b.work.insert_parts(&group), members);
        } else {
            assert!(b.work.insert_parts(&group).is_empty());
        }
        assert_eq!(b.work.doc.assets, assets);
        assert_eq!(b.work.paging.order.contains(&9), index == 0);
        states.push(snapshot(&path)?);
    }
    states.pop();
    for (&page, expected) in focus[1..].iter().zip(states.into_iter().rev()) {
        advance(&cap, &path, true)?;
        views::check(&mut panel, &path, (page, page))?;
        assert!(snapshot(&path)? == expected);
    }
    Ok(())
}
