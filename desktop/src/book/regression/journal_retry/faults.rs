//! One injected interruption per real Save, compared with a fresh writer.
use super::*;
use magazine::trials::{Fault, during};

fn attempt(fault: Fault, warm: bool) -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let sibling = path.with_extension("v11.bak");
    let mut app = issue(&cap)?;
    let b = app.book.as_mut().unwrap();
    b.write(&app.editor, &path)?;
    if warm {
        type_in(&mut app, "first")?;
        app.book.as_mut().unwrap().write(&app.editor, &path)?;
    }
    let before = ok(fs::read(&path))?;
    type_in(&mut app, "second")?;
    let b = app.book.as_mut().unwrap();
    let first = during(fault, || save_dialog(b, &app.editor, false, &mut app.bar));
    let doc = b.work.live.document.clone();
    let parts = b.magazine_parts(&app.editor)?;
    let reference = dir.0.join("reference.v11");
    ok(fs::write(&reference, &before))?;
    let mut control = ok(RecordSession::open_magazine(
        &reference,
        fingerprint(&before),
    ))?;
    ok(control.replace_magazine_parts(&doc, parts.clone()))?;
    let expected = ok(fs::read(&reference))?;
    let primary = ok(fs::read(&path))?;
    let mirror = ok(fs::read(&sibling))?;
    println!(
        "{fault:?} warm={warm} primary +{} mirror {}/{} first={first:?}",
        primary.len() - before.len(),
        mirror.len(),
        before.len()
    );
    assert!(expected.starts_with(&primary) && before.starts_with(&mirror));
    match fault {
        Fault::Read | Fault::Length => {
            first?;
            assert!(primary == expected && mirror == before && !b.changes.dirty);
            assert!(app.bar.report.contains("checked"));
        }
        Fault::Before | Fault::Name | Fault::MirrorRead => {
            assert!(first.is_err() && b.changes.dirty && primary == before && mirror == before);
            assert!(b.disk.writer.is_none());
            save_dialog(b, &app.editor, false, &mut app.bar)?;
        }
        Fault::Created | Fault::MirrorPartial => {
            assert!(first.is_err() && primary == before && mirror.len() < before.len());
            dialogs::replies([("finish", "No")]);
            assert!(!b.save(&app.editor, false)?);
            assert!(ok(fs::read(&sibling))? == mirror);
            dialogs::replies([("finish", "Yes")]);
            assert!(!b.save(&app.editor, false)?);
            assert!(
                b.changes.dirty
                    && ok(fs::read(&path))? == before
                    && ok(fs::read(&sibling))? == before
            );
            assert!(b.save(&app.editor, false)?);
        }
        Fault::MirrorSync | Fault::First | Fault::Partial | Fault::Sync => {
            assert!(first.is_err() && b.changes.dirty && b.changes.history_dirty);
            for _ in 0..2 {
                assert!(b.save(&app.editor, false).is_err());
            }
            let rescue = dir.0.join("safe.v11");
            dialogs::replies([("rescue", "Yes"), ("save", rescue.to_str().unwrap())]);
            assert!(b.save(&app.editor, true)?);
            assert!(ok(magazine::read(&ok(fs::read(rescue))?))? == (doc, parts));
            assert!(ok(fs::read(path))? == primary && ok(fs::read(sibling))? == mirror);
            return Ok(());
        }
        Fault::Inspect => unreachable!(),
    }
    save_dialog(b, &app.editor, false, &mut app.bar)?;
    assert!(b.disk.last_bytes == 0 && !b.changes.dirty && !b.changes.history_dirty);
    assert!(ok(fs::read(path))? == expected && ok(fs::read(sibling))? == before);
    Ok(())
}
macro_rules! cases {
    ($($name:ident:$point:ident),*) => {$(
        #[test]
        fn $name()->R<()> {
            attempt(Fault::$point,false)?;
            if Fault::$point!=Fault::Created {attempt(Fault::$point,true)?;}
            Ok(())
        }
    )*};
}
cases!(empty:Created, seed:MirrorPartial, mirror_sync:MirrorSync, mirror_read:MirrorRead,
    name:Name, before:Before, first:First, partial:Partial, sync:Sync, read:Read, length:Length);

#[test]
fn earlier_save_is_checked_before_saving_newer_work() -> R<()> {
    for fault in [Fault::Read, Fault::Before] {
        let dir = Trial::new()?;
        let cap = capture()?;
        let path = dir.path();
        let mut app = issue(&cap)?;
        app.book.as_mut().unwrap().write(&app.editor, &path)?;
        type_in(&mut app, "corrected")?;
        let b = app.book.as_mut().unwrap();
        let first =
            magazine::trials::sequence(fault, Some(Fault::Inspect), || b.save(&app.editor, false));
        assert!(
            first.is_err()
                && b.changes.dirty
                && b.disk.storage.pending()
                && b.disk.writer.is_none()
        );
        let earlier = ok(fs::read(&path))?;
        type_in(&mut app, " and revised")?;
        let b = app.book.as_mut().unwrap();
        b.work
            .optional
            .insert("optional/late".into(), vec![1, 2, 3]);
        assert!(b.save(&app.editor, false)?);
        let latest = ok(fs::read(&path))?;
        assert!(latest.starts_with(&earlier) && latest.len() > earlier.len());
        assert!(ok(fs::read(path.with_extension("v11.bak")))? == earlier);
        assert!(
            ok(magazine::read(&latest))?
                == (b.work.live.document.clone(), b.magazine_parts(&app.editor)?)
        );
        assert!(b.save(&app.editor, false)? && b.disk.last_bytes == 0);
    }
    Ok(())
}

