//! TD72. A refused paragraph must not trap a publisher in a Docket field.
use super::*;
use winit::event::Ime;

fn panel(a: &mut App, x: i64, y: i64) -> R<()> {
    studio_press(
        a,
        i64::from(a.view.size.0) - 346 + x,
        i64::from(bar::MAGAZINE_HEIGHT) + y,
    )
}

fn footer(a: &mut App, apply: bool) -> R<()> {
    let y = i64::from(a.view.size.1) - 30;
    let x = if apply { 70 } else { 208 };
    let (w, _) = a.view.size;
    let pixel =
        (y as usize + bar::MAGAZINE_HEIGHT as usize) * w as usize + w as usize - 346 + x as usize;
    // Keep the sample's hit test separate from the recovery assertions.
    if !apply || !a.book.as_ref().unwrap().retry_available() {
        assert_eq!(workspace_pixels(a)?[pixel], 0xe4eeed);
    }
    let result = panel(a, x, y);
    if result.is_err() {
        // The press failed, but the user still releases the button.
        hold(a, false)?;
    }
    result
}

pub(super) fn draft_width(a: &mut App) -> R<()> {
    key(a, N::F6)?;
    pick(a, 230, 300, false)?;
    assert_eq!(a.book.as_ref().unwrap().single_art(), Some(1));
    panel(a, 120, 202)?;
    a.input(Event::Ime(Ime::Commit("510".into())))?;
    assert!(a.book.as_ref().unwrap().pending_docket());
    assert!(a.book.as_ref().unwrap().docket_source()?.contains("510"));
    assert_eq!(page_art(a).rect[2], 552);
    Ok(())
}

#[test]
fn e03b_width_first_intercepts_add() -> R<()> {
    let cap = capture()?;
    for (route, apply) in [
        ("Enter", true),
        ("Escape", false),
        ("Apply", true),
        ("Cancel", false),
    ] {
        let mut a = issue(&cap)?;
        draft_width(&mut a)?;
        let b = a.book.as_ref().unwrap();
        let before = orders(b);
        let accepted = b.work.live.document.clone();
        without_storage(|| dock_drag(&mut a, (82, 56), (82, 56)))?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.work.live.document, accepted);
        assert!(b.pending_docket() && !b.retry_available());
        assert_eq!(orders(b), before);
        assert!(a.bar.message.contains("Docket entry"), "{}", a.bar.message);
        assert!(b.docket_source()?.contains("510"));
        match route {
            "Enter" => key(&mut a, N::Enter)?,
            "Escape" => key(&mut a, N::Escape)?,
            _ => footer(&mut a, apply)?,
        }
        assert!(!a.book.as_ref().unwrap().pending_docket());
        assert_eq!(page_art(&a).rect[2], if apply { 510 } else { 552 });
        dock_drag(&mut a, (82, 56), (82, 56))?;
        assert_eq!(
            a.book.as_ref().unwrap().work.paging.order.len(),
            before.display.len() + 1
        );
        println!("Width first: Add intercepted, {route} succeeded, fresh Add worked");
    }
    Ok(())
}

// Keep the first host available for prepare_flow. Withhold the last host
// exactly for the text event, restoring it before any recovery control.
fn refuse_text(a: &mut App) -> R<()> {
    key(a, N::F6)?;
    key(a, N::Escape)?;
    let b = a.book.as_ref().unwrap();
    assert!(a.docks.docket_open && b.accepts_text(a.docks.dragging()));
    let t = &b.work.doc.stories[b.active];
    let last = t.frames.last().unwrap().page;
    assert!(last > t.frames[0].page);
    let rest = a.book.as_mut().unwrap().work.live.slots.split_off(last);
    let result = without_storage(|| a.input(Event::Ime(Ime::Commit("Lantern".into()))));
    a.book.as_mut().unwrap().work.live.slots.extend(rest);
    assert_eq!(result.unwrap_err(), "Page");
    assert!(a.book.as_ref().unwrap().retry_available());
    assert!(
        current(a)?
            .paragraphs
            .iter()
            .any(|p| p.text.contains("Lantern"))
    );
    Ok(())
}

fn inspect_width(a: &mut App) -> R<()> {
    // Two clicks on the Docket's next-asset arrow, then the width row.
    panel(a, 60, 62)?;
    panel(a, 60, 62)?;
    assert_eq!(a.book.as_ref().unwrap().single_art(), Some(1));
    let source = a.book.as_ref().unwrap().docket_source()?;
    let message = a.book.as_ref().unwrap().pending_message().unwrap();
    for (x, y) in [(120, 202), (260, 202), (330, 202), (240, 62), (300, 62)] {
        let result = panel(a, x, y);
        if result.is_err() {
            hold(a, false)?;
        }
        let b = a.book.as_ref().unwrap();
        assert!(
            !b.pending_docket(),
            "Opened a conflicting entry at {x}, {y}"
        );
        assert_eq!(result.unwrap_err(), message);
        assert_eq!(b.docket_source()?, source);
        assert!(b.retry_available());
    }
    assert_eq!(key(a, N::F7).unwrap_err(), message);
    assert_eq!(a.docket_key(&K::Named(N::F7), None).unwrap_err(), message);
    assert!(!a.book.as_ref().unwrap().pending_docket());
    Ok(())
}

