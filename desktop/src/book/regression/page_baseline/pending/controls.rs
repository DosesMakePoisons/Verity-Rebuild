//! E03b. Compare the page button, direct Add and recovery during private edits.
mod page_commands;
mod recovery;
#[cfg(feature = "journal-tests")]
mod storage;
use super::*;
use winit::event::{DeviceId, ElementState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Control {
    Rotate,
    Dimension,
    Frame,
    Artwork,
    Spacing,
    Transform,
}
use Control::*;
const CONTROLS: [Control; 6] = [Rotate, Dimension, Frame, Artwork, Spacing, Transform];

fn active(a: &App, control: Control) -> bool {
    let b = a.book.as_ref().unwrap();
    match control {
        Rotate => b.pending_rotation(),
        Dimension => b.field_active() && !b.pending_rotation() && b.transform.drag.is_none(),
        Frame => a.editor.active_frame().is_some(),
        Artwork => b.gesture.is_some(),
        Spacing => a.editor.tools.adjusting(),
        Transform => b.transform.drag.is_some(),
    }
}

fn begin(a: &mut App, control: Control) -> R<()> {
    match control {
        Rotate | Dimension | Transform => {
            a.enter_select();
            pick(a, 230, 300, false)?;
            begin_selection(a, control)?;
        }
        Frame => {
            a.view = View {
                size: (1280, 880),
                offset: (320, 20),
                scale: 100,
                paper_size: (640, 840),
            };
            move_pointer(a, (914, 668))?;
            hold(a, true)?;
            move_pointer(a, (860, 668))?;
        }
        Artwork => {
            let pos = a.view.screen(230, 300);
            let b = a.book.as_mut().unwrap();
            b.select_art(Some(1));
            assert!(b.on_page(&mut a.editor, a.view, (pos, (230, 300)))?);
            move_pointer(a, (pos.0 + 13, pos.1))?;
        }
        Spacing => {
            context_at(a, 159, 552)?;
            menu_click(a, "Line gap and height")?;
            let (x, y, _) = a.editor.divider(a.view, 0)?;
            move_pointer(a, (x, y))?;
            hold(a, true)?;
            move_pointer(a, (x, y + 6))?;
        }
    }
    assert!(active(a, control), "{control:?}");
    Ok(())
}

fn begin_selection(a: &mut App, control: Control) -> R<()> {
    match control {
        Rotate => {
            context_at(a, 170, 300)?;
            menu_click(a, "Rotate...")?;
            type_in(a, "15")?;
        }
        Dimension => {
            a.choose_field(2);
            type_in(a, "510")?;
        }
        Transform => {
            let pos = a.view.screen(230, 300);
            move_pointer(a, pos)?;
            hold(a, true)?;
            move_pointer(a, (pos.0 + 13, pos.1))?;
        }
        _ => unreachable!(),
    }
    Ok(())
}

// A parked editor can hold earlier text without editing the frame being dragged.
// No failure flag or gesture state is manufactured.
const PARKED: usize = 10;
fn stage(a: &mut App) -> R<Vec<u8>> {
    let b = a.book.as_mut().unwrap();
    assert_ne!(b.active, PARKED);
    let e = b.editors[PARKED].as_mut().unwrap();
    e.place_test_caret(0, 0)?;
    e.paste("Lantern")?;
    let mut text = b.work.doc.stories[PARKED].clone();
    e.snapshot(&mut text)?;
    assert!(text.paragraphs[0].text.starts_with("Lantern"));
    ok(serde_json::to_vec(&text))
}

fn refuse(a: &mut App, control: Control) -> R<Vec<u8>> {
    let draft = stage(a)?;
    if matches!(control, Frame | Artwork | Transform | Spacing) {
        assert_eq!(
            a.execute(Do::Page(Add)).unwrap_err(),
            "Finish the drag first"
        );
        assert!(!a.book.as_ref().unwrap().retry_available());
        interrupt(a, |a| a.book.as_mut().unwrap().publish(&a.editor));
    } else {
        interrupt(a, |a| a.execute(Do::Page(Add)));
    }
    assert!(active(a, control));
    assert!(a.book.as_ref().unwrap().retry_available());
    Ok(draft)
}

fn rotation_button(a: &mut App, apply: bool) -> R<()> {
    let (w, h) = a.view.size;
    let x = i64::from(w) / 2 - 186 + if apply { 300 } else { 210 };
    let y = i64::from(h) / 2 - 110 + 183 + i64::from(bar::MAGAZINE_HEIGHT + bar::FOOT) / 2;
    let result = studio_press(a, x, y);
    if result.is_err() {
        hold(a, false)?;
    }
    result
}

fn finish(a: &mut App, control: Control, apply: bool) -> R<()> {
    match control {
        Rotate => rotation_button(a, apply),
        Dimension => key(a, if apply { N::Enter } else { N::Escape }),
        _ if apply => hold(a, false),
        _ => a.input(Event::MouseInput {
            device_id: DeviceId::dummy(),
            state: ElementState::Pressed,
            button: MouseButton::Right,
        }),
    }
}
fn parked(a: &App) -> R<Vec<u8>> {
    let b = a.book.as_ref().unwrap();
    let mut text = b.work.doc.stories[PARKED].clone();
    b.editors[PARKED].as_ref().unwrap().snapshot(&mut text)?;
    ok(serde_json::to_vec(&text))
}

fn verify_pending(a: &mut App, draft: &[u8], before: &Orders) -> R<()> {
    let b = a.book.as_mut().unwrap();
    assert!(b.retry_available());
    assert_eq!(&orders(b), before);
    assert_ne!(ok(serde_json::to_vec(&b.work.doc.stories[PARKED]))?, draft);
    assert!(b.check_file_action(&a.editor).is_err());
    assert!(b.close(&a.editor).is_err());
    assert_eq!(parked(a)?, draft);
    Ok(())
}

fn verified_retry(a: &mut App, draft: &[u8], before: &Orders) -> R<()> {
    if a.book.as_ref().unwrap().preview_held() {
        a.held_key_input(&K::Named(N::F5), true, false)?;
    } else {
        retry(a)?;
    }
    let b = a.book.as_ref().unwrap();
    assert!(!b.retry_available());
    assert_eq!(&orders(b), before);
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[PARKED]))?, draft);
    assert_eq!(status(a), "Unsaved changes");
    assert!(a.execute(Do::RetryEdit).is_err());
    assert_eq!(parked(a)?, draft);
    Ok(())
}

