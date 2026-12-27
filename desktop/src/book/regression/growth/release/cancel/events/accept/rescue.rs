//! An explicit choice must leave a complete publication for each layout.
use super::*;
mod cl15;
mod variants;
use crate::editing::interruption::{Point, stop};

fn rescue(a: &mut App, path: &Path, choice: &str) -> R<()> {
    dialogs::replies([
        ("compare", choice),
        ("recovery-folder", path.parent().unwrap().to_str().unwrap()),
    ]);
    key(a, N::F7)
}

fn check_undo<'a>(mut b: Book<'a>, mut e: Editor<'a>, count: usize) -> R<()> {
    for _ in 0..count {
        b.story_history(&mut e, false)?;
    }
    assert_eq!(e.draft_words()?, "Hello Hello Hello");
    Ok(())
}
#[test]
fn resize22_rescue_permanent() -> R<()> {
    let cap = capture()?;
    for fault in [Some(BeforeGrowth), Some(AfterGrowth), None] {
        let mut a = narrow(&cap)?;
        let folder = Trial::new()?;
        let path = folder.path();
        saved(a.book.as_mut().unwrap(), &a.editor, &path)?;
        let disk = ok(fs::read(&path))?;
        edit_first(&mut a)?;
        let old = a.editor.binding();
        let words = a.editor.draft_words()?;
        begin(&mut a)?;
        let new = a.editor.binding();
        if let Some(f) = fault {
            arm(Some(f));
            assert!(exit(&mut a, Release).is_err());
            assert!(key(&mut a, N::F5).is_err());
        } else {
            stop(Point::ConfirmBatch, || exit(&mut a, Release));
        }
        let pick = if fault == Some(BeforeGrowth) {
            "Before"
        } else {
            "Resized"
        };
        rescue(&mut a, &path, pick)?;
        assert!(
            !a.book.as_ref().unwrap().recovery_active(),
            "F7 must leave safely"
        );
        assert_eq!(
            a.editor.binding(),
            if pick == "Before" {
                old.clone()
            } else {
                new.clone()
            }
        );
        assert!(a.window_close());
        drop(a);
        for (name, binding, count) in [("Resized.v11", new, 2), ("Before.v11", old.clone(), 1)] {
            let (b, e) = Book::load(&cap, Some(path.with_file_name(name)))?;
            assert_eq!(e.binding(), binding);
            assert_eq!(e.draft_words()?, words);
            assert_eq!(e.state21().3, [count, 0]);
            check_undo(b, e, count)?;
        }
        let (mut b, mut e) = Book::load(&cap, Some(path.with_file_name("Resized.v11")))?;
        b.story_history(&mut e, false)?;
        assert_eq!(e.binding(), old);
        assert_eq!(e.draft_words()?, words);
        b.story_history(&mut e, false)?;
        assert_eq!(e.draft_words()?, "Hello Hello Hello");
        arm(None);
        assert!(disk == ok(fs::read(&path))?);
    }
    Ok(())
}

#[test]
fn resize22_rescue_competitor() -> R<()> {
    let cap = capture()?;
    for change in 0..3 {
        let mut a = narrow(&cap)?;
        let folder = Trial::new()?;
        let path = folder.path();
        edit_first(&mut a)?;
        begin(&mut a)?;
        let b = a.book.as_mut().unwrap();
        match change {
            0 => change_owner(b)?,
            1 => b.work.live.slots.swap(0, 1),
            _ => b.work.doc.stories[b.active].frames[0].rect[0] += 1,
        }
        let newer = b.work.live.clone();
        let rect = b.work.doc.stories[b.active].frames[0].rect;
        assert!(exit(&mut a, Release).is_err());
        rescue(&mut a, &path, "Current")?;
        assert!(!a.editor.cancel_pending());
        drop(a);
        let (mut b, mut e) = Book::load(&cap, Some(path.with_file_name("Current.v11")))?;
        assert!(b.work.live.slots == newer.slots);
        if change != 2 {
            assert!(b.work.live.document == newer.document);
        }
        if change == 2 {
            assert_eq!(b.work.doc.stories[b.active].frames[0].rect, rect);
        }
        assert_eq!(e.draft_words()?, "aHello Hello Hello");
        b.story_history(&mut e, false)?;
        assert_eq!(e.draft_words()?, "Hello Hello Hello");
        for name in ["Before.v11", "Resized.v11"] {
            Book::load(&cap, Some(path.with_file_name(name)))?;
        }
    }
    Ok(())
}

#[test]
fn resize22_rescue_interrupted() -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    edit_first(&mut a)?;
    begin(&mut a)?;
    arm(Some(BeforeGrowth));
    assert!(exit(&mut a, Release).is_err());
    let live = a.book.as_ref().unwrap().work.live.clone();
    let state = a.editor.state21();
    dialogs::replies([("compare", "")]);
    key(&mut a, N::F7)?;
    let dir = Trial::new()?;
    let taken = dir.path().with_file_name("Resized.v11");
    ok(fs::write(&taken, b"Occupied"))?;
    assert!(rescue(&mut a, &dir.path(), "Before").is_err());
    assert_eq!(ok(fs::read(&taken))?, b"Occupied");
    assert!(a.book.as_ref().unwrap().work.live == live);
    assert_eq!(a.editor.state21(), state);
    assert!(!a.window_close());
    let retry = Trial::new()?;
    rescue(&mut a, &retry.path(), "Resized")?;
    assert!(a.window_close());
    arm(None);
    Ok(())
}

#[test]
fn resize22_rescue_recorded_conflict() -> R<()> {
    let cap = capture()?;
    for fault in [AfterGrowth, BeforeGrowth] {
        let mut a = narrow(&cap)?;
        let dir = Trial::new()?;
        edit_first(&mut a)?;
        let old = a.editor.binding();
        begin(&mut a)?;
        let resized = a.editor.binding();
        arm(Some(fault));
        assert!(exit(&mut a, Release).is_err());
        a.editor.revision += 1;
        let b = a.book.as_mut().unwrap();
        let i = b.active;
        b.work.doc.stories[i].frames[0].rect[0] += 1;
        let rect = b.work.doc.stories[i].frames[0].rect;
        assert!(key(&mut a, N::F5).is_err());
        rescue(&mut a, &dir.path(), "Current")?;
        let b = a.book.as_mut().unwrap();
        assert_eq!(b.work.doc.stories[b.active].frames[0].rect, rect);
        b.story_history(&mut a.editor, false)?;
        assert_eq!(a.editor.binding(), old);
        if fault == AfterGrowth {
            assert_eq!(a.editor.draft_words()?, "aHello Hello Hello");
            b.story_history(&mut a.editor, false)?;
        }
        assert_eq!(a.editor.draft_words()?, "Hello Hello Hello");
        let (mut b, mut e) = Book::load(&cap, Some(dir.path().with_file_name("Resized.v11")))?;
        assert_eq!(e.binding(), resized);
        assert_ne!(b.work.doc.stories[b.active].frames[0].rect, rect);
        b.story_history(&mut e, false)?;
        assert_eq!(e.draft_words()?, "aHello Hello Hello");
        arm(None);
    }
    Ok(())
}