#[test]
fn optional_only_failure_survives_publish_and_close() -> R<()> {
    let dir = Trial::new()?;
    let cap = capture()?;
    let (mut b, e) = Book::load(&cap, None)?;
    b.write(&e, &dir.path())?;
    b.work.optional.insert("optional/only".into(), vec![4, 2]);
    assert!(during(Fault::Name, || b.save(&e, false)).is_err());
    b.publish(&e)?;
    assert_eq!(b.save_status(&e).label(), "Check save");
    dialogs::replies([("close", "Cancel")]);
    assert!(!b.close(&e)?);
    dialogs::replies([("close", "Yes"), ("checked", "OK")]);
    assert!(during(Fault::Read, || b.close(&e))?);
    assert_eq!(
        ok(magazine::read(&ok(fs::read(dir.path()))?))?.1["optional/only"],
        [4, 2]
    );
    Ok(())
}

#[test]
fn finish_refuses_a_changed_prefix_or_a_failed_flush() -> R<()> {
    for alter in [true, false] {
        let cap = capture()?;
        let dir = Trial::new()?;
        let path = dir.path();
        let backup = path.with_extension("v11.bak");
        let mut app = issue(&cap)?;
        app.book.as_mut().unwrap().write(&app.editor, &path)?;
        let base = ok(fs::read(&path))?;
        type_in(&mut app, "revision")?;
        let b = app.book.as_mut().unwrap();
        assert!(during(Fault::MirrorPartial, || b.save(&app.editor, false)).is_err());
        assert!(fs::remove_file(&backup).is_err());
        if alter {
            ok(fs::write(&backup, &base[..12]))?;
        }
        dialogs::replies([("finish", "Yes")]);
        assert!(during(Fault::MirrorSync, || b.save(&app.editor, false)).is_err());
        assert!(b.save(&app.editor, false).is_err());
        let expected = if alter { &base[..12] } else { &base };
        assert!(ok(fs::read(&backup))? == expected && ok(fs::read(path))? == base);
    }
    Ok(())
}

#[test]
fn cancellation_and_failed_open_keep_the_live_redo() -> R<()> {
    let dir = Trial::new()?;
    let path = dir.path();
    let cap = capture()?;
    let mut app = issue(&cap)?;
    let b = app.book.as_mut().unwrap();
    b.write(&app.editor, &path)?;
    let saved = ok(fs::read(&path))?;
    let story = b.active;
    type_in(&mut app, "undo this")?;
    let b = app.book.as_mut().unwrap();
    assert!(during(Fault::Before, || b.save(&app.editor, false)).is_err());
    let redo = b.work.live.document.clone();
    app.editor.history(false)?;
    b.publish(&app.editor)?;
    assert!(b.changes.history_dirty && b.work.live.document != redo);
    let expected = b.magazine_parts(&app.editor)?;
    dialogs::replies([("close", "Yes")]);
    assert!(
        during(Fault::Before, || open_dialog(
            b,
            &mut app.editor,
            (&mut app.view, &app.docks)
        ))
        .is_err()
    );
    let missing = dir.0.join("missing.v11");
    dialogs::replies([("close", "No"), ("open", missing.to_str().unwrap())]);
    assert!(open_dialog(b, &mut app.editor, (&mut app.view, &app.docks)).is_err());
    assert!(b.disk.storage.pending() && b.changes.dirty && ok(fs::read(&path))? == saved);
    assert!(b.save(&app.editor, false)?);
    assert!(ok(magazine::read(&ok(fs::read(&path))?))?.1 == expected);
    drop(app);
    let (mut book, mut editor) = Book::load(&cap, Some(path))?;
    book.focus(&mut editor, 2, story)?;
    editor.history(true)?;
    book.publish(&editor)?;
    assert_eq!(book.work.live.document, redo);
    Ok(())
}

#[test]
fn no_completion_without_creation_evidence_in_this_opening() -> R<()> {
    let dir = Trial::new()?;
    let path = dir.path();
    let cap = capture()?;
    let mut app = issue(&cap)?;
    app.book.as_mut().unwrap().write(&app.editor, &path)?;
    let before = ok(fs::read(&path))?;
    type_in(&mut app, "not saved")?;
    let b = app.book.as_mut().unwrap();
    assert!(during(Fault::Created, || b.save(&app.editor, false)).is_err());
    assert!(b.disk.storage.incomplete());
    drop(app);
    let (mut reopened, e) = Book::load(&cap, Some(path.clone()))?;
    reopened
        .work
        .optional
        .insert("optional/new".into(), vec![2]);
    assert!(reopened.save(&e, false).is_err());
    assert!(!reopened.disk.storage.incomplete());
    assert!(
        ok(fs::read(&path))? == before && ok(fs::read(path.with_extension("v11.bak")))?.is_empty()
    );
    Ok(())
}
