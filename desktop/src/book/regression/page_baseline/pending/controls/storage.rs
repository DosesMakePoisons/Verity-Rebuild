//! J11. Observe calls to the real journal and installation writers.
use super::*;
use crate::book::regression::page_baseline::pending::recovery::during;
use crate::editing::pending::Scope;

fn counts() -> [usize; 3] {
    let [primary, backup] = magazine::trials::writes();
    [primary, backup, INSTALLS.get()]
}

fn no_writes<T>(run: impl FnOnce() -> T) -> T {
    let before = counts();
    let result = without_storage(run);
    assert_eq!(counts(), before);
    result
}

fn toolbar(a: &mut App, label: &str) -> R<()> {
    let x = workspace::button_x(a, label)?;
    studio_press(a, x, 12)
}

fn refused_close(a: &mut App) -> String {
    assert!(!a.window_close());
    a.bar.message.clone()
}

fn wide(a: &mut App) {
    a.canvas_resize((2200, 900));
}

#[test]
fn gate08_toolbar_and_window_refuse_without_writes() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    let path = trial.path();
    let before = counts();
    save(&mut a, &path)?;
    wide(&mut a);
    assert!(counts()[2] > before[2]);
    let disk = ok(fs::read(&path))?;
    for scope in [Scope::Partial, Scope::Uncertain, Scope::Unadopted] {
        during(&mut a, scope, |a| {
            let reason = a.book.as_ref().unwrap().pending_error();
            assert_eq!(toolbar(a, "Save").unwrap_err(), reason);
            assert_eq!(toolbar(a, "Save as").unwrap_err(), reason);
            assert_eq!(toolbar(a, "Open").unwrap_err(), reason);
            assert_eq!(shortcut(a, "s").unwrap_err(), reason);
            assert!(!a.window_close());
            assert_eq!(a.bar.message, reason);
            Ok(())
        })?;
    }
    assert_eq!(ok(fs::read(&path))?, disk);
    assert!(!path.with_extension("v11.bak").exists());
    paragraph(&mut a)?;
    toolbar(&mut a, "Save")?;
    assert!(counts()[0] > before[0] && counts()[1] > before[1]);
    assert_eq!(status(&a), "Saved");
    assert!(a.window_close());
    Ok(())
}

#[test]
fn gate08_first_refusal_on_each_file_route() -> R<()> {
    let cap = capture()?;
    for route in 0..5 {
        let trial = Trial::new()?;
        let mut a = issue(&cap)?;
        save(&mut a, &trial.path())?;
        wide(&mut a);
        if route < 3 {
            let x = workspace::button_x(&a, ["Save", "Save as", "Open"][route])?;
            move_pointer(&mut a, (x, 12 - i64::from(bar::MAGAZINE_HEIGHT)))?;
        }
        paragraph(&mut a)?;
        let stamp = a.editor.draft_stamp();
        no_writes(|| {
            let slots = a.book.as_mut().unwrap().work.live.slots.split_off(3);
            let reason = match route {
                0..=2 => hold(&mut a, true).unwrap_err(),
                3 => shortcut(&mut a, "s").unwrap_err(),
                _ => refused_close(&mut a),
            };
            a.book.as_mut().unwrap().work.live.slots.extend(slots);
            assert!(reason.contains("Page"), "{reason}");
            assert!(a.book.as_ref().unwrap().retry_available());
            assert!(a.editor.matches_draft(&stamp));
            retry(&mut a)
        })?;
        assert_eq!(status(&a), "Unsaved changes");
    }
    Ok(())
}

#[test]
fn gate08_active_controls_wait_for_release() -> R<()> {
    let cap = capture()?;
    for control in [Rotate, Frame, Spacing, Transform, Artwork] {
        let trial = Trial::new()?;
        let mut a = issue(&cap)?;
        save(&mut a, &trial.path())?;
        begin(&mut a, control)?;
        no_writes(|| {
            check_private_routes(&mut a, &trial.path());
            assert!(!a.window_close());
            assert!(active(&a, control));
            assert!(!a.bar.message.is_empty());
        });
    }
    Ok(())
}

