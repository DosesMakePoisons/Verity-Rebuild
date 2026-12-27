//! Save As, journal and fresh history in both directions.
use super::*;
fn replay(how: Exit, dy: i64) -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    if dy == 60 {
        let (mut b, e) = grown(&cap)?;
        update_policy(&mut b, |p| {
            p.contraction = verity_document::Contraction::Remove
        })?;
        a.book = Some(b);
        a.editor = e;
    }
    let b = a.book.as_mut().unwrap();
    let i = b.active;
    let file = Trial::new()?;
    let path = file.path();
    saved(b, &a.editor, &path)?;
    b.prepare_flow(&mut a.editor)?;
    let e = &mut a.editor;
    e.range21(dy != 2)?;
    let before = e.binding();
    let original = e.locations();
    let depth = e.state21().3[0];
    e.drag21()?;
    e.move21(dy)?;
    let after = e.binding();
    let accepted = e.locations();
    println!(
        "release {how:?} {dy} {} -> {}",
        before.1.len(),
        after.1.len()
    );
    assert_eq!(after.1.len(), if dy < 0 { 3 } else { 2 });
    exit(&mut a, how)?;
    let b = a.book.as_mut().unwrap();
    let e = &mut a.editor;
    assert_eq!(e.state21().3, [depth + 1, 0]);
    assert_eq!(e.binding(), after);
    assert_eq!(b.work.doc.pages.len(), if dy == 2 { 8 } else { 9 });
    let words = e.draft_words()?;
    b.story_history(e, false)?;
    b.publish(e)?;
    assert_eq!(e.binding(), before);
    assert!(e.locations() == original);
    b.story_history(e, true)?;
    b.publish(e)?;
    assert_eq!(e.binding(), after);
    let copy = path.with_file_name("resized.v11");
    b.write_mode(e, &copy, true)?;
    let path = copy;
    let prior = ok(fs::read(&path))?;
    let (mut fresh, mut cold) = Book::load(&cap, Some(path.clone()))?;
    fresh.focus(&mut cold, 0, i)?;
    assert_eq!(cold.binding(), after);
    assert!(cold.locations() == accepted);
    drop((fresh, cold));
    saved(b, e, &path)?;
    assert!(ok(fs::read(&path))?.starts_with(&prior));
    drop(a);
    for redo in [false, true, false] {
        let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
        b.focus(&mut e, 0, i)?;
        b.story_history(&mut e, redo)?;
        b.publish(&e)?;
        assert_eq!(&e.binding(), if redo { &after } else { &before });
        assert_eq!(words, e.draft_words()?);
        assert!(e.locations() == if redo { accepted } else { original });
        b.write(&e, &path)?;
    }
    Ok(())
}
#[test]
fn resize22_grow() -> R<()> {
    for how in [Release, Enter, Modal] {
        replay(how, -32)?;
    }
    Ok(())
}
#[test]
fn resize22_steady() -> R<()> {
    for how in [Release, Enter, Modal] {
        replay(how, 2)?;
    }
    Ok(())
}
#[test]
fn resize22_shorten() -> R<()> {
    for how in [Release, Enter, Modal] {
        replay(how, 60)?;
    }
    Ok(())
}
