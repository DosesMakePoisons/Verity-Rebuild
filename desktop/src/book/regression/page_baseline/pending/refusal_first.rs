//! E03b. Start in text mode and send real input events after a refusal.
use super::*;
use winit::event::Ime;

fn type_and_refuse(a: &mut App) -> R<Vec<u8>> {
    let b = a.book.as_mut().unwrap();
    assert!(b.accepts_text(a.docks.dragging()));
    let story = &b.work.doc.stories[b.active];
    let last = story.frames.last().unwrap().page;
    assert!(last > story.frames[0].page);
    let rest = b.work.live.slots.split_off(last);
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
    bytes(a)
}

fn popup(a: &mut App, name: &str) -> R<()> {
    let (x, y) = if name == "Line gap and height" {
        (159, 552)
    } else {
        (170, 300)
    };
    context_at(a, x, y)?;
    if name == "Edit dimensions..." {
        menu_click(a, "Move and rotate    >")?;
    }
    menu_click(a, name)
}

fn recover(a: &mut App, draft: &[u8], before: &Orders) -> R<()> {
    assert!(a.book.as_ref().unwrap().retry_available());
    assert_eq!(bytes(a)?, draft);
    retry(a)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b), *before);
    assert!(!b.retry_available());
    assert_eq!(
        ok(serde_json::to_vec(&b.work.doc.stories[b.active]))?,
        draft
    );
    assert_eq!(status(a), "Unsaved changes");
    Ok(())
}

#[test]
fn e03b_refusal_first_menus_keep_the_paragraph() -> R<()> {
    let cap = capture()?;
    for name in [
        "Rotate...",
        "Edit dimensions...",
        "Move horizontally    G X",
        "Line gap and height",
    ] {
        let mut a = issue(&cap)?;
        let before = orders(a.book.as_ref().unwrap());
        let draft = type_and_refuse(&mut a)?;
        without_storage(|| menu_exit(&mut a, name, &draft, &before))?;
    }
    Ok(())
}

fn menu_exit(a: &mut App, name: &str, draft: &[u8], before: &Orders) -> R<()> {
    let original = page_art(a).rect;
    let story = a.book.as_ref().unwrap().active;
    let caret = a.editor.cursor_source();
    let result = popup(a, name);
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.active, story);
    if name == "Line gap and height" {
        assert!(result.is_err());
        assert!(!a.editor.tools.spacing());
        assert!(b.accepts_text(a.docks.dragging()));
        assert_eq!(a.editor.cursor_source(), caret, "{name} moved the caret");
    } else {
        assert_eq!(a.editor.cursor_source(), caret);
    }
    println!(
        "{name} result {result:?} dialog={} field={} drag={} adjusting={}",
        b.pending_rotation(),
        b.field_active(),
        b.transform.drag.is_some(),
        a.editor.tools.adjusting()
    );
    if result.is_ok() && b.pending_rotation() {
        let (w, h) = a.view.size;
        studio_press(
            a,
            i64::from(w) / 2 + 24,
            i64::from(h + bar::MAGAZINE_HEIGHT + bar::FOOT) / 2 + 73,
        )?;
    } else if result.is_ok() && b.transform.drag.is_some() {
        a.input(Event::MouseInput {
            device_id: winit::event::DeviceId::dummy(),
            state: winit::event::ElementState::Pressed,
            button: MouseButton::Right,
        })?;
    }
    assert!(!a.editor.tools.adjusting());
    recover(a, draft, before)?;
    if a.book.as_ref().unwrap().field_active() {
        key(a, N::Escape)?;
    }
    assert!(!a.book.as_ref().unwrap().field_active());
    assert_eq!(page_art(a).rect, original);
    assert_eq!(art_angle(a), 0);
    Ok(())
}

#[test]
fn e03b_ordinary_menu_move_changes_the_selected_artwork() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let original = page_art(&a).rect;
    popup(&mut a, "Move horizontally    G X")?;
    assert!(a.book.as_ref().unwrap().transform.drag.is_some());
    let (x, y) = a.pointer.unwrap();
    move_pointer(&mut a, (x + 32, y))?;
    hold(&mut a, true)?;
    hold(&mut a, false)?;
    assert!(a.book.as_ref().unwrap().transform.drag.is_none());
    assert_ne!(page_art(&a).rect[0], original[0]);
    Ok(())
}

#[test]
fn e03b_refusal_first_move_preserves_text_on_confirmation() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let before = orders(a.book.as_ref().unwrap());
    let original = page_art(&a).rect;
    let draft = type_and_refuse(&mut a)?;
    without_storage(|| -> R<()> {
        popup(&mut a, "Move horizontally    G X")?;
        assert!(a.book.as_ref().unwrap().transform.drag.is_some());
        let (x, y) = a.pointer.unwrap();
        move_pointer(&mut a, (x + 32, y))?;
        let result = hold(&mut a, true);
        hold(&mut a, false)?;
        let b = a.book.as_ref().unwrap();
        println!(
            "Move confirmation {result:?} drag remains={} original={original:?} now={:?}",
            b.transform.drag.is_some(),
            page_art(&a).rect
        );
        assert!(result.is_err());
        assert!(b.transform.drag.is_some());
        assert_eq!(page_art(&a).rect, original);
        recover(&mut a, &draft, &before)?;
        assert_eq!(page_art(&a).rect, original);
        key(&mut a, N::Enter)?;
        assert_ne!(page_art(&a).rect, original);
        assert!(a.book.as_ref().unwrap().transform.drag.is_none());
        Ok(())
    })
}
