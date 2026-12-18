use super::*;
#[test]
fn backspace_removes_indent_before_joining() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.point((48, 175), false)?;
    e.format(Format::First(18))?;
    assert_eq!(e.selection.1.point.x.count(), 66);
    e.edit(Command::Backspace)?;
    assert_eq!(e.selection.1.source, P(1, 0));
    assert_eq!(e.selection.1.point.x.count(), 48);
    e.history(false)?;
    assert_eq!(e.selection.1.point.x.count(), 66);
    Ok(())
}
#[test]
fn reverse_selection_all_modes_and_clear() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.point((490, 175), false)?;
    e.point((54, 175), true)?;
    let span = e.range();
    assert!(e.paragraph_count() >= 3);
    for f in [
        Format::Left(8),
        Format::First(18),
        Format::Right(4),
        Format::ResetIndents,
    ] {
        e.format(f)?;
    }
    for mode in [
        Composition::Balanced,
        Composition::KnuthPlass,
        Composition::Greedy,
    ] {
        e.format(Format::Compose(mode))?;
        assert_eq!(span, e.range());
        let read = ok(e.story.read(&e.story.stamp()))?;
        for (i, p) in read.paragraphs().iter().enumerate() {
            let selected = (span.0.0..span.0.0 + e.paragraph_count()).contains(&i);
            assert_eq!(
                p.local().composition,
                if selected { mode } else { Composition::Greedy }
            );
            assert_eq!(
                [p.local().first, p.local().start, p.local().end],
                [Some(Length::ZERO); 3]
            );
        }
        check_starts(&e)?;
    }
    Ok(())
}
fn check_starts(e: &Editor<'_>) -> Result<(), String> {
    let ui = e.current()?;
    for row in ui.layout().page_lines(e.page) {
        let c = ok(row)?.first;
        if c.source.0 > 0 {
            assert_eq!(c.point.x.count(), if c.frame.get() == 2 { 48 } else { 432 });
        }
    }
    Ok(())
}
