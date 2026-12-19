//! Check the origin, exact walk, mixed path streams and analytic extrema.
//! Used by: cargo test.

use verity_numbers::{
    angle::Angle, length::Length, ratio::Ratio, refusal::Refusal, rounding::Cause, skew::Skew,
};
use verity_shapes::{
    Bounds, Chain, Failure, Level, Packed, Page, Path, Piece, Point, Rectangle, Shape, Size,
};

fn point(x: i64, y: i64) -> Result<Point, Failure> {
    Ok(Point::new(Length::new(x)?, Length::new(y)?))
}
fn page(x: i64, y: i64) -> Result<Point<Page>, Failure> {
    Ok(Point::new(Length::new(x)?, Length::new(y)?))
}
fn level(angle: i64) -> Result<Level, Failure> {
    Ok(Level {
        x: Ratio::new(1, 1)?,
        y: Ratio::new(1, 1)?,
        angle: Angle::new(angle)?,
        skew: Skew::new(0)?,
        offset: (Length::ZERO, Length::ZERO),
    })
}
fn size(x: i64, y: i64) -> Result<Size, Failure> {
    Size::new(Length::new(x)?, Length::new(y)?).map_err(|_| Failure::Range)
}
fn edges(a: i64, b: i64, c: i64, d: i64) -> Result<Bounds, Failure> {
    Ok(Bounds {
        low: page(a, b)?,
        high: page(c, d)?,
    })
}

#[test]
fn intermediate_fractions_and_top_origin() -> Result<(), Failure> {
    let mut half = level(0)?;
    half.x = Ratio::new(1, 2)?;
    half.offset = (Length::new(10)?, Length::new(4)?);
    let start = point(-1, 3)?;
    assert_eq!(Chain::new(&[half])?.place(start)?.point, page(9, 7)?);
    let mut outer = level(90_000_000_000)?;
    outer.x = Ratio::new(2, 1)?;
    outer.y = Ratio::new(-3, 1)?;
    outer.offset = (Length::new(100)?, Length::new(-9)?);
    let placed = Chain::new(&[half, outer])?.place(start)?;
    assert_eq!(placed.point, page(121, 10)?);
    assert!(placed.steps.is_empty());
    assert_eq!(
        placed.exact_walk.map(|p| p.0.cause()),
        Some(Cause::ParentGrid)
    );
    Ok(())
}

#[test]
fn overflow_and_near_singular_skew() -> Result<(), Failure> {
    let mut large = level(0)?;
    large.x = Ratio::new(2, 1)?;
    let limit = 9_007_199_254_740_991;
    let p = point(limit, 0)?;
    let answer = Chain::new(&[large])?.place(p);
    assert!(matches!(answer, Err(Failure::Number(Refusal::LengthRange))));
    large.offset.0 = Length::new(-limit)?;
    assert_eq!(Chain::new(&[large])?.place(p)?.point, page(limit, 0)?);
    let mut near = level(0)?;
    near.skew = Skew::new(89_999_999_999)?;
    assert_eq!(
        Chain::new(&[near])?.place(point(0, 1)?)?.point,
        page(57_295_779_513, 1)?
    );
    // N6, ruled 2026-12-19: the sine of 30 degrees is exactly a half, which rounds away
    // from zero.
    assert_eq!(
        Chain::new(&[level(30_000_000_000)?])?
            .place(point(1, 0)?)
            .map(|placed| placed.point),
        Ok(page(1, 1)?)
    );
    Ok(())
}

#[test]
fn fallback_before_a_reflection() -> Result<(), Failure> {
    let mut tiny = level(0)?;
    tiny.x = Ratio::new(7_968_000_000_000_000_001, 8_000_000_000_000_000_001)?;
    let mut flip = level(90_000_000_000)?;
    flip.x = Ratio::new(-1, 1)?;
    let levels = [tiny, tiny, tiny, flip];
    let chain = Chain::new(&levels)?;
    let start = point(17, 7)?;
    let result = chain.place(start)?;
    assert_eq!(result.point, page(-7, -17)?);
    assert_eq!(result.steps.len(), 2);
    let step = result.steps.first().ok_or(Failure::Range)?;
    assert_eq!(step.level, 1);
    assert!(!step.vertical);
    assert_eq!(step.rounding.cause(), Cause::WorkingLimit);
    let pieces = [Piece::Line(start)];
    let run = Path::new(start, &pieces, true).map_err(|_| Failure::Range)?;
    let b = chain.bounds(Shape::Path(run))?;
    assert_eq!(b, edges(-7, -17, -7, -14)?);
    Ok(())
}

