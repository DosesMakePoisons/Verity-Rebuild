//! Check the exact answers taught by the owner's ruling of 2026-12-19, "yes, teach Verity
//! the exact answers": the sine or cosine of an odd multiple of exactly 30 degrees is exactly
//! plus or minus a half, and the tangent of an exactly 45 degree skew is exactly one. A placed
//! coordinate that is then exactly a half rounds away from zero (N3, N6) rather than being
//! refused as uncertain. Every other angle keeps its behaviour.
//!
//! A positive angle turns the first axis toward the second (N6), so a turn by `a` takes
//! `(x, y)` to `(x cos a - y sin a, x sin a + y cos a)`. A level scales, skews along x, turns,
//! then translates; a skew `s` takes `(x, y)` to `(x + y tan s, y)`.
//! Used by: cargo test.

use verity_numbers::{angle::Angle, length::Length, ratio::Ratio, skew::Skew};
use verity_shapes::{Chain, Failure, Level, Page, Point};

/// A turn in nanodegrees, folded by whole turns; the authored point; the expected point.
type Turn = (i64, (i64, i64), (i64, i64));

/// A skew in nanodegrees; the vertical scale as top and bottom; the authored point; the
/// expected point.
type Slant = (i64, (i64, i64), (i64, i64), (i64, i64));

/// N6, ruled 2026-12-19. Each row has one coordinate that is exactly a half before rounding.
const THIRTY_FAMILY: [Turn; 50] = [
    (30_000_000_000, (1, 0), (1, 1)),
    (30_000_000_000, (-1, 0), (-1, -1)),
    (30_000_000_000, (3, 0), (3, 2)),
    (30_000_000_000, (0, 1), (-1, 1)),
    (30_000_000_000, (0, -1), (1, -1)),
    (30_000_000_000, (0, 3), (-2, 3)),
    (150_000_000_000, (1, 0), (-1, 1)),
    (150_000_000_000, (-1, 0), (1, -1)),
    (150_000_000_000, (3, 0), (-3, 2)),
    (150_000_000_000, (0, 1), (-1, -1)),
    (150_000_000_000, (0, -1), (1, 1)),
    (150_000_000_000, (0, 3), (-2, -3)),
    (210_000_000_000, (1, 0), (-1, -1)),
    (210_000_000_000, (-1, 0), (1, 1)),
    (210_000_000_000, (3, 0), (-3, -2)),
    (210_000_000_000, (0, 1), (1, -1)),
    (210_000_000_000, (0, -1), (-1, 1)),
    (210_000_000_000, (0, 3), (2, -3)),
    (330_000_000_000, (1, 0), (1, -1)),
    (330_000_000_000, (-1, 0), (-1, 1)),
    (330_000_000_000, (3, 0), (3, -2)),
    (330_000_000_000, (0, 1), (1, 1)),
    (330_000_000_000, (0, -1), (-1, -1)),
    (330_000_000_000, (0, 3), (2, 3)),
    (60_000_000_000, (1, 0), (1, 1)),
    (60_000_000_000, (-1, 0), (-1, -1)),
    (60_000_000_000, (3, 0), (2, 3)),
    (60_000_000_000, (0, 1), (-1, 1)),
    (60_000_000_000, (0, -1), (1, -1)),
    (60_000_000_000, (0, 3), (-3, 2)),
    (120_000_000_000, (1, 0), (-1, 1)),
    (120_000_000_000, (-1, 0), (1, -1)),
    (120_000_000_000, (3, 0), (-2, 3)),
    (120_000_000_000, (0, 1), (-1, -1)),
    (120_000_000_000, (0, -1), (1, 1)),
    (120_000_000_000, (0, 3), (-3, -2)),
    (240_000_000_000, (1, 0), (-1, -1)),
    (240_000_000_000, (-1, 0), (1, 1)),
    (240_000_000_000, (3, 0), (-2, -3)),
    (240_000_000_000, (0, 1), (1, -1)),
    (240_000_000_000, (0, -1), (-1, 1)),
    (240_000_000_000, (0, 3), (3, -2)),
    (300_000_000_000, (1, 0), (1, -1)),
    (300_000_000_000, (-1, 0), (-1, 1)),
    (300_000_000_000, (3, 0), (2, -3)),
    (300_000_000_000, (0, 1), (1, 1)),
    (300_000_000_000, (0, -1), (-1, -1)),
    (300_000_000_000, (0, 3), (3, 2)),
    (390_000_000_000, (1, 0), (1, 1)),
    (-330_000_000_000, (0, 1), (-1, 1)),
];

