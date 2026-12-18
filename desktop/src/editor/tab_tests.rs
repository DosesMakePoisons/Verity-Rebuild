use super::*;
fn body(e: &Editor<'_>) -> Result<String, String> {
    let read = ok(e.story.read(&e.story.stamp()))?;
    Ok(ok(read.paragraph(1))?.text().to_owned())
}
#[test]
fn inline_tab_editing_and_history() -> Result<(), String> {
    let cap = crate::capture()?;
    for mode in [
        Composition::Greedy,
        Composition::Balanced,
        Composition::KnuthPlass,
    ] {
        let mut e = sample(&cap)?;
        e.point((48, 175), false)?;
        e.format(Format::Compose(mode))?;
        let initial = e.image()?;
        e.tab(false)?;
        assert_eq!(e.selection.1.source, P(1, 1));
        assert_eq!(e.selection.1.point.x.count(), 96);
        assert_eq!(body(&e)?, format!("\t{STORY}"));
        e.tab(false)?;
        assert_eq!(e.selection.1.point.x.count(), 144);
        e.edit(Command::Text("Hi"))?;
        assert_eq!(body(&e)?, format!("\t\tHi{STORY}"));
        e.history(false)?;
        e.edit(Command::Backspace)?;
        assert_eq!(body(&e)?, format!("\t{STORY}"));
        e.history(false)?;
        assert_eq!(body(&e)?, format!("\t\t{STORY}"));
        e.history(true)?;
        e.tab(true)?;
        assert_eq!(initial, e.image()?);
        e.key(Key::Next, false)?;
        e.key(Key::Next, false)?;
        let before = e.selection.1.point.x;
        e.tab(false)?;
        assert_eq!(e.selection.1.point.x.count(), 96);
        assert_eq!(body(&e)?, STORY.replacen("By", "By\t", 1));
        e.key(Key::Previous, false)?;
        assert_eq!(before, e.selection.1.point.x);
        e.edit(Command::Delete)?;
        assert_eq!(body(&e)?, STORY);
        assert_eq!(e.state()?.1.first, Some(Length::ZERO));
    }
    Ok(())
}
#[test]
fn inline_tab_selection_and_justification() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.click((56, 175), false, 2)?;
    e.tab(false)?;
    assert_eq!(body(&e)?, STORY.replacen("By", "\t", 1));
    e.history(false)?;
    assert_eq!(body(&e)?, STORY);
    e.key(Key::Next, false)?;
    e.edit(Command::Text(" a"))?;
    e.tab(false)?;
    let at = e.selection.1.source;
    e.format(Format::Align(Alignment::Justified))?;
    for mode in [
        Composition::Greedy,
        Composition::Balanced,
        Composition::KnuthPlass,
    ] {
        e.format(Format::Compose(mode))?;
        assert_eq!(e.selection.1.point.x.count(), 96);
        let y = e.selection.1.point.y.count() - 5;
        e.point((96, y as u32), false)?;
        assert_eq!(e.selection.1.source, at);
    }
    Ok(())
}