fn start_failure(a: &mut App, c: Control, pointer: bool) -> R<Vec<u8>> {
    if !pointer {
        return refuse(a, c);
    }
    // App::input attempts publication after pointer motion, even if Add
    // itself cannot reach the page command during a captured gesture.
    let draft = stage(a)?;
    // Direct artwork capture consumes motion before App::pointer updates.
    // Repeat the actual last point, not a different move to a fallback point.
    let pos = if c == Artwork {
        let (x, y) = a.view.screen(230, 300);
        (x + 13, y)
    } else {
        a.pointer.unwrap_or((800, 250))
    };
    interrupt(a, |a| move_pointer(a, pos));
    assert!(active(a, c));
    Ok(draft)
}

fn cancel_case(a: &mut App, c: Control, pointer: bool) -> R<()> {
    let before = orders(a.book.as_ref().unwrap());
    let old = page_art(a).rect;
    begin(a, c)?;
    let doc = a.book.as_ref().unwrap().work.live.document.clone();
    let draft = start_failure(a, c, pointer)?;
    verify_pending(a, &draft, &before)?;
    finish(a, c, false)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.live.document, doc);
    assert_eq!(page_art(a).rect, old);
    verify_pending(a, &draft, &before)?;
    assert!(!active(a, c));
    verified_retry(a, &draft, &before)?;
    assert!(!active(a, c));
    assert_eq!(page_art(a).rect, old);
    assert_eq!(art_angle(a), 0);
    Ok(())
}

#[test]
fn e03b_explicit_cancel_then_recovery() -> R<()> {
    let cap = capture()?;
    for c in CONTROLS {
        for pointer in [false, true] {
            let mut a = issue(&cap)?;
            let writes = STORAGE_ENTRIES.get();
            cancel_case(&mut a, c, pointer)?;
            assert_eq!(STORAGE_ENTRIES.get(), writes);
        }
    }
    Ok(())
}

