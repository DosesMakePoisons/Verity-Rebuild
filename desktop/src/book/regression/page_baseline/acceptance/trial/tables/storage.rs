//! R4.08. Compare the complete saved generation with one uninterrupted append.
use super::*;
use magazine::trials::{Fault, sequence, writes};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Apply,
    Undo,
    Redo,
    SamePages,
}

fn change(a: &mut App, path: &Path, stage: Stage) -> R<String> {
    joint::blank(a, path)?;
    let group = uid();
    install(a, &group)?;
    if stage == Stage::Apply {
        return Ok(group);
    }
    save(a, path)?;
    reopen(a, path)?;
    a.enter_select();
    if stage == Stage::SamePages {
        a.visit(8)?;
        a.enter_select();
        a.book.as_mut().unwrap().select_art(Some(0));
        edit(a, &group, 86)?;
    }
    shortcut(a, "z")?;
    if stage == Stage::Redo {
        save(a, path)?;
        reopen(a, path)?;
        joint::cancel_then_redo(a)?;
    }
    let b = a.book.as_ref().unwrap();
    if stage == Stage::SamePages {
        assert!(b.work.doc.pages == b.changes.saved_pages && b.work.art.available(true));
    }
    assert!(b.changes.dirty && b.changes.history_dirty);
    Ok(group)
}

fn attempt(stage: Stage, point: Fault, defer: bool) -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let backup = path.with_extension("v11.bak");
    let mut a = issue(&cap)?;
    let group = change(&mut a, &path, stage)?;
    let base = ok(fs::read(&path))?;
    let b = a.book.as_mut().unwrap();
    let prior = Before::read(b, &a.editor)?;
    let parts = b.magazine_parts(&a.editor)?;
    let reference = path.with_file_name("control.v11");
    ok(fs::write(&reference, &base))?;
    let mut writer = ok(RecordSession::open_magazine(&reference, fingerprint(&base)))?;
    ok(writer.replace_magazine_parts(&prior.doc, parts.clone()))?;
    let expected = ok(fs::read(&reference))?;
    let initial = writes();
    let result = sequence(point, defer.then_some(Fault::Inspect), || {
        b.save(&a.editor, false)
    });
    let after = writes();
    let primary = ok(fs::read(&path))?;
    let mirror = ok(fs::read(&backup))?;
    println!("{stage:?} {point:?} deferred={defer} writes {initial:?} -> {after:?} {result:?}");
    assert!(expected.starts_with(&primary) && base.starts_with(&mirror));
    assert!(b.magazine_parts(&a.editor)? == parts);
    assert_eq!(b.selected_id(), prior.focus.3);
    if point == Fault::Read && !defer {
        assert!(result? && !b.changes.dirty && !b.changes.history_dirty);
    } else {
        assert!(result.is_err() && b.changes.dirty && b.changes.history_dirty);
        prior.check(b, &a.editor)?;
    }
    if defer {
        assert!(b.disk.storage.pending())
    }
    let dest = retry(&mut a, &path, point, (&base, &expected, &primary, &mirror))?;
    let b = a.book.as_mut().unwrap();
    joint::check(b, &prior)?;
    assert_eq!(b.selected_id(), prior.focus.3);
    assert!(!b.changes.dirty && !b.changes.history_dirty);
    assert!(ok(fs::read(&backup))? == base);
    let bytes = ok(fs::read(&dest))?;
    assert!(dest != path || bytes == expected);
    assert!(ok(magazine::read(&bytes))? == (prior.doc.clone(), parts));
    reopen(&mut a, &dest)?;
    verify(&mut a, &group, stage, &prior)
}

fn retry(
    a: &mut App,
    path: &Path,
    point: Fault,
    (base, expected, primary, mirror): (&[u8], &[u8], &[u8], &[u8]),
) -> R<PathBuf> {
    let b = a.book.as_mut().unwrap();
    let after = writes();
    match point {
        Fault::MirrorPartial => {
            assert!(primary == base && mirror.len() < base.len());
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
            assert!(
                b.save(&a.editor, false).is_err() && b.changes.dirty && b.changes.history_dirty
            );
            assert_eq!(writes(), after);
            let dest = path.with_file_name("rescued.v11");
            dialogs::replies([("rescue", "Yes"), ("save", dest.to_str().unwrap())]);
            assert!(b.save(&a.editor, true)?);
            assert!(ok(fs::read(path))? == primary);
            return Ok(dest);
        }
        _ => unreachable!(),
    }
    Ok(path.to_path_buf())
}

fn verify(a: &mut App, group: &str, stage: Stage, prior: &Before) -> R<()> {
    let b = a.book.as_ref().unwrap();
    joint::check(b, prior)?;
    assert_eq!(
        b.work.insert_parts(group).len(),
        if stage == Stage::Undo { 0 } else { 3 }
    );
    let redo = matches!(stage, Stage::Undo | Stage::SamePages);
    a.enter_select();
    shortcut(a, if redo { "y" } else { "z" })?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.insert_parts(group).len(), if redo { 3 } else { 0 });
    assert_eq!(b.page, 8);
    assert!(a.transforming());
    if stage == Stage::SamePages {
        read_table(a, group, 86)?;
    }
    shortcut(a, if redo { "z" } else { "y" })?;
    joint::check(a.book.as_ref().unwrap(), prior)
}

fn matrix(stage: Stage) -> R<()> {
    for point in [
        Fault::MirrorPartial,
        Fault::Before,
        Fault::Read,
        Fault::Partial,
        Fault::Sync,
    ] {
        attempt(stage, point, false)?;
    }
    for point in [Fault::Before, Fault::Read] {
        attempt(stage, point, true)?;
    }
    Ok(())
}
#[test]
fn table20_save_apply() -> R<()> {
    matrix(Stage::Apply)
}
#[test]
fn table20_save_undo() -> R<()> {
    matrix(Stage::Undo)
}
#[test]
fn table20_save_redo() -> R<()> {
    matrix(Stage::Redo)
}
#[test]
fn table20_save_same_pages_changed_redo() -> R<()> {
    matrix(Stage::SamePages)
}
