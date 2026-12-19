//! Mutate only a private candidate. Shared endpoints move together. A split
//! keeps the first edge's number and appends the new vertices and edges.
//! Used by: the joined outline's visual and text operations.
use super::super::{bezier::Cubic, turn::nearest};
use super::HandleMode;
use super::{
    BAD_EDGE, BAD_VERTEX, COLLAPSE, Curve, Edge, JoinedEdge, JoinedOutline, LIMIT, Length, OUTSIDE,
    OutlineEdit, Point, Region, ResultOf, index, next,
};

impl JoinedOutline {
    // Keep the original fill for new subdivision points on a straight
    // or curved span and for gaps in the stroke.
    pub(super) fn change(&mut self, edit: OutlineEdit) -> ResultOf<bool> {
        match edit {
            OutlineEdit::Subdivide { edge, cuts } => self.subdivide(edge, cuts, None)?,
            OutlineEdit::InsertVertex {
                edge,
                numerator,
                denominator,
            } => self.subdivide(edge, 1, Some((numerator, denominator)))?,
            OutlineEdit::MoveVertex { vertex, dx, dy } => {
                self.shift(vertex, dx, dy)?;
                return Ok(dx != Length::ZERO || dy != Length::ZERO);
            }
            OutlineEdit::MoveEdge { edge, dx, dy } => {
                let span = *self.edge(edge).ok_or(BAD_EDGE)?;
                available(span)?;
                self.shift(span.start, dx, dy)?;
                self.shift(span.end, dx, dy)?;
                return Ok(dx != Length::ZERO || dy != Length::ZERO);
            }
            OutlineEdit::Curve { edge, bend } => return self.bend(edge, bend),
            OutlineEdit::MoveHandle { edge, end, delta } => return self.drag(edge, end, delta),
            OutlineEdit::SetHandle { edge, end, point } => return self.place(edge, end, point),
            OutlineEdit::Handles { vertex, mode } => return self.set_mode(vertex, mode),
            OutlineEdit::Straighten(edge) => return self.straighten(edge),
            OutlineEdit::DeleteEdge(edge) => self.gap(edge, true)?,
            OutlineEdit::RestoreEdge(edge) => self.gap(edge, false)?,
        }
        Ok(false)
    }

    fn shift(&mut self, number: u16, dx: Length, dy: Length) -> ResultOf<()> {
        self.vertices
            .get_mut(index(number))
            .ok_or(BAD_VERTEX)?
            .shift(dx, dy)?;
        self.shift_handles(number, dx, dy)
    }

    fn gap(&mut self, number: u16, remove: bool) -> ResultOf<()> {
        let edge = self.edges.get_mut(index(number)).ok_or(BAD_EDGE)?;
        if edge.removed == remove {
            return Err("This edge already has the requested stroke state.");
        }
        edge.removed = remove;
        Ok(())
    }

    fn subdivide(&mut self, number: u16, cuts: u16, at: Option<(u16, u16)>) -> ResultOf<()> {
        if cuts == 0 {
            return Err("Choose at least one cut.");
        }
        let edge = *self.edge(number).ok_or(BAD_EDGE)?;
        if edge.removed {
            return Err("Restore this edge before subdividing it.");
        }
        let parts = cuts.checked_add(1).ok_or(LIMIT)?;
        next(self.edges.len().saturating_add(index(cuts)))?;
        next(self.vertices.len().saturating_add(index(cuts)))?;
        let path = Span::new(self, edge)?;
        if let Some((n, d)) = at {
            return insert(self, edge, &path, (n, d));
        }
        split(self, edge, &path, (1..=parts).map(|i| (i, parts)))
    }

    fn put(&mut self, mut edge: JoinedEdge, replace: bool) -> ResultOf<()> {
        if replace {
            *self.edges.get_mut(index(edge.number)).ok_or(BAD_EDGE)? = edge;
        } else {
            edge.number = next(self.edges.len())?;
            self.edges.push(edge);
        }
        Ok(())
    }

    pub(super) fn region(&self) -> ResultOf<Region> {
        let mut boundary = Vec::new();
        for &edge in &self.edges {
            let path = Span::new(self, edge)?;
            path.draw(&mut boundary)?;
            check_budget(boundary.len())?;
        }
        Region::joined(boundary)
    }
}

fn check_budget(count: usize) -> ResultOf<()> {
    if count > 131_072 {
        return Err(LIMIT);
    }
    Ok(())
}

fn available(span: JoinedEdge) -> ResultOf<()> {
    if span.removed {
        return Err("Restore this edge before moving it.");
    }
    Ok(())
}

fn insert(
    outline: &mut JoinedOutline,
    edge: JoinedEdge,
    path: &Span,
    (n, d): (u16, u16),
) -> ResultOf<()> {
    if n == 0 || n >= d {
        return Err("Pick a position strictly between the two ends of the edge.");
    }
    split(outline, edge, path, [(n, d), (d, d)])
}