/// N6, ruled 2026-12-19. An even coordinate times a half is a whole number.
const EVEN_COORDINATES: [Turn; 7] = [
    (30_000_000_000, (2, 0), (2, 1)),
    (30_000_000_000, (-2, 0), (-2, -1)),
    (30_000_000_000, (0, 2), (-1, 2)),
    (30_000_000_000, (4, 0), (3, 2)),
    (30_000_000_000, (0, -4), (2, -3)),
    (60_000_000_000, (2, 0), (1, 2)),
    (60_000_000_000, (0, 2), (-2, 1)),
];

/// N3, N6, ruled 2026-12-19. One nanodegree either side of the family moves the half off
/// its tie, so it rounds to the side it now lies on.
const NEIGHBOURS: [Turn; 4] = [
    (29_999_999_999, (1, 0), (1, 0)),
    (30_000_000_001, (1, 0), (1, 1)),
    (59_999_999_999, (1, 0), (1, 1)),
    (60_000_000_001, (1, 0), (0, 1)),
];

/// N6, ruled 2026-12-19. Unit height gives whole answers; half height gives exact halves.
const FORTY_FIVE_SKEWS: [Slant; 10] = [
    (45_000_000_000, (1, 1), (0, 1), (1, 1)),
    (45_000_000_000, (1, 1), (2, -3), (-1, -3)),
    (45_000_000_000, (1, 1), (-4, 7), (3, 7)),
    (-45_000_000_000, (1, 1), (0, 1), (-1, 1)),
    (-45_000_000_000, (1, 1), (3, 2), (1, 2)),
    (-45_000_000_000, (1, 1), (-1, -4), (3, -4)),
    (45_000_000_000, (1, 2), (0, 1), (1, 1)),
    (45_000_000_000, (1, 2), (0, -3), (-2, -2)),
    (-45_000_000_000, (1, 2), (0, 1), (-1, 1)),
    (-45_000_000_000, (1, 2), (0, 3), (-2, 2)),
];

fn point(x: i64, y: i64) -> Result<Point, Failure> {
    Ok(Point::new(Length::new(x)?, Length::new(y)?))
}
fn page(x: i64, y: i64) -> Result<Point<Page>, Failure> {
    Ok(Point::new(Length::new(x)?, Length::new(y)?))
}
fn turned(nanodegrees: i64) -> Result<Level, Failure> {
    Ok(Level {
        x: Ratio::new(1, 1)?,
        y: Ratio::new(1, 1)?,
        angle: Angle::new_by_whole_turns(nanodegrees),
        skew: Skew::new(0)?,
        offset: (Length::ZERO, Length::ZERO),
    })
}
fn place(level: Level, from: (i64, i64)) -> Result<Point<Page>, Failure> {
    Ok(Chain::new(&[level])?.place(point(from.0, from.1)?)?.point)
}
fn check_turns(rows: &[Turn]) -> Result<(), Failure> {
    for &(nanodegrees, from, to) in rows {
        let answer = place(turned(nanodegrees)?, from);
        assert_eq!(answer, Ok(page(to.0, to.1)?), "{nanodegrees} at {from:?}");
    }
    Ok(())
}

// N3, N6, ruled 2026-12-19. Odd on-axis points across the family: the half rounds away
// from zero, the other coordinate is a multiple of the square root of three over two.
#[test]
fn n6_thirty_degree_family_rounds_halves_away_from_zero() -> Result<(), Failure> {
    check_turns(&THIRTY_FAMILY)
}

// N6, ruled 2026-12-19. Whole answers at the family stay whole.
#[test]
fn n6_even_coordinates_at_thirty_degrees_are_whole() -> Result<(), Failure> {
    check_turns(&EVEN_COORDINATES)
}

// N3, N6, ruled 2026-12-19. The exact answer belongs to the family alone.
#[test]
fn n6_neighbours_of_thirty_degrees_keep_the_tie_rule() -> Result<(), Failure> {
    check_turns(&NEIGHBOURS)
}

// N6, ruled 2026-12-19. A generic angle on a coordinate near 10^15 still has an enclosure
// that straddles a rounding boundary, so it is still refused.
#[test]
fn n6_generic_angle_far_out_stays_uncertain() -> Result<(), Failure> {
    let far = point(1_000_000_000_000_000, 0)?;
    let answer = Chain::new(&[turned(17_123_456_789)?])?.place(far);
    assert_eq!(answer.map(|placed| placed.point), Err(Failure::Uncertain));
    Ok(())
}

// N6, ruled 2026-12-19. A 45 degree skew adds or takes away the scaled height exactly.
#[test]
fn n6_forty_five_degree_skew_is_exact() -> Result<(), Failure> {
    for (nanodegrees, (top, bottom), from, to) in FORTY_FIVE_SKEWS {
        let slanted = Level {
            y: Ratio::new(top, bottom)?,
            skew: Skew::new(nanodegrees)?,
            ..turned(0)?
        };
        let answer = place(slanted, from);
        assert_eq!(answer, Ok(page(to.0, to.1)?), "{nanodegrees} at {from:?}");
    }
    Ok(())
}
