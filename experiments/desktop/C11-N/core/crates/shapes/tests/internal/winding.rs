//! The ray runs to the right, preserving the direction of a closed run.
//! Used by: cargo test.
use super::{Length, Path, Piece, Point, QueryError, winding};
#[test]
fn signed_crossings() -> Result<(), QueryError> {
    let low = Length::new(-1).map_err(|_| QueryError::Range)?;
    let high = low.negate();
    let mut pieces = [
        Piece::Line(Point::new(high, low)),
        Piece::Line(Point::new(high, high)),
        Piece::Line(Point::new(low, high)),
    ];
    let start = Point::new(low, low);
    let mid = Point::new(Length::ZERO, Length::ZERO);
    for sign in [1, -1] {
        let path = Path::new(start, &pieces, true).map_err(|_| QueryError::Range)?;
        assert_eq!(winding(&[path], mid)?, Some(sign));
        pieces.reverse();
    }
    Ok(())
}
