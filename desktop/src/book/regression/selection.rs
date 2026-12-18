use super::*;

#[test]
fn toolbar_undo_tracks_linked_selection() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let orig = bytes(&mut a)?;
    shortcut(&mut a, "a")?;
    visible(&a);
    type_in(&mut a, "short")?;
    visible(&a);
    a.tool(Tool::Undo)?;
    visible(&a);
    assert_eq!(bytes(&mut a)?, orig);
    a.tool(Tool::Redo)?;
    visible(&a);
    assert_eq!(current(&mut a)?.paragraphs[0].text, "short");
    Ok(())
}
#[test]
fn empty_continuation_cannot_type_into_another_page() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "a")?;
    type_in(&mut a, "short")?;
    let before = bytes(&mut a)?;
    focus(&mut a, 3)?;
    let _ = type_in(&mut a, "x");
    assert!(bytes(&mut a)? == before, "typed into the hidden frame");
    Ok(())
}
#[test]
fn tab_preserves_single_paragraph_selection() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let orig = current(&mut a)?.paragraphs[0].text.clone();
    a.mods = ModifiersState::SHIFT;
    for _ in 0..3 {
        key(&mut a, N::ArrowRight)?;
    }
    a.mods = ModifiersState::empty();
    key(&mut a, N::Tab)?;
    let p = current(&mut a)?.paragraphs.remove(0);
    assert_eq!(p.text, orig);
    assert_eq!(p.style[6], 48);
    a.mods = ModifiersState::SHIFT;
    key(&mut a, N::Tab)?;
    assert_eq!(current(&mut a)?.paragraphs[0].style[6], 0);
    Ok(())
}
#[test]
fn indent_over_a_link_is_consistent() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let before = bytes(&mut a)?;
    shortcut(&mut a, "a")?;
    key(&mut a, N::Tab)?;
    assert!(current(&mut a)?.paragraphs.iter().all(|p| p.style[6] == 48));
    a.mods = ModifiersState::SHIFT;
    key(&mut a, N::Tab)?;
    assert!(bytes(&mut a)? == before);
    Ok(())
}
#[test]
fn switching_slots_discards_untyped_colour() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.tool(Tool::Set(Format::Color(13)))?;
    focus(&mut a, 3)?;
    assert_ne!(a.editor.state()?.0.color, 13);
    Ok(())
}
