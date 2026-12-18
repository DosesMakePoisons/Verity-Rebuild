use super::*;

#[test]
fn stale_trials_and_font_changes() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.editor.place_test_caret(0, 0)?;
    a.editor.check_cache()
}
#[test]
fn incremental_matches_full_real_fonts() -> R<()> {
    let cap = capture()?;
    for mode in modes() {
        let mut hot = issue(&cap)?;
        let mut full = issue(&cap)?;
        full.editor.font.cold = true;
        for a in [&mut hot, &mut full] {
            compose(a, mode)?;
            focus(a, 3)?;
            a.editor.font.calls.set(0);
        }
        for step in 0..24 {
            differential_step(&mut hot, step)?;
            differential_step(&mut full, step)?;
            hot.editor.compare_layout(&full.editor)?;
            assert!(bytes(&mut hot)? == bytes(&mut full)?);
        }
        let n = hot.editor.font.calls.get();
        let m = full.editor.font.calls.get();
        println!("{mode:?}: 24 comparisons, incremental line calls {n}, full {m}");
        assert!(n > 0 && n < m);
    }
    Ok(())
}
#[test]
fn incremental_typing_work() -> R<()> {
    let cap = capture()?;
    for cold in [false, true] {
        let mut a = issue(&cap)?;
        compose(&mut a, Composition::KnuthPlass)?;
        a.editor.font.cold = cold;
        let original = bytes(&mut a)?;
        a.editor.font.calls.set(0);
        let start = std::time::Instant::now();
        for _ in 0..30 {
            type_in(&mut a, "é")?;
            key(&mut a, N::Backspace)?;
        }
        println!(
            "cold={cold} 60 changes {:?}, line calls {}",
            start.elapsed(),
            a.editor.font.calls.get()
        );
        assert!(original == bytes(&mut a)?);
    }
    Ok(())
}
#[test]
fn indent_then_join_preserves_ink_and_undo() -> R<()> {
    let cap = capture()?;
    for mode in modes() {
        let mut a = issue(&cap)?;
        compose(&mut a, mode)?;
        key(&mut a, N::Tab)?;
        key(&mut a, N::Tab)?;
        let original = bytes(&mut a)?;
        a.editor.place_test_caret(0, 6)?;
        key(&mut a, N::Enter)?;
        let split = bytes(&mut a)?;
        for expected in [48, 0] {
            key(&mut a, N::Backspace)?;
            assert_eq!(current(&mut a)?.paragraphs[1].style[6], expected);
            visible(&a);
        }
        let unindented = bytes(&mut a)?;
        key(&mut a, N::Backspace)?;
        assert!(bytes(&mut a)? == original);
        a.tool(Tool::Undo)?;
        assert!(bytes(&mut a)? == unindented);
        a.tool(Tool::Redo)?;
        assert!(bytes(&mut a)? == original);
        a.tool(Tool::Undo)?;
        a.editor.place_test_caret(0, 6)?;
        key(&mut a, N::Delete)?;
        assert!(bytes(&mut a)? == original);
        for _ in 0..3 {
            a.tool(Tool::Undo)?;
        }
        assert!(bytes(&mut a)? == split);
    }
    Ok(())
}
