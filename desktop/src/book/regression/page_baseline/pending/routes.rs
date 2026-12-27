//! Retry and refusal through editor events, dialogs and file commands.
use super::*;

#[test]
fn a05_final_composed_text_never_changes_the_failed_draft() -> R<()> {
    use winit::event::Ime;
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    a.input(Event::Ime(Ime::Preedit("pré".into(), None)))?;
    let _ = a.input(Event::Ime(Ime::Commit("présent".into())));
    assert!(bytes(&mut a)? == text);
    let message = a.book.as_ref().unwrap().pending_message().unwrap();
    assert!(message.contains("présent") && message.contains("Ctrl+C"));
    assert!(retry(&mut a).is_err());
    let b = a.book.as_mut().unwrap();
    assert!(b.copy_pending(|_| Err("Clipboard busy".into())).is_err());
    assert!(b.pending_message().unwrap().contains("présent"));
    b.copy_pending(|s| {
        assert_eq!(s, "présent");
        Ok(())
    })?;
    retry(&mut a)?;
    assert!(bytes(&mut a)? == text);
    Ok(())
}

#[test]
fn a05_retrieval_is_available_before_retry() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    let b = a.book.as_ref().unwrap();
    assert!(b.pending_message().unwrap().contains("Ctrl+C"));
    let expected = current(&mut a)?
        .paragraphs
        .into_iter()
        .map(|p| p.text)
        .collect::<Vec<_>>()
        .join("\r\n");
    a.book.as_mut().unwrap().copy_pending(|s| {
        assert_eq!(s, expected);
        Ok(())
    })?;
    assert_eq!(status(&a), "Edit pending");
    assert!(bytes(&mut a)? == text);
    Ok(())
}

#[test]
fn a05_failed_draft_survives_intervening_typing_undo_and_navigation() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let active = a.book.as_ref().unwrap().active;
    let position = a.editor.cursor_source();
    let rev = a.editor.revision;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    assert!(type_in(&mut a, "x").is_err());
    assert!(
        bytes(&mut a)? == text,
        "A new keystroke changed a failed draft"
    );
    assert!(shortcut(&mut a, "z").is_err());
    assert!(shortcut(&mut a, "y").is_err());
    assert!(a.visit(1).is_err());
    assert_eq!(a.book.as_ref().unwrap().active, active);
    assert_eq!(a.editor.cursor_source(), position);
    assert_eq!(a.editor.revision, rev);
    retry(&mut a)?;
    assert_eq!(status(&a), "Unsaved changes");
    assert!(bytes(&mut a)? == text);
    Ok(())
}

#[test]
fn a05_failed_input_is_not_a_manual_page_candidate() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    let prior = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    let count = a.book.as_ref().unwrap().work.doc.stories.len();
    assert!(a.execute(Do::AddText).is_err());
    assert_eq!(a.book.as_ref().unwrap().work.doc.stories.len(), count);
    assert!(bytes(&mut a)? == prior);
    retry(&mut a)?;
    Ok(())
}

#[test]
fn a05_incidental_event_does_not_retry_a_failed_edit() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    let accepted = a.book.as_ref().unwrap().work.live.document.clone();
    paragraph(&mut a)?;
    let draft = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    a.input(Event::Focused(true))?;
    assert_eq!(a.book.as_ref().unwrap().work.live.document, accepted);
    assert!(bytes(&mut a)? == draft);
    assert_eq!(status(&a), "Edit pending");
    Ok(())
}

#[test]
fn a06_first_sync_before_save_as_chooser() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::SaveAs));
    assert_eq!(status(&a), "Edit pending");
    Ok(())
}