#[test]
fn skew_order_and_elliptical_extents() -> Result<(), Failure> {
    let turn = level(30_000_000_000)?;
    let mut skew = turn;
    skew.x = Ratio::new(3, 2)?;
    skew.y = Ratio::new(2, 3)?;
    skew.skew = Skew::new(10_000_000_000)?;
    skew.offset = (Length::new(100)?, Length::new(-200)?);
    let result = Chain::new(&[skew])?.place(point(1000, 1000)?)?;
    assert_eq!(result.point, page(1168, 1186)?);
    assert!(result.exact_walk.is_none());
    let wide = size(200, 100)?;
    let levels = [turn];
    let chain = Chain::new(&levels)?;
    assert_eq!(chain.bounds(Shape::Ellipse(wide)), edges(-29, 27, 152, 160));
    let rect = Rectangle::new(wide, Length::new(30)?).map_err(|_| Failure::Range)?;
    assert_eq!(
        chain.bounds(Shape::Rectangle(rect)),
        edges(-40, 10, 163, 176)
    );
    let huge = Rectangle::new(size(101, 101)?, Length::new(300)?).map_err(|_| Failure::Range)?;
    assert_eq!(
        chain.bounds(Shape::Rectangle(huge)),
        chain.bounds(Shape::Ellipse(huge.size()))
    );
    assert_eq!(huge.radius().count(), 300);
    Ok(())
}

#[test]
fn cubic_and_quadratic_extrema() -> Result<(), Failure> {
    let a = point(0, 0)?;
    let pieces = [
        Piece::Quadratic(point(5, 20)?, point(10, 0)?),
        Piece::Cubic(point(10, -40)?, point(20, -40)?, point(20, 0)?),
    ];
    let p = Path::new(a, &pieces, false).map_err(|_| Failure::Range)?;
    let result = Chain::new(&[])?.bounds(Shape::Path(p))?;
    assert_eq!(result, edges(0, -30, 20, 10)?);
    Ok(())
}

#[test]
fn compound_sequence_survives_packing() -> Result<(), Failure> {
    let start = point(9, -6)?;
    let first = point(-12, 44)?;
    let second = point(54, 98)?;
    let pieces = [
        Piece::Line(first),
        Piece::Cubic(start, second, start),
        Piece::Quadratic(first, first),
        Piece::Line(start),
    ];
    let levels = [level(27_000_000_000)?, level(-84_000_000_000)?];
    let chain = Chain::new(&levels)?;
    for closed in [true, false] {
        let run = Path::new(start, &pieces, closed).map_err(|_| Failure::Range)?;
        let compact = Packed::from_path(run);
        assert_eq!(compact.start(), start);
        assert_eq!(compact.counts(), (4, 7));
        assert_eq!(compact.is_closed(), closed);
        assert!(compact.pieces().eq(pieces));
        assert_eq!(
            chain.packed_bounds(&compact)?,
            chain.bounds(Shape::Path(run))?
        );
    }
    Ok(())
}

#[test]
fn identity_ellipse_and_repeated_reflections() -> Result<(), Failure> {
    assert_eq!(
        Chain::new(&[])?.bounds(Shape::Ellipse(size(9, 13)?))?,
        edges(0, 0, 9, 13)?
    );
    let mut tiny = level(0)?;
    tiny.x = Ratio::new(7_968_000_000_000_000_001, 8_000_000_000_000_000_001)?;
    let mut flip = level(-90_000_000_000)?;
    flip.x = Ratio::new(-1, 1)?;
    let start = point(17, 7)?;
    let pieces = [Piece::Line(start)];
    let run = Path::new(start, &pieces, true).map_err(|_| Failure::Range)?;
    let levels = [tiny, tiny, tiny, flip];
    assert_eq!(
        Chain::new(&levels)?.bounds(Shape::Path(run))?,
        edges(7, 14, 7, 17)?
    );
    Ok(())
}

// X10, Wlk 2. Each prefix turns the same authored box another quarter turn.
#[test]
fn long_proof_x10_quarter_turns() -> Result<(), Failure> {
    let rect = Rectangle::new(size(9, 13)?, Length::ZERO).map_err(|_| Failure::Range)?;
    let shape = Shape::Rectangle(rect);
    let start = edges(0, 0, 9, 13)?;
    let quadrants = [
        edges(-13, 0, 0, 9)?,
        edges(-9, -13, 0, 0)?,
        edges(0, -9, 13, 0)?,
        start,
    ];
    let turn = level(90_000_000_000)?;
    let mut levels = Vec::new();
    for expected in quadrants.into_iter().cycle().take(400) {
        levels.push(turn);
        assert_eq!(
            Chain::new(&levels)?.bounds(shape)?,
            expected,
            "turn {}",
            levels.len()
        );
    }
    assert_eq!(Chain::new(&[])?.bounds(shape)?, start);
    Ok(())
}

