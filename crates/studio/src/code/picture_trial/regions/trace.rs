//! Trace exposed edges after combining shapes. Use the original lines and arcs as
//! candidates, and the final fill to discard internal seams. The measured strips
//! help locate crossings but their rectangular steps never become drawing edges.
//! Used by: construction of the editable joined outline.
#[path = "build_outline.rs"]
mod build;
#[path = "junctions.rs"]
mod junctions;
use super::super::{Cell, Part, turn::Turn};
use super::{
    BTreeMap, Curve, Draft, Edge, JoinedEdge, JoinedOutline, Length, Point, Region, ResultOf, next,
};
use crate::code::picture_trial::{Field, Side};
use std::collections::BTreeSet;
use verity_document::Identity;

const COMPLEX: &str = "This outline has too many crossings. Use fewer parts.";
const OPEN: &str = "These edges do not close. Try a different selection.";

#[derive(Clone, Copy)]
struct Source {
    edge: Edge,
    marked: bool,
}

#[derive(Default)]
struct Trace {
    sources: Vec<Source>,
    pins: BTreeMap<Length, BTreeSet<Length>>,
    levels: BTreeSet<Length>,
    // Rotating a cut and rotating its two ends round separately. Preserve
    // the actual picked point, even if it falls just off the rounded chord.
    cuts: BTreeMap<(Point, Point), Vec<Point>>,
    visible: BTreeMap<usize, Vec<(Length, Length)>>,
}

struct Piece {
    start: Point,
    end: Point,
    marked: bool,
    curve: Option<Edge>,
}

impl Trace {
    fn pin(&mut self, (x, y): Point) {
        self.pins.entry(y).or_default().insert(x);
        self.levels.insert(y);
    }

    fn pin_all(&mut self, points: Vec<Point>) {
        for point in points {
            self.pin(point);
        }
    }

    fn source(&mut self, draft: &Draft, id: Identity, marked: bool) -> ResultOf<Region> {
        for point in draft
            .joined_outline(id)
            .into_iter()
            .flat_map(JoinedOutline::vertices)
        {
            self.pin((point.x, point.y));
        }
        if let Some(shape) = draft.picture(id) {
            self.authored(shape)?;
        }
        let region = draft.region(id)?;
        self.collect(&region, marked)?;
        Ok(region)
    }

    fn authored(&mut self, shape: &crate::code::picture_trial::Picture) -> ResultOf<()> {
        if !shape.shape_field_active(Field::Corner) {
            return Ok(());
        }
        let frame = Cell::placement(shape)?;
        let turn = Turn::new(shape.rotation);
        let sides = [Side::Top, Side::Left, Side::Bottom, Side::Right];
        for side in sides.into_iter().filter(|&side| shape.cuts_on(side) > 0) {
            self.side_pins(shape, side, (frame, turn))?;
        }
        Ok(())
    }

    fn side_pins(
        &mut self,
        shape: &crate::code::picture_trial::Picture,
        side: Side,
        (frame, turn): (Cell, Turn),
    ) -> ResultOf<()> {
        let segments = shape.edge_segments(side)?;
        let start = turn.vertex(frame, segments.first().ok_or(OPEN)?.start)?;
        let end = turn.vertex(frame, segments.last().ok_or(OPEN)?.end)?;
        let points = segments
            .iter()
            .skip(1)
            .map(|s| turn.vertex(frame, s.start))
            .collect::<ResultOf<Vec<_>>>()?;
        if start.1 == end.1 || shape.fill_segments(side)?.len() != 1 {
            self.pin_all(points);
            return Ok(());
        }
        let key = if start.1 < end.1 {
            (start, end)
        } else {
            (end, start)
        };
        let cuts = self.cuts.entry(key).or_default();
        cuts.extend(points);
        cuts.sort_by_key(|p| p.1);
        cuts.dedup();
        Ok(())
    }

    fn collect(&mut self, region: &Region, marked: bool) -> ResultOf<()> {
        if region.outline.is_empty() {
            return region.cells().try_for_each(|cell| self.cell(cell, marked));
        }
        for part in &region.outline {
            self.part(part, marked)?;
        }
        Ok(())
    }

