//! Merged shapes, Boolean results and confirmed bridges use the same editable outline. Adjacent edges share a vertex
//! and the numbers of untouched parts survive further subdivisions.
//! Used by: D14 edge picks, movement and checked draft edits.
#[path = "handles.rs"]
mod handles;
pub use handles::{HandleEnd, HandleMode};
#[path = "reshape.rs"]
mod reshape;
#[path = "trace.rs"]
mod trace;
use super::{BezierHandles, Region, ResultOf, section::Edge, selection::Point};
use crate::code::{
    Diagnostic,
    picture_trial::{Draft, Preview, Request},
};
use std::collections::BTreeMap;
use verity_document::Identity;
use verity_numbers::length::Length;

const LIMIT: &str = "Use fewer cuts. The outline has too many parts.";
const BAD_EDGE: &str = "Choose an edge on this outline, starting at 1.";
const BAD_VERTEX: &str = "Choose a vertex on this outline, starting at 1.";
const OUTSIDE: &str = "That move would take the outline outside the grid.";
const COLLAPSE: &str = "Keep neighboring vertices apart. Try a smaller move or fewer cuts.";

/// One shared handle on the page. Used by: the joined vertex picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JoinedVertex {
    /// Stable one-based selection number.
    pub number: u16,
    /// Horizontal page position.
    pub x: Length,
    /// Vertical page position.
    pub y: Length,
    /// How the two Bézier handles at this point respond to editing.
    pub mode: HandleMode,
    /// An endpoint or subdivision of an exposed bridge edge.
    pub bridge: bool,
    /// An endpoint or subdivision of a subtraction boundary.
    pub cut: bool,
}

/// A visible portion of an outer or inner boundary. Used by: edge selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JoinedEdge {
    /// Stable one-based selection number.
    pub number: u16,
    /// Number of the first shared vertex.
    pub start: u16,
    /// Number of the other shared vertex.
    pub end: u16,
    /// This edge came from an exposed part of the bridge.
    pub bridge: bool,
    /// This edge was exposed by a subtraction.
    pub cut: bool,
    /// A stroke gap leaves the closed fill intact.
    pub removed: bool,
    /// Two control points when this edge is an editable cubic Bézier.
    pub handles: Option<BezierHandles>,
    // A clipped analytical arc is retained until its handles are moved.
    curve: Option<Curve>,
}

// The stored junction can be a few grid steps away from the analytic
// crossing. Keep that snap separate from an intentional drag of the handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Curve {
    arc: Edge,
    first: Length,
    last: Length,
}

impl Curve {
    fn translate(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        self.arc.translate(dx, dy)?;
        self.first = self.first.plus(dx).map_err(|_| OUTSIDE)?;
        self.last = self.last.plus(dx).map_err(|_| OUTSIDE)?;
        Ok(())
    }
}

impl JoinedEdge {
    /// Whether the segment follows a curve. Used by: the edge inspector.
    pub fn curved(&self) -> bool {
        self.curve.is_some() || self.handles.is_some()
    }
}

/// Indexed outline in page coordinates. Used by: compound shape handles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JoinedOutline {
    vertices: Vec<JoinedVertex>,
    edges: Vec<JoinedEdge>,
}

/// A one-time change to the joined outline. Used by: Docket and visual editing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlineEdit {
    /// Insert evenly spaced vertices along an existing edge.
    Subdivide {
        /// Selected edge.
        edge: u16,
        /// Number of new points.
        cuts: u16,
    },
    /// Insert one vertex at a specific fraction of the edge parameter.
    InsertVertex {
        /// Edge to split.
        edge: u16,
        /// Position measured from its start, strictly inside the edge.
        numerator: u16,
        /// Denominator of the position.
        denominator: u16,
    },
    /// Move a corner, junction or inserted vertex by a signed page distance.
    MoveVertex {
        /// Selected vertex.
        vertex: u16,
        /// Right is positive.
        dx: Length,
        /// Down is positive.
        dy: Length,
    },
    /// Translate an edge together with its shared endpoints.
    MoveEdge {
        /// Selected edge.
        edge: u16,
        /// Right is positive.
        dx: Length,
        /// Down is positive.
        dy: Length,
    },
    /// Turn a segment into a cubic Bézier, optionally bending its midpoint.
    Curve {
        /// Selected edge.
        edge: u16,
        /// Signed midpoint offset in page coordinates. None uses a default bend.
        bend: Option<(Length, Length)>,
    },
    /// Move one Bézier handle by a signed distance.
    MoveHandle {
        /// Selected edge.
        edge: u16,
        /// Which end of the edge owns the handle.
        end: HandleEnd,
        /// Horizontal and vertical distance.
        delta: (Length, Length),
    },
    /// Place one Bézier handle at a specific grid location.
    SetHandle {
        /// Selected edge.
        edge: u16,
        /// Which end of the edge owns the handle.
        end: HandleEnd,
        /// Absolute page coordinates.
        point: (Length, Length),
    },
    /// Change how a point's two handles work together.
    Handles {
        /// Shared vertex.
        vertex: u16,
        /// Relationship between neighboring handles.
        mode: HandleMode,
    },
    /// Replace a curve by the direct line between its current endpoints.
    Straighten(u16),
    /// Open a gap in the stroke only.
    DeleteEdge(u16),
    /// Close an existing stroke gap.
    RestoreEdge(u16),
}

