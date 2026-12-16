//! Keep every control and authored closure decision, even at the point limit.
//! Used by: cargo test.

use verity_numbers::length::Length;
use verity_numbers::refusal::Refusal as NumberError;
use verity_shapes::{Path, Piece, Point, Refusal, Shape};

const ZERO: Length = Length::ZERO;

fn point(x: i64, y: i64) -> Result<Point, NumberError> {
    Ok(Point::new(Length::new(x)?, Length::new(y)?))
}

#[test]
fn a_concave_outline_needs_no_special_kind() -> Result<(), NumberError> {
    let first = point(-8, -6)?;
    let pieces = [
        Piece::Line(point(8, -6)?),
        Piece::Line(point(8, 6)?),
        Piece::Line(point(0, 0)?),
        Piece::Line(point(-8, 6)?),
    ];
    let run = Path::new(first, &pieces, true);
    assert_eq!(run.map(Path::start), Ok(first));
    assert_eq!(run.map(Path::is_closed), Ok(true));
    assert_eq!(run.map(Path::pieces), Ok(pieces.as_slice()));
    assert_eq!(
        run.map(|r| std::ptr::eq(r.pieces(), pieces.as_slice())),
        Ok(true)
    );
    Ok(())
}

#[test]
fn returning_to_start_does_not_decide_closure() -> Result<(), NumberError> {
    let p = point(-7, 3)?;
    let q = point(0, 9)?;
    let r = point(11, -8)?;
    let pieces = [
        Piece::Line(q),
        Piece::Quadratic(q, r),
        Piece::Cubic(r, q, p),
    ];
    let open = Path::new(p, &pieces, false);
    let closed = Path::new(p, &pieces, true);
    assert_eq!(open.map(Path::is_closed), Ok(false));
    assert_eq!(closed.map(Path::is_closed), Ok(true));
    assert_ne!(open.map(Shape::Path), closed.map(Shape::Path));
    assert_eq!(open.map(Path::pieces), Ok(pieces.as_slice()));
    assert_eq!(closed.map(Path::pieces), open.map(Path::pieces));
    Ok(())
}

#[test]
fn coincident_points_and_crossings_preserve_order() -> Result<(), NumberError> {
    let p = point(0, 0)?;
    assert_eq!(Path::new(p, &[], false), Err(Refusal::EmptyPath));
    let repeated = [Piece::Cubic(p, p, p)];
    assert_eq!(
        Path::new(p, &repeated, false).map(Path::pieces),
        Ok(repeated.as_slice())
    );
    let bow = [
        Piece::Line(point(8, 8)?),
        Piece::Line(point(0, 8)?),
        Piece::Line(point(8, 0)?),
    ];
    assert_eq!(
        Path::new(p, &bow, true).map(Path::pieces),
        Ok(bow.as_slice())
    );
    Ok(())
}

#[test]
fn independent_point_budgets() {
    let p = Point::new(ZERO, ZERO);
    assert_eq!(Path::MAX_POINTS, 65_536);
    for (piece, n, tail) in [
        (Piece::Line(p), 65_535, false),
        (Piece::Quadratic(p, p), 32_767, true),
        (Piece::Cubic(p, p, p), 21_845, false),
    ] {
        let mut pieces = vec![piece; n];
        if tail {
            pieces.push(Piece::Line(p));
        }
        for closed in [true, false] {
            assert_eq!(
                Path::new(p, &pieces, closed).map(Path::is_closed),
                Ok(closed)
            );
        }
        pieces.push(Piece::Line(p));
        assert_eq!(Path::new(p, &pieces, false), Err(Refusal::TooManyPoints));
    }
}

#[test]
fn tiny_changes_at_the_last_piece() {
    let p = Point::new(ZERO, ZERO);
    let mut pieces = vec![Piece::Cubic(p, p, p); 21_844];
    pieces.push(Piece::Quadratic(p, p));
    pieces.push(Piece::Line(p));
    assert!(Path::new(p, &pieces, true).is_ok());
    if let Some(last) = pieces.last_mut() {
        *last = Piece::Quadratic(p, p);
    }
    assert_eq!(Path::new(p, &pieces, true), Err(Refusal::TooManyPoints));
}
