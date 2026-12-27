//! Repair 1A.2 comparisons. Exercise the caller before changing its rule.
use super::*;
use winit::event::Ime;

#[test]
fn e04_add_explanation_belongs_to_the_current_failure() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let trial = Trial::new()?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    let claim = "No page was added";
    assert!(
        without_storage(|| a.execute(Do::Save))
            .unwrap_err()
            .contains(claim)
    );
    // All mappings missing stops at the identity check, on the same record.
    interrupt(&mut a, retry);
    let b = a.book.as_mut().unwrap();
    assert!(b.pending_message().unwrap().contains(claim));
    assert!(b.pending_message().unwrap().contains("target changed"));
    // Fail the sync itself, after validating the original story hosts.
    let last = b
        .work
        .doc
        .stories
        .iter()
        .flat_map(|s| &s.frames)
        .map(|f| f.page)
        .max()
        .unwrap();
    assert!(
        b.work.doc.stories[b.active]
            .frames
            .iter()
            .all(|f| f.page < last)
    );
    b.work.live.invalidate();
    let rest = b.work.live.slots.split_off(last);
    let r = without_storage(|| retry(&mut a));
    a.book.as_mut().unwrap().work.live.slots.extend(rest);
    assert_eq!(r.unwrap_err(), "Page");
    assert!(
        !a.book
            .as_ref()
            .unwrap()
            .pending_message()
            .unwrap()
            .contains(claim)
    );
    retry(&mut a)?;
    paragraph(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Save));
    assert!(
        !a.book
            .as_ref()
            .unwrap()
            .pending_message()
            .unwrap()
            .contains(claim)
    );
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    assert!(
        a.book
            .as_ref()
            .unwrap()
            .pending_message()
            .unwrap()
            .contains(claim)
    );
    retry(&mut a)
}

#[test]
fn e05_disabled_composition_and_copy_failure_keep_uninserted_text() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    for event in [
        Ime::Preedit("one".into(), None),
        Ime::Commit("two".into()),
        Ime::Preedit("three".into(), None),
        Ime::Disabled,
    ] {
        a.input(Event::Ime(event))?;
    }
    assert!(a.bar.preedit.is_empty());
    assert!(retry(&mut a).unwrap_err().contains("Copy"));
    let b = a.book.as_mut().unwrap();
    assert!(
        b.copy_pending(|s| {
            assert_eq!(s, "twothree");
            Err("busy".into())
        })
        .is_err()
    );
    b.copy_pending(|s| {
        assert_eq!(s, "twothree");
        Ok(())
    })?;
    b.copy_pending(|s| {
        assert!(s.starts_with("A paragraph before Add."));
        Ok(())
    })?;
    retry(&mut a)?;
    assert_eq!(bytes(&mut a)?, text);
    Ok(())
}

#[test]
fn e01b_direct_export_uses_dispatch_guard_before_chooser() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let trial = Trial::new()?;
    let dir = trial.path();
    ok(fs::create_dir(&dir))?;
    dialogs::replies([("export", dir.to_str().unwrap())]);
    a.execute(Do::Export)?;
    let target = ok(fs::read_dir(&dir))?.next().unwrap().unwrap().path();
    assert_eq!(
        ok(fs::read_dir(target))?.count(),
        a.book.as_ref().unwrap().work.total()
    );
    paragraph(&mut a)?;
    let draft = bytes(&mut a)?;
    let accepted = a.book.as_ref().unwrap().work.live.document.clone();
    dialogs::replies([("export", "")]);
    a.execute(Do::Export)?;
    assert_eq!(status(&a), "Edit pending");
    assert_eq!(a.book.as_ref().unwrap().work.live.document, accepted);
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    let warning = a.book.as_ref().unwrap().pending_message().unwrap();
    without_storage(|| {
        assert_eq!(a.execute(Do::Export).unwrap_err(), warning);
        assert_eq!(studio_press(&mut a, 1210, 20).unwrap_err(), warning);
        assert_eq!(shortcut(&mut a, "k").unwrap_err(), warning);
        assert_eq!(
            a.execute(Do::Show(docks::Panel::Output)).unwrap_err(),
            warning
        );
    });
    assert_eq!(a.book.as_ref().unwrap().work.live.document, accepted);
    assert_eq!(bytes(&mut a)?, draft);
    retry(&mut a)
}

