//! A story edit has a separate history from the page moves. A new
//! occurrence at the same byte offset must never use an abandoned link.
use super::*;

fn step(a: &mut App, redo: bool) -> R<()> {
    let before = a.editor.slot_index();
    a.book
        .as_mut()
        .unwrap()
        .story_history(&mut a.editor, redo)?;
    a.sync_page(before)
}

fn occurrence(b: &Book, byte: usize, dest: Dest) -> R<u64> {
    let t = &b.doc.stories[b.active];
    let p = &t.paragraphs[0];
    assert!(b.inline_at(t, (0, byte)) == Some(dest));
    assert!(b.inline_at(t, (0, byte - 1)).is_none());
    let tail = match dest.0 {
        50 => "See page 97",
        32 => "See page 100",
        _ => return Err("Unexpected target".into()),
    };
    assert_eq!(&p.text[byte..], tail);
    let display = displayed(b, b.active)?;
    assert_eq!(
        display,
        format!("é See page 100 / See page 97 / See page 100!{tail}")
    );
    let hit = b.source_byte(t, (0, display.len() - 1)).unwrap();
    assert_eq!(hit, (0, p.text.len() - 1));
    assert!(b.inline_at(t, hit) == Some(dest));
    Ok(p.origins.last().ok_or("Missing reference origin")?.origin)
}

fn restored_backup(cap: &Capture, file: &Path, expected: &Saved) -> R<()> {
    let backup = file.with_extension("v11.bak");
    let (mut b, mut e) = Book::load(cap, Some(backup))?;
    b.story_history(&mut e, true)?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    assert_eq!(b.live.document, expected.0);
    assert!(b.magazine_parts(&e)? == expected.1);
    Ok(())
}

#[test]
fn replacement_at_the_same_offset_keeps_its_own_origin_and_exact_history() -> R<()> {
    let cap = capture()?;
    let file = transform_dir()?.join("text-branch.v11");
    let (mut a, first) = example(&cap)?;
    move_page(&mut a, 7)?;
    a.jump_heading(first)?;
    let b = a.book.as_ref().unwrap();
    let byte = b.doc.stories[first].paragraphs[0].text.len();
    let id = settlement::owner(b, first).value();
    let future = format!("step/{id}/1/");
    let old = Dest(50, None);
    let new = Dest(32, None);
    link(&mut a, byte, old)?;
    let original = reopen(&mut a, &file)?;
    let old_origin = occurrence(a.book.as_ref().unwrap(), byte, old)?;
    let spent = a.editor.fragment_floor();
    step(&mut a, false)?;
    let undone = reopen(&mut a, &file)?;
    assert_eq!(a.editor.cursor_source(), (0, byte));
    assert_eq!(a.editor.fragment_floor(), spent);
    assert!(undone.1.contains_key(&format!("{future}0")));
    check(a.book.as_ref().unwrap(), first, Order::LastFirst)?;
    step(&mut a, true)?;
    assert!(reopen(&mut a, &file)? == original);
    step(&mut a, false)?;
    assert!(reopen(&mut a, &file)? == undone);
    let prior = ok(fs::read(&file))?;
    link(&mut a, byte, new)?;
    let branch = reopen(&mut a, &file)?;
    let origin = occurrence(a.book.as_ref().unwrap(), byte, new)?;
    assert!(origin > old_origin);
    assert!(a.editor.fragment_floor() > spent);
    assert!(branch.1.keys().all(|k| !k.starts_with(&future)));
    assert_eq!(ok(fs::read(file.with_extension("v11.bak")))?, prior);
    restored_backup(&cap, &file, &original)?;
    step(&mut a, true)?;
    assert!(reopen(&mut a, &file)? == branch);
    step(&mut a, false)?;
    let new_undo = reopen(&mut a, &file)?;
    assert!(new_undo.1[&format!("{future}0")] != undone.1[&format!("{future}0")]);
    check(a.book.as_ref().unwrap(), first, Order::LastFirst)?;
    step(&mut a, true)?;
    assert!(reopen(&mut a, &file)? == branch);
    assert_eq!(occurrence(a.book.as_ref().unwrap(), byte, new)?, origin);
    Ok(())
}
