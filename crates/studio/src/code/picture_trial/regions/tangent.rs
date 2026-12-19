//! Construct handles in fixed page units. A bend specifies the displacement
//! of the midpoint, where the two inner Bézier weights add up to three quarters.
//! Used by: the Curve action and the relationships between neighboring handles.
use super::super::super::turn::nearest;
use super::super::{OUTSIDE, reshape::Span};
use super::{BezierHandles, JoinedEdge, JoinedOutline, Length, Point, ResultOf};

type Vector = (i128, i128);
const SHORT: &str = "Separate the points to give the tangent a direction.";

fn grid(n: i128) -> ResultOf<Length> {
    Length::new(i64::try_from(n).map_err(|_| OUTSIDE)?).map_err(|_| OUTSIDE)
}

fn diff(a: Point, b: Point) -> Vector {
    (
        i128::from(a.0.count()).saturating_sub(i128::from(b.0.count())),
        i128::from(a.1.count()).saturating_sub(i128::from(b.1.count())),
    )
}

fn norm((x, y): Vector) -> i128 {
    // Seven substep bits leave enough room for both squared components.
    let square = |d: i128| d.saturating_mul(128).saturating_pow(2);
    square(x).saturating_add(square(y)).isqrt()
}

fn project(center: Point, direction: Vector, length: i128) -> ResultOf<Point> {
    let size = norm(direction);
    if size == 0 {
        return Err(SHORT);
    }
    let place = |origin: Length, delta: i128| {
        grid(i128::from(origin.count()).saturating_add(nearest(delta.saturating_mul(length), size)))
    };
    Ok((place(center.0, direction.0)?, place(center.1, direction.1)?))
}

pub(super) fn along(center: Point, neighbor: Point, from: Point) -> ResultOf<Point> {
    project(
        center,
        diff(neighbor, from),
        nearest(norm(diff(neighbor, center)), 3),
    )
}

pub(super) fn opposite(center: Point, pick: Point, other: Point, mirror: bool) -> ResultOf<Point> {
    let direction = diff(center, pick);
    let reach = if mirror {
        norm(direction)
    } else {
        norm(diff(center, other))
    };
    project(center, direction, reach)
}

pub(super) fn bend_line(
    start: Point,
    end: Point,
    offset: Option<Point>,
) -> ResultOf<BezierHandles> {
    let (dx, dy) = diff(end, start);
    let (x, y) = offset.map_or(
        (nearest(dy, 6), nearest(dx.saturating_neg(), 6)),
        |(x, y)| (i128::from(x.count()), i128::from(y.count())),
    );
    let place = |a: Length, b: Length, move_by: i128| {
        let d = i128::from(b.count().saturating_sub(a.count()));
        let delta = nearest(d.saturating_add(move_by.saturating_mul(4)), 3);
        grid(i128::from(a.count()).saturating_add(delta))
    };
    Ok(BezierHandles {
        start: (place(start.0, end.0, x)?, place(start.1, end.1, y)?),
        end: (place(end.0, start.0, x)?, place(end.1, start.1, y)?),
    })
}

// Explicitly convert an elliptical arc to a cubic. Preserve both endpoints,
// its midpoint and the difference between the two quarter samples. The y
// controls at the endpoints give a horizontal tangent at each ellipse pole.
pub(super) fn arc_fit(
    path: &JoinedOutline,
    edge: JoinedEdge,
    offset: Option<Point>,
) -> ResultOf<BezierHandles> {
    let span = Span::new(path, edge)?;
    let a = path.point(edge.start)?;
    let b = path.point(edge.end)?;
    let (x, y) = offset.unwrap_or((Length::ZERO, Length::ZERO));
    let mid = i128::from(span.at(1, 2)?.0.count()).saturating_add(i128::from(x.count()));
    let base = mid
        .saturating_mul(8)
        .saturating_sub(i128::from(a.0.count()))
        .saturating_sub(i128::from(b.0.count()))
        .saturating_mul(6);
    let apart = diff(span.at(5, 32)?, span.at(27, 32)?)
        .0
        .saturating_mul(64)
        .saturating_sub(diff(a, b).0.saturating_mul(26));
    let rise = nearest(i128::from(y.count()).saturating_mul(4), 3);
    let up = |value: Length| grid(i128::from(value.count()).saturating_add(rise));
    Ok(BezierHandles {
        start: (grid(nearest(base.saturating_add(apart), 36))?, up(a.1)?),
        end: (grid(nearest(base.saturating_sub(apart), 36))?, up(b.1)?),
    })
}