#[test]
fn e01_visit_still_publishes_an_ordinary_paragraph() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let draft = bytes(&mut a)?;
    let story = a.book.as_ref().unwrap().active;
    without_storage(|| a.visit(1))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[story]))?, draft);
    assert_eq!(status(&a), "Unsaved changes");
    Ok(())
}

#[test]
fn e04_retry_checks_each_original_binding_and_editor() -> R<()> {
    let cap = capture()?;
    for change in [
        "id", "frame", "page", "hosts", "basis", "revision", "stamp", "set",
    ] {
        let mut a = issue(&cap)?;
        paragraph(&mut a)?;
        interrupt(&mut a, |a| a.execute(Do::Page(Add)));
        let b = a.book.as_mut().unwrap();
        let t = &mut b.work.doc.stories[b.active];
        let page = t.frames[0].page;
        match change {
            "id" => t.id = uid(),
            "frame" => t.frames[0].rect[0] += 1,
            "page" => b.work.doc.pages[page].id = uid(),
            "hosts" => b.work.live.slots.swap(page, page + 1),
            "basis" => crate::book::regression::growth::automatic(b)?,
            "revision" => a.editor.revision += 1,
            "stamp" => {
                let rev = a.editor.revision;
                a.editor.paste("second")?;
                a.editor.history(false)?;
                a.editor.revision = rev;
            }
            "set" => b.editors[10].as_mut().unwrap().paste("another")?,
            _ => unreachable!(),
        }
        let draft = bytes(&mut a)?;
        let doc = a.book.as_ref().unwrap().work.live.document.clone();
        let reason = without_storage(|| retry(&mut a)).unwrap_err();
        assert!(reason.contains("changed"), "{change} {reason}");
        assert_eq!(a.book.as_ref().unwrap().work.live.document, doc);
        assert_eq!(bytes(&mut a)?, draft);
        assert!(a.book.as_ref().unwrap().retry_available());
    }
    Ok(())
}

#[test]
fn e01b_exceptions_are_explicit_for_every_command() -> R<()> {
    use crate::editing::permission::Command as Class;
    use transform::context::Choice;
    use verity_studio::pages::commands::Step as Movement;
    use workspace::{Do::*, Picker};
    assert_eq!(Page(Add).class(), Class::Page);
    assert_eq!(RetryEdit.class(), Class::Retry);
    assert_eq!(UndoPending.class(), Class::Retry);
    for action in [Save, SaveAs, Open] {
        assert_eq!(action.class(), Class::File);
    }
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Save));
    let commands = [
        Palette(Picker::File),
        Object(ObjectAction::Fill),
        Insert(insert::Kind::Table),
        Library(library::Action::Open),
        Asset(assets::Action::Place),
        Outline(0),
        Mark(1),
        Jump(threads::Dest(0, None)),
        Inline(threads::Dest(0, None)),
        Assign(fields::Action::Plain),
        Spreads,
        Docket,
        Preset(1),
        Lock,
        Reset,
        SaveLayout,
        Show(docks::Panel::Output),
        Transform(Choice::Rotate),
        Cycle,
        Pick(transform::Pick::Select),
        Indent(false),
        Story(0),
        Export,
        AddText,
        PageColor,
        Justify,
        FitTitle,
        Panels,
        Preview,
        ProofPage(0),
        Visit(0),
        Step(Movement::Next),
        Artwork(false),
        Deselect,
        Tool(crate::Tool::Undo),
    ];
    without_storage(|| {
        for cmd in commands {
            assert_eq!(cmd.class(), Class::Other);
            assert!(a.execute(cmd).is_err());
        }
    });
    Ok(())
}