fn protect_both_drafts(a: &mut App) -> R<()> {
    let draft = a.book.as_ref().unwrap().docket_source()?;
    let message = a.book.as_ref().unwrap().pending_message().unwrap();
    assert!(
        message.contains("Escape") && !message.contains("F5"),
        "{message}"
    );
    for k in [N::Enter, N::Tab, N::F6] {
        assert_eq!(key(a, k).unwrap_err(), message);
    }
    a.mods = ModifiersState::CONTROL;
    assert!(key(a, N::Escape).is_err());
    a.mods = ModifiersState::empty();
    let reason = retry(a).unwrap_err();
    assert!(reason.contains("Docket") && reason.contains("Escape"));
    assert_eq!(footer(a, true).unwrap_err(), message);
    studio_press(a, 240, 20)?;
    assert!(a.bar.message.contains("Docket entry"));
    assert!(shortcut(a, "s").is_err());
    let b = a.book.as_mut().unwrap();
    assert!(b.close(&a.editor).is_err());
    assert!(b.retry_available() && b.pending_docket());
    assert_eq!(b.docket_source()?, draft);
    Ok(())
}

#[test]
fn e03b_refusal_then_width_blocked_retry_save_and_reopen() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let disk = ok(fs::read(&path))?;
    let original = bytes(&mut a)?;
    let b = a.book.as_ref().unwrap();
    let accepted = b.work.live.document.clone();
    let story = b.active;
    let before = orders(b);
    let art = history(b)?;
    refuse_text(&mut a)?;
    let text = bytes(&mut a)?;
    assert_ne!(text, original);
    let caret = a.editor.cursor_source();
    let rev = a.editor.revision;
    without_storage(|| -> R<()> {
        inspect_width(&mut a)?;
        assert!(key(&mut a, N::Escape).is_err());
        assert!(shortcut(&mut a, "s").is_err());
        assert!(a.book.as_mut().unwrap().close(&a.editor).is_err());
        let b = a.book.as_ref().unwrap();
        assert!(b.retry_available() && !b.pending_docket());
        assert_eq!(b.work.live.document, accepted);
        assert_eq!(a.editor.cursor_source(), caret);
        assert_eq!(a.editor.revision, rev);
        assert_eq!(bytes(&mut a)?, text);
        retry(&mut a)
    })?;
    assert_eq!(status(&a), "Unsaved changes");
    let b = a.book.as_ref().unwrap();
    assert_eq!(history(b)?, art);
    assert_eq!(orders(b), before);
    assert_eq!(page_art(&a).rect[2], 552);
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[story]))?, text);
    assert!(ok(fs::read(&path))? == disk);
    key(&mut a, N::Escape)?;
    shortcut(&mut a, "z")?;
    assert_eq!(bytes(&mut a)?, original);
    shortcut(&mut a, "y")?;
    assert_eq!(bytes(&mut a)?, text);
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b), before);
    assert_eq!(history(b)?, art);
    assert_eq!(page_art(&a).rect[2], 552);
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[story]))?, text);
    assert_eq!(status(&a), "Saved");
    println!("Width refused, F5 recovered text once, Undo, Redo, Save and reopen verified");
    Ok(())
}

// Direct command probe, not a sequence of UI actions. Stage earlier typing
// without App::input's normal trailing publication, then call Add directly.
#[test]
fn e03b_direct_add_with_changed_width_and_unsettled_story() -> R<()> {
    cancel_width(false)
}

#[test]
fn e03b_escape_cancels_only_width_before_retry() -> R<()> {
    cancel_width(true)
}

fn retrieve_extra(a: &mut App, expected: &str) -> R<()> {
    assert!(retry(a).unwrap_err().contains("Copy"));
    a.book.as_mut().unwrap().copy_pending(|s| {
        assert_eq!(s, expected);
        Ok(())
    })
}

