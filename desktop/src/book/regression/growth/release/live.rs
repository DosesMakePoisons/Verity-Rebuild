//! The field, inline display and both routes must agree with the same table.
use super::*;
use fields::{Action, Role};
use threads::Dest;
use verity_document::{NumberStyle, Numbering, Opening, Visibility};
use verity_studio::pagination::protection::Target;

mod restarts;
mod widths;

type Saved = (verity_document::Document, magazine::Parts);

fn thread<'a>(
    a: &mut App<'a>,
    [page, next]: [usize; 2],
    (width, top): (i64, i64),
    text: &str,
) -> R<usize> {
    let b = a.book.as_mut().unwrap();
    let mut t = overflow::frame(page, [40, top, width, 44], "Draft", 14);
    t.frames.push(Room {
        id: uid(),
        page: next,
        rect: [40, top, 500, 120],
        anchor: None,
    });
    let editor = b.work.live.editor(b.cap, &t)?;
    let i = b.work.doc.stories.len();
    b.work.doc.stories.push(t);
    b.editors.push(Some(editor));
    b.focus(&mut a.editor, page, i)?;
    a.editor.select_all()?;
    a.editor.paste(text)?;
    b.publish(&a.editor)?;
    Ok(i)
}

fn reopen(a: &mut App, path: &Path) -> R<Saved> {
    let b = a.book.as_mut().unwrap();
    let parts = saved(b, &a.editor, path)?;
    let doc = b.work.live.document.clone();
    let old = (
        b.active,
        b.page,
        a.editor.locations(),
        a.editor.fragment_floor(),
    );
    let bytes = ok(fs::read(path))?;
    let (mut book, editor) = Book::load(b.cap, Some(path.to_owned()))?;
    assert_eq!(doc, book.work.live.document);
    assert_eq!(b.live_table()?, book.live_table()?);
    assert!(book.magazine_parts(&editor)? == parts);
    assert_eq!(
        old,
        (
            book.active,
            book.page,
            editor.locations(),
            editor.fragment_floor()
        )
    );
    assert!(!book.changes.dirty && !book.changes.history_dirty);
    assert_eq!(ok(fs::read(path))?, bytes);
    *b = book;
    a.editor = editor;
    Ok((doc, parts))
}

fn restored_backup(cap: &Capture, file: &Path, expected: &Saved) -> R<()> {
    let backup = file.with_extension("v11.bak");
    let (mut b, mut e) = Book::load(cap, Some(backup))?;
    b.story_history(&mut e, true)?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    assert_eq!(b.work.live.document, expected.0);
    assert!(b.magazine_parts(&e)? == expected.1);
    Ok(())
}

fn history(a: &mut App, redo: bool) -> R<()> {
    a.book.as_mut().unwrap().object_history(&mut a.editor, redo)
}

fn story_step(a: &mut App, redo: bool) -> R<()> {
    let before = a.editor.slot_index();
    a.book
        .as_mut()
        .unwrap()
        .story_history(&mut a.editor, redo)?;
    a.sync_page(before)
}

fn displayed(b: &Book, i: usize) -> R<String> {
    let mut text = b.work.doc.stories[i].clone();
    b.field(i)?.ok_or("Missing display")?.snapshot(&mut text)?;
    Ok(text.paragraphs[0].text.clone())
}

fn linked(b: &Book, field: usize, slot: usize, source: &[u8]) -> R<()> {
    let d = Dest(26, Some(2));
    let target = b.route(d)?;
    let page = b.work.live.slots[slot];
    assert_eq!(target.page, page);
    assert_eq!(b.destination_slot(d)?, slot);
    let fixed = b
        .live_table()?
        .resolve(&Target::Page(b.work.live.slots[2]))
        .unwrap();
    assert_eq!((fixed.page, fixed.physical), (b.work.live.slots[2], 3));
    assert_eq!(fixed.side.label, "3");
    let expected = format!("See page {}", slot + 1);
    assert_eq!(displayed(b, field)?, expected);
    assert!(b.field_dest(&b.work.doc.stories[field]) == Some(d));
    let t = &b.work.doc.stories[11];
    assert!(displayed(b, 11)?.starts_with(&expected));
    assert!(b.inline_at(t, (0, 9)) == Some(d));
    assert_eq!(ok(serde_json::to_vec(t))?, source);
    Ok(())
}

