//! Check exact coordinates and the distinction between storage and drawing.
//! Used by: cargo test.

use verity_numbers::decimal::Decimal;
use verity_numbers::length::Length;
use verity_numbers::measure::{UNITS_PER_INCH, UNITS_PER_MILLIMETRE, UNITS_PER_POINT};
use verity_numbers::quarter_turn::QuarterTurns;
use verity_numbers::refusal::Refusal as NumberError;
use verity_numbers::rounding::{Cause, Direction, Rounding};
use verity_shapes::{Page, Point, Rectangle, Refusal, Shape, Size};

const LIMIT: i64 = 9_007_199_254_740_991;

#[test]
fn one_inch_three_ways() -> Result<(), NumberError> {
    let rule = Rounding {
        direction: Direction::Nearest,
        cause: Cause::Typed,
    };
    let inch = Decimal::new(1, 0)?.to_length(UNITS_PER_INCH, rule)?;
    assert_eq!(
        inch,
        Decimal::new(254, 1)?.to_length(UNITS_PER_MILLIMETRE, rule)?
    );
    assert_eq!(inch, Decimal::new(72, 0)?.to_length(UNITS_PER_POINT, rule)?);
    let point = Point::<Page>::new(inch.result(), Length::ZERO);
    assert_eq!(point.x.count(), 3_657_600);
    assert_eq!(size_of_val(&point), size_of::<[Length; 2]>());
    Ok(())
}

#[test]
fn exact_shifts_or_no_point() -> Result<(), NumberError> {
    let low = Length::new(-LIMIT)?;
    let high = Length::new(LIMIT)?;
    let one = Length::new(1)?;
    let p = Point::<Page>::new(high, low);
    assert_eq!(p.shifted(one, one), Err(NumberError::LengthRange));
    assert_eq!(
        p.shifted(one.negate(), one.negate()),
        Err(NumberError::LengthRange)
    );
    assert_eq!(
        p.shifted(low, high)?,
        Point::new(Length::ZERO, Length::ZERO)
    );
    assert_eq!(p.shifted(one.negate(), one)?.shifted(one, one.negate())?, p);
    Ok(())
}

#[test]
fn quarter_turns_at_extremes() -> Result<(), NumberError> {
    for x in [-LIMIT, -23, 0, 3, LIMIT] {
        for y in [-LIMIT, -1, 0, 11, LIMIT] {
            let a = Length::new(x)?;
            let b = Length::new(y)?;
            let p: Point = Point::new(a, b);
            let q = p.turned(QuarterTurns::One);
            assert_eq!(q, Point::new(b.negate(), a));
            assert_eq!(q.turned(QuarterTurns::Three), p);
            assert_eq!(
                p.turned(QuarterTurns::Two),
                Point::new(a.negate(), b.negate())
            );
            assert_eq!(p.turned(QuarterTurns::Zero), p);
        }
    }
    Ok(())
}

#[test]
fn positive_dimensions_keep_the_requested_radius() -> Result<(), NumberError> {
    let a = Length::new(1)?;
    let b = Length::new(7)?;
    for invalid in [Length::ZERO, a.negate()] {
        assert_eq!(Size::new(invalid, b), Err(Refusal::EmptySize));
        assert_eq!(Size::new(a, invalid), Err(Refusal::EmptySize));
    }
    let size = Size::new(a, b);
    assert_eq!(size.map(|s| (s.width(), s.height())), Ok((a, b)));
    let big = Length::new(LIMIT)?;
    for radius in [Length::ZERO, a, big] {
        let rect = size.and_then(|s| Rectangle::new(s, radius));
        assert_eq!(rect.map(Rectangle::size), size);
        assert_eq!(rect.map(Rectangle::radius), Ok(radius));
        assert_ne!(rect.map(Shape::Rectangle), size.map(Shape::Ellipse));
    }
    assert_eq!(
        size.and_then(|s| Rectangle::new(s, a.negate())),
        Err(Refusal::NegativeRadius)
    );
    Ok(())
}

#[test]
fn independent_grid_for_mixed_shifts() -> Result<(), NumberError> {
    let values = [-LIMIT, -1, 0, 1, LIMIT];
    for x in values {
        for y in values {
            check_shifts(x, y, &values)?;
        }
    }
    Ok(())
}

fn check_shifts(x: i64, y: i64, values: &[i64]) -> Result<(), NumberError> {
    let p: Point = Point::new(Length::new(x)?, Length::new(y)?);
    for &dx in values {
        for &dy in values {
            let target = x
                .checked_add(dx)
                .zip(y.checked_add(dy))
                .filter(in_range)
                .ok_or(NumberError::LengthRange);
            assert_eq!(
                p.shifted(Length::new(dx)?, Length::new(dy)?)
                    .map(|q| (q.x.count(), q.y.count())),
                target
            );
        }
    }
    Ok(())
}

fn in_range(&(x, y): &(i64, i64)) -> bool {
    let domain = -LIMIT..=LIMIT;
    domain.contains(&x) && domain.contains(&y)
}
