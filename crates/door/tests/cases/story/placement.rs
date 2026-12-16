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