impl JoinedVertex {
    fn shift(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        self.x = self.x.plus(dx).map_err(|_| OUTSIDE)?;
        self.y = self.y.plus(dy).map_err(|_| OUTSIDE)?;
        Ok(())
    }
}

fn index(number: u16) -> usize {
    // Zero is not a selectable number. Leave it outside any outline.
    usize::from(number).checked_sub(1).unwrap_or(usize::MAX)
}

fn next(count: usize) -> ResultOf<u16> {
    u16::try_from(count.saturating_add(1)).map_err(|_| LIMIT)
}

impl JoinedOutline {
    /// Current one-based vertex list. Used by: selection and position readouts.
    pub fn vertices(&self) -> &[JoinedVertex] {
        &self.vertices
    }

    /// Exposed edges including the edges of holes. Used by: selection and stroke gaps.
    pub fn edges(&self) -> &[JoinedEdge] {
        &self.edges
    }

    /// Find a handle by its stable number. Used by: visual handles and Docket picks.
    pub fn vertex(&self, number: u16) -> Option<&JoinedVertex> {
        self.vertices.get(index(number))
    }

    /// Find a segment by its stable number. Used by: the edge picker.
    pub fn edge(&self, number: u16) -> Option<&JoinedEdge> {
        self.edges.get(index(number))
    }

    fn point(&self, number: u16) -> ResultOf<Point> {
        let p = self.vertex(number).ok_or(BAD_VERTEX)?;
        Ok((p.x, p.y))
    }

    fn add_vertex(&mut self, (x, y): Point, (bridge, cut): (bool, bool)) -> ResultOf<u16> {
        let number = next(self.vertices.len())?;
        self.vertices.push(JoinedVertex {
            number,
            mode: HandleMode::Free,
            x,
            y,
            bridge,
            cut,
        });
        Ok(number)
    }

    fn shared(
        &mut self,
        known: &mut BTreeMap<Point, u16>,
        point: Point,
        flags: (bool, bool),
    ) -> ResultOf<u16> {
        if let Some(&number) = known.get(&point) {
            let vertex = self.vertices.get_mut(index(number)).ok_or(BAD_VERTEX)?;
            vertex.bridge |= flags.0;
            vertex.cut |= flags.1;
            return Ok(number);
        }
        let number = self.add_vertex(point, flags)?;
        known.insert(point, number);
        Ok(number)
    }

    pub(in super::super) fn translate(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        for point in &mut self.vertices {
            point.shift(dx, dy)?;
        }
        for handles in self
            .edges
            .iter_mut()
            .filter_map(|edge| edge.handles.as_mut())
        {
            handles.translate(dx, dy)?;
        }
        for curve in self.edges.iter_mut().filter_map(|edge| edge.curve.as_mut()) {
            curve.translate(dx, dy)?;
        }
        Ok(())
    }
}

impl Draft {
    /// Look up a merged shape, applied Boolean result or confirmed connection. Used by: joined edge and vertex picks.
    pub fn joined_outline(&self, id: Identity) -> Option<&JoinedOutline> {
        self.compound(id)?.outline.as_ref()
    }

    /// Preview an edit, then update dependent cuts and any pending bridge.
    /// Used by: visual handles and the selected object's Docket commands.
    /// # Errors
    /// Reject unavailable outlines, missing parts, collapsed edges and invalid dependent geometry.
    pub fn edit_outline(&self, id: Identity, edit: OutlineEdit) -> Result<Preview, Diagnostic> {
        let mut request = Request::new(self, "");
        let error = |why: &'static str| Diagnostic::at("", 0..0, why);
        let item = request.next.compounds.get_mut(&id).ok_or_else(|| {
            error("Choose a merged shape, applied Boolean result or confirmed connection.")
        })?;
        if item.definition.is_some() {
            return Err(error(super::super::LIVE_EDIT));
        }
        let outline = item.outline.as_mut().ok_or_else(|| {
            error("Choose a merged shape, applied Boolean result or confirmed connection.")
        })?;
        if outline.change(edit).map_err(error)? {
            item.region = outline.region().map_err(error)?;
        }
        request.finish()
    }
}
