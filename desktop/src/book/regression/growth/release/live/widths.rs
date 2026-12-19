//! Several link widths change on one line. Its next paragraph is itself
//! the target of links in another story spanning the same two pages.
use super::*;
use pages::Action::Move;

mod story;

fn thread<'a>(a: &mut App<'a>, width: i64, top: i64, text: &str) -> R<usize> {
    let b = a.book.as_mut().unwrap();
    let mut t = overflow::frame(0, [40, top, width, 44], "Draft", 14);
    t.frames.push(Room {
        id: uid(),
        page: 1,
        rect: [40, top, 500, 120],
        anchor: None,
    });
    let editor = b.live.editor(b.cap, &t)?;
    let i = b.doc.stories.len();
    b.doc.stories.push(t);
    b.editors.push(Some(editor));
    b.focus(&mut a.editor, 0, i)?;
    a.editor.select_all()?;
    a.editor.paste(text)?;
    b.publish(&a.editor)?;
    Ok(i)
}

fn link(a: &mut App, byte: usize, dest: Dest) -> R<()> {
    a.editor.place_test_caret(0, byte)?;
    a.insert_link(dest)
}

#[test]
fn shorter_styled_number_keeps_the_next_character_intact() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    update_policy(a.book.as_mut().unwrap(), |p| {
        p.numbering = Numbering::Start(100)
    })?;
    let i = thread(&mut a, 268, 100, "é")?;
    link(&mut a, 0, Dest(23, None))?;
    let b = a.book.as_ref().unwrap();
    let mut source = b.doc.stories[i].clone();
    let row = &mut source.paragraphs[0];
    assert_eq!(row.text, "See page 100é");
    // The last digit has a different style from the first two and the suffix.
    row.runs = vec![
        (11, 0, 0, 0, 10, 0),
        (12, 0, 0, 1, 10, 0),
        (14, 0, 0, 0, 2, 0),
    ];
    b.live.editor(b.cap, &source)?;
    let original = ok(serde_json::to_vec(&source))?;
    let copy = b.inline_copy(&source, false, |_| Ok("1".into()))?.unwrap();
    b.live.editor(b.cap, &copy)?;
    let projected = &copy.paragraphs[0];
    assert_eq!(projected.text, "See page 1é");
    assert_eq!(projected.runs, [(10, 0, 0, 0, 10, 0), (12, 0, 0, 0, 2, 0)]);
    assert_eq!(ok(serde_json::to_vec(&source))?, original);
    Ok(())
}

fn mark(a: &mut App) -> R<()> {
    a.editor.place_test_caret(1, 0)?;
    a.mark_paragraph(1)
}

fn example(cap: &Capture) -> R<(App<'_>, usize)> {
    let mut a = issue(cap)?;
    update_policy(a.book.as_mut().unwrap(), |p| {
        p.numbering = Numbering::Start(97)
    })?;
    a.jump_heading(50)?;
    a.assign(Action::Heading(1))?;
    // The first frame in each pair has room for two lines. Expanding
    // the references pushes the marked paragraph into the next frame.
    // The last paragraph occupies the second frame even in the source.
    // Landing on it instead of the displayed heading would lose the caret.
    let first = thread(&mut a, 268, 100, "é  /  / !\r\nLead\r\nTail")?;
    update_policy(a.book.as_mut().unwrap(), |p| {
        p.numbering = Numbering::Start(9);
        p.overflow = verity_document::Overflow::Automatic;
    })?;
    // Insert from the right so the saved origin order differs from reading order.
    link(&mut a, 9, Dest(32, None))?;
    link(&mut a, 6, Dest(50, None))?;
    link(&mut a, 3, Dest(32, None))?;
    mark(&mut a)?;
    let second = thread(&mut a, 151, 300, " / !\r\nEcho\r\nEnd")?;
    assert_eq!(second, first + 1);
    let lead = Dest(first, Some(1));
    link(&mut a, 3, lead)?;
    link(&mut a, 0, lead)?;
    mark(&mut a)?;
    Ok((a, first))
}

#[test]
fn removing_a_linked_heading_keeps_unrelated_pages_available() -> R<()> {
    let cap = capture()?;
    let (mut a, first) = example(&cap)?;
    let lead = Dest(first, Some(1));
    let other = Dest(23, None);
    let expected = a.book.as_ref().unwrap().destination_slot(other)?;
    a.jump_dest(lead)?;
    a.mark_paragraph(0)?;
    let b = a.book.as_ref().unwrap();
    assert!(b.destination_slot(lead).is_err());
    assert_eq!(b.destination_slot(other)?, expected);
    assert!(b.field(first + 1).is_err());
    let source = &b.doc.stories[first + 1];
    let mut copy = source.clone();
    b.editing_link(source).unwrap().snapshot(&mut copy)?;
    assert_eq!(copy.paragraphs[0].text, "See page ? / See page ?!");
    assert_eq!(source.paragraphs[0].text, "See page 9 / See page 9!");
    assert!(b.inline_at(source, (0, 9)).is_none());
    assert!(b.destination_slot(Dest(first + 1, Some(1))).is_ok());
    shortcut(&mut a, "z")?;
    check(a.book.as_ref().unwrap(), first, Order::Start)
}

