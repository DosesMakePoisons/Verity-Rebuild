//! Selection scope, preview isolation and sparse local changes.
//! Used by: public story tests.
use super::{
    A, Check, Error, Length, NonZeroU8, Overrides, Pos, Role, Span, fixture, id, ok, open, range,
};
use std::sync::Arc;

#[test]
fn scopes_use_half_open_ends_and_visit_each_paragraph_once() -> Check {
    let (c, b) = open(&fixture("shared"))?;
    let mut s = ok(c.story(b, id(1)?, "abcd"))?;
    let size = ok(Length::new(333_333))?;
    let local = Overrides {
        size: Some(size),
        ..Overrides::default()
    };
    let setup = ok(s.preview(
        &s.stamp(),
        [
            A::Copy(0, 1),
            A::Copy(0, 2),
            A::Copy(0, 3),
            A::Format(1, local),
        ],
    ))?;
    assert!(ok(s.accept(setup))?);
    let stamp = s.stamp();
    let sel = ok(s.select(
        &stamp,
        &[
            Span(Pos(3, 0), Pos(3, 0)),
            Span(Pos(2, 0), Pos(0, 3)),
            range(0, 1),
        ],
    ))?;
    assert_eq!(sel.paragraph_indices().collect::<Vec<_>>(), [0, 1, 3]);
    let mut calls = vec![];
    let plan = ok(s.format_selected(&sel, |mut f| {
        calls.push(f.size);
        f.first = Some(size.negate());
        f
    }))?;
    assert_eq!(calls, [None, Some(size), None]);
    let v = plan.proposed();
    let old = ok(s.read(&stamp))?;
    assert_eq!(ok(v.paragraph(1))?.local().size, Some(size));
    assert_eq!(ok(v.paragraph(3))?.local().first, Some(size.negate()));
    assert_eq!(ok(old.paragraph(3))?.local().first, None);
    assert!(std::ptr::eq(ok(old.paragraph(2))?, ok(v.paragraph(2))?));
    assert!(ok(s.accept(plan))?);
    let stale = s.format_selected(&sel, |f| {
        calls.clear();
        f
    });
    assert_eq!(stale.err(), Some(Error::Stale));
    assert_eq!(calls.len(), 3);
    assert!(ok(s.undo(&s.stamp()))?);
    assert_eq!(ok(ok(s.read(&s.stamp()))?.paragraph(1))?.local(), local);
    Ok(())
}

