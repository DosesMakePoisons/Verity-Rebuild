//! Focus and command routing through Studio and native composition events.
use super::*;
mod cl21;
use winit::event::Ime;

#[test]
fn composed_text_only_commits_once_and_stays_literal() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.execute(workspace::Do::AddText)?;
    let before = bytes(&mut a)?;
    a.input(Event::Ime(Ime::Preedit("Côt".into(), None)))?;
    assert_eq!(bytes(&mut a)?, before);
    a.input(Event::Ime(Ime::Commit("/".into())))?;
    assert!(a.bar.palette.is_none());
    a.input(Event::Ime(Ime::Commit("Côte".into())))?;
    assert_eq!(current(&mut a)?.paragraphs[0].text, "/Côte");
    shortcut(&mut a, "z")?;
    assert_eq!(current(&mut a)?.paragraphs[0].text, "/");
    shortcut(&mut a, "k")?;
    a.input(Event::Ime(Ime::Commit("add text frame".into())))?;
    let n = a.book.as_ref().unwrap().work.doc.stories.len();
    key(&mut a, N::Enter)?;
    assert_eq!(a.book.as_ref().unwrap().work.doc.stories.len(), n + 1);
    Ok(())
}

#[test]
fn altgr_text_and_slashes_in_running_text() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.execute(workspace::Do::AddText)?;
    a.mods = ModifiersState::CONTROL | ModifiersState::ALT;
    a.press(K::Character("k".into()), Some("@"))?;
    a.mods = ModifiersState::empty();
    for c in " 1/2 https://verity.test/a".chars() {
        type_in(&mut a, &c.to_string())?;
    }
    assert_eq!(
        current(&mut a)?.paragraphs[0].text,
        "@ 1/2 https://verity.test/a"
    );
    assert!(a.bar.palette.is_none());
    a.enter_select();
    a.input(Event::Ime(Ime::Commit("w".into())))?;
    assert!(a.bar.proof.is_none());
    assert_eq!(
        current(&mut a)?.paragraphs[0].text,
        "@ 1/2 https://verity.test/a"
    );
    Ok(())
}

#[test]
fn selected_number_is_replaced_by_backspace_in_both_fields() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.bar.field = Some((1, "12345".into()));
    a.bar.selected = true;
    type_in(&mut a, "7")?;
    assert_eq!(a.bar.field.as_ref().unwrap().1, "7");
    key(&mut a, N::Escape)?;
    studio_press(&mut a, 1100, 200)?;
    key(&mut a, N::Backspace)?;
    type_in(&mut a, "47")?;
    key(&mut a, N::Enter)?;
    assert_eq!(current(&mut a)?.frames[0].rect[0], 47);
    Ok(())
}

#[test]
fn search_rejects_changed_selection_on_enter() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    b.select_art(Some(1));
    shortcut(&mut a, "k")?;
    type_in(&mut a, "toggle fit")?;
    a.book.as_mut().unwrap().select_art(None);
    assert_eq!(
        key(&mut a, N::Enter).unwrap_err(),
        "Search target changed. Reopen search."
    );
    assert!(a.bar.palette.is_none());
    Ok(())
}

#[test]
fn search_refuses_replaced_page_on_click() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "k")?;
    type_in(&mut a, "page 1   /")?;
    let b = a.book.as_mut().unwrap();
    b.work.doc.pages[0].id = uid();
    move_pointer(&mut a, (540, 140 - i64::from(bar::MAGAZINE_HEIGHT)))?;
    assert_eq!(
        hold(&mut a, true).unwrap_err(),
        "Search target changed. Reopen search."
    );
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.page, 2);
    assert!(a.bar.palette.is_none());
    Ok(())
}

#[test]
fn search_rejects_a_removed_library_source() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(assets::Action::Jump(2, 1))?;
    a.library_action(library::Action::Create(false))?;
    shortcut(&mut a, "k")?;
    type_in(&mut a, "place linked copy")?;
    let b = a.book.as_mut().unwrap();
    let before = b.work.placements().len();
    b.work.doc.pages[2].shared.clear();
    assert_eq!(
        key(&mut a, N::Enter).unwrap_err(),
        "Search target changed. Reopen search."
    );
    assert_eq!(a.book.as_ref().unwrap().work.placements().len(), before);
    Ok(())
}

#[test]
fn menu_rejects_replaced_page_with_same_artwork() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    context_at(&mut a, 320, 350)?;
    a.book.as_mut().unwrap().work.doc.pages[2].id = uid();
    assert_eq!(
        menu_click(&mut a, "Rotate 90 clockwise").unwrap_err(),
        "Menu target changed"
    );
    assert_eq!(art_angle(&a), 0);
    Ok(())
}

#[test]
fn pages_search_refuses_changed_browse_and_reading_order() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let before = bytes(&mut a)?;
    shortcut(&mut a, "k")?;
    type_in(&mut a, "delete page")?;
    a.book.as_mut().unwrap().viewing.browse = Some(4);
    assert_eq!(
        key(&mut a, N::Enter).unwrap_err(),
        "Search target changed. Reopen search."
    );
    a.book.as_mut().unwrap().viewing.browse = None;
    assert!(bytes(&mut a)? == before);
    shortcut(&mut a, "k")?;
    type_in(&mut a, "page 1   /")?;
    a.book.as_mut().unwrap().work.paging.order.swap(0, 1);
    assert_eq!(
        key(&mut a, N::Enter).unwrap_err(),
        "Search target changed. Reopen search."
    );
    assert_eq!(a.book.as_ref().unwrap().page, 2);
    Ok(())
}

#[test]
fn pages_drag_refuses_a_replaced_destination() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.execute(workspace::Do::Spreads)?;
    move_pointer(&mut a, (178, 230))?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (193, 345))?;
    a.book.as_mut().unwrap().work.doc.pages[4].id = uid();
    assert_eq!(
        hold(&mut a, false).unwrap_err(),
        "Reading order changed. Choose the target again."
    );
    assert_eq!(
        a.book.as_ref().unwrap().work.paging.order,
        (0..8).collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
fn pages_search_keyboard_and_toolbar_step_by_spread() -> R<()> {
    use verity_studio::pages::commands::Step;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.execute(workspace::Do::Spreads)?;
    a.visit(2)?;
    shortcut(&mut a, "k")?;
    type_in(&mut a, "next page")?;
    key(&mut a, N::Enter)?;
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    key(&mut a, N::PageUp)?;
    assert_eq!(a.book.as_ref().unwrap().page, 1);
    a.execute(workspace::Do::Step(Step::Next))?;
    assert_eq!(a.book.as_ref().unwrap().page, 3);
    Ok(())
}

#[test]
fn pages_last_page_refusal_matches_search_and_dock() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    for i in 0..7 {
        a.visit(i)?;
        a.page_action(pages::Action::Delete)?;
    }
    let before = bytes(&mut a)?;
    shortcut(&mut a, "k")?;
    type_in(&mut a, "delete page")?;
    assert_eq!(key(&mut a, N::Enter).unwrap_err(), "Keep at least one page");
    assert_eq!(
        dock_drag(&mut a, (192, 56), (192, 56)).unwrap_err(),
        "Keep at least one page"
    );
    assert!(bytes(&mut a)? == before);
    Ok(())
}