#[test]
fn gate08_rotation_owns_mouse_and_key_before_file_dispatch() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    wide(&mut a);
    begin(&mut a, Rotate)?;
    a.mods = ModifiersState::CONTROL;
    no_writes(|| a.rotation_key(&K::Character("s".into()), Some("s")))?;
    a.mods = ModifiersState::empty();
    assert!(active(&a, Rotate));
    no_writes(|| toolbar(&mut a, "Save"))?;
    assert_eq!(art_angle(&a), 0);
    assert_eq!(status(&a), "Saved");
    Ok(())
}

#[test]
fn gate08_close_and_open_wait_for_private_docket() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    docket::draft_width(&mut a)?;
    no_writes(|| {
        assert!(!a.window_close());
        assert!(a.execute(Do::Open).is_err());
        assert!(shortcut(&mut a, "s").is_err());
        assert!(a.book.as_ref().unwrap().pending_docket());
    });
    Ok(())
}

#[test]
fn gate08_close_during_selection_sheet_or_workspace_drag() -> R<()> {
    let cap = capture()?;
    for route in 0..3 {
        let trial = Trial::new()?;
        let mut a = issue(&cap)?;
        save(&mut a, &trial.path())?;
        let p = match route {
            0 => a.view.screen(159, 552),
            1 => {
                let (_, p) = a.book.as_ref().unwrap().sheet_at(&a.docks, a.view, 1)?;
                (p.0 + 10, p.1 - 24)
            }
            _ => (1100, 15),
        };
        move_pointer(&mut a, p)?;
        hold(&mut a, true)?;
        let b = a.book.as_ref().unwrap();
        assert!(
            match route {
                0 => a.drag,
                1 => a.docks.sheet.is_some(),
                _ => a.docks.dragging(),
            },
            "drag {route}"
        );
        let before = orders(b);
        let page = b.page;
        let stamp = a.editor.draft_stamp();
        no_writes(|| assert!(a.window_close()));
        let b = a.book.as_ref().unwrap();
        assert_eq!(orders(b), before);
        assert_eq!(b.page, page);
        assert!(a.editor.matches_draft(&stamp));
    }
    Ok(())
}

#[test]
fn gate08_close_cancel_save_and_open_do_not_lose_earlier_work() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    let stamp = a.editor.draft_stamp();
    let before = counts();
    dialogs::replies([("close", "Cancel")]);
    assert!(!a.window_close());
    dialogs::replies([("close", "No"), ("open", "")]);
    a.execute(Do::Open)?;
    assert!(a.editor.matches_draft(&stamp));
    assert_eq!(counts(), before);
    dialogs::replies([("close", "Yes")]);
    assert!(a.window_close());
    dialogs::without_prompts(|| ());
    assert!(counts()[0] > before[0] && counts()[1] > before[1]);
    assert_eq!(status(&a), "Saved");
    reopen(&mut a, &trial.path())?;
    assert_eq!(
        a.book.as_ref().unwrap().work.doc.stories[26].paragraphs[0].text,
        "A paragraph before Add."
    );
    Ok(())
}

#[test]
fn gate08_dirty_thumbnail_close_saves_without_drop() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    let (_, p) = a.book.as_ref().unwrap().sheet_at(&a.docks, a.view, 1)?;
    move_pointer(&mut a, (p.0 + 10, p.1 - 24))?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (p.0 + 10, p.1 + 90))?;
    let b = a.book.as_ref().unwrap();
    assert!(a.docks.sheet.is_some() && b.changes.dirty);
    let before = orders(b);
    let page = b.page;
    let writes = counts();
    dialogs::replies([("close", "Yes")]);
    assert!(a.window_close());
    dialogs::without_prompts(|| ());
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b), before);
    assert_eq!(b.page, page);
    assert_eq!(counts()[0], writes[0] + 1);
    assert_eq!(status(&a), "Saved");
    reopen(&mut a, &trial.path())?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b), before);
    assert_eq!(
        b.work.doc.stories[26].paragraphs[0].text,
        "A paragraph before Add."
    );
    Ok(())
}