#[test]
fn e01_display_cannot_grant_permission() -> R<()> {
    let cap = capture()?;
    for display in [None, Some("Texte en attente"), Some("Saved")] {
        let trial = Trial::new()?;
        let mut a = issue(&cap)?;
        save(&mut a, &trial.path())?;
        let disk = ok(fs::read(trial.path()))?;
        paragraph(&mut a)?;
        let draft = bytes(&mut a)?;
        interrupt(&mut a, |a| a.execute(Do::Save));
        let before = a.book.as_ref().unwrap().work.live.document.clone();
        workspace::edit_status::with_display(display, || {
            assert_eq!(
                a.book.as_ref().unwrap().pending_message().as_deref(),
                display
            );
            assert!(!workspace_pixels(&a).unwrap().is_empty());
            without_storage(|| denied_routes(&mut a));
        });
        assert_eq!(a.book.as_ref().unwrap().work.live.document, before);
        assert_eq!(bytes(&mut a)?, draft);
        assert_eq!(ok(fs::read(trial.path()))?, disk);
        retry(&mut a)?;
        workspace::edit_status::with_display(display, || -> R<()> {
            paragraph(&mut a)?;
            let draft = bytes(&mut a)?;
            let story = a.book.as_ref().unwrap().active;
            without_storage(|| a.visit(1))?;
            let b = a.book.as_mut().unwrap();
            assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[story]))?, draft);
            b.publish(&a.editor)?;
            a.press_pointer(true)?;
            a.execute(Do::Page(Add))?;
            let b = a.book.as_mut().unwrap();
            b.install(&a.editor, insert::Model::new("Table"), uid())?;
            a.execute(Do::Save)?;
            assert_eq!(status(&a), "Saved");
            Ok(())
        })?;
    }
    Ok(())
}
fn denied_routes(a: &mut App) {
    let b = a.book.as_mut().unwrap();
    assert!(b.publish(&a.editor).is_err());
    assert!(
        b.install(&a.editor, insert::Model::new("Table"), uid())
            .is_err()
    );
    assert!(a.visit(1).is_err());
    assert!(a.press_pointer(true).is_err());
    assert!(a.execute(Do::AddText).is_err());
    assert!(a.execute(Do::Save).is_err());
}

#[test]
fn e01b_open_output_and_search_cannot_bypass_dispatch() -> R<()> {
    let cap = capture()?;
    for search in [false, true] {
        let mut a = issue(&cap)?;
        if search {
            a.execute(Do::Palette(workspace::Picker::Commands("Export PNG")))?;
            move_pointer(&mut a, (640, 130 - i64::from(bar::MAGAZINE_HEIGHT)))?;
            dialogs::replies([("export", "")]);
            hold(&mut a, true)?;
            dialogs::without_prompts(|| ());
            paragraph(&mut a)?;
            a.execute(Do::Palette(workspace::Picker::Commands("Export PNG")))?;
        } else {
            a.execute(Do::Show(docks::Panel::Output))?;
            let p = a
                .book
                .as_ref()
                .unwrap()
                .export_point(&a.docks, &a.editor, a.view)?;
            move_pointer(&mut a, p)?;
            dialogs::replies([("export", "")]);
            assert!(a.dock_click(p)?);
            dialogs::without_prompts(|| ());
            paragraph(&mut a)?;
        }
        interrupt(&mut a, |a| a.book.as_mut().unwrap().publish(&a.editor));
        let warning = a.book.as_ref().unwrap().pending_message().unwrap();
        if !search {
            let result = without_storage(|| a.dock_click(a.pointer.unwrap()));
            assert_eq!(result.unwrap_err(), warning);
        }
        let result = without_storage(|| hold(&mut a, true));
        assert_eq!(result.unwrap_err(), warning);
        retry(&mut a)?;
    }
    Ok(())
}