type Saved = (verity_document::Document, magazine::Parts);

#[derive(Clone, Copy)]
enum Order {
    Start,
    LastFirst,
    Branch,
}

fn check(b: &Book, first: usize, order: Order) -> R<()> {
    let (slot, line) = match order {
        Order::Start => (0, "é See page 99 / See page 102 / See page 99!"),
        Order::LastFirst => (1, "é See page 100 / See page 97 / See page 100!"),
        Order::Branch => (1, "é See page 100 / See page 102 / See page 100!"),
    };
    let second = first + 1;
    let number = slot + 9;
    assert_eq!(b.total(), 8);
    assert_eq!(displayed(b, first)?, line);
    assert_eq!(
        displayed(b, second)?,
        format!("See page {number} / See page {number}!")
    );
    assert_eq!(
        b.doc.stories[first].paragraphs[0].text,
        "é See page 99 / See page 102 / See page 99!"
    );
    assert_eq!(
        b.doc.stories[second].paragraphs[0].text,
        "See page 9 / See page 9!"
    );
    for i in [first, second] {
        let d = Dest(i, Some(1));
        let t = &b.doc.stories[i];
        let id = t.paragraphs[1].serial;
        assert_eq!(b.positions[&(i, id)], 0);
        assert_eq!(b.field(i)?.unwrap().mark_slot(1), Some(slot));
        assert_eq!(b.destination_slot(d)?, slot);
        assert_eq!(b.route(d)?.page, b.live.slots[slot]);
        let role = Role::Paragraph(t.id.clone(), id, false);
        assert_eq!(
            b.resolve(&b.doc.stories[11], &role)?,
            [format!("See page {number}")]
        );
    }
    assert_eq!(b.resolve(&b.doc.stories[11], &Role::Running)?, ["Echo"]);
    let last = b.resolve(&b.doc.stories[first], &Role::Running);
    if slot == 0 {
        assert_eq!(last?, ["Echo"]);
    } else {
        assert!(last.is_err());
    }
    Ok(())
}

fn reopen(a: &mut App, path: &Path) -> R<Saved> {
    let b = a.book.as_mut().unwrap();
    let parts = saved(b, &a.editor, path)?;
    let doc = b.live.document.clone();
    let old = (
        b.active,
        b.page,
        a.editor.locations(),
        a.editor.fragment_floor(),
    );
    let bytes = ok(fs::read(path))?;
    let (mut book, editor) = Book::load(b.cap, Some(path.to_owned()))?;
    assert_eq!(doc, book.live.document);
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
    assert!(!book.dirty && !book.history_dirty);
    assert_eq!(ok(fs::read(path))?, bytes);
    *b = book;
    a.editor = editor;
    Ok((doc, parts))
}

fn checkpoint(a: &mut App, file: &Path, first: usize, order: Order) -> R<Saved> {
    let b = a.book.as_ref().unwrap();
    check(b, first, order)?;
    let page = b.destination_slot(Dest(first, Some(1)))?;
    for i in [first, first + 1] {
        a.jump_dest(Dest(i, Some(1)))?;
        assert_eq!(a.book.as_ref().unwrap().page, page);
        assert_eq!(a.editor.cursor_source(), (1, 0));
    }
    let saved = reopen(a, file)?;
    let b = a.book.as_ref().unwrap();
    check(b, first, order)?;
    assert_eq!(b.page, page);
    Ok(saved)
}

fn move_page(a: &mut App, slot: usize) -> R<()> {
    a.visit(slot)?;
    a.page_action(Move(slot, 2, false))
}

fn history(a: &mut App, redo: bool) -> R<()> {
    a.book.as_mut().unwrap().object_history(&mut a.editor, redo)
}