fn split(
    outline: &mut JoinedOutline,
    edge: JoinedEdge,
    path: &Span,
    intervals: impl IntoIterator<Item = (u16, u16)>,
) -> ResultOf<()> {
    let mut start = edge.start;
    let mut previous = path.start;
    let mut child = edge;
    let mut from = 0;
    for (i, parts) in intervals {
        let cubic = path.cubic.map(|c| c.section(from, i, parts)).transpose()?;
        let end = match cubic {
            Some(c) => c.end,
            None => path.at(i, parts)?,
        };
        if end == previous {
            return Err(COLLAPSE);
        }
        child.start = start;
        child.end = if i == parts {
            edge.end
        } else {
            outline.add_vertex(end, (edge.bridge, edge.cut))?
        };
        child.handles = cubic.map(|c| c.handles);
        if cubic.is_some() && i != parts {
            outline
                .vertices
                .get_mut(index(child.end))
                .ok_or(BAD_VERTEX)?
                .mode = HandleMode::Aligned;
        }
        child.curve = path.slice(from, i, parts)?;
        outline.put(child, from == 0)?;
        from = i;
        start = child.end;
        previous = end;
    }
    Ok(())
}

pub(super) struct Span {
    start: Point,
    end: Point,
    original: Option<Curve>,
    cubic: Option<Cubic>,
}

fn steps(n: i128) -> ResultOf<Length> {
    Length::new(i64::try_from(n).map_err(|_| OUTSIDE)?).map_err(|_| OUTSIDE)
}

fn fraction(a: Length, b: Length, i: u16, parts: u16) -> i128 {
    let delta = i128::from(b.count()).saturating_sub(i128::from(a.count()));
    nearest(delta.saturating_mul(i128::from(i)), i128::from(parts))
}

fn between(a: Length, b: Length, i: u16, parts: u16) -> ResultOf<Length> {
    steps(i128::from(a.count()).saturating_add(fraction(a, b, i, parts)))
}

fn height(arc: Edge, i: u16, parts: u16) -> ResultOf<Length> {
    between(arc.top, arc.bottom, i, parts)
}

impl Span {
    pub(super) fn new(outline: &JoinedOutline, edge: JoinedEdge) -> ResultOf<Self> {
        let start = outline.point(edge.start)?;
        let end = outline.point(edge.end)?;
        if start == end {
            return Err(COLLAPSE);
        }
        Ok(Self {
            start,
            end,
            original: edge.curve,
            cubic: edge.handles.map(|handles| Cubic {
                start,
                handles,
                end,
            }),
        })
    }

    fn slice(&self, from: u16, i: u16, parts: u16) -> ResultOf<Option<Curve>> {
        let Some(curve) = self.original else {
            return Ok(None);
        };
        let arc = curve.arc;
        let top = height(arc, from, parts)?;
        let bottom = height(arc, i, parts)?;
        if top == bottom {
            return Err(COLLAPSE);
        }
        let first = if from == 0 {
            curve.first
        } else {
            arc.at_row(top, false)?
        };
        let last = if i == parts {
            curve.last
        } else {
            arc.at_row(bottom, false)?
        };
        Ok(Some(Curve {
            arc: arc.clipped(top, bottom),
            first,
            last,
        }))
    }

    pub(super) fn at(&self, i: u16, parts: u16) -> ResultOf<Point> {
        if i == parts {
            return Ok(self.end);
        }
        let mut x = between(self.start.0, self.end.0, i, parts)?;
        let y = between(self.start.1, self.end.1, i, parts)?;
        if let Some(curve) = self.original {
            let arc = curve.arc;
            let sample = arc.at_row(height(arc, i, parts)?, false)?;
            let chord = between(curve.first, curve.last, i, parts)?;
            let bend = i128::from(sample.count().saturating_sub(chord.count()));
            x = steps(i128::from(x.count()).saturating_add(bend))?;
        }
        Ok((x, y))
    }

    fn draw(&self, edges: &mut Vec<Edge>) -> ResultOf<()> {
        if let Some(curve) = self.cubic {
            return curve.boundary(edges);
        }
        let Some(curve) = self.original else {
            edges.extend(Edge::line(self.start, self.end));
            return Ok(());
        };
        let arc = curve.arc;
        let dx = self.start.0.minus(curve.first).map_err(|_| OUTSIDE)?;
        let dy = self.start.1.minus(arc.top).map_err(|_| OUTSIDE)?;
        if curve.last.plus(dx) == Ok(self.end.0) && arc.bottom.plus(dy) == Ok(self.end.1) {
            let mut moved = arc;
            moved.translate(dx, dy)?;
            edges.push(moved);
            return Ok(());
        }
        self.deformed(edges)
    }

    // Preserve the bend from the original chord as the endpoints move.
    // Approximate only a deformed arc. Untouched arcs remain analytical.
    fn deformed(&self, edges: &mut Vec<Edge>) -> ResultOf<()> {
        let mut previous = self.start;
        for n in 1..=128 {
            let point = self.at(n, 128)?;
            edges.extend(Edge::line(previous, point));
            previous = point;
        }
        Ok(())
    }
}
