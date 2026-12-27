//! J11. No settlement, file prompts or writes while the editor owns a draft.
use super::super::journal_retry::Trial;
use super::*;
use crate::book::workspace::Do;

fn refuse<T>(result: R<T>, reason: &str) {
    assert!(
        result.is_err_and(|message| message.contains(reason)),
        "Expected refusal for {reason}"
    );
}

fn blocked(a: &mut App, path: &Path, reason: &str) -> R<()> {
    let b = a.book.as_ref().unwrap();
    let doc = b.work.live.document.clone();
    let pages = b.work.doc.pages.clone();
    let saved = (
        b.disk.hash,
        b.changes.dirty,
        b.changes.history_dirty,
        b.disk.path.clone(),
    );
    let original = ok(fs::read(path))?;
    let backup = path.with_extension("v11.bak");
    let mirror = ok(backup.try_exists())?
        .then(|| fs::read(&backup))
        .transpose()
        .map_err(|e| e.to_string())?;
    let destination = path.with_file_name("another.v11");
    dialogs::without_prompts(|| {
        let b = a.book.as_mut().unwrap();
        refuse(b.write(&a.editor, path), reason);
        refuse(b.write_mode(&a.editor, &destination, true), reason);
        refuse(b.close(&a.editor), reason);
        refuse(b.save(&a.editor, false), reason);
        refuse(b.save(&a.editor, true), reason);
        refuse(b.finish_backup(&a.editor), reason);
        refuse(a.execute(Do::Save), reason);
        refuse(a.execute(Do::SaveAs), reason);
        refuse(a.execute(Do::Open), reason);
        refuse(shortcut(a, "s"), reason);
        refuse(shortcut(a, "o"), reason);
        a.mods = ModifiersState::CONTROL | ModifiersState::SHIFT;
        refuse(type_in(a, "S"), reason);
        a.mods = ModifiersState::empty();
    });
    let b = a.book.as_ref().unwrap();
    assert!(b.work.live.document == doc && b.work.doc.pages == pages);
    assert_eq!(
        saved,
        (
            b.disk.hash,
            b.changes.dirty,
            b.changes.history_dirty,
            b.disk.path.clone()
        )
    );
    assert!(ok(fs::read(path))? == original);
    match mirror {
        Some(bytes) => assert!(ok(fs::read(backup))? == bytes),
        None => assert!(!ok(backup.try_exists())?),
    }
    assert!(!destination.exists());
    Ok(())
}

#[test]
fn save_never_accepts_a_docket_entry() -> R<()> {
    for input in ["510", "-"] {
        let cap = capture()?;
        let dir = Trial::new()?;
        let mut a = issue(&cap)?;
        start(&mut a)?;
        let path = dir.path();
        a.book.as_mut().unwrap().write(&a.editor, &path)?;
        row(&mut a, 2, 120)?;
        type_in(&mut a, input)?;
        blocked(&mut a, &path, "Docket")?;
        assert!(a.book.as_ref().unwrap().pending_docket());
        if input == "510" {
            key(&mut a, N::Enter)?;
            assert_eq!(page_art(&a).rect[2], 510);
        } else {
            assert!(key(&mut a, N::Enter).is_err());
            key(&mut a, N::Escape)?;
            assert_eq!(page_art(&a).rect[2], 552);
        }
        shortcut(&mut a, "s")?;
        assert!(!a.book.as_ref().unwrap().changes.dirty);
    }
    Ok(())
}

#[test]
fn file_commands_wait_for_line_spacing_release() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let mut a = issue(&cap)?;
    a.book.as_mut().unwrap().write(&a.editor, &path)?;
    context_at(&mut a, 159, 552)?;
    menu_click(&mut a, "Line gap and height")?;
    let (x, y, _) = a.editor.divider(a.view, 0)?;
    move_pointer(&mut a, (x, y))?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (x, y + 6))?;
    assert!(a.editor.tools.adjusting());
    blocked(&mut a, &path, "drag")?;
    assert!(a.editor.tools.adjusting());
    hold(&mut a, false)?;
    assert!(!a.editor.tools.adjusting());
    shortcut(&mut a, "s")?;
    assert!(a.book.as_ref().unwrap().disk.last_bytes > 0);
    Ok(())
}

#[test]
fn file_commands_wait_for_rotation_dialog() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let mut a = issue(&cap)?;
    a.book.as_mut().unwrap().write(&a.editor, &path)?;
    a.enter_select();
    pick(&mut a, 230, 300, false)?;
    context_at(&mut a, 170, 300)?;
    menu_click(&mut a, "Rotate...")?;
    assert!(a.book.as_ref().unwrap().pending_rotation());
    dialogs::without_prompts(|| refuse(a.book.as_mut().unwrap().close(&a.editor), "rotation"));
    blocked(&mut a, &path, "rotation")?;
    assert!(a.book.as_ref().unwrap().pending_rotation());
    a.input(Event::Focused(false))?;
    assert!(!a.book.as_ref().unwrap().field_active());
    assert_eq!(art_angle(&a), 0);
    shortcut(&mut a, "s")?;
    Ok(())
}

#[cfg(feature = "journal-tests")]
mod interrupted {
    use super::*;
    use magazine::trials::{Fault, during};

    fn interrupt(a: &mut App, path: &Path) -> R<()> {
        let b = a.book.as_mut().unwrap();
        b.write(&a.editor, path)?;
        b.work
            .optional
            .insert("optional/pending".into(), vec![4, 2]);
        assert!(during(Fault::Created, || b.save(&a.editor, false)).is_err());
        assert!(b.disk.storage.incomplete());
        assert!(ok(fs::read(path.with_extension("v11.bak")))?.is_empty());
        Ok(())
    }