#[test]
fn both_headings_follow_a_move_and_a_different_move_after_undo() -> R<()> {
    let cap = capture()?;
    let file = transform_dir()?.join("widths.v11");
    let (mut a, first) = example(&cap)?;
    let start = checkpoint(&mut a, &file, first, Order::Start)?;
    move_page(&mut a, 7)?;
    let moved = checkpoint(&mut a, &file, first, Order::LastFirst)?;
    history(&mut a, false)?;
    let undo = checkpoint(&mut a, &file, first, Order::Start)?;
    assert_eq!(undo.0, start.0);
    assert!(undo.1.keys().any(|k| k.starts_with("art/1/")));
    history(&mut a, true)?;
    assert!(checkpoint(&mut a, &file, first, Order::LastFirst)? == moved);
    history(&mut a, false)?;
    assert!(checkpoint(&mut a, &file, first, Order::Start)? == undo);
    let prior = ok(fs::read(&file))?;
    move_page(&mut a, 5)?;
    let branch = checkpoint(&mut a, &file, first, Order::Branch)?;
    assert_ne!(branch.0, moved.0);
    assert_eq!(ok(fs::read(file.with_extension("v11.bak")))?, prior);
    assert!(!branch.1.keys().any(|k| k.starts_with("art/1/")));
    history(&mut a, true)?;
    assert!(checkpoint(&mut a, &file, first, Order::Branch)? == branch);
    history(&mut a, false)?;
    let next = checkpoint(&mut a, &file, first, Order::Start)?;
    assert_eq!(next.0, undo.0);
    assert!(next.1["art/1/0"] != undo.1["art/1/0"]);
    let common = |mut parts: magazine::Parts| {
        parts.remove("art/1/0");
        parts
    };
    assert!(common(next.1) == common(undo.1));
    history(&mut a, true)?;
    assert!(checkpoint(&mut a, &file, first, Order::Branch)? == branch);
    Ok(())
}

// All three references share a paragraph and the first and third share
// a target. A multi-byte prefix makes a character count the wrong offset.
fn offsets(a: &mut App, first: usize, middle: &str) -> R<()> {
    a.jump_heading(first)?;
    let b = a.book.as_ref().unwrap();
    let t = &b.doc.stories[first];
    let mut source = "é ".len();
    let mut display = source;
    for (key, old, new) in [(32, "99", "100"), (50, "102", middle), (32, "99", "100")] {
        let number = display + "See page ".len();
        let start = source + "See page ".len();
        for at in display..number + new.len() {
            let hit = b.source_byte(t, (0, at)).ok_or("Lost source")?;
            assert_eq!(hit, (0, (source + at - display).min(start + old.len() - 1)));
            assert!(b.inline_at(t, hit) == Some(Dest(key, None)));
        }
        let end = start + old.len();
        let after = number + new.len();
        assert_eq!(b.source_byte(t, (0, after)), Some((0, end)));
        assert!(b.inline_at(t, (0, end)).is_none());
        let positions = (start..end)
            .map(|at| (at, (number + at - start).min(after - 1)))
            .chain([(end, after)]);
        for (at, pos) in positions {
            a.editor.place_test_caret(0, at)?;
            let live = b
                .live_inline(first, &a.editor)?
                .ok_or("Missing live caret")?;
            assert_eq!(live.cursor_source(), (0, pos));
        }
        source = end + " / ".len();
        display = after + " / ".len();
    }
    Ok(())
}

#[test]
fn the_same_source_frame_can_show_the_caret_on_either_page() -> R<()> {
    let cap = capture()?;
    let file = transform_dir()?.join("caret.v11");
    let (mut a, first) = example(&cap)?;
    move_page(&mut a, 7)?;
    offsets(&mut a, first, "97")?;
    for paragraph in [1, 0, 1] {
        let before = a.editor.slot_index();
        a.editor.place_test_caret(paragraph, 0)?;
        assert_eq!(a.editor.slot_index(), before);
        a.sync_page(before)?;
        assert_eq!(a.book.as_ref().unwrap().page, paragraph);
        reopen(&mut a, &file)?;
        let b = a.book.as_ref().unwrap();
        let display = b.live_inline(first, &a.editor)?.unwrap();
        assert_eq!(display.slot_index(), paragraph);
        assert_eq!(a.editor.slot_index(), 0);
        assert_eq!(display.cursor_source(), (paragraph, 0));
    }
    history(&mut a, false)?;
    move_page(&mut a, 5)?;
    offsets(&mut a, first, "102")?;
    reopen(&mut a, &file)?;
    offsets(&mut a, first, "102")?;
    let source = [(0, 3, 1), (1, 0, 1)];
    a.editor.resume(source)?;
    a.sync_page(0)?;
    assert_eq!(a.editor.locations(), source);
    reopen(&mut a, &file)?;
    let b = a.book.as_ref().unwrap();
    let display = b.live_inline(first, &a.editor)?.unwrap();
    assert_eq!(b.page, 1);
    assert_eq!(display.locations(), [(0, 3, 1), (1, 0, 2)]);
    assert_eq!(a.editor.locations(), source);
    Ok(())
}
