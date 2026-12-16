//! Whole-strip checks with exact boundaries, reversed contours and curved interiors.
//! Used by: cargo test.
use verity_numbers::length::Length;
use verity_shapes::{Fill, Path, Piece, Point, QueryError, Region, Relation, Run, Strip};
type ResultOf<T> = Result<T, QueryError>;
fn l(x: i64) -> ResultOf<Length> {
    Length::new(x).map_err(|_| QueryError::Range)
}
fn p(x: i64, y: i64) -> ResultOf<Point> {
    Ok(Point::new(l(x)?, l(y)?))
}
fn run(a: i64, b: i64) -> ResultOf<Run> {
    Ok(Run {
        left: l(a)?,
        right: l(b)?,
    })
}
fn strip(a: i64, b: i64) -> ResultOf<Strip> {
    Ok(Strip {
        width: run(-50, 50)?,
        height: run(a, b)?,
    })
}
fn path(start: Point, pieces: &[Piece]) -> ResultOf<Path<'_>> {
    Path::new(start, pieces, true).map_err(|_| QueryError::Range)
}
fn ring(a: i64, b: i64) -> ResultOf<[Piece; 3]> {
    Ok([
        Piece::Line(p(b, a)?),
        Piece::Line(p(b, b)?),
        Piece::Line(p(a, b)?),
    ])
}
#[test]
fn holes_are_a_fill_decision() -> ResultOf<()> {
    let outside = ring(-40, 40)?;
    let mut hole = ring(-10, 10)?;
    let big = path(p(-40, -40)?, &outside)?;
    let paths = [big, path(p(-10, -10)?, &hole)?];
    let mid = strip(-5, 5)?;
    assert_eq!(
        mid.available(&paths, Fill::EvenOdd, Region::Outside)?.runs,
        [run(-50, -40)?, run(-10, 10)?, run(40, 50)?]
    );
    assert_eq!(
        mid.available(&paths, Fill::EvenOdd, Region::Inside)?.runs,
        [run(-40, -10)?, run(10, 40)?]
    );
    assert_eq!(
        mid.available(&paths, Fill::NonZero, Region::Outside)?.runs,
        [run(-50, -40)?, run(40, 50)?]
    );
    assert_eq!(
        Fill::EvenOdd.classify(&paths, p(0, 0)?)?,
        Relation::Side(Region::Outside)
    );
    assert_eq!(
        Fill::NonZero.classify(&paths, p(0, 0)?)?,
        Relation::Side(Region::Inside)
    );
    assert_eq!(
        Fill::NonZero.classify(&paths, p(0, -10)?)?,
        Relation::Boundary
    );
    hole.reverse();
    let reverse = [big, path(p(-10, -10)?, &hole)?];
    assert_eq!(
        Fill::NonZero.classify(&reverse, p(0, 0)?)?,
        Relation::Side(Region::Outside)
    );
    Ok(())
}
#[test]
fn a_sloping_edge_reaches_beyond_the_midline() -> ResultOf<()> {
    let edges = [Piece::Line(p(9, 10)?), Piece::Line(p(-11, 10)?)];
    let tri = [path(p(-11, 0)?, &edges)?];
    assert_eq!(
        strip(1, 7)?
            .available(&tri, Fill::EvenOdd, Region::Outside)?
            .runs,
        [run(-50, -11)?, run(3, 50)?]
    );
    assert_eq!(
        strip(1, 7)?
            .available(&tri, Fill::EvenOdd, Region::Inside)?
            .runs,
        [run(-11, -9)?]
    );
    assert_eq!(
        strip(10, 14)?
            .available(&tri, Fill::EvenOdd, Region::Outside)?
            .runs,
        [run(-50, 50)?]
    );
    assert_eq!(
        strip(-9, 0)?
            .available(&tri, Fill::EvenOdd, Region::Outside)?
            .runs,
        [run(-50, 50)?]
    );
    assert_eq!(
        strip(-3, 11)?
            .available(&tri, Fill::EvenOdd, Region::Outside)?
            .runs,
        [run(-50, -11)?, run(9, 50)?]
    );
    assert_eq!(Fill::EvenOdd.classify(&tri, p(-3, 4)?)?, Relation::Boundary);
    assert_eq!(
        Fill::EvenOdd.classify(&tri, p(-2, 4)?)?,
        Relation::Side(Region::Outside)
    );
    assert_eq!(
        Fill::EvenOdd.classify(&tri, p(-4, 4)?)?,
        Relation::Side(Region::Inside)
    );
    Ok(())
}
#[test]
fn contact_open_and_degenerate() -> ResultOf<()> {
    let pieces = ring(-5, 5)?;
    let open = Path::new(p(-5, -5)?, &pieces, false).map_err(|_| QueryError::Range)?;
    assert_eq!(
        strip(0, 1)?.available(&[open], Fill::EvenOdd, Region::Outside),
        Err(QueryError::OpenPath)
    );
    assert_eq!(
        strip(0, 0)?.available(&[], Fill::EvenOdd, Region::Inside),
        Err(QueryError::EmptyStrip)
    );
    let empty = Strip {
        width: run(0, 0)?,
        height: run(0, 2)?,
    };
    assert_eq!(
        empty.available(&[], Fill::NonZero, Region::Outside),
        Err(QueryError::EmptyStrip)
    );
    let bar = [Piece::Line(p(3, 0)?)];
    let path = [path(p(-5, 0)?, &bar)?];
    assert_eq!(
        strip(-1, 1)?
            .available(&path, Fill::EvenOdd, Region::Outside)?
            .runs,
        [run(-50, -5)?, run(3, 50)?]
    );
    assert_eq!(
        strip(0, 2)?
            .available(&path, Fill::EvenOdd, Region::Outside)?
            .runs,
        [run(-50, 50)?]
    );
    Ok(())
}
#[test]
fn two_arch_encodings() -> ResultOf<()> {
    let a = p(-30, 0)?;
    let end = p(30, 0)?;
    let quadratic = [Piece::Quadratic(p(0, 60)?, end)];
    let cubic = [Piece::Cubic(p(-10, 40)?, p(10, 40)?, end)];
    for arch in [path(a, &quadratic)?, path(a, &cubic)?] {
        let inside = strip(1, 15)?.available(&[arch], Fill::EvenOdd, Region::Inside)?;
        assert!(inside.enclosed_curve);
        assert_eq!(inside.runs, [run(-20, 20)?]);
        assert_eq!(
            Fill::EvenOdd.classify(&[arch], p(0, 5)?),
            Err(QueryError::CurvedPoint)
        );
        assert_eq!(
            strip(31, 40)?
                .available(&[arch], Fill::EvenOdd, Region::Outside)?
                .runs,
            [run(-50, 50)?]
        );
    }
    Ok(())
}

