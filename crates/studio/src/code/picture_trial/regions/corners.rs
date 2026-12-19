//! Rotating a rounded corner moves its center and both tangencies together.
//! Used by: the fill outline of a rounded or subdivided rectangle.
use super::{Cell, Edge, Outline, RANGE, Ratio, ResultOf, SCALE, Turn};
use verity_numbers::length::Length;

type Point = (Length, Length);

struct Corner {
    center: Point,
    first: Point,
    last: Point,
}

impl Corner {
    fn new(frame: Cell, turn: Turn, radius: Length, (x, y): Point) -> ResultOf<Self> {
        let cx = if x == frame.left {
            x.plus(radius)
        } else {
            x.minus(radius)
        }
        .map_err(|_| RANGE)?;
        let cy = if y == frame.top {
            y.plus(radius)
        } else {
            y.minus(radius)
        }
        .map_err(|_| RANGE)?;
        Ok(Self {
            center: turn.point(frame, (cx, cy))?,
            first: turn.point(frame, (x, cy))?,
            last: turn.point(frame, (cx, y))?,
        })
    }

    fn circle(&self, radius: Length) -> ResultOf<Cell> {
        let (x, y) = self.center;
        Ok(Cell {
            left: x.minus(radius).map_err(|_| RANGE)?,
            top: y.minus(radius).map_err(|_| RANGE)?,
            right: x.plus(radius).map_err(|_| RANGE)?,
            bottom: y.plus(radius).map_err(|_| RANGE)?,
        })
    }
}

impl Outline {
    pub(super) fn corners(&mut self, frame: Cell, radius: Length, turn: Turn) -> ResultOf<()> {
        let aligned = turn.sin == 0 || turn.cos == 0;
        if aligned {
            self.curve_cuts(frame.quarter_box(turn)?, radius, 1)?;
        }
        let points = [
            (frame.left, frame.top),
            (frame.right, frame.top),
            (frame.left, frame.bottom),
            (frame.right, frame.bottom),
        ];
        for point in points {
            let corner = Corner::new(frame, turn, radius, point)?;
            let circle = corner.circle(radius)?;
            self.add_corner(&corner, circle, aligned)?;
        }
        Ok(())
    }

    fn add_corner(&mut self, corner: &Corner, circle: Cell, aligned: bool) -> ResultOf<()> {
        let start = self.edges.len();
        self.corner_edges(corner, circle);
        if !aligned {
            self.corner_cuts(start)?;
        }
        Ok(())
    }

    fn corner_edges(&mut self, corner: &Corner, circle: Cell) {
        let (cx, cy) = corner.center;
        let (a, b) = corner.first;
        let (c, d) = corner.last;
        // A horizontal ray can visit both sides of a turned quarter circle.
        // Split at the pole so each branch has a single crossing per row.
        let pole = if b.min(d) < cy {
            circle.top
        } else {
            circle.bottom
        };
        if a.min(c) < cx && a.max(c) > cx {
            self.arc_between(circle, a < cx, (pole, b));
            self.arc_between(circle, c < cx, (pole, d));
        } else {
            self.arc_between(circle, a.min(c) < cx, (b, d));
        }
    }

    fn arc_between(&mut self, circle: Cell, left: bool, (a, b): (Length, Length)) {
        if a != b {
            self.edges.push(Edge::arc(circle, left, a.min(b), a.max(b)));
        }
    }

    fn corner_cuts(&mut self, start: usize) -> ResultOf<()> {
        add_cuts(self.edges.iter().skip(start), &mut self.cuts)
    }
}

fn add_cuts<'a>(
    edges: impl Iterator<Item = &'a Edge>,
    cuts: &mut std::collections::BTreeSet<Length>,
) -> ResultOf<()> {
    for edge in edges {
        let span = edge.bottom.minus(edge.top).map_err(|_| RANGE)?;
        for n in 1..48 {
            let y = Ratio::new(n, 48)
                .and_then(|part| span.scale(part, SCALE))
                .and_then(|v| edge.top.plus(v.result()))
                .map_err(|_| RANGE)?;
            cuts.insert(y);
        }
    }
    Ok(())
}
