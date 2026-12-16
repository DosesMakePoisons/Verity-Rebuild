//! Reverse edits must project to the requested grid cell. Child offsets remain typed.
//! Used by: cargo test.
use verity_numbers::{
    angle::Angle, child_steps::ChildSteps, length::Length, ratio::Ratio, skew::Skew,
};
use verity_shapes::{Chain, Coordinates, Failure, GridLevel, Level, Point, place_across};
fn level() -> Result<Level, Failure> {
    Ok(Level {
        x: Ratio::new(1, 1)?,
        y: Ratio::new(1, 1)?,
        skew: Skew::new(0)?,
        angle: Angle::new(0)?,
        offset: (Length::ZERO, Length::ZERO),
    })
}
#[test]
fn inverse_requires_exact_reprojection() -> Result<(), Failure> {
    let mut a = level()?;
    a.angle = Angle::new(30_000_000_000)?;
    a.offset = (Length::new(123)?, Length::new(-78)?);
    a.skew = Skew::new(7_000_000_000)?;
    let mut b = level()?;
    b.x = Ratio::new(-5, 2)?;
    b.y = Ratio::new(3, 1)?;
    let levels = [a, b];
    let t = Chain::new(&levels)?;
    let start = Point::new(Length::new(115)?, Length::new(-144)?);
    let target = t.place(start)?.point;
    assert_eq!(t.inverse_candidate(target)?, start);
    b.x = Ratio::new(0, 1)?;
    assert_eq!(
        Chain::new(&[b])?.inverse_candidate(target),
        Err(Failure::Singular)
    );
    b.x = Ratio::new(2, 1)?;
    let cell = Point::new(Length::new(1)?, Length::new(1)?);
    assert_eq!(
        Chain::new(&[b])?.inverse_candidate(cell),
        Err(Failure::OffGrid)
    );
    Ok(())
}
#[test]
fn child_grid_through_parent_without_double_rounding() -> Result<(), Failure> {
    let unit = Length::new(1)?;
    let sub = ChildSteps::new(1)?;
    let common = level()?;
    let child = Coordinates::Child(sub, sub.negate());
    let parent = Coordinates::Units(unit, unit.negate());
    let up = GridLevel {
        scale: (common.x, common.y),
        angle: common.angle,
        skew: common.skew,
        offset: parent,
    };
    let down = GridLevel {
        offset: child,
        ..up
    };
    let answer = place_across(child, &[up, down])?;
    assert_eq!(answer.child_levels, [1]);
    let count = ChildSteps::new(1002)?;
    assert_eq!(answer.position, Coordinates::Child(count, count.negate()));
    assert_eq!(
        place_across(parent, &[down, up])?.position,
        Coordinates::Units(Length::new(2)?, Length::new(-2)?)
    );
    assert_eq!(place_across(child, &[])?.position, child);
    Ok(())
}