#[test]
fn negative_origin_and_no_zero_length_runs() -> ResultOf<()> {
    let pieces = [Piece::Line(p(20, 10)?), Piece::Line(p(-10, 10)?)];
    let path = [path(p(-10, -10)?, &pieces)?];
    let mut q = strip(-9, -7)?;
    q.width = run(-10, 30)?;
    assert_eq!(
        q.available(&path, Fill::EvenOdd, Region::Outside)?.runs,
        [run(-5, 30)?]
    );
    assert_eq!(
        q.available(&path, Fill::EvenOdd, Region::Inside)?.runs,
        [run(-10, -9)?]
    );
    Ok(())
}

use verity_numbers::{angle::Angle, ratio::Ratio, skew::Skew};
use verity_shapes::{Chain, Level, Obstacle, WrapError};

fn object(paths: &[Path<'_>], stroke: i64, gap: i64, angle: i64) -> ResultOf<Obstacle> {
    let r = Ratio::new(1, 1).map_err(|_| QueryError::Range)?;
    let levels = [Level {
        x: r,
        y: r,
        skew: Skew::new(0).map_err(|_| QueryError::Range)?,
        angle: Angle::new(angle).map_err(|_| QueryError::Range)?,
        offset: (l(0)?, l(0)?),
    }];
    let chain = Chain::new(&levels).map_err(|_| QueryError::Range)?;
    Obstacle::new(paths, Fill::EvenOdd, &chain, l(stroke)?, l(gap)?).map_err(|_| QueryError::Range)
}
#[test]
fn independent_fills_and_padding() -> ResultOf<()> {
    let a = ring(-20, 5)?;
    let b = ring(-5, 20)?;
    let c = ring(28, 34)?;
    let first = path(p(-20, -20)?, &a)?;
    let second = path(p(-5, -5)?, &b)?;
    let mid = strip(-2, 2)?;
    assert_eq!(mid.around(&[])?.runs, [mid.width]);
    let obj = [object(&[first], 3, 2, 0)?, object(&[second], 4, 1, 0)?];
    assert_eq!(mid.around(&obj)?.runs, [run(-50, -24)?, run(23, 50)?]);
    assert_eq!(strip(-25, -24)?.around(&obj)?.runs, [mid.width]);
    assert_eq!(
        strip(-24, -23)?.around(&obj)?.runs,
        [run(-50, -24)?, run(9, 50)?]
    );
    let mut separate = [
        object(&[first], 0, 0, 0)?,
        object(&[path(p(28, 28)?, &c)?], 0, 0, 0)?,
    ];
    for _ in 0..2 {
        assert_eq!(
            strip(-30, 40)?.around(&separate)?.runs,
            [run(-50, -20)?, run(5, 28)?, run(34, 50)?]
        );
        separate.reverse();
    }
    assert!(mid.around(&[object(&[first], 0, 60, 0)?])?.runs.is_empty());
    Ok(())
}
#[test]
fn turn_and_guard() -> ResultOf<()> {
    let pieces = ring(10, 20)?;
    let sq = path(p(10, 10)?, &pieces)?;
    let mid = strip(12, 18)?;
    let turn = object(&[sq], 0, 0, 90_000_000_000)?;
    assert_eq!(mid.around(&[turn])?.runs, [run(-50, -20)?, run(-10, 50)?]);
    let tilt = object(&[sq], 0, 0, 45_000_000_000)?;
    assert_eq!(
        strip(0, 40)?.around(&[tilt])?.runs,
        [run(-50, -8)?, run(8, 50)?]
    );
    let a = [Piece::Quadratic(p(0, 60)?, p(30, 0)?)];
    let b = [Piece::Cubic(p(-10, 40)?, p(10, 40)?, p(30, 0)?)];
    for arch in [path(p(-30, 0)?, &a)?, path(p(-30, 0)?, &b)?] {
        let out = strip(1, 15)?.around(&[object(&[arch], 0, 0, 0)?])?;
        assert!(out.enclosed_curve);
        assert_eq!(out.runs, [run(-50, -30)?, run(30, 50)?]);
    }
    Ok(())
}
#[test]
fn invalid_obstacle() -> ResultOf<()> {
    let t = Chain::new(&[]).map_err(|_| QueryError::Range)?;
    let pieces = ring(1, 4)?;
    let open = Path::new(p(1, 1)?, &pieces, false).map_err(|_| QueryError::Range)?;
    let make = |w, g| Obstacle::new(&[open], Fill::NonZero, &t, w, g).err();
    assert_eq!(make(l(-1)?, l(1)?), Some(WrapError::Negative));
    assert_eq!(make(l(1)?, l(-1)?), Some(WrapError::Negative));
    assert_eq!(make(l(0)?, l(0)?), Some(WrapError::Open));
    Ok(())
}
#[test]
fn reversing_a_loop_preserves_room() -> ResultOf<()> {
    let a = p(-300_000, -100)?;
    let b = p(-100_000, 139)?;
    let c = p(100_000, -139)?;
    let d = p(300_000, 100)?;
    let forward = [Piece::Cubic(b, c, d)];
    let reverse = [Piece::Cubic(c, b, a)];
    let mut band = strip(-5, 5)?;
    band.width = run(-400_000, 400_000)?;
    let room =
        |s, pieces: &[Piece]| band.available(&[path(s, pieces)?], Fill::NonZero, Region::Outside);
    assert_eq!(room(a, &forward)?, room(d, &reverse)?);
    Ok(())
}
#[test]
fn touching_exclusions_leave_no_zero_width_slot() -> ResultOf<()> {
    let left = ring(-25, 0)?;
    let right = ring(0, 25)?;
    let band = strip(-10, 10)?;
    let mut pair = [
        object(&[path(p(-25, -25)?, &left)?], 0, 0, 0)?,
        object(&[path(p(0, 0)?, &right)?], 0, 0, 0)?,
    ];
    for _ in 0..2 {
        assert_eq!(band.around(&pair)?.runs, [run(-50, -25)?, run(25, 50)?]);
        pair.reverse();
    }
    Ok(())
}

#[test]
fn projected_controls_and_inactive_rings() -> ResultOf<()> {
    let a = [Piece::Quadratic(p(0, 60)?, p(30, 0)?)];
    let inner = ring(-8, 8)?;
    let paths = [path(p(-30, 0)?, &a)?, path(p(-8, -8)?, &inner)?];
    let objects = [object(&paths, 0, 0, 0)?];
    for y in -10..36 {
        let q = strip(y, y.strict_add(1))?;
        assert_eq!(
            q.around(&objects)?,
            q.available(&paths, Fill::EvenOdd, Region::Outside)?
        );
    }
    let far = strip(60, 65)?.around(&objects)?;
    assert!(far.enclosed_curve);
    assert_eq!(far.runs, [run(-50, 50)?]);
    Ok(())
}
#[test]
fn polygon_metadata_survives_vertical_skip() -> ResultOf<()> {
    let edges = ring(-10, 10)?;
    let obj = [object(&[path(p(-10, -10)?, &edges)?], 0, 0, 0)?];
    for y in [0_i64, 10, 22] {
        let out = strip(y, y.strict_add(2))?.around(&obj)?;
        assert!(!out.enclosed_curve);
    }
    Ok(())
}
#[test]
fn rounding_on_either_axis_requires_guard() -> ResultOf<()> {
    let pieces = ring(-9, 9)?;
    let square = path(p(-9, -9)?, &pieces)?;
    let one = Ratio::new(1, 1).map_err(|_| QueryError::Range)?;
    let half = Ratio::new(1, 2).map_err(|_| QueryError::Range)?;
    for (x, y) in [(one, half), (half, one)] {
        let level = [Level {
            x,
            y,
            angle: Angle::new(0).map_err(|_| QueryError::Range)?,
            skew: Skew::new(0).map_err(|_| QueryError::Range)?,
            offset: (l(0)?, l(0)?),
        }];
        let chain = Chain::new(&level).map_err(|_| QueryError::Range)?;
        let edge = chain
            .place(p(9, 9)?)
            .map_err(|_| QueryError::Range)?
            .point
            .x
            .count()
            .strict_add(1);
        let obj = Obstacle::new(&[square], Fill::EvenOdd, &chain, l(0)?, l(0)?)
            .map_err(|_| QueryError::Range)?;
        assert_eq!(
            strip(-1, 1)?.around(&[obj])?.runs,
            [run(-50, edge.strict_neg())?, run(edge, 50)?]
        );
    }
    Ok(())
}
