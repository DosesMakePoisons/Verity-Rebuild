//! A handle belongs to one end of a cubic. A vertex can coordinate the handles
//! of two incident edges, independent of the direction each edge was drawn.
//! Used by: path drags, the handle inspector and Docket.
#[path = "tangent.rs"]
mod tangent;
use super::super::bezier::shift;
use super::{
    BAD_EDGE, BAD_VERTEX, BezierHandles, JoinedEdge, JoinedOutline, Length, Point, ResultOf, index,
};
use tangent::{along, arc_fit, bend_line, opposite};

const MISSING: &str = "Curve this edge first to give it two handles.";
const GAP: &str = "Restore this edge before changing its curve.";
const JUNCTION: &str = "Choose a point where exactly two edges meet.";

/// End of the numbered edge. Used by: the Bézier handle picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleEnd {
    /// First vertex.
    Start,
    /// Last vertex.
    End,
}

/// How two controls at a shared vertex respond to dragging. Used by: path editing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleMode {
    /// Independent directions and lengths.
    Free,
    /// Stay on the same tangent with independent lengths.
    Aligned,
    /// Stay on the same tangent at equal distances.
    Mirrored,
    /// Derive tangents from neighboring points until dragged.
    Auto,
    /// Aim directly at the neighboring points until dragged.
    Vector,
}

#[derive(Clone, Copy)]
struct Pick {
    number: u16,
    end: HandleEnd,
}

impl Pick {
    fn edge(self, path: &JoinedOutline) -> ResultOf<JoinedEdge> {
        let edge = *path.edge(self.number).ok_or(BAD_EDGE)?;
        if edge.removed {
            return Err(GAP);
        }
        Ok(edge)
    }

    fn vertex(self, edge: JoinedEdge) -> u16 {
        match self.end {
            HandleEnd::Start => edge.start,
            HandleEnd::End => edge.end,
        }
    }

    fn neighbor(self, path: &JoinedOutline) -> ResultOf<Point> {
        let edge = self.edge(path)?;
        path.point(match self.end {
            HandleEnd::Start => edge.end,
            HandleEnd::End => edge.start,
        })
    }

    fn get(self, path: &JoinedOutline) -> ResultOf<Point> {
        let controls = self.edge(path)?.handles.ok_or(MISSING)?;
        Ok(match self.end {
            HandleEnd::Start => controls.start,
            HandleEnd::End => controls.end,
        })
    }

    fn put(self, path: &mut JoinedOutline, point: Point) -> ResultOf<()> {
        let control = path
            .edge_mut(self.number)?
            .handles
            .as_mut()
            .ok_or(MISSING)?;
        match self.end {
            HandleEnd::Start => control.start = point,
            HandleEnd::End => control.end = point,
        }
        Ok(())
    }
}

impl JoinedEdge {
    fn at(self, v: u16) -> Option<Pick> {
        let end = if self.start == v {
            HandleEnd::Start
        } else if self.end == v {
            HandleEnd::End
        } else {
            return None;
        };
        Some(Pick {
            number: self.number,
            end,
        })
    }

    fn shift_control(&mut self, v: u16, delta: Point) -> ResultOf<Option<u16>> {
        let Some(h) = &mut self.handles else {
            return Ok(None);
        };
        if self.start == v {
            shift(&mut h.start, delta.0, delta.1)?;
            return Ok(Some(self.end));
        }
        if self.end == v {
            shift(&mut h.end, delta.0, delta.1)?;
            return Ok(Some(self.start));
        }
        Ok(None)
    }
}

impl JoinedOutline {
    fn edge_mut(&mut self, n: u16) -> ResultOf<&mut JoinedEdge> {
        self.edges.get_mut(index(n)).ok_or(BAD_EDGE)
    }

    fn mode(&mut self, v: u16) -> ResultOf<&mut HandleMode> {
        Ok(&mut self.vertices.get_mut(index(v)).ok_or(BAD_VERTEX)?.mode)
    }

    fn pair(&self, v: u16) -> ResultOf<(Pick, Pick)> {
        let mut picks = self.edges.iter().filter_map(|e| e.at(v));
        let a = picks.next().ok_or(JUNCTION)?;
        let b = picks.next().ok_or(JUNCTION)?;
        if picks.next().is_some() {
            return Err(JUNCTION);
        }
        Ok((a, b))
    }

