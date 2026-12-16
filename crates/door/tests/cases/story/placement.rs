//! Page reads on a retained story.
//! Used by: integration tests.
use super::{A, Check, Length, Pos, fixture, id, ok, open};
#[test]
fn placement_checks_stamp_and_docket_even_for_unused_frames() -> Check {
    use std::num::NonZeroU64;
    use verity_door::story::{
        PlaceError,
        measure::Direction,
        placement::{Frame, Plan, Point, Size},
    };
    use verity_stand_in::StandIn;
    let (capture, base) = open(&fixture("shared"))?;
    let side = ok(Length::new(20_000_000))?;
    let frame = Frame {
        key: NonZeroU64::MIN,
        page: id(4)?,
        origin: Point::new(Length::ZERO, Length::ZERO),
        size: ok(Size::new(side, side))?,
        obstacles: &[],
    };
    let plan = ok(Plan::new(vec![frame], Direction::LeftToRight))?;
    let mut s = ok(capture.story(base, id(1)?, "alpha"))?;
    let stamp = s.stamp();
    assert_eq!(
        ok(ok(s.read(&stamp))?.resolved(0))?.formats.alignment,
        verity_document::Alignment::Centre
    );
    let rows = ok(s.place(&stamp, &plan, &StandIn))?.rows().to_vec();
    assert_eq!(rows.len(), 1);
    for page in [id(18)?, id(9)?, id(999)?] {
        let extra = Frame {
            key: NonZeroU64::new(2).ok_or("key")?,
            page,
            ..frame
        };
        let bad = ok(Plan::new(vec![frame, extra], Direction::LeftToRight))?;
        assert_eq!(
            s.place(&stamp, &bad, &StandIn).err(),
            Some(PlaceError::Page)
        );
    }
    let review = ok(s.preview(&stamp, [A::Replace(Pos(0, 0), Pos(0, 1), "X")]))?;
    assert!(ok(s.accept(review))?);
    assert_eq!(
        s.place(&stamp, &plan, &StandIn).err(),
        Some(PlaceError::Stale)
    );
    assert!(ok(s.undo(&s.stamp()))?);
    assert_eq!(
        s.place(&stamp, &plan, &StandIn).err(),
        Some(PlaceError::Stale)
    );
    assert_eq!(ok(s.place(&s.stamp(), &plan, &StandIn))?.rows(), rows);
    let indexed = capture.with_page_links();
    let fresh = ok(indexed.story(base, id(1)?, "alpha"))?;
    assert_eq!(
        ok(fresh.place(&fresh.stamp(), &plan, &StandIn))?.rows(),
        rows
    );
    Ok(())
}

#[test]
fn trial_and_grouped_selections_are_bound_to_one_story_revision() -> Check {
    use verity_door::story::{
        PlaceError,
        measure::Direction,
        placement::{Frame, Plan},
    };
    use verity_stand_in::StandIn;
    let (capture, base) = open(&fixture("shared"))?;
    let frame = sample()?;
    let make = |frames| ok(Plan::new(frames, Direction::LeftToRight));
    let plan = make(vec![frame])?;
    let mut story = ok(capture.story(base, id(1)?, "alpha"))?;
    let other = ok(capture.story(base, id(1)?, "alpha"))?;
    let stamp = story.stamp();
    let sel = ok(story.select(&stamp, &[super::range(5, 4), super::range(0, 1)]))?;
    check_groups(&story, &sel, &plan)?;
    let edit = ok(story.replace(&sel, "ZZ"))?;
    let stale = ok(story.replace(&sel, ""))?;
    assert_eq!(
        other.trial_place(&edit, &plan, &StandIn).err(),
        Some(PlaceError::Stale)
    );
    let bad = make(vec![Frame {
        page: id(18)?,
        ..frame
    }])?;
    assert_eq!(
        story.trial_place(&edit, &bad, &StandIn).err(),
        Some(PlaceError::Page)
    );
    let trial = ok(story.trial_place(&edit, &plan, &StandIn))?;
    assert_eq!(ok(trial.line(0))?.text, "ZZlphZZ");
    let rows = trial.rows().to_vec();
    assert_eq!(
        ok(ok(story.place(&stamp, &plan, &StandIn))?.line(0))?.text,
        "alpha"
    );
    assert!(ok(story.accept(edit))?);
    assert_eq!(
        ok(story.place(&story.stamp(), &plan, &StandIn))?.rows(),
        rows
    );
    assert_eq!(
        story.highlights(&sel, &plan, &StandIn),
        Err(PlaceError::Stale)
    );
    assert!(ok(story.undo(&story.stamp()))?);
    assert_eq!(
        story.trial_place(&stale, &plan, &StandIn).err(),
        Some(PlaceError::Stale)
    );
    assert!(ok(story.redo(&story.stamp()))?);
    assert_eq!(
        ok(story.place(&story.stamp(), &plan, &StandIn))?.rows(),
        rows
    );
    Ok(())
}

fn sample() -> Result<verity_door::story::placement::Frame<'static>, String> {
    use std::num::NonZeroU64;
    use verity_door::story::placement::{Frame, Point, Size};
    let side = ok(Length::new(20_000_000))?;
    let frame = Frame {
        key: NonZeroU64::MIN,
        page: id(4)?,
        origin: Point::new(Length::ZERO, Length::ZERO),
        size: ok(Size::new(side, side))?,
        obstacles: &[],
    };
    Ok(frame)
}
fn check_groups(
    story: &verity_door::story::Story<'_>,
    sel: &verity_door::story::Selection,
    plan: &verity_door::story::placement::Plan<'_>,
) -> Check {
    use verity_door::story::{
        PlaceError,
        measure::Direction,
        placement::{Error, Plan},
    };
    use verity_stand_in::StandIn;
    let make = |frames| ok(Plan::new(frames, Direction::LeftToRight));
    let groups = ok(story.highlights(sel, plan, &StandIn))?;
    assert_eq!(
        groups
            .iter()
            .flatten()
            .map(|h| (h.from.source, h.to.source))
            .collect::<Vec<_>>(),
        [(Pos(0, 0), Pos(0, 1)), (Pos(0, 4), Pos(0, 5))]
    );
    assert_eq!(
        story.highlights(sel, &make(vec![])?, &StandIn),
        Err(PlaceError::Layout(Error::Missing))
    );
    Ok(())
}
