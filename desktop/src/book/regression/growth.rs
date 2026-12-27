//! Native membership follows every part of a table through grouped history.
use super::*;
fn membership(b: &Book) -> Vec<usize> {
    b.work
        .live
        .document
        .pages()
        .map(|p| b.work.live.slots.iter().position(|&id| id == p).unwrap())
        .collect()
}
#[test]
fn table_growth_replay() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let before = membership(b);
    let mut model = insert::Model::new("Table");
    model.rows.resize(85, model.rows[1].clone());
    let group = uid();
    b.install(&a.editor, model, group.clone())?;
    let parts = b.work.insert_parts(&group);
    assert!(parts.len() >= 3);
    let after = membership(b);
    assert_eq!(after, b.work.paging.order);
    let selected = b.selected_id().ok_or("Missing insert selection")?;
    let slots = b.work.live.slots.clone();
    let native = b.work.live.document.clone();
    let assets = b.work.doc.assets.clone();
    let drawn = b.work.doc.pages.clone();
    let path = transform_dir()?.join("growth.v11");
    b.write(&a.editor, &path)?;
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    assert_eq!(membership(&b), after);
    assert_eq!(b.work.live.document, native);
    b.object_history(&mut e, false)?;
    assert_eq!(membership(&b), before);
    assert_eq!(b.work.paging.order, before);
    assert_eq!(b.work.live.slots, slots);
    assert!(b.work.insert_parts(&group).is_empty());
    assert!(b.selected_id().is_none());
    b.write(&e, &path)?;
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    assert_eq!(membership(&b), before);
    b.object_history(&mut e, true)?;
    assert_eq!(membership(&b), after);
    assert_eq!(b.work.paging.order, after);
    assert_eq!(b.work.live.document, native);
    assert_eq!(b.work.live.slots, slots);
    assert_eq!(b.selected_id(), Some(selected));
    assert_eq!(b.work.insert_parts(&group), parts);
    assert_eq!(b.work.doc.assets, assets);
    assert!(b.work.doc.pages == drawn);
    Ok(())
}
#[test]
fn late_growth_failure_discards_all_parts() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    let mut model = insert::Model::new("Table");
    model.rows.resize(85, model.rows[1].clone());
    let mut snapshot = b.work.live.document.snapshot();
    snapshot.counter = (1 << 53) - 2;
    b.work.live.document =
        verity_document::Document::open(snapshot).map_err(|e| format!("{e:?}"))?;
    let native = b.work.live.document.clone();
    let slots = b.work.live.slots.clone();
    let pages = b.work.doc.pages.clone();
    let assets = b.work.doc.assets.clone();
    let dirty = b.changes.dirty;
    assert!(b.install(&a.editor, model, uid()).is_err());
    assert_eq!(b.work.live.document, native);
    assert_eq!(b.work.live.slots, slots);
    assert_eq!(b.work.doc.assets, assets);
    assert!(b.work.doc.pages == pages);
    assert_eq!(b.changes.dirty, dirty);
    Ok(())
}

#[test]
fn four_linked_frames() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = Book::load(&cap, None)?;
    let path = transform_dir()?.join("links.v11");
    let slot = b.create_page(&e, 5, false)?;
    let mut t = overflow::frame(2, [12, 20, 260, 80], "Words", 14);
    for page in [2, 4, slot] {
        let mut room = t.frames[0].clone();
        room.page = page;
        room.id = uid();
        room.rect[1] += 100;
        t.frames.push(room);
    }
    let mut wrong = t.clone();
    wrong.frames[3].page = 0;
    assert!(b.work.live.editor(&cap, &wrong).is_err());
    let expected = (
        b.work.live.document.dockets().nth(1).unwrap(),
        [2, 2, 4, slot].map(|i| b.work.live.slots[i]).to_vec(),
    );
    let editor = b.work.live.editor(&cap, &t)?;
    assert_eq!(editor.binding(), expected);
    let key = t.id.clone();
    b.work.doc.stories.push(t);
    b.editors.push(Some(editor));
    b.write(&e, &path)?;
    let (b, _) = Book::load(&cap, Some(path))?;
    let i = b.work.destination(&key).ok_or("story")?;
    assert_eq!(b.editors[i].as_ref().unwrap().binding(), expected);
    Ok(())
}

#[test]
fn detached_dockets_and_move_restore() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let path = transform_dir()?.join("detached.v11");
    a.page_action(pages::Action::Add)?;
    a.visit(0)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let original = b.work.live.document.clone();
    let slots = b.work.live.slots.clone();
    for _ in 0..2 {
        b.object_history(&mut a.editor, false)?;
    }
    b.write(&a.editor, &path)?;
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    for slot in [8, 9] {
        let i = b
            .work
            .doc
            .stories
            .iter()
            .position(|t| t.frames[0].page == slot)
            .ok_or("archived story")?;
        let page = slots[slot];
        let owner = original.page_place(page).unwrap().docket;
        assert_eq!(
            b.editors[i].as_ref().unwrap().binding(),
            (owner, vec![page])
        );
        assert!(b.work.live.document.row(page).is_none());
    }
    for _ in 0..2 {
        b.object_history(&mut e, true)?;
    }
    assert_eq!(b.work.live.document, original);
    Ok(())
}

