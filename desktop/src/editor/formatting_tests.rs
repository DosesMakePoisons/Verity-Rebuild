use super::*;
use Format::*;
#[test]
fn inline_range_and_history() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.click((56, 175), false, 2)?;
    let before = e.image()?;
    let changes = [
        Family(2),
        Size(22),
        Color(3),
        Flag(1),
        Flag(2),
        Flag(4),
        Flag(8),
        Flag(16),
        Track(4),
    ];
    for f in changes {
        e.format(f)?;
    }
    let changed = e.image()?;
    assert!(before != changed);
    let p = ok(ok(e.story.read(&e.story.stamp()))?.paragraph(1))?;
    assert_eq!(
        p.ink()[0],
        Ink {
            family: 2,
            size: 22,
            color: 3,
            flags: 31,
            tracking: 4
        }
    );
    assert_eq!(p.ink()[2], Ink::default());
    for _ in changes {
        e.history(false)?;
    }
    assert!(e.image()? == before);
    for _ in changes {
        e.history(true)?;
    }
    assert!(e.image()? == changed);
    e.format(Clear)?;
    assert!(e.image()? == before);
    Ok(())
}
#[test]
fn typing_and_splits() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.point((48, 175), false)?;
    e.format(Flag(1))?;
    e.format(Family(6))?;
    e.edit(Command::Text("caf\u{e9}"))?;
    e.edit(Command::Break)?;
    e.edit(Command::Text("test"))?;
    let source = ok(e.story.read(&e.story.stamp()))?;
    assert_eq!(ok(source.paragraph(1))?.text(), "caf\u{e9}");
    assert_eq!(ok(source.paragraph(2))?.ink()[3].family, 6);
    assert_eq!(ok(source.paragraph(2))?.ink()[4], Ink::default());
    for _ in 0..3 {
        e.history(false)?;
    }
    assert_eq!(
        ok(ok(e.story.read(&e.story.stamp()))?.paragraph(1))?.text(),
        STORY
    );
    Ok(())
}
#[test]
fn paragraph_controls_and_atomic_overflow() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.point((48, 175), false)?;
    for f in [
        Leading(27),
        Left(12),
        Right(8),
        First(-4),
        Before(4),
        After(8),
        Align(Alignment::End),
        Align(Alignment::Justified),
        Compose(Composition::Balanced),
    ] {
        e.format(f)?;
    }
    let (_, f) = e.state()?;
    assert_eq!(f.first.unwrap().count(), -4);
    assert_eq!(f.composition, Composition::Balanced);
    assert_eq!(f.alignment, Some(Alignment::Justified));
    let ui = e.current()?;
    assert_eq!(ok(ui.layout().line(1))?.first.point.x.count(), 56);
    assert_eq!(ok(ui.layout().line(1))?.last.point.x.count(), 376);
    e.select_all()?;
    let before = e.image()?;
    let count = e.undo.len();
    assert!(e.format(Size(70)).is_err());
    assert_eq!(count, e.undo.len());
    assert!(before == e.image()?);
    Ok(())
}
#[test]
fn all_faces_and_sizes() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.click((56, 175), false, 2)?;
    for i in 0..crate::font::FAMILIES.len() {
        e.format(Family(i as u8))?;
        for f in [1, 2, 1, 2] {
            e.format(Flag(f))?;
            e.image()?;
        }
    }
    Ok(())
}
#[test]
fn balanced_changes_breaks_without_changing_source() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.select_all()?;
    let breaks = |e: &Editor<'_>| -> Result<Vec<P>, String> {
        Ok(e.current()?
            .layout()
            .rows()
            .iter()
            .map(|r| r.start)
            .collect())
    };
    let original = breaks(&e)?;
    e.format(Compose(Composition::Balanced))?;
    assert_ne!(breaks(&e)?, original);
    assert_eq!(
        ok(ok(e.story.read(&e.story.stamp()))?.paragraph(1))?.text(),
        STORY
    );
    e.history(false)?;
    assert_eq!(breaks(&e)?, original);
    Ok(())
}
