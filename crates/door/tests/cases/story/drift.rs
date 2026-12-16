//! X10. Check every moved revision and both directions through its history.
//! Used by: Door story acceptance tests.
use super::{
    A, Check, Error, Length, NonZeroU8, Overrides, Placement, Pos, Role, TextError, fixture, id,
    ok, open, range,
};
use std::sync::Arc;
use verity_door::story::{Attachment, Dependency as D, Paragraph, Story, View};

const STEPS: u16 = 1000;
const LEVEL: NonZeroU8 = NonZeroU8::MIN;

fn size(n: u16) -> Result<Length, String> {
    ok(Length::new(
        500_000_i64.checked_add(i64::from(n)).ok_or("size")?,
    ))
}

fn location(n: u16) -> (usize, usize) {
    if n.is_multiple_of(2) { (0, 1) } else { (1, 0) }
}

// The expected source and byte offsets come from the step number alone.
fn check(view: View<'_>, original: &[Arc<Paragraph>], n: u16) -> Check {
    let [moving, neighbour, fixed] = original else {
        return Err("setup".into());
    };
    let (at, other) = location(n);
    assert_eq!(view.paragraphs().len(), 3);
    assert!(std::ptr::eq(ok(view.paragraph(other))?, neighbour.as_ref()));
    assert!(std::ptr::eq(ok(view.paragraph(2))?, fixed.as_ref()));
    let p = ok(view.paragraph(at))?;
    assert!(p.same_paragraph(moving));
    assert_eq!(p.text(), format!("λ{n}xy"));
    assert_eq!(p.role(), Role::Heading(LEVEL));
    assert_eq!(
        p.local(),
        Overrides {
            first: Some(size(0)?.negate()),
            ..Overrides::default()
        }
    );
    assert_eq!(ok(view.resolved(at))?.formats.size, size(n)?);
    assert_eq!(
        view.headings()
            .map(|(l, h)| (l, h.text()))
            .collect::<Vec<_>>(),
        [(LEVEL, p.text())]
    );
    let offset = format!("λ{n}x").len();
    let asset = id(6)?;
    assert_eq!(
        p.attachments(),
        [
            (offset, Attachment::Note("note".into())),
            (offset, Attachment::Image(asset))
        ]
    );
    assert_eq!(
        view.placements().collect::<Vec<_>>(),
        [Placement {
            at: Pos(at, offset),
            slot: 1,
            asset
        }]
    );
    Ok(())
}

fn rewind(s: &mut Story<'_>, original: &[Arc<Paragraph>]) -> Check {
    for n in (0..STEPS).rev() {
        let old = s.stamp();
        assert!(ok(s.undo(&old))?);
        assert_eq!(s.read(&old).err(), Some(Error::Stale));
        let stamp = s.stamp();
        let (at, other) = location(n);
        let end = format!("λ{n}xy").len();
        let refused = [
            A::Move(at, other),
            A::Replace(Pos(other, 0), Pos(other, end), ""),
        ];
        assert_eq!(
            s.preview(&stamp, refused).err(),
            Some(Error::Text(TextError::AttachedContent))
        );
        check(ok(s.read(&stamp))?, original, n)?;
    }
    Ok(())
}

fn prepare(s: &mut Story<'_>) -> Check {
    let setup = ok(s.preview(
        &s.stamp(),
        [
            A::Split(Pos(0, 5)),
            A::Split(Pos(1, 1)),
            A::Role(0, Role::Heading(LEVEL)),
            A::HeadingSize(LEVEL, Some(size(0)?)),
            A::Format(
                0,
                Overrides {
                    first: Some(size(0)?.negate()),
                    ..Overrides::default()
                },
            ),
            A::Image(Pos(0, 4), id(6)?),
            A::Note(Pos(0, 4), "note"),
        ],
    ))?;
    assert!(ok(s.accept(setup))?);
    Ok(())
}

fn advance(s: &mut Story<'_>, original: &[Arc<Paragraph>], n: u16) -> Check {
    let old = s.stamp();
    let (to, from) = location(n);
    let previous = n.checked_sub(1).ok_or("step")?;
    let end = format!("λ{previous}").len();
    let prefix = format!("λ{n}");
    let group = ok(s.preview(
        &old,
        [
            A::Move(from, to),
            A::Replace(Pos(to, 0), Pos(to, end), &prefix),
            A::HeadingSize(LEVEL, Some(size(n)?)),
        ],
    ))?;
    check(group.proposed(), original, n)?;
    check(ok(s.read(&old))?, original, previous)?;
    assert!(ok(s.accept(group))?);
    assert_eq!(s.read(&old).err(), Some(Error::Stale));
    check(ok(s.read(&s.stamp()))?, original, n)?;
    Ok(())
}

#[test]
fn long_proof_x10_moved_headings_keep_exact_source_through_grouped_history() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let mut s = ok(capture.story(base, id(1)?, "λ0xyAB"))?;
    let start = ok(s.observe(&s.stamp(), &[D::Count, D::Paragraph(0), D::Format(0)]))?;
    prepare(&mut s)?;
    let initial = s.stamp();
    let original = ok(s.read(&initial))?.paragraphs().to_vec();
    check(ok(s.read(&initial))?, &original, 0)?;
    let selection = ok(s.select(&initial, &[range(0, 2)]))?;
    let pending = ok(s.replace(&selection, "z"))?;
    let stable = ok(s.observe(&initial, &[D::Count, D::Paragraph(2), D::Format(2)]))?;
    let outline = ok(s.observe(&initial, &[D::Headings]))?;
    let placements = ok(s.observe(&initial, &[D::Placements]))?;
    let sibling = ok(capture.story(base, id(1)?, "λ0xyAB"))?;
    assert_eq!(sibling.reusable(&stable), Err(Error::Stale));
    for n in 1..=STEPS {
        advance(&mut s, &original, n)?;
        assert!(ok(s.reusable(&stable))?);
        assert!(!ok(s.reusable(&outline))?);
        // Returning to paragraph zero recovers the placement until the prefix grows.
        assert_eq!(ok(s.reusable(&placements))?, n.is_multiple_of(2) && n < 10);
    }
    let last = s.stamp();
    let final_reads = ok(s.observe(&last, &[D::Headings, D::Format(0), D::Placements]))?;
    rewind(&mut s, &original)?;
    assert!(ok(s.reusable(&outline))?);
    assert!(ok(s.reusable(&placements))?);
    assert_eq!(s.read(&initial).err(), Some(Error::Stale));
    assert_eq!(s.fragments(&selection).err(), Some(Error::Stale));
    assert_eq!(s.accept(pending), Err(Error::Stale));
    for n in 1..=STEPS {
        let old = s.stamp();
        assert!(ok(s.redo(&old))?);
        assert_eq!(s.undo(&old), Err(Error::Stale));
        check(ok(s.read(&s.stamp()))?, &original, n)?;
    }
    assert!(!ok(s.redo(&s.stamp()))?);
    assert!(ok(s.reusable(&final_reads))?);
    assert_eq!(s.read(&last).err(), Some(Error::Stale));
    rewind(&mut s, &original)?;
    assert!(ok(s.undo(&s.stamp()))?);
    assert!(!ok(s.undo(&s.stamp()))?);
    assert_eq!(ok(ok(s.read(&s.stamp()))?.paragraph(0))?.text(), "λ0xyAB");
    assert!(ok(s.reusable(&start))?);
    assert_eq!(s.stamp().base(), base);
    Ok(())
}