    fn part(&mut self, part: &Part, marked: bool) -> ResultOf<()> {
        match part {
            Part::Cells(cells) => cells.iter().try_for_each(|&cell| self.cell(cell, marked)),
            Part::Boundary(edges) => edges.iter().try_for_each(|&edge| self.push(edge, marked)),
            Part::Apply(_) => Ok(()),
        }
    }

    fn cell(&mut self, cell: Cell, marked: bool) -> ResultOf<()> {
        for x in [cell.left, cell.right] {
            let side = Edge::line((x, cell.top), (x, cell.bottom)).ok_or(OPEN)?;
            self.push(side, marked)?;
        }
        Ok(())
    }

    fn push(&mut self, edge: Edge, marked: bool) -> ResultOf<()> {
        self.pin((edge.at_row(edge.top, false)?, edge.top));
        self.pin((edge.at_row(edge.bottom, false)?, edge.bottom));
        self.sources.push(Source { edge, marked });
        Ok(())
    }

    // On a row through the fill every run has two exposed crossings. Matching
    // their coordinates back to source edges removes covered parts and seams.
    fn row(&self, area: &Region, y: Length, budget: &mut usize) -> ResultOf<Vec<usize>> {
        *budget = budget.checked_sub(self.sources.len()).ok_or(COMPLEX)?;
        let mut at = BTreeMap::new();
        let active = self
            .sources
            .iter()
            .enumerate()
            .filter(|(_, s)| s.edge.top <= y && y < s.edge.bottom);
        for (i, source) in active {
            at.entry(source.edge.at_row(y, true)?).or_insert(i);
        }
        let runs = area.row_runs(y, true)?;
        runs.into_iter()
            .flat_map(|r| [r.left, r.right])
            .map(|x| at.get(&x).copied().ok_or(OPEN))
            .collect()
    }

    fn scan(&mut self, area: &Region) -> ResultOf<()> {
        if self.sources.iter().any(|s| s.edge.curved()) {
            self.levels
                .extend(area.bands.iter().flat_map(|b| [b.top, b.bottom]));
        }
        let mut work: Vec<_> = self
            .levels
            .iter()
            .rev()
            .skip(1)
            .zip(self.levels.iter().rev())
            .map(|(&a, &b)| (a, b))
            .collect();
        sweep(self, area, &mut work)
    }

    // At an Exclude crossing an edge can stay visible on both sides of the
    // crossing while changing from the start of a run to its end. Split it
    // there and give any horizontal through that point the same vertex.
    fn crossings(&mut self, previous: &[usize], seen: &[usize], y: Length) -> ResultOf<()> {
        if previous == seen {
            return Ok(());
        }
        let order: BTreeMap<_, _> = previous
            .iter()
            .copied()
            .enumerate()
            .map(|(i, id)| (id, i.is_multiple_of(2)))
            .collect();
        let changed = seen.iter().copied().enumerate().filter(|&(i, id)| {
            order
                .get(&id)
                .is_some_and(|&left| left != i.is_multiple_of(2))
        });
        for (_, id) in changed {
            let edge = self.sources.get(id).ok_or(OPEN)?.edge;
            self.pin((edge.at_row(y, false)?, y));
        }
        Ok(())
    }

    fn record(&mut self, seen: &[usize], top: Length, bottom: Length) -> ResultOf<()> {
        for &id in seen {
            let edge = self.sources.get(id).ok_or(OPEN)?.edge;
            let split = self
                .pins
                .get(&top)
                .is_some_and(|xs| edge.at_row(top, false).is_ok_and(|x| xs.contains(&x)));
            append(self.visible.entry(id).or_default(), (top, bottom), split);
        }
        Ok(())
    }

    fn pieces(&self) -> ResultOf<Vec<Piece>> {
        let mut result = Vec::new();
        for (&id, spans) in &self.visible {
            let source = *self.sources.get(id).ok_or(OPEN)?;
            let line = source.piece(source.edge.top, source.edge.bottom)?;
            let cuts = self
                .cuts
                .get(&(line.start, line.end))
                .map(Vec::as_slice)
                .unwrap_or_default();
            source.write_spans(spans, cuts, &mut result)?;
        }
        Ok(result)
    }