#[test]
fn live05_all_real_stops_block_files_proofs_and_export() -> R<()> {
    use crate::editing::interruption::{Point, stop};
    let cap = capture()?;
    for scope in [Scope::Partial, Scope::Unadopted, Scope::Uncertain] {
        let trial = Trial::new()?;
        let mut a = issue(&cap)?;
        a.canvas_resize((2700, 900));
        linked(&mut a, &trial.path())?;
        let b = a.book.as_mut().unwrap();
        match scope {
            Scope::Partial => stop(Point::AfterFlow, || b.publish(&a.editor)),
            Scope::Uncertain => stop(Point::ConfirmBatch, || b.publish(&a.editor)),
            Scope::Unadopted => {
                b.work.live.slots.swap(0, 1);
                assert!(b.publish(&a.editor).is_err());
                b.work.live.slots.swap(0, 1);
            }
        }
        assert_eq!(b.recovery_scope(), Some(scope));
        let reason = b.pending_error();
        let disk = ok(fs::read(trial.path()))?;
        no_writes(|| verify_stop(&mut a, &trial, scope, reason))?;
        assert_eq!(ok(fs::read(trial.path()))?, disk);
    }
    Ok(())
}

#[test]
fn live05_toolbar_withdraw_after_failed_rebuild() -> R<()> {
    use crate::editing::interruption::{Point, stop};
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    wide(&mut a);
    let i = linked(&mut a, &trial.path())?;
    let b = a.book.as_mut().unwrap();
    let mut snap = b.work.live.document.snapshot();
    snap.counter += 1 << 32;
    b.work.live.document = verity_document::Document::open(snap).map_err(|e| format!("{e:?}"))?;
    assert!(b.publish(&a.editor).is_err());
    stop(Point::Remeasure, || a.retry_key_input(true, false));
    assert!(a.retry_key_input(true, false).is_err());
    let before = counts();
    dialogs::replies([("undo-pending", "Undo")]);
    toolbar(&mut a, "Undo pending edit  F4")?;
    assert_eq!(counts(), before);
    assert_eq!(a.editor.draft_words()?, "Hello Hello");
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.doc.stories[i].frames.len(), 2);
    assert_eq!(status(&a), "Unsaved changes");
    Ok(())
}

fn verify_stop(a: &mut App, trial: &Trial, scope: Scope, reason: String) -> R<()> {
    for title in ["Save", "Save as", "Open"] {
        assert_eq!(toolbar(a, title).unwrap_err(), reason);
    }
    a.mods = ModifiersState::CONTROL;
    assert_eq!(
        a.pressed_input(K::Character("s".into()), None).unwrap_err(),
        reason
    );
    a.mods = ModifiersState::empty();
    assert_eq!(refused_close(a), reason);
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.write(&a.editor, &trial.path()).unwrap_err(), reason);
    assert_eq!(
        b.export_pages(&a.editor, &trial.path()).unwrap_err(),
        reason
    );
    assert_eq!(
        b.proof_sheet((&a.editor, &a.docks), (a.view, &mut []), 0)
            .unwrap_err(),
        reason
    );
    if scope != Scope::Unadopted {
        assert!(key(a, N::F4).is_err());
    }
    if scope == Scope::Uncertain {
        assert!(a.retry_key_input(true, false).is_err());
        assert!(!a.book.as_ref().unwrap().retry_available());
    } else {
        toolbar(a, "Retry edit  F5")?;
        assert_eq!(status(a), "Unsaved changes");
    }
    Ok::<(), String>(())
}