#[test]
fn e03b_ordinary_apply_controls() -> R<()> {
    let cap = capture()?;
    for c in CONTROLS {
        let mut a = issue(&cap)?;
        let rect = page_art(&a).rect;
        begin(&mut a, c)?;
        let rev = a.editor.revision;
        finish(&mut a, c, true)?;
        assert!(!active(&a, c));
        match c {
            Rotate => assert_eq!(art_angle(&a), 150),
            Dimension => assert_eq!(page_art(&a).rect[2], 510),
            Artwork | Transform => assert_ne!(page_art(&a).rect, rect, "{c:?}"),
            Frame | Spacing => assert_ne!(a.editor.revision, rev, "{c:?}"),
        }
    }
    Ok(())
}

#[test]
fn e03b_add_button_during_private_input() -> R<()> {
    let cap = capture()?;
    for c in CONTROLS {
        let mut a = issue(&cap)?;
        begin(&mut a, c)?;
        let before = orders(a.book.as_ref().unwrap());
        INPUT.set(Some(checkpoint));
        // Release a held drag over Add. For fields, make a new click.
        move_pointer(&mut a, (82, 56))?;
        if matches!(c, Rotate | Dimension) {
            hold(&mut a, true)?;
        }
        hold(&mut a, false)?;
        INPUT.set(None);
        let hit = CHECKPOINT.take().is_some();
        let b = a.book.as_ref().unwrap();
        assert!(!active(&a, c));
        println!("Add button {c:?} reached change preparation={hit}");
        if c == Dimension {
            assert!(hit);
            assert_eq!(page_art(&a).rect[2], 510);
            assert_eq!(b.work.paging.order.len(), before.display.len() + 1);
        } else {
            assert!(!hit);
            assert_eq!(orders(b), before);
        }
    }
    Ok(())
}

#[test]
fn exit_width() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    begin(&mut a, Dimension)?;
    move_pointer(&mut a, (82, 56))?;
    assert!(active(&a, Dimension));
    // As in the direct Docket case, stage text without trailing publication.
    a.editor.paste("Lantern")?;
    let draft = bytes(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let before = orders(b);
    let doc = b.work.live.document.clone();
    let t = &b.work.doc.stories[b.active];
    let last = t.frames.last().unwrap().page;
    assert!(last > t.frames[0].page);
    let rest = b.work.live.slots.split_off(last);
    let r = without_storage(|| hold(&mut a, true));
    a.book.as_mut().unwrap().work.live.slots.extend(rest);
    assert_eq!(r.unwrap_err(), "Page");
    without_storage(|| -> R<()> {
        hold(&mut a, false)?;
        let b = a.book.as_ref().unwrap();
        assert!(b.retry_available());
        assert_eq!(b.work.live.document, doc);
        assert_eq!(orders(b), before);
        println!(
            "Add first sync: width field active={} artwork width={}",
            active(&a, Dimension),
            page_art(&a).rect[2]
        );
        assert_eq!(bytes(&mut a)?, draft);
        retry(&mut a)
    })?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        ok(serde_json::to_vec(&b.work.doc.stories[b.active]))?,
        draft
    );
    assert_eq!(orders(b), before);
    assert!(active(&a, Dimension));
    assert_eq!(page_art(&a).rect[2], 552);
    finish(&mut a, Dimension, true)?;
    assert_eq!(page_art(&a).rect[2], 510);
    assert_eq!(orders(a.book.as_ref().unwrap()), before);
    Ok(())
}

#[test]
fn e03_private_input_precedes_all_file_routes() -> R<()> {
    let cap = capture()?;
    for c in CONTROLS {
        let trial = Trial::new()?;
        let path = trial.path();
        let mut a = issue(&cap)?;
        save(&mut a, &path)?;
        let disk = ok(fs::read(&path))?;
        begin(&mut a, c)?;
        let draft = stage(&mut a)?;
        if c != Dimension {
            without_storage(|| check_private_routes(&mut a, &path));
        }
        interrupt(&mut a, |a| a.book.as_mut().unwrap().publish(&a.editor));
        without_storage(|| check_private_routes(&mut a, &path));
        assert!(active(&a, c));
        assert_eq!(ok(fs::read(&path))?, disk);
        assert!(!path.with_extension("v11.bak").exists());
        assert_eq!(parked(&a)?, draft);
        finish(&mut a, c, false)?;
        retry(&mut a)?;
        save(&mut a, &path)?;
        assert_eq!(status(&a), "Saved");
    }
    Ok(())
}