    // A horizontal boundary joins consecutive unmatched endpoints at a
    // height. Keep the meeting points even if all three tops are flush.
    fn horizontals(&self, pieces: &mut Vec<Piece>, marked: &Region) -> ResultOf<()> {
        let mut rows = BTreeMap::<Length, BTreeSet<Length>>::new();
        for p in pieces.iter() {
            toggle(&mut rows, p.start);
            toggle(&mut rows, p.end);
        }
        for (y, xs) in rows {
            self.join_row(pieces, (y, xs), marked)?;
        }
        Ok(())
    }

    fn join_row(
        &self,
        pieces: &mut Vec<Piece>,
        (y, xs): (Length, BTreeSet<Length>),
        marked: &Region,
    ) -> ResultOf<()> {
        let mut ends = xs.into_iter();
        while let Some(left) = ends.next() {
            self.horizontal(pieces, (left, y, ends.next().ok_or(OPEN)?), marked)?;
        }
        Ok(())
    }

    fn horizontal(
        &self,
        pieces: &mut Vec<Piece>,
        (left, y, right): (Length, Length, Length),
        marked: &Region,
    ) -> ResultOf<()> {
        let mut start = left;
        let pins = self
            .pins
            .get(&y)
            .into_iter()
            .flat_map(|xs| xs.range(left..right))
            .copied();
        for x in pins.filter(|&x| x > left).chain([right]) {
            let mid = grid(start.count().saturating_add(x.count()).div_euclid(2))?;
            let above =
                Length::new(y.count().saturating_sub(1)).is_ok_and(|row| marked.contains(mid, row));
            pieces.push(Piece {
                start: (start, y),
                end: (x, y),
                marked: above != marked.contains(mid, y),
                curve: None,
            });
            start = x;
        }
        Ok(())
    }
}

fn sweep(trace: &mut Trace, area: &Region, work: &mut Vec<(Length, Length)>) -> ResultOf<()> {
    let mut budget = 4_000_000;
    let mut previous = Vec::new();
    while let Some((top, bottom)) = work.pop() {
        let mid = grid(top.count().saturating_add(bottom.count()).div_euclid(2))?;
        let seen = trace.row(area, mid, &mut budget)?;
        if mid != top
            && (trace.row(area, top, &mut budget)? != seen
                || trace.row(area, grid(bottom.count().saturating_sub(1))?, &mut budget)? != seen)
        {
            work.extend([(mid, bottom), (top, mid)]);
            continue;
        }
        trace.crossings(&previous, &seen, top)?;
        trace.record(&seen, top, bottom)?;
        previous = seen;
    }
    Ok(())
}

fn grid(count: i64) -> ResultOf<Length> {
    Length::new(count).map_err(|_| OPEN)
}

fn toggle(rows: &mut BTreeMap<Length, BTreeSet<Length>>, (x, y): Point) {
    let row = rows.entry(y).or_default();
    if !row.insert(x) {
        row.remove(&x);
    }
}

fn append(spans: &mut Vec<(Length, Length)>, (top, bottom): (Length, Length), split: bool) {
    if !split
        && let Some(last) = spans.last_mut()
        && last.1 == top
    {
        last.1 = bottom;
    } else {
        spans.push((top, bottom));
    }
}

impl Source {
    fn write_spans(
        self,
        spans: &[(Length, Length)],
        cuts: &[Point],
        pieces: &mut Vec<Piece>,
    ) -> ResultOf<()> {
        for &(top, bottom) in spans {
            let part = self.piece(top, bottom)?;
            let first = cuts.partition_point(|p| p.1 <= top);
            let last = cuts.partition_point(|p| p.1 < bottom);
            cut_piece(part, cuts.get(first..last).ok_or(OPEN)?, pieces);
        }
        Ok(())
    }

    fn piece(self, top: Length, bottom: Length) -> ResultOf<Piece> {
        let edge = self.edge;
        let (top, bottom) = edge.include_poles(top, bottom)?;
        let start = (edge.at_row(top, false)?, top);
        let end = (edge.at_row(bottom, false)?, bottom);
        let curve = edge.curved().then_some(edge.clipped(top, bottom));
        Ok(Piece {
            start,
            end,
            curve,
            marked: self.marked,
        })
    }
}

fn cut_piece(mut part: Piece, cuts: &[Point], pieces: &mut Vec<Piece>) {
    for &point in cuts {
        pieces.push(Piece { end: point, ..part });
        part.start = point;
    }
    pieces.push(part);
}