#[test]
fn a_reference_and_an_inline_link_follow_a_moved_paragraph_through_reopen_and_undo() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let d = Dest(26, Some(2));
    a.editor.place_test_caret(2, 0)?;
    a.mark_paragraph(2)?;
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(d)?;
    a.visit(7)?;
    a.execute(workspace::Do::AddText)?;
    let field = a.book.as_ref().unwrap().active;
    a.assign(Action::Paragraph(d, false))?;
    let b = a.book.as_ref().unwrap();
    let source = ok(serde_json::to_vec(&b.work.doc.stories[11]))?;
    let target = b.route(d)?.target.clone();
    linked(b, field, 2, &source)?;
    a.jump_dest(d)?;
    a.enter_select();
    number(&mut a, 3, "192")?;
    linked(a.book.as_ref().unwrap(), field, 3, &source)?;
    shortcut(&mut a, "z")?;
    linked(a.book.as_ref().unwrap(), field, 2, &source)?;
    shortcut(&mut a, "y")?;
    a.jump_heading(11)?;
    a.execute(workspace::Do::Preview)?;
    let (x, y) = View::portrait((1280, 824)).screen(184, 477);
    studio_press(&mut a, x, y + 40)?;
    assert_eq!(a.bar.proof, Some(3));
    key(&mut a, N::Escape)?;
    a.jump_dest(d)?;
    assert_eq!(a.editor.cursor_source(), (2, 0));
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    let file = transform_dir()?.join("live-move.v11");
    let parts = saved(a.book.as_mut().unwrap(), &a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    assert!(parts == b.magazine_parts(&e)?);
    let bytes = ok(fs::read(&file))?;
    linked(&b, field, 3, &source)?;
    b.focus(&mut e, 3, 26)?;
    for (redo, slot) in [(false, 2), (true, 3)] {
        // The frame height belongs to the artwork history.
        b.object_history(&mut e, redo)?;
        assert_eq!(*b.route(d)?.target, target);
        linked(&b, field, slot, &source)?;
    }
    assert_eq!(ok(fs::read(file))?, bytes);
    Ok(())
}

fn roman(b: &Book, index: usize) -> R<()> {
    let target = Dest(23, None);
    let side = b.route(target)?;
    assert_eq!((side.physical, side.side.label.as_str()), (4, "viii"));
    assert!(!side.side.visible);
    assert_eq!(b.destination_slot(target)?, 2);
    assert_eq!(
        b.resolve(&b.work.doc.stories[23], &Role::Number(false))?,
        [" "]
    );
    assert_eq!(
        b.resolve(&b.work.doc.stories[32], &Role::Number(true))?,
        ["Page x of 9"]
    );
    let t = &b.work.doc.stories[index];
    assert_eq!(t.paragraphs[0].text, "See page 8!");
    assert_eq!(displayed(b, index)?, "See page viii!");
    for byte in 9..13 {
        let source = b.source_byte(t, (0, byte)).unwrap();
        assert_eq!(source, (0, 9));
        assert!(b.inline_at(t, source) == Some(target));
    }
    assert_eq!(b.source_byte(t, (0, 13)), Some((0, 10)));
    assert!(b.inline_at(t, (0, 10)).is_none());
    assert_eq!(b.value(&b.work.doc.stories[9]).as_deref(), Some("viii"));
    assert_eq!(b.value(&b.work.doc.stories[22]).as_deref(), Some(" "));
    let role = Role::Reference(b.work.doc.stories[23].id.clone(), false);
    assert_eq!(
        b.resolve(&b.work.doc.stories[11], &role)?,
        ["See page viii"]
    );
    Ok(())
}