#[test]
fn e05_focus_out_clears_ordinary_preedit_but_preserves_refused_composition() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    a.input(Event::Ime(Ime::Preedit("old".into(), None)))?;
    interrupt(&mut a, |a| a.input(Event::Focused(true)));
    a.input(Event::Ime(Ime::Commit("kept".into())))?;
    a.input(Event::Ime(Ime::Disabled))?;
    assert_eq!(a.bar.preedit, "old");
    a.input(Event::Focused(false))?;
    assert!(a.bar.preedit.is_empty());
    assert!(retry(&mut a).is_err());
    a.book.as_mut().unwrap().copy_pending(|s| {
        assert_eq!(s, "kept");
        Ok(())
    })?;
    retry(&mut a)
}

#[cfg(feature = "journal-tests")]
#[test]
fn e08_reopen_only_sees_new_text_after_a_separate_save() -> R<()> {
    use magazine::trials::{Fault, during};
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let b = a.book.as_mut().unwrap();
    let story = b.active;
    let old = ok(serde_json::to_vec(&b.work.doc.stories[story]))?;
    b.work.optional.insert("optional/trial".into(), vec![1, 2]);
    assert!(during(Fault::Created, || b.save(&a.editor, false)).is_err());
    assert!(b.disk.storage.incomplete());
    paragraph(&mut a)?;
    let new = bytes(&mut a)?;
    assert_ne!(old, new);
    interrupt(&mut a, |a| a.execute(Do::Save));
    retry(&mut a)?;
    dialogs::replies([("finish", "Yes")]);
    a.execute(Do::Save)?;
    assert_eq!(status(&a), "Check save");
    for expected in [old, new] {
        let (reopened, _) = Book::load(&cap, Some(path.clone()))?;
        assert_eq!(
            ok(serde_json::to_vec(&reopened.work.doc.stories[story]))?,
            expected
        );
        drop(reopened);
        a.execute(Do::Save)?;
        assert_eq!(status(&a), "Saved");
    }
    Ok(())
}

#[cfg(feature = "journal-tests")]
#[test]
fn e02_real_attempts_lead_and_stale_reports_cannot_hide_pending_work() -> R<()> {
    use crate::book::journal::State;
    use magazine::trials::{Fault, sequence};
    let cap = capture()?;
    for (fault, next, state, warning) in [
        (Fault::Before, None, State::Retry, "needs a retry"),
        (
            Fault::Before,
            Some(Fault::Inspect),
            State::Inspect,
            "needs checking",
        ),
        (Fault::Created, None, State::Incomplete, "still incomplete"),
        (
            Fault::Partial,
            None,
            State::Frozen,
            "original file is blocked",
        ),
    ] {
        let trial = Trial::new()?;
        let mut a = issue(&cap)?;
        save(&mut a, &trial.path())?;
        let b = a.book.as_mut().unwrap();
        b.work.optional.insert("optional/trial".into(), vec![1, 2]);
        assert!(sequence(fault, next, || b.save(&a.editor, false)).is_err());
        assert!(b.disk.storage.attempt_state() == Some(state), "{fault:?}");
        let disk = ok(fs::read(trial.path()))?;
        paragraph(&mut a)?;
        check_stale(&mut a)?;
        let b = a.book.as_mut().unwrap();
        b.focus(&mut a.editor, 1, 10)?;
        check_stale(&mut a)?;
        interrupt(&mut a, |a| a.execute(Do::Save));
        check_stale(&mut a)?;
        assert!(
            a.book
                .as_ref()
                .unwrap()
                .pending_message()
                .unwrap()
                .contains(warning)
        );
        assert!(without_storage(|| a.execute(Do::Save)).is_err());
        assert!(ok(fs::read(trial.path()))? == disk);
        retry(&mut a)?;
        assert_eq!(status(&a), "Check save");
    }
    Ok(())
}
#[cfg(feature = "journal-tests")]
fn check_stale(a: &mut App) -> R<()> {
    assert_eq!(status(a), "Check save");
    a.bar.report.clear();
    let clean = workspace_pixels(a)?;
    a.bar.report = "Saved a new copy. Old success".into();
    a.bar.message = "Save problem. Old failure".into();
    assert!(workspace_pixels(a)? == clean);
    a.bar.message.clear();
    a.bar.report.clear();
    Ok(())
}
