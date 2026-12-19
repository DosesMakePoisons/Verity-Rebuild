//! At a sloping intersection the two rounded x positions can differ even
//! though the edges actually cross within the same grid row. Only weld a pair
//! whose order reverses across that row. Keep real short horizontal segments.
//! Used by: the final shared vertex list for a Boolean, merge or bridge.
use super::{BTreeMap, BTreeSet, Edge, Length, OPEN, Piece, Point, ResultOf, Trace, grid};

pub(super) fn align_crossings(trace: &Trace, pieces: &mut [Piece]) -> ResultOf<()> {
    let mut rows = BTreeMap::<Length, BTreeSet<usize>>::new();
    for (&id, spans) in &trace.visible {
        let edge = trace.sources.get(id).ok_or(OPEN)?.edge;
        let clipped = spans
            .iter()
            .flat_map(|&(a, b)| [a, b])
            .filter(|&y| edge.top < y && y < edge.bottom);
        for y in clipped {
            rows.entry(y).or_default().insert(id);
        }
    }
    let mut shared = BTreeMap::new();
    for (y, ids) in rows {
        intersections(trace, y, ids, &mut shared)?;
    }
    for piece in pieces {
        snap(&mut piece.start, &shared);
        snap(&mut piece.end, &shared);
    }
    Ok(())
}

fn intersections(
    trace: &Trace,
    y: Length,
    ids: BTreeSet<usize>,
    shared: &mut BTreeMap<Point, Length>,
) -> ResultOf<()> {
    let mut row = Vec::new();
    for id in ids {
        let edge = trace.sources.get(id).ok_or(OPEN)?.edge;
        row.push(Crossing::new(edge, y)?);
    }
    row.sort_by_key(|p| p.x);
    for (a, b) in row.iter().zip(row.iter().skip(1)) {
        if let Some(x) = a.meets(b) {
            shared.insert((a.x, y), x);
            shared.insert((b.x, y), x);
        }
    }
    Ok(())
}

fn snap(point: &mut Point, shared: &BTreeMap<Point, Length>) {
    if let Some(&x) = shared.get(point) {
        point.0 = x;
    }
}

struct Crossing {
    x: Length,
    above: Length,
    below: Length,
}

impl Crossing {
    fn new(edge: Edge, y: Length) -> ResultOf<Self> {
        let prior = grid(y.count().saturating_sub(1))?;
        Ok(Self {
            x: edge.at_row(y, false)?,
            above: edge.at_row(prior, true)?,
            below: edge.at_row(y, true)?,
        })
    }

    fn meets(&self, other: &Self) -> Option<Length> {
        if self.x == other.x || self.above.cmp(&other.above) == self.below.cmp(&other.below) {
            return None;
        }
        // Use the more vertical edge. In particular a vertical side stays
        // exactly on its authored page coordinate when clipped by a curve.
        let run = |p: &Self| p.above.count().abs_diff(p.below.count());
        Some(if run(self) <= run(other) {
            self.x
        } else {
            other.x
        })
    }
}