    fn complete(a: &mut App, path: &Path) -> R<()> {
        let original = ok(fs::read(path))?;
        let b = a.book.as_mut().unwrap();
        assert!(b.disk.storage.incomplete());
        dialogs::replies([("finish", "Yes")]);
        save_dialog(b, &a.editor, false, &mut a.bar)?;
        assert!(a.bar.report.contains("Backup finished") && b.disk.storage.pending());
        assert!(ok(fs::read(path))? == original);
        assert!(ok(fs::read(path.with_extension("v11.bak")))? == original);
        assert!(b.save(&a.editor, false)? && !b.disk.storage.pending());
        let bytes = ok(fs::read(path))?;
        assert!(bytes.starts_with(&original) && bytes.len() > original.len());
        assert!(
            ok(magazine::read(&bytes))?
                == (b.work.live.document.clone(), b.magazine_parts(&a.editor)?)
        );
        assert!(b.save(&a.editor, false)? && b.disk.last_bytes == 0);
        Ok(())
    }

    #[test]
    fn interrupted_save_preserves_entry_until_apply_or_escape() -> R<()> {
        for end in [N::Enter, N::Escape] {
            let cap = capture()?;
            let dir = Trial::new()?;
            let path = dir.path();
            let mut a = issue(&cap)?;
            start(&mut a)?;
            interrupt(&mut a, &path)?;
            row(&mut a, 2, 120)?;
            type_in(&mut a, "510")?;
            dialogs::without_prompts(|| refuse(shortcut(&mut a, "s"), "Docket"));
            blocked(&mut a, &path, "Docket")?;
            assert!(a.book.as_ref().unwrap().pending_docket());
            key(&mut a, end)?;
            assert_eq!(
                page_art(&a).rect[2],
                if end == N::Enter { 510 } else { 552 }
            );
            complete(&mut a, &path)?;
        }
        Ok(())
    }

    #[test]
    fn direct_completion_checks_the_editor() -> R<()> {
        let cap = capture()?;
        let dir = Trial::new()?;
        let mut a = issue(&cap)?;
        let path = dir.path();
        start(&mut a)?;
        interrupt(&mut a, &path)?;
        row(&mut a, 2, 120)?;
        type_in(&mut a, "-")?;
        let b = a.book.as_mut().unwrap();
        refuse(b.finish_backup(&a.editor), "Docket");
        assert!(b.disk.storage.incomplete() && b.pending_docket());
        assert!(ok(fs::read(path.with_extension("v11.bak")))?.is_empty());
        key(&mut a, N::Escape)?;
        complete(&mut a, &path)
    }

    #[test]
    fn no_backup_completion_during_object_drag() -> R<()> {
        let cap = capture()?;
        let dir = Trial::new()?;
        let mut a = issue(&cap)?;
        let path = dir.path();
        start(&mut a)?;
        interrupt(&mut a, &path)?;
        drag(&mut a)?;
        assert!(a.book.as_ref().unwrap().transform.drag.is_some());
        blocked(&mut a, &path, "drag")?;
        assert!(a.book.as_ref().unwrap().transform.drag.is_some());
        hold(&mut a, false)?;
        complete(&mut a, &path)
    }

    #[test]
    fn no_backup_completion_during_artwork_gesture() -> R<()> {
        let cap = capture()?;
        let dir = Trial::new()?;
        let mut a = issue(&cap)?;
        let path = dir.path();
        interrupt(&mut a, &path)?;
        let b = a.book.as_mut().unwrap();
        b.select_art(Some(1));
        let pos = a.view.screen(230, 300);
        assert!(b.on_page(&mut a.editor, a.view, (pos, (230, 300)))?);
        assert!(b.gesture.is_some());
        blocked(&mut a, &path, "drag")?;
        assert!(a.book.as_ref().unwrap().gesture.is_some());
        Ok(())
    }

    #[test]
    fn no_backup_completion_during_frame_resize() -> R<()> {
        let cap = capture()?;
        let dir = Trial::new()?;
        let mut a = issue(&cap)?;
        let path = dir.path();
        interrupt(&mut a, &path)?;
        a.view = View {
            size: (1280, 880),
            offset: (320, 20),
            scale: 100,
            paper_size: (640, 840),
        };
        let y = 668;
        move_pointer(&mut a, (914, y))?;
        hold(&mut a, true)?;
        move_pointer(&mut a, (860, y))?;
        assert!(a.editor.active_frame().is_some());
        blocked(&mut a, &path, "drag")?;
        assert!(a.editor.active_frame().is_some());
        hold(&mut a, false)?;
        complete(&mut a, &path)
    }

    #[test]
    fn declining_completion_explains_what_is_still_pending() -> R<()> {
        let cap = capture()?;
        let dir = Trial::new()?;
        let mut a = issue(&cap)?;
        let path = dir.path();
        interrupt(&mut a, &path)?;
        let before = ok(fs::read(&path))?;
        dialogs::replies([("finish", "No")]);
        a.execute(Do::Save)?;
        assert!(a.bar.report.contains("incomplete") && a.bar.report.contains("Save As"));
        let b = a.book.as_mut().unwrap();
        assert!(b.disk.storage.incomplete());
        dialogs::replies([("close", "Yes"), ("finish", "No"), ("incomplete", "OK")]);
        assert!(!b.close(&a.editor)?);
        assert!(
            ok(fs::read(&path))? == before
                && ok(fs::read(path.with_extension("v11.bak")))?.is_empty()
        );
        complete(&mut a, &path)
    }
}