#[test]
fn rejected_bulk_preserves_the_original_and_redo() -> Check {
    let (c, b) = open(&fixture("shared"))?;
    let mut s = ok(c.story(b, id(1)?, "abcd"))?;
    let setup = ok(s.preview(&s.stamp(), [A::Split(Pos(0, 2)), A::Split(Pos(1, 0))]))?;
    assert!(ok(s.accept(setup))?);
    let spans = [Span(Pos(2, 1), Pos(0, 1))];
    let sel = ok(s.select(&s.stamp(), &spans))?;
    let role = Role::Heading(NonZeroU8::MIN);
    let plan = ok(s.role_selected(&sel, role))?;
    assert_eq!(plan.proposed().headings().count(), 3);
    assert!(ok(s.accept(plan))?);
    assert!(ok(s.undo(&s.stamp()))?);
    assert_eq!(s.role_selected(&sel, role).err(), Some(Error::Stale));
    let sel = ok(s.select(&s.stamp(), &spans))?;
    let before = ok(s.read(&s.stamp()))?.paragraphs().to_vec();
    let mut sizes = [
        ok(Length::new(400_000))?,
        ok(Length::new(500_000))?,
        Length::ZERO,
    ]
    .into_iter();
    assert!(
        s.format_selected(&sel, |mut f| {
            f.size = sizes.next();
            f
        })
        .is_err()
    );
    assert!(sizes.next().is_none());
    let noop = ok(s.format_selected(&sel, |f| f))?;
    assert!(
        before
            .iter()
            .zip(noop.proposed().paragraphs())
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    assert!(!ok(s.accept(noop))?);
    assert!(ok(s.redo(&s.stamp()))?);
    assert_eq!(ok(s.read(&s.stamp()))?.headings().count(), 3);
    Ok(())
}

#[test]
fn heading_reflow_borrows_the_reviewed_source_and_undo_restores_spacing() -> Check {
    use verity_door::story::measure::{Boundary, Retarget};
    let (c, b) = open(&fixture("shared"))?;
    let mut s = ok(c.story(b, id(1)?, "abcdxyz"))?;
    let setup = ok(s.preview(
        &s.stamp(),
        [
            A::Split(Pos(0, 4)),
            A::Role(0, Role::Heading(NonZeroU8::MIN)),
        ],
    ))?;
    assert!(ok(s.accept(setup))?);
    let old = ok(s.read(&s.stamp()))?;
    assert_eq!(
        old.measure(2).err(),
        Some(Error::Text(super::TextError::MissingParagraph))
    );
    let first = ok(old.measure(0))?;
    assert!(std::ptr::eq(first.paragraph(), ok(old.paragraph(0))?));
    let breaks = ok(first.breaks(&[2]))?;
    let before = ok(old.spacing(1, Boundary::Within))?;
    let size = ok(Length::new(700_000))?;
    let plan = ok(s.preview(
        &s.stamp(),
        [
            A::HeadingSize(NonZeroU8::MIN, Some(size)),
            A::Format(
                0,
                Overrides {
                    after: Some(size),
                    ..Overrides::default()
                },
            ),
        ],
    ))?;
    let v = plan.proposed();
    let measured = ok(v.measure(0))?;
    assert_eq!(measured.formats().size, size);
    assert_eq!(
        breaks.compare(0, &ok(measured.breaks(&[1, 2]))?),
        Ok(Retarget::Exact(1))
    );
    assert_eq!(ok(v.spacing(1, Boundary::Natural))?.applied, Length::ZERO);
    assert_eq!(ok(v.spacing(1, Boundary::Within))?.after, Some(size));
    assert!(ok(s.accept(plan))?);
    assert!(ok(s.undo(&s.stamp()))?);
    assert_eq!(
        ok(ok(s.read(&s.stamp()))?.spacing(1, Boundary::Within))?,
        before
    );
    Ok(())
}

#[test]
fn offscreen_bulk_matches_explicit_actions_and_leaves_unread_results_reusable() -> Check {
    use verity_door::story::Dependency;
    let (c, b) = open(&fixture("shared"))?;
    let mut s = ok(c.story(b, id(1)?, "abc"))?;
    let init = ok(s.preview(&s.stamp(), (1..4000).map(|i| A::Copy(0, i))))?;
    assert!(ok(s.accept(init))?);
    let stamp = s.stamp();
    let stable = ok(s.observe(
        &stamp,
        &[
            Dependency::Count,
            Dependency::Paragraph(1000),
            Dependency::Format(1000),
        ],
    ))?;
    let changed = ok(s.observe(&stamp, &[Dependency::Format(3999)]))?;
    let spans = [
        Span(Pos(3999, 3), Pos(2000, 0)),
        Span(Pos(0, 0), Pos(1000, 0)),
    ];
    let sel = ok(s.select(&stamp, &spans))?;
    let size = ok(Length::new(580_123))?;
    let update = |f: Overrides| Overrides {
        size: Some(size),
        ..f
    };
    let bulk = ok(s.format_selected(&sel, update))?;
    let direct = ok(s.preview(
        &stamp,
        (0..1000)
            .chain(2000..4000)
            .map(|i| A::Format(i, update(Overrides::default()))),
    ))?;
    let paired = bulk
        .proposed()
        .paragraphs()
        .iter()
        .zip(direct.proposed().paragraphs());
    assert!(
        paired
            .into_iter()
            .all(|(a, b)| a.same_paragraph(b) && a.local() == b.local() && a.text() == b.text())
    );
    assert!(ok(s.accept(bulk))?);
    assert_eq!(s.accept(direct), Err(Error::Stale));
    assert!(ok(s.reusable(&stable))?);
    assert!(!ok(s.reusable(&changed))?);
    assert!(ok(s.undo(&s.stamp()))?);
    assert!(ok(s.reusable(&changed))?);
    Ok(())
}