fn check_private_routes(a: &mut App, path: &Path) {
    let b = a.book.as_mut().unwrap();
    let before = b.work.live.document.clone();
    let reason = b.check_file_action(&a.editor).unwrap_err();
    for result in [
        b.save(&a.editor, false).map(drop),
        b.save(&a.editor, true).map(drop),
        b.write(&a.editor, path),
        b.write_mode(&a.editor, &path.with_extension("new"), true),
        b.close(&a.editor).map(drop),
        b.finish_backup(&a.editor),
    ] {
        assert_eq!(result.unwrap_err(), reason);
    }
    assert_eq!(b.work.live.document, before);
    for cmd in [Do::Open, Do::Save, Do::SaveAs] {
        assert_eq!(a.execute(cmd).unwrap_err(), reason);
    }
}

#[test]
fn a04_scope_private_controls_can_cancel_without_releasing_text() -> R<()> {
    use crate::editing::pending::Scope;
    let cap = capture()?;
    for control in CONTROLS {
        for scope in [Scope::Unadopted, Scope::Partial, Scope::Uncertain] {
            let mut a = issue(&cap)?;
            begin(&mut a, control)?;
            let draft = stage(&mut a)?;
            let doc = a.book.as_ref().unwrap().work.live.document.clone();
            super::recovery::during(&mut a, scope, |a| check_held(a, control))?;
            assert_eq!(parked(&a)?, draft);
            assert_eq!(a.book.as_ref().unwrap().work.live.document, doc);
        }
    }
    Ok(())
}

fn check_held(a: &mut App, control: Control) -> R<()> {
    let b = a.book.as_ref().unwrap();
    let expected = match control {
        Rotate => "Apply or cancel the rotation first",
        Dimension => "Confirm or cancel the field first",
        _ => "Finish the drag first",
    };
    assert_eq!(b.check_file_action(&a.editor).unwrap_err(), expected);
    assert!(b.pending_error().contains("Escape"));
    assert!(finish(a, control, true).is_err());
    assert!(active(a, control));
    finish(a, control, false)?;
    assert!(!active(a, control));
    assert!(a.book.as_ref().unwrap().recovery_active());
    assert!(a.execute(Do::Save).is_err());
    Ok(())
}

#[test]
fn insert18_private_resize_and_pending_cancel() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    begin(&mut a, Frame)?;
    let prior = history(a.book.as_ref().unwrap())?;
    for held in [false, true] {
        if held {
            a.book.as_mut().unwrap().hold_preview(&a.editor);
        }
        insert::controls::script([]);
        assert!(a.technical(Some(insert::Kind::Table)).is_err());
        assert!(insert::controls::seen().is_empty());
        assert!(active(&a, Frame));
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.preview_held(), held);
        assert_eq!(history(b)?, prior);
    }
    finish(&mut a, Frame, false)
}

#[test]
fn insert18_docket_and_rotation_keep_their_drafts() -> R<()> {
    let cap = capture()?;
    for field in [true, false] {
        let mut a = issue(&cap)?;
        if field {
            docket::draft_width(&mut a)?;
        } else {
            begin(&mut a, Rotate)?;
        }
        let prior = history(a.book.as_ref().unwrap())?;
        insert::controls::script([]);
        assert!(a.technical(Some(insert::Kind::Table)).is_err());
        assert!(insert::controls::seen().is_empty());
        let b = a.book.as_ref().unwrap();
        assert_eq!(history(b)?, prior);
        if field {
            assert!(b.pending_docket() && b.docket_source()?.contains("510"));
        } else {
            assert!(active(&a, Rotate));
        }
    }
    Ok(())
}

#[test]
fn insert18_recovery_precedes_dialog() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let slots = std::mem::take(&mut b.work.live.slots);
    let failure = b.publish(&a.editor);
    b.work.live.slots = slots;
    assert!(failure.is_err() && b.retry_available());
    let prior = b.pending_message().unwrap();
    let draft = bytes(&mut a)?;
    insert::controls::script([]);
    assert_eq!(a.technical(Some(insert::Kind::Table)).unwrap_err(), prior);
    assert!(insert::controls::seen().is_empty());
    assert_eq!(bytes(&mut a)?, draft);
    let b = a.book.as_mut().unwrap();
    assert!(b.retry_available());
    b.retry_text(&a.editor)
}

pub(in crate::book) fn cancel_table_resize(a: &mut App) -> R<()> {
    begin(a, Frame)?;
    finish(a, Frame, false)?;
    assert!(!active(a, Frame));
    Ok(())
}
