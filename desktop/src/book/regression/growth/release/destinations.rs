//! Read destinations from the same measured proposal as native references.
use super::*;
use settlement::{example, owner};
use verity_document::{Identity, Opening};
use verity_studio::pagination::{Destinations, Error, protection::Target};

fn table(book: &Book) -> R<Destinations> {
    book.settled_output(&book.work.live.document, 8)
        .map(|(_, t)| t)
}

fn paragraph(book: &Book, index: usize) -> Target {
    let id = owner(book, book.active);
    let serial = book.work.doc.stories[book.active].paragraphs[index].serial;
    Target::Paragraph(Identity::new(id.value() + serial).unwrap())
}

#[test]
fn a_hidden_opening_counts_the_blank_and_excludes_the_archived_page() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Right, 1)?;
    shorten(&mut b, &mut e)?;
    let before = b.magazine_parts(&e)?;
    let slots = &b.work.live.slots;
    let (_, short) = b.plan_removals(&e).unwrap().rehearse(&b)?.replay()?;
    let (layout, output) = b.settled_output(&short.document, 2)?;
    assert_eq!(layout.blanks.len(), 1);
    let key = Target::Story(owner(&b, 23));
    let opening = output.resolve(&key).unwrap();
    assert_eq!((opening.page, opening.physical), (slots[2], 5));
    assert_eq!(opening.side.label, "5");
    assert!(opening.side.right && !opening.side.visible);
    assert_eq!(
        opening.side,
        output.resolve(&Target::Page(slots[2])).unwrap().side
    );
    let retired = Target::Page(slots[9]);
    assert_eq!(
        output.resolve(&retired),
        Err(Error::MissingDestination(retired.clone()))
    );
    assert!(table(&b)?.resolve(&retired).is_ok());
    let photo = Target::Object(b.work.doc.pages[8].objects[0].id.clone());
    assert_eq!(output.resolve(&photo).unwrap().page, slots[8]);
    assert_eq!(b.work.paging.order.len(), 10);
    assert!(b.magazine_parts(&e)? == before);
    Ok(())
}

fn headings<'a>(cap: &'a Capture) -> R<(Book<'a>, Editor<'a>)> {
    let (mut b, mut e) = Book::load(cap, None)?;
    add_story(&mut b, &mut e)?;
    b.prepare_flow(&mut e)?;
    e.select_all()?;
    e.paste("Hello\r\nHello")?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    let (key, _) = add_reference(&mut b, &e)?;
    let second = b.work.doc.stories[b.active].paragraphs[1].serial;
    b.work.doc.pages[0]
        .levels
        .get_mut(&key)
        .unwrap()
        .insert(second, 1);
    let reference = &b.work.doc.stories[11];
    b.work.doc.pages[reference.frames[0].page].fields.insert(
        reference.id.clone(),
        fields::Role::Paragraph(key, second, false),
    );
    b.refresh_positions(&e)?;
    b.publish(&e)?;
    Ok((b, e))
}

#[test]
fn a_marked_paragraph_moves_without_rebinding_to_the_identical_heading() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = headings(&cap)?;
    let path = transform_dir()?.join("destinations.v11");
    let first = paragraph(&b, 0);
    let second = paragraph(&b, 1);
    assert_ne!(first, second);
    let old = table(&b)?;
    assert_eq!(old.resolve(&first).unwrap().page, b.work.live.slots[0]);
    assert_eq!(old.resolve(&second).unwrap().page, b.work.live.slots[1]);
    b.focus(&mut e, 0, b.active)?;
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 5)?;
    e.edit(Command::Text(" Hello"))?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    let moved = table(&b)?;
    assert_eq!(second, paragraph(&b, 1));
    assert_eq!(moved.resolve(&second).unwrap().page, b.work.live.slots[8]);
    assert_eq!(moved.resolve(&first).unwrap().page, b.work.live.slots[0]);
    let records = saved(&mut b, &e, &path)?;
    let file = ok(fs::read(&path))?;
    drop((b, e));
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    assert_eq!(table(&b)?, moved);
    assert!(records == b.magazine_parts(&e)?);
    assert!(!b.changes.dirty && !b.changes.history_dirty);
    b.story_history(&mut e, false)?;
    b.publish(&e)?;
    assert_eq!(table(&b)?, old);
    b.story_history(&mut e, true)?;
    b.publish(&e)?;
    assert_eq!(table(&b)?, moved);
    assert_eq!(ok(fs::read(path))?, file);
    Ok(())
}

#[test]
fn a_missing_serial_cannot_redirect_to_the_other_heading() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = headings(&cap)?;
    let original = table(&b)?;
    let reference = &b.work.doc.stories[11];
    let page = reference.frames[0].page;
    let key = reference.id.clone();
    let former = b.work.doc.pages[page].fields[&key].clone();
    let story = b.work.doc.stories[b.active].id.clone();
    b.work.doc.pages[page]
        .fields
        .insert(key.clone(), fields::Role::Paragraph(story, u64::MAX, false));
    let before = b.magazine_parts(&e)?;
    assert_eq!(table(&b).unwrap_err(), "Missing reference destination");
    assert!(b.magazine_parts(&e)? == before);
    b.work.doc.pages[page].fields.insert(key, former);
    assert_eq!(table(&b)?, original);
    Ok(())
}

#[test]
fn stale_legacy_positions_do_not_select_another_frame() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = headings(&cap)?;
    let before = b.magazine_parts(&e)?;
    let serial = b.work.doc.stories[b.active].paragraphs[1].serial;
    let old = b
        .work
        .paging
        .positions
        .insert((b.active, serial), usize::MAX)
        .unwrap();
    assert_eq!(table(&b).unwrap_err(), "Missing paragraph heading");
    b.work.paging.positions.insert((b.active, serial), old);
    b.work.paging.positions.insert((b.active, u64::MAX), 0);
    assert_eq!(table(&b).unwrap_err(), "Missing paragraph heading");
    b.work.paging.positions.remove(&(b.active, u64::MAX));
    assert!(table(&b)?.resolve(&paragraph(&b, 1)).is_ok());
    assert!(b.magazine_parts(&e)? == before);
    Ok(())
}
