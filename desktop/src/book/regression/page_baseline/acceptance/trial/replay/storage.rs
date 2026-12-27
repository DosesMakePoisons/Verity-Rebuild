//! R4.07. A new blank precedes the continuation made by typing on page four.
use super::*;
use magazine::trials::{Fault, sequence, writes};

// Created interrupts just after opening an empty backup. Separately make
// creation itself impossible on disk, then let the same Save retry.
#[test]
fn replay16_backup_name_blocked() -> R<()> {
    let cap = capture()?;
    for miss in [false, true] {
        let trial = Trial::new()?;
        let path = trial.path();
        let backup = path.with_extension("v11.bak");
        let mut a = issue(&cap)?;
        let i = linked_on(&mut a, &path, 3)?;
        let base = ok(fs::read(&path))?;
        if miss {
            failure(BeforeVisit, || a.page_action(Add));
        } else {
            a.page_action(Add)?;
        }
        let b = a.book.as_mut().unwrap();
        let expected = (b.work.live.document.clone(), b.magazine_parts(&a.editor)?);
        let story = ok(serde_json::to_vec(&b.work.doc.stories[i]))?;
        ok(fs::create_dir(&backup))?;
        let initial = writes();
        assert!(b.save(&a.editor, false).is_err());
        assert!(b.changes.dirty && b.changes.history_dirty && backup.is_dir());
        assert!(writes() == initial && ok(fs::read(&path))? == base);
        order(b, &[0, 1, 2, 3, 9, 8, 4, 5, 6, 7], true)?;
        ok(fs::remove_dir(&backup))?;
        assert!(b.save(&a.editor, false)?);
        assert!(ok(fs::read(&backup))? == base);
        assert!(ok(magazine::read(&ok(fs::read(&path))?))? == expected);
        reopen(&mut a, &path)?;
        a.enter_select();
        shortcut(&mut a, "z")?;
        order(
            a.book.as_ref().unwrap(),
            &[0, 1, 2, 3, 8, 4, 5, 6, 7],
            false,
        )?;
        shortcut(&mut a, "y")?;
        let b = a.book.as_ref().unwrap();
        order(b, &[0, 1, 2, 3, 9, 8, 4, 5, 6, 7], true)?;
        assert!(ok(serde_json::to_vec(&b.work.doc.stories[i]))? == story);
    }
    Ok(())
}

fn attempt(point: Fault, defer: bool, miss: bool) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let backup = path.with_extension("v11.bak");
    let mut a = issue(&cap)?;
    let i = linked_on(&mut a, &path, 3)?;
    let base = ok(fs::read(&path))?;
    if miss {
        assert!(failure(BeforeVisit, || a.page_action(Add)).contains("page was added"));
    } else {
        a.page_action(Add)?;
    }
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.visible_page(), if miss { 3 } else { 9 });
    let added = [0, 1, 2, 3, 9, 8, 4, 5, 6, 7];
    order(b, &added, true)?;
    let t = &b.work.doc.stories[i];
    assert_eq!(t.paragraphs[0].text, "Hello Hello Hello");
    assert_eq!(
        t.frames.iter().map(|r| r.page).collect::<Vec<_>>(),
        [3, 3, 8]
    );
    let story = ok(serde_json::to_vec(t))?;
    let slots = b.work.live.slots.clone();
    let doc = b.work.live.document.clone();
    let parts = b.magazine_parts(&a.editor)?;
    let reference = path.with_file_name("reference.v11");
    ok(fs::write(&reference, &base))?;
    let mut control = ok(RecordSession::open_magazine(&reference, fingerprint(&base)))?;
    ok(control.replace_magazine_parts(&doc, parts.clone()))?;
    let expected = ok(fs::read(&reference))?;
    let initial = writes();
    let first = sequence(point, defer.then_some(Fault::Inspect), || {
        b.save(&a.editor, false)
    });
    let primary = ok(fs::read(&path))?;
    let mirror = ok(fs::read(&backup))?;
    let after = writes();
    println!("{point:?} deferred={defer} missed={miss} writes {initial:?} -> {after:?} {first:?}");
    assert!(expected.starts_with(&primary) && base.starts_with(&mirror));
    assert!(b.work.live.document == doc && b.magazine_parts(&a.editor)? == parts);
    if point == Fault::Read && !defer {
        assert!(first? && !b.changes.dirty && !b.changes.history_dirty);
    } else {
        assert!(first.is_err() && b.changes.dirty && b.changes.history_dirty);
    }
    if defer {
        assert!(b.disk.storage.pending());
    }
    let mut dest = path.clone();
    match point {
        Fault::Created => {
            assert!(primary == base && mirror.is_empty() && initial[0] == after[0]);
            dialogs::replies([("finish", "Yes")]);
            assert!(!b.save(&a.editor, false)? && b.changes.dirty && writes()[0] == after[0]);
            assert!(b.save(&a.editor, false)?);
        }
        Fault::Before => {
            assert!(primary == base && mirror == base);
            assert!(b.save(&a.editor, false)? && writes()[0] > after[0]);
        }
        Fault::Read => {
            assert!(primary == expected && mirror == base);
            assert!(b.save(&a.editor, false)?);
            assert_eq!(writes(), after);
        }
        Fault::Partial | Fault::Sync => {
            assert!(primary.len() > base.len() && mirror == base);
            assert_eq!(primary == expected, point == Fault::Sync);
            for _ in 0..2 {
                assert!(
                    b.save(&a.editor, false).is_err() && b.changes.dirty && b.changes.history_dirty
                );
                assert_eq!(writes(), after);
            }
            dest = path.with_file_name("recovered.v11");
            dialogs::replies([("rescue", "Yes"), ("save", dest.to_str().unwrap())]);
            assert!(b.save(&a.editor, true)?);
            assert!(ok(fs::read(&path))? == primary);
        }
        _ => unreachable!(),
    }
    assert!(!b.changes.dirty && !b.changes.history_dirty);
    assert!(ok(fs::read(&backup))? == base);
    let bytes = ok(fs::read(&dest))?;
    if dest == path {
        assert!(bytes == expected);
    }
    assert!(ok(magazine::read(&bytes))? == (doc, parts));
    reopen(&mut a, &dest)?;
    let b = a.book.as_ref().unwrap();
    order(b, &added, true)?;
    assert!(b.work.doc.pages[9].objects.is_empty() && b.work.doc.pages[9].auto.is_none());
    a.enter_select();
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    order(b, &[0, 1, 2, 3, 8, 4, 5, 6, 7], false)?;
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[i]))? == story);
    shortcut(&mut a, "y")?;
    let b = a.book.as_ref().unwrap();
    order(b, &added, true)?;
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[i]))? == story && b.work.live.slots == slots);
    Ok(())
}
fn both(point: Fault, defer: bool) -> R<()> {
    attempt(point, defer, false)?;
    attempt(point, defer, true)
}
#[test]
fn replay16_backup() -> R<()> {
    both(Fault::Created, false)
}
#[test]
fn replay16_verified_old() -> R<()> {
    both(Fault::Before, false)
}
#[test]
fn replay16_delayed_old() -> R<()> {
    both(Fault::Before, true)
}
#[test]
fn replay16_verified_new() -> R<()> {
    both(Fault::Read, false)
}
#[test]
fn replay16_delayed_new() -> R<()> {
    both(Fault::Read, true)
}
#[test]
fn replay16_torn() -> R<()> {
    both(Fault::Partial, false)
}
#[test]
fn replay16_unconfirmed_sync() -> R<()> {
    both(Fault::Sync, false)
}
