use super::*;
#[test]
fn mixed_emphasis_unifies_and_undo_restores() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.click((56, 175), false, 2)?;
    e.format(Format::Flag(1))?;
    e.format(Format::Family(2))?;
    e.format(Format::First(18))?;
    e.select_all()?;
    let m = e.mixed()?;
    assert!(m.font && m.size && m.align && m.flags == 1 && m.fields[1]);
    e.format(Format::Flag(1))?;
    assert_eq!(e.mixed()?.flags, 0);
    assert_eq!(e.state()?.0.flags, 1);
    e.history(false)?;
    assert_eq!(e.mixed()?.flags, 1);
    Ok(())
}
#[test]
fn three_modes_hold_text_and_selection() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.click((56, 175), false, 2)?;
    let original = e.image()?;
    let span = e.range();
    for mode in [
        Composition::Balanced,
        Composition::KnuthPlass,
        Composition::Greedy,
    ] {
        e.cycle_story()?;
        assert_eq!(e.range(), span);
        let read = ok(e.story.read(&e.story.stamp()))?;
        for p in read.paragraphs() {
            assert_eq!(p.local().composition, mode)
        }
        verify_targets(&e)?;
    }
    assert!(e.image()? == original);
    e.history(false)?;
    assert_eq!(e.state()?.1.composition, Composition::KnuthPlass);
    e.history(true)?;
    assert!(e.image()? == original);
    Ok(())
}
fn verify_targets(e: &Editor<'_>) -> Result<(), String> {
    let ui = e.current()?;
    assert_eq!(ok(ui.fragments())?, [["By"]]);
    for line in ui.layout().page_lines(e.page) {
        let l = ok(line)?;
        for stop in &l.row.run.stops {
            let x = l.first.point.x.count() + stop.advance.result().count();
            let y = l.first.point.y.count() - 5;
            let hits = ok(ui.targets(&e.camera, e.page, (x as u32, y as u32)))?;
            assert_eq!(
                hits.first().and_then(|h| h.caret).map(|c| c.source),
                Some(P(l.first.source.0, stop.byte))
            );
        }
    }
    Ok(())
}
