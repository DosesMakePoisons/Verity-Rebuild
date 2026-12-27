//! Interrupted journal writes after a successful retry or retained-frame return.
use super::*;
use magazine::trials::{Fault as Write, sequence, writes};

fn attempt(f: Fault, point: Write, defer: bool) -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    let file = Trial::new()?;
    let path = file.path();
    let b = a.book.as_mut().unwrap();
    let i = b.active;
    saved(b, &a.editor, &path)?;
    let base = ok(fs::read(&path))?;
    edit_first(&mut a)?;
    begin(&mut a)?;
    arm(Some(f));
    let accepted = f != Adopt;
    assert!(a.finish_layout(accepted).is_err());
    if accepted {
        arm(None);
        key(&mut a, N::F5)?;
    } else {
        key(&mut a, N::F6)?;
        arm(None);
    }
    let b = a.book.as_mut().unwrap();
    let binding = a.editor.binding();
    let parts = b.magazine_parts(&a.editor)?;
    let doc = b.work.live.document.clone();
    let reference = path.with_file_name("control.v11");
    ok(fs::write(&reference, &base))?;
    let mut writer = ok(RecordSession::open_magazine(&reference, fingerprint(&base)))?;
    ok(writer.replace_magazine_parts(&doc, parts.clone()))?;
    let expected = ok(fs::read(&reference))?;
    let answer = sequence(point, defer.then_some(Write::Inspect), || {
        b.save(&a.editor, false)
    });
    println!("Resize {f:?} write {point:?} deferred={defer} {answer:?}");
    if point == Write::Read && !defer {
        assert!(answer? && !b.changes.dirty);
    } else {
        assert!(answer.is_err() && b.changes.dirty && b.changes.history_dirty);
    }
    let primary = ok(fs::read(&path))?;
    let backup = path.with_extension("v11.bak");
    assert!(expected.starts_with(&primary));
    assert!(base.starts_with(&ok(fs::read(&backup))?));
    let dest = finish(&mut a, &path, point, &primary)?;
    assert!(ok(fs::read(&backup))? == base);
    let bytes = ok(fs::read(&dest))?;
    assert!(path != dest || bytes == expected);
    assert!(ok(magazine::read(&bytes))? == (doc, parts));
    let (mut b, mut e) = Book::load(&cap, Some(dest))?;
    b.focus(&mut e, 0, i)?;
    assert_eq!(binding, e.binding());
    b.story_history(&mut e, false)?;
    assert_eq!(e.binding().1.len(), 2);
    assert_eq!(
        e.draft_words()?,
        if accepted {
            "aHello Hello Hello"
        } else {
            "Hello Hello Hello"
        }
    );
    Ok(())
}
fn finish(a: &mut App, path: &Path, point: Write, primary: &[u8]) -> R<PathBuf> {
    let b = a.book.as_mut().unwrap();
    let after = writes();
    match point {
        Write::MirrorPartial => {
            dialogs::replies([("finish", "Yes")]);
            assert!(!b.save(&a.editor, false)? && b.changes.dirty && writes()[0] == after[0]);
        }
        Write::Before => {}
        Write::Read => {
            assert!(b.save(&a.editor, false)?);
            assert_eq!(writes(), after);
            return Ok(path.to_path_buf());
        }
        Write::Partial | Write::Sync => {
            assert!(
                b.save(&a.editor, false).is_err() && b.changes.dirty && b.changes.history_dirty
            );
            assert_eq!(writes(), after);
            let dest = path.with_file_name("recovered.v11");
            dialogs::replies([("rescue", "Yes"), ("save", dest.to_str().unwrap())]);
            assert!(b.save(&a.editor, true)?);
            assert!(ok(fs::read(path))? == primary);
            return Ok(dest);
        }
        _ => unreachable!(),
    }
    assert!(b.save(&a.editor, false)?);
    Ok(path.to_path_buf())
}
fn matrix(f: Fault) -> R<()> {
    for point in [
        Write::Before,
        Write::Read,
        Write::Partial,
        Write::Sync,
        Write::MirrorPartial,
    ] {
        attempt(f, point, false)?;
        if matches!(point, Write::Before | Write::Read) {
            attempt(f, point, true)?;
        }
    }
    Ok(())
}
#[test]
fn resize22_write_before() -> R<()> {
    matrix(BeforeGrowth)
}
#[test]
fn resize22_write_after() -> R<()> {
    matrix(AfterGrowth)
}
#[test]
fn resize22_write_return() -> R<()> {
    matrix(Adopt)
}