#[test]
fn automatic_linked_book_reopens_and_releases_frames() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    let mut t = overflow::frame(0, [40, 60, 48, 28], "Hello Hello", 14);
    t.frames.push(Room {
        id: uid(),
        page: 1,
        rect: [40, 60, 48, 28],
        anchor: None,
    });
    let name = t.id.clone();
    let mut item = b.work.live.editor(&cap, &t)?;
    item.show_slot(1)?;
    b.work.doc.stories.push(t);
    b.editors.push(Some(item));
    b.focus(&mut e, 1, b.editors.len() - 1)?;
    b.publish(&e)?;
    automatic(&mut b)?;
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 11)?;
    e.edit(Command::Break)?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    assert_eq!(b.work.doc.stories[b.active].paragraphs.len(), 2);
    b.prepare_flow(&mut e)?;
    e.edit(Command::Backspace)?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    assert_eq!(b.work.doc.stories[b.active].paragraphs.len(), 1);
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    b.prepare_flow(&mut e)?;
    e.select_all()?;
    e.paste("Hello\r\nHello\r\nHello")?;
    b.publish(&e)?;
    assert_eq!(b.work.doc.stories[b.active].paragraphs.len(), 3);
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(
        b.work.doc.stories[b.active].paragraphs[0].text,
        "Hello Hello"
    );
    for reverse in [false, true] {
        b.prepare_flow(&mut e)?;
        e.check_linked_resize(reverse, false)?;
        b.publish(&e)?;
        b.prepare_flow(&mut e)?;
        e.check_linked_resize(reverse, true)?;
        b.publish(&e)?;
        b.story_history(&mut e, false)?;
        b.publish(&e)?;
    }
    b.prepare_flow(&mut e)?;
    e.check_linked_resize(false, true)?;
    b.publish(&e)?;
    b.prepare_flow(&mut e)?;
    e.select_all()?;
    e.paste("Hello Hello Hello")?;
    b.publish(&e)?;
    let original = b.work.live.document.clone();
    for accept in [false, true] {
        b.prepare_flow(&mut e)?;
        e.shrink_linked(accept)?;
        b.publish(&e)?;
        if accept {
            assert_eq!(b.work.doc.stories[b.active].frames.len(), 3);
            b.story_history(&mut e, false)?;
            b.publish(&e)?;
        } else {
            assert_eq!(b.work.live.document, original);
        }
        assert_eq!(b.work.doc.stories[b.active].frames.len(), 2);
    }
    for _ in 0..2 {
        b.story_history(&mut e, false)?;
        b.publish(&e)?;
    }
    e.show_slot(1)?;
    let before = b.work.paging.order.len();
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 11)?;
    e.edit(Command::Text(" Hello"))?;
    b.publish(&e)?;
    b.work.check_overflow()?;
    b.follow(&mut e)?;
    assert_eq!(b.work.paging.order.len(), before + 1);
    let page = b.page;
    let after = b.work.live.document.clone();
    let caret = e.locations();
    let path = transform_dir()?.join("linked.v11");
    b.write(&e, &path)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    let index = b.work.destination(&name).ok_or("linked story")?;
    assert_eq!(b.page, page);
    assert_eq!(b.active, index);
    assert_eq!(e.locations(), caret);
    assert_eq!(b.work.live.document, after);
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(b.work.paging.order.len(), before);
    assert_eq!(b.work.doc.stories[index].frames.len(), 2);
    b.write(&e, &path)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    let index = b.work.destination(&name).ok_or("linked story")?;
    b.focus(&mut e, 1, index)?;
    b.story_history(&mut e, true)?;
    b.follow(&mut e)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, after);
    b.prepare_flow(&mut e)?;
    e.select_all()?;
    e.paste("Hello")?;
    b.publish(&e)?;
    assert_eq!(b.work.doc.stories[index].frames.len(), 2);
    assert_eq!(b.work.paging.order.len(), before + 1);
    b.write(&e, &path)?;
    drop(b);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    let index = b.work.destination(&name).ok_or("linked story")?;
    b.focus(&mut e, 0, index)?;
    e.history(false)?;
    b.publish(&e)?;
    assert_eq!(b.work.live.document, after);
    Ok(())
}

pub(super) fn automatic(b: &mut Book) -> R<()> {
    update_policy(b, |policy| {
        policy.overflow = verity_document::Overflow::Automatic
    })
}

fn update_policy(b: &mut Book, edit: impl FnOnce(&mut verity_document::DocketPagination)) -> R<()> {
    use verity_document::{Change, Outcome, Own};
    let doc = &b.work.live.document;
    let docket = doc
        .page_place(b.work.live.slots[b.work.doc.stories[b.active].frames[0].page])
        .map_err(|e| e.sentence())?
        .docket;
    let Some(Own::Docket(d)) = doc.row(docket).map(|r| &r.own) else {
        return Err("Missing docket".into());
    };
    let mut policy = d.pagination;
    edit(&mut policy);
    let Outcome::Done(revised, ..) = doc
        .apply(Change::SetPagination(docket, policy))
        .map_err(|e| e.sentence())?
    else {
        return Err("policy".into());
    };
    b.work.live.document = revised;
    Ok(())
}

mod incremental;
mod release;