#[test]
fn a06_known_failure_blocks_file_actions_even_after_mapping_returns() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let disk = ok(fs::read(&path))?;
    let target = path.with_file_name("another.v11");
    let accepted = a.book.as_ref().unwrap().work.live.document.clone();
    paragraph(&mut a)?;
    let draft = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    without_storage(|| {
        let b = a.book.as_mut().unwrap();
        assert!(
            b.save(&a.editor, false).is_err(),
            "Save implicitly accepted a failed draft"
        );
        assert!(b.save(&a.editor, true).is_err());
        assert!(b.write(&a.editor, &path).is_err());
        assert!(b.write_mode(&a.editor, &target, true).is_err());
        assert!(b.close(&a.editor).is_err());
        assert!(
            b.finish_backup(&a.editor)
                .unwrap_err()
                .contains("Retry edit")
        );
        for cmd in [Do::Save, Do::SaveAs, Do::Open] {
            assert!(a.execute(cmd).is_err());
        }
        assert!(shortcut(&mut a, "s").is_err());
        assert!(shortcut(&mut a, "o").is_err());
    });
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.live.document, accepted);
    assert_eq!(b.disk.path.as_ref(), Some(&path));
    assert_eq!(status(&a), "Edit pending");
    assert!(bytes(&mut a)? == draft);
    assert!(!target.exists() && !path.with_extension("v11.bak").exists());
    assert!(ok(fs::read(&path))? == disk);
    Ok(())
}

#[test]
fn a05_changed_host_refuses_retry_without_redirecting_input() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    let doc = a.book.as_ref().unwrap().work.live.document.clone();
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    a.book.as_mut().unwrap().work.live.slots.swap(2, 3);
    let result = retry(&mut a);
    let b = a.book.as_mut().unwrap();
    b.work.live.slots.swap(2, 3);
    assert!(result.is_err());
    assert!(b.work.live.document == doc);
    assert!(bytes(&mut a)? == text);
    retry(&mut a)?;
    assert_eq!(status(&a), "Unsaved changes");
    Ok(())
}

#[test]
fn a06_close_and_open_do_not_consume_failed_input() -> R<()> {
    for opening in [false, true] {
        let cap = capture()?;
        let trial = Trial::new()?;
        let mut a = issue(&cap)?;
        save(&mut a, &trial.path())?;
        paragraph(&mut a)?;
        let draft = bytes(&mut a)?;
        let action: fn(&mut App) -> R<()> = if opening {
            |a| a.execute(Do::Open)
        } else {
            |a| a.book.as_mut().unwrap().close(&a.editor).map(drop)
        };
        interrupt(&mut a, action);
        assert!(bytes(&mut a)? == draft);
        assert_eq!(status(&a), "Edit pending");
    }
    Ok(())
}

#[cfg(feature = "journal-tests")]
#[test]
fn a07_incomplete_backup_and_failed_input_stay_separate() -> R<()> {
    use magazine::trials::{Fault, during};
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let original = ok(fs::read(&path))?;
    let backup = path.with_extension("v11.bak");
    let b = a.book.as_mut().unwrap();
    b.work.optional.insert("optional/trial".into(), vec![1, 2]);
    assert!(during(Fault::Created, || b.save(&a.editor, false)).is_err());
    assert!(b.disk.storage.incomplete());
    paragraph(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Save));
    assert_eq!(status(&a), "Check save");
    without_storage(|| {
        let b = a.book.as_mut().unwrap();
        assert!(b.finish_backup(&a.editor).is_err());
        assert!(a.execute(Do::Save).is_err());
    });
    let message = a.book.as_ref().unwrap().pending_message().unwrap();
    assert!(
        message.contains("Edit pending") && message.contains("backup"),
        "{message}"
    );
    retry(&mut a)?;
    assert_eq!(status(&a), "Check save");
    assert!(ok(fs::read(&backup))?.is_empty());
    dialogs::replies([("finish", "No")]);
    a.execute(Do::Save)?;
    assert!(a.bar.report.contains("incomplete"));
    dialogs::replies([("finish", "Yes")]);
    a.execute(Do::Save)?;
    assert!(ok(fs::read(&backup))? == original);
    assert!(ok(fs::read(&path))? == original);
    assert_eq!(status(&a), "Check save");
    a.execute(Do::Save)?;
    assert_eq!(status(&a), "Saved");
    assert!(ok(fs::read(&path))? != original);
    Ok(())
}