#[test]
fn removing_a_mark_does_not_retarget_a_link_or_prevent_undo() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let d = Dest(26, Some(2));
    a.editor.place_test_caret(2, 0)?;
    a.mark_paragraph(2)?;
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(d)?;
    a.jump_dest(d)?;
    let b = a.book.as_ref().unwrap();
    let old = b.route(d)?.target.clone();
    let source = ok(serde_json::to_vec(&b.work.doc.stories[11]))?;
    a.mark_paragraph(0)?;
    let b = a.book.as_ref().unwrap();
    assert!(b.inline_at(&b.work.doc.stories[11], (0, 9)).is_none());
    assert!(b.field(11).is_err());
    assert!(b.destination_slot(d).is_err());
    assert_eq!(b.destination_slot(Dest(23, None))?, 2);
    assert_eq!(source, ok(serde_json::to_vec(&b.work.doc.stories[11]))?);
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(*b.route(d)?.target, old);
    assert!(b.inline_at(&b.work.doc.stories[11], (0, 9)) == Some(d));
    assert!(displayed(b, 11)?.starts_with("See page 3"));
    Ok(())
}

#[test]
fn a_suppressed_roman_number_remains_a_reference_on_both_sides_of_a_save() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    update_policy(a.book.as_mut().unwrap(), |p| {
        p.opening_page = Opening::Left;
        p.folio_visibility = Visibility::SuppressOpening;
        p.number_style = NumberStyle::LowerRoman;
        p.numbering = Numbering::Start(8);
    })?;
    a.visit(7)?;
    a.execute(workspace::Do::AddText)?;
    let i = a.book.as_ref().unwrap().active;
    a.editor.select_all()?;
    type_in(&mut a, "!")?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(Dest(23, None))?;
    let b = a.book.as_mut().unwrap();
    roman(b, i)?;
    assert_eq!(a.editor.cursor_source(), (0, 10));
    assert_eq!(
        b.live_inline(i, &a.editor)?.unwrap().cursor_source(),
        (0, 13)
    );
    let file = transform_dir()?.join("live-roman.v11");
    let parts = saved(b, &a.editor, &file)?;
    drop(a);
    let (mut b, e) = Book::load(&cap, Some(file))?;
    roman(&b, i)?;
    assert!(parts == b.magazine_parts(&e)?);
    Ok(())
}

fn draw(b: &Book, e: &Editor) -> R<Vec<u32>> {
    let v = View {
        offset: (0, 0),
        ..View::portrait((1280, 740))
    };
    let mut pixels = vec![0; 1280 * 740];
    studio::navigator(b, (e, &Workspace::default()), (v, &mut pixels))?;
    Ok(pixels)
}

#[test]
fn renaming_a_heading_refreshes_dependent_titles_and_keeps_unrelated_previews() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.visit(3)?;
    a.execute(workspace::Do::AddText)?;
    let title = a.book.as_ref().unwrap().active;
    a.assign(Action::Running)?;
    a.visit(7)?;
    a.execute(workspace::Do::AddText)?;
    let number = a.book.as_ref().unwrap().active;
    a.assign(Action::Number(false))?;
    a.jump_heading(23)?;
    let b = a.book.as_ref().unwrap();
    assert!(b.field_dest(&b.work.doc.stories[title]) == Some(Dest(23, None)));
    draw(b, &a.editor)?;
    let old = b.viewing.previews.borrow()[7].as_ref().unwrap().1.as_ptr();
    assert_eq!(displayed(b, number)?, "08");
    let initial = displayed(b, title)?;
    shortcut(&mut a, "a")?;
    type_in(&mut a, "Café")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), 8);
    assert_eq!(displayed(b, title)?, "Café");
    assert_eq!(displayed(b, number)?, "08");
    assert!(b.viewing.previews.borrow()[3].is_none());
    assert!(b.viewing.previews.borrow()[1].is_none());
    assert_eq!(
        b.viewing.previews.borrow()[7].as_ref().unwrap().1.as_ptr(),
        old
    );
    draw(b, &a.editor)?;
    assert_eq!(
        b.viewing.previews.borrow()[7].as_ref().unwrap().1.as_ptr(),
        old
    );
    shortcut(&mut a, "z")?;
    assert_eq!(displayed(a.book.as_ref().unwrap(), title)?, initial);
    Ok(())
}