    pub(super) fn bend(&mut self, n: u16, offset: Option<Point>) -> ResultOf<bool> {
        let edge = *self.edge(n).ok_or(BAD_EDGE)?;
        if edge.removed {
            return Err(GAP);
        }
        if edge.handles.is_some() {
            return Err("This edge already has handles. Move a handle or straighten the edge.");
        }
        let controls = if edge.curve.is_some() {
            arc_fit(self, edge, offset)?
        } else {
            bend_line(self.point(edge.start)?, self.point(edge.end)?, offset)?
        };
        let target = self.edge_mut(n)?;
        target.curve = None;
        target.handles = Some(controls);
        Ok(true)
    }

    pub(super) fn straighten(&mut self, n: u16) -> ResultOf<bool> {
        let edge = self.edge_mut(n)?;
        if edge.removed {
            return Err(GAP);
        }
        if !edge.curved() {
            return Err("This edge is already straight.");
        }
        edge.curve = None;
        edge.handles = None;
        let ends = [edge.start, edge.end];
        for v in ends {
            *self.mode(v)? = HandleMode::Free;
        }
        Ok(true)
    }

    pub(super) fn drag(&mut self, n: u16, end: HandleEnd, delta: Point) -> ResultOf<bool> {
        let mut point = Pick { number: n, end }.get(self)?;
        shift(&mut point, delta.0, delta.1)?;
        self.place(n, end, point)
    }

    pub(super) fn place(&mut self, n: u16, end: HandleEnd, point: Point) -> ResultOf<bool> {
        let pick = Pick { number: n, end };
        let v = pick.vertex(pick.edge(self)?);
        if pick.get(self)? == point {
            return Ok(false);
        }
        pick.put(self, point)?;
        let mode = self.mode(v)?;
        *mode = match *mode {
            HandleMode::Auto => HandleMode::Aligned,
            HandleMode::Vector => HandleMode::Free,
            other @ (HandleMode::Free | HandleMode::Aligned | HandleMode::Mirrored) => other,
        };
        if *mode == HandleMode::Free {
            return Ok(true);
        }
        let (a, b) = self.pair(v)?;
        let other = if a.number == n { b } else { a };
        self.follow(v, pick, other)?;
        Ok(true)
    }

    fn follow(&mut self, v: u16, leader: Pick, other: Pick) -> ResultOf<()> {
        let mirror = *self.mode(v)? == HandleMode::Mirrored;
        let center = self.point(v)?;
        let next = opposite(center, leader.get(self)?, other.get(self)?, mirror)?;
        other.put(self, next)
    }

    pub(super) fn set_mode(&mut self, v: u16, mode: HandleMode) -> ResultOf<bool> {
        let center = self.point(v)?;
        if mode == HandleMode::Free {
            *self.mode(v)? = mode;
            return Ok(false);
        }
        let (mut a, mut b) = self.pair(v)?;
        if a.edge(self)?.handles.is_none() {
            std::mem::swap(&mut a, &mut b);
        }
        for pick in [a, b] {
            self.enable(pick)?;
        }
        *self.mode(v)? = mode;
        match mode {
            HandleMode::Free => (),
            HandleMode::Aligned | HandleMode::Mirrored => self.follow(v, a, b)?,
            HandleMode::Auto | HandleMode::Vector => self.tangents(center, (a, b), mode)?,
        }
        Ok(true)
    }

    fn enable(&mut self, pick: Pick) -> ResultOf<()> {
        let edge = pick.edge(self)?;
        if edge.handles.is_some() {
            return Ok(());
        }
        let offset = edge.curve.is_none().then_some((Length::ZERO, Length::ZERO));
        self.bend(pick.number, offset)?;
        Ok(())
    }

    fn tangents(&mut self, center: Point, (a, b): (Pick, Pick), mode: HandleMode) -> ResultOf<()> {
        let (first, last) = (a.neighbor(self)?, b.neighbor(self)?);
        let (from, to) = if mode == HandleMode::Auto {
            (last, first)
        } else {
            (center, center)
        };
        a.put(self, along(center, first, from)?)?;
        b.put(self, along(center, last, to)?)
    }

    pub(super) fn shift_handles(&mut self, v: u16, dx: Length, dy: Length) -> ResultOf<()> {
        let mut changed = vec![v];
        for edge in &mut self.edges {
            changed.extend(edge.shift_control(v, (dx, dy))?);
        }
        for number in changed {
            self.adjust(number)?;
        }
        Ok(())
    }

    fn adjust(&mut self, v: u16) -> ResultOf<()> {
        let mode = *self.mode(v)?;
        if matches!(mode, HandleMode::Auto | HandleMode::Vector) {
            self.tangents(self.point(v)?, self.pair(v)?, mode)?;
        }
        Ok(())
    }
}