// X10, X9. Carry the inverse edit into the next move. Both axes stay on the
// scale's exact lattice throughout, so any change of a single unit is a failure.
#[test]
fn long_proof_x10_moves_and_zoom() -> Result<(), Failure> {
    let zoom = Level {
        x: Ratio::new(3, 2)?,
        y: Ratio::new(3, 2)?,
        offset: (Length::new(-7)?, Length::new(5)?),
        ..level(0)?
    };
    let levels = [zoom];
    let chain = Chain::new(&levels)?;
    let start = point(10, -12)?;
    let mut current = start;
    // At zoom 3/2 the start maps to (8, -13) and every outward move adds (6, -9).
    let outward = (1_i64..=400).map(|n| (4, -6, n));
    let returning = (0_i64..400).rev().map(|n| (-4, 6, n));
    for (dx, dy, n) in outward.chain(returning) {
        current = current.shifted(Length::new(dx)?, Length::new(dy)?)?;
        let x = n
            .checked_mul(6)
            .and_then(|v| v.checked_add(8))
            .ok_or(Failure::Range)?;
        let y = n
            .checked_mul(-9)
            .and_then(|v| v.checked_sub(13))
            .ok_or(Failure::Range)?;
        let placed = chain.place(current)?;
        assert_eq!(placed.point, page(x, y)?, "move {dx}, {n}");
        assert!(placed.steps.is_empty());
        let recovered = chain.inverse_candidate(placed.point)?;
        assert_eq!(recovered, current, "inverse {dx}, {n}");
        current = recovered;
    }
    assert_eq!(current, start);
    Ok(())
}

// X10, Chi 12. Rounding at the parent would erase the seven child steps.
#[test]
fn long_proof_x10_grid_nesting() -> Result<(), Failure> {
    use verity_numbers::{child_steps::ChildSteps, rounding::Loss};
    use verity_shapes::{Coordinates, GridLevel, place_across};

    let seven = ChildSteps::new(7)?;
    let start = Coordinates::Child(seven, seven.negate());
    let five = Length::new(5)?;
    let offset = ChildSteps::new(-15_000)?;
    let third = Ratio::new(1, 3)?;
    let triple = Ratio::new(3, 1)?;
    let parent = GridLevel {
        scale: (third, third),
        angle: Angle::new(0)?,
        skew: Skew::new(0)?,
        offset: Coordinates::Units(five, five.negate()),
    };
    let child = GridLevel {
        scale: (triple, triple),
        offset: Coordinates::Child(offset, offset.negate()),
        ..parent
    };
    let mut levels = Vec::new();
    let mut children = Vec::new();
    for depth in 1..=300 {
        let (position, top, bottom) = if depth % 2 == 1 {
            levels.push(parent);
            (parent.offset, -7, 3000)
        } else {
            children.push(levels.len());
            levels.push(child);
            (start, 0, 1)
        };
        let result = place_across(start, &levels)?;
        assert_eq!(result.position, position, "level {depth}");
        assert_eq!(result.child_levels, children, "level {depth}");
        assert!(result.earlier.is_empty(), "level {depth}");
        let Some((Loss::Exact(x), Loss::Exact(y))) = result.losses else {
            return Err(Failure::Uncertain);
        };
        assert_eq!((x.top(), x.bottom()), (top, bottom), "level {depth}");
        assert_eq!((y.top(), y.bottom()), (-top, bottom), "level {depth}");
    }
    Ok(())
}

// X10, X12. Unique widths distinguish the sources even if two heights coincide.
// Reuse each rectangle after all the others have passed through the same chain.
#[test]
fn long_proof_x10_interleaved_boxes() -> Result<(), Failure> {
    let levels = [level(90_000_000_000)?];
    let chain = Chain::new(&levels)?;
    let mut seed = 0x8b71_3cd9_u32;
    let mut first = Vec::new();
    for width in 1..=1000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let height = i64::from(seed >> 16) + 1;
        let rectangle =
            Rectangle::new(size(width, height)?, Length::ZERO).map_err(|_| Failure::Range)?;
        let bounds = chain.bounds(Shape::Rectangle(rectangle))?;
        assert_eq!(bounds, edges(-height, 0, 0, width)?, "width {width}");
        first.push((rectangle, bounds, width, height));
    }
    let identity = Chain::new(&[])?;
    for (rectangle, bounds, width, height) in first {
        let shape = Shape::Rectangle(rectangle);
        assert_eq!(chain.bounds(shape)?, bounds, "repeated width {width}");
        assert_eq!(
            identity.bounds(shape)?,
            edges(0, 0, width, height)?,
            "source width {width}"
        );
    }
    Ok(())
}

#[test]
fn wide_grid_crossing_rounds_only_at_destination() -> Result<(), Failure> {
    use verity_numbers::child_steps::ChildSteps;
    use verity_shapes::{Coordinates, GridLevel, place_across};
    let n = 1_i64 << 60;
    let r = Ratio::new(n, n + 1)?;
    let units =
        |a, b| -> Result<_, Failure> { Ok(Coordinates::Units(Length::new(a)?, Length::new(b)?)) };
    let child = |a, b| -> Result<_, Failure> {
        Ok(Coordinates::Child(ChildSteps::new(a)?, ChildSteps::new(b)?))
    };
    for (from, offset, expected) in [
        (units(1, -1)?, child(7, -7)?, child(1007, -1007)?),
        (child(1000, -1000)?, units(7, -7)?, units(8, -8)?),
    ] {
        let result = place_across(
            from,
            &[GridLevel {
                angle: Angle::new(0)?,
                skew: Skew::new(0)?,
                scale: (r, r),
                offset,
            }],
        )?;
        assert_eq!(result.position, expected);
        assert!(result.earlier.is_empty());
        assert!(result.losses.is_some());
    }
    Ok(())
}