fn cancel_width(keyboard: bool) -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let disk = ok(fs::read(&path))?;
    let original = bytes(&mut a)?;
    draft_width(&mut a)?;
    let b = a.book.as_ref().unwrap();
    let before = orders(b);
    let story = b.active;
    let doc = b.work.live.document.clone();
    let width = b.docket_source()?;
    a.editor.paste("Earlier text")?;
    let draft = bytes(&mut a)?;
    assert_ne!(draft, original);
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    without_storage(|| -> R<()> {
        protect_both_drafts(&mut a)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.work.live.document, doc);
        assert_eq!(b.docket_source()?, width);
        assert_eq!(orders(b), before);
        assert_eq!(bytes(&mut a)?, draft);
        assert!(ok(fs::read(&path))? == disk);
        if keyboard {
            a.input(Event::Ime(Ime::Commit("after".into())))?;
            assert_eq!(a.book.as_ref().unwrap().docket_source()?, width);
            key(&mut a, N::Escape)?;
        } else {
            assert!(!retry(&mut a).unwrap_err().contains("Apply"));
            footer(&mut a, false)?;
        }
        let b = a.book.as_ref().unwrap();
        assert!(b.retry_available() && !b.pending_docket());
        assert_eq!(b.work.live.document, doc);
        assert_eq!(bytes(&mut a)?, draft);
        assert_eq!(page_art(&a).rect[2], 552);
        if keyboard {
            retrieve_extra(&mut a, "after")?;
        }
        retry(&mut a)
    })?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b), before);
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[story]))?, draft);
    assert_eq!(page_art(&a).rect[2], 552);
    assert!(ok(fs::read(path))? == disk);
    println!("Direct Add: both drafts intact until explicit Cancel discarded width 510");
    Ok(())
}

#[test]
fn e03b_width_attempt_after_refusal_keeps_ime_input_separate() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    refuse_text(&mut a)?;
    let draft = bytes(&mut a)?;
    without_storage(|| -> R<()> {
        inspect_width(&mut a)?;
        let width = a.book.as_ref().unwrap().docket_source()?;
        assert!(type_in(&mut a, "510").is_err());
        a.input(Event::Ime(Ime::Commit("510".into())))?;
        assert_eq!(a.book.as_ref().unwrap().docket_source()?, width);
        retrieve_extra(&mut a, "510")?;
        studio_press(&mut a, 240, 20)
    })?;
    assert!(!a.book.as_ref().unwrap().retry_available());
    assert_eq!(status(&a), "Unsaved changes");
    assert_eq!(bytes(&mut a)?, draft);
    assert_eq!(page_art(&a).rect[2], 552);
    println!("Commit after refusal: 510 held separately, recovered once, never inserted");
    Ok(())
}

#[test]
fn e03b_browsing_cannot_retarget_an_unfinished_transform() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    key(&mut a, N::F6)?;
    pick(&mut a, 230, 300, false)?;
    a.choose_field(2);
    type_in(&mut a, "510")?;
    let b = a.book.as_ref().unwrap();
    assert!(b.field_active());
    let asset = b.single_art().unwrap();
    let accepted = b.work.live.document.clone();
    // Stage a direct Add like the two-draft probe above.
    a.editor.paste("Earlier text")?;
    let draft = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    without_storage(|| -> R<()> {
        let result = panel(&mut a, 60, 62);
        if result.is_err() {
            hold(&mut a, false)?;
        }
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.single_art(), Some(asset));
        assert!(b.field_active() && b.retry_available());
        assert_eq!(b.work.live.document, accepted);
        assert_eq!(bytes(&mut a)?, draft);
        Ok(())
    })
}

#[test]
fn e03b_refusal_with_panel_open_allows_retry_before_row_entry() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    refuse_text(&mut a)?;
    let text = bytes(&mut a)?;
    panel(&mut a, 60, 62)?;
    panel(&mut a, 60, 62)?;
    assert!(!a.book.as_ref().unwrap().pending_docket());
    without_storage(|| retry(&mut a))?;
    assert_eq!(status(&a), "Unsaved changes");
    assert_eq!(bytes(&mut a)?, text);
    panel(&mut a, 120, 202)?;
    assert!(a.book.as_ref().unwrap().pending_docket());
    key(&mut a, N::Escape)?;
    assert!(!a.book.as_ref().unwrap().pending_docket());
    println!("Panel and asset only: F5 worked before opening the row");
    Ok(())
}

#[test]
fn a04_scope_docket_cancel_only_by_key_and_mouse() -> R<()> {
    use crate::editing::pending::Scope;
    let cap = capture()?;
    for scope in [Scope::Unadopted, Scope::Partial, Scope::Uncertain] {
        for mouse in [false, true] {
            let mut a = issue(&cap)?;
            draft_width(&mut a)?;
            let before = a.book.as_ref().unwrap().work.live.document.clone();
            super::recovery::during(&mut a, scope, |a| cancel_only(a, mouse))?;
            assert_eq!(a.book.as_ref().unwrap().work.live.document, before);
            assert_eq!(page_art(&a).rect[2], 552);
        }
    }
    Ok(())
}
fn cancel_only(a: &mut App, mouse: bool) -> R<()> {
    let b = a.book.as_ref().unwrap();
    assert!(b.pending_error().contains("Escape"));
    assert!(
        b.check_file_action(&a.editor)
            .unwrap_err()
            .contains("Docket")
    );
    assert!(retry(a).unwrap_err().contains("Docket"));
    assert!(a.book.as_ref().unwrap().pending_docket());
    if mouse {
        footer(a, false)?;
    } else {
        key(a, N::Escape)?;
    }
    let b = a.book.as_ref().unwrap();
    assert!(b.recovery_active() && !b.pending_docket());
    assert!(b.check_file_action(&a.editor).is_err());
    Ok(())
}
