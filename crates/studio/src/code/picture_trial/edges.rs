//! Subdivide the straight side of a box. Vertices live in the shape's own space.
//! A missing stroke leaves both end points available for later edits.
//! Used by: the D14 edge tools and one-time Docket commands.
mod geometry;
mod read;
pub(super) use read::{joined_pick, positive, side};

use super::{Check, Diagnostic, Draft, Field, Picture, Preview, Request, missing};
use std::collections::{BTreeMap, BTreeSet};
use verity_document::Identity;
use verity_numbers::{length::Length, ratio::Ratio, rounding::Rounded};

type ResultOf<T> = Result<T, &'static str>;

/// Side of the unrotated box. Used by: the edge picker and command reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// Left to right across the top.
    Top,
    /// Top to bottom on the right.
    Right,
    /// Left to right across the bottom.
    Bottom,
    /// Top to bottom on the left.
    Left,
}

/// Local coordinates measured from the box's top left. Used by: vertex handles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vertex {
    /// Horizontal position with grid loss.
    pub x: Rounded<Length>,
    /// Vertical position with grid loss.
    pub y: Rounded<Length>,
}

/// One span between neighboring points. Used by: the edge preview and hit testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    /// One-based, including gaps.
    pub number: u16,
    /// First point of this span.
    pub start: Vertex,
    /// Last point, shared with the next span.
    pub end: Vertex,
    /// Omit this span from the stroke. The fill boundary stays connected.
    pub removed: bool,
}

/// Adjustable preview for a selected side. Used by: the Subdivide control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CutControl {
    /// Inspector wording.
    pub label: &'static str,
    /// Each cut adds one point and one segment.
    pub cuts: u16,
}

impl Default for CutControl {
    fn default() -> Self {
        Self {
            label: "Number of cuts",
            cuts: 1,
        }
    }
}

/// One explicit action within a selected shape. Used by: buttons, drags and Docket commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeEdit {
    /// Place this many equally spaced internal vertices.
    Subdivide(u16),
    /// Move an inserted vertex along the local axes by signed distances.
    MoveVertex {
        /// Inserted vertices start at one. The corners stay in place.
        number: u16,
        /// Right is positive.
        dx: Length,
        /// Down is positive.
        dy: Length,
    },
    /// Translate both inserted vertices of an interior segment together.
    MoveSegment {
        /// A segment between two cuts.
        number: u16,
        /// Right is positive.
        dx: Length,
        /// Down is positive.
        dy: Length,
    },
    /// Leave a gap in the stroke, preserving the numbering and fill.
    DeleteSegment(u16),
    /// Put the missing span back using the current stroke.
    RestoreSegment(u16),
    /// Explicitly discard all cuts, moves and gaps on this side.
    Reset,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Division {
    cuts: u16,
    // Coordinates are exact shares of the current side and cross dimension.
    moved: BTreeMap<u16, (Ratio, Ratio)>,
    removed: BTreeSet<u16>,
}

impl Draft {
    /// Try one command against the current box. Used by: visual edge tools.
    /// # Errors
    /// Refuse invalid selections, collapsed spans, locked changes and excessive cuts.
    pub fn edit_edge(&self, id: Identity, side: Side, edit: EdgeEdit) -> Check<Preview> {
        let mut request = Request::new(self, "");
        let picture = request.next.pictures.get_mut(&id).ok_or_else(missing)?;
        picture
            .edit_side(side, edit)
            .map_err(|why| Diagnostic::at("", 0..0, why))?;
        request.finish()
    }
}

impl Picture {
    pub(super) fn cuts_on(&self, side: Side) -> u16 {
        self.divisions.get(&side).map_or(0, |d| d.cuts)
    }

    pub(super) fn has_stroke_gap(&self) -> bool {
        self.divisions.values().any(|side| !side.removed.is_empty())
    }

    pub(super) fn has_moved_vertices(&self) -> bool {
        self.divisions.values().any(|side| !side.moved.is_empty())
    }

    /// Start with one cut or show the current setting. Used by: Subdivide's preview.
    /// # Errors
    /// Select a straight part of a rectangle or square.
    pub fn cut_control(&self, side: Side) -> ResultOf<CutControl> {
        self.edge_frame(side)?;
        let mut control = CutControl::default();
        if let Some(division) = self.divisions.get(&side) {
            control.cuts = division.cuts;
        }
        Ok(control)
    }

    fn edit_side(&mut self, side: Side, edit: EdgeEdit) -> ResultOf<()> {
        let frame = self.edge_frame(side)?;
        let held = self.locked.contains(&Field::Stroke);
        match edit {
            EdgeEdit::Subdivide(cuts) => self.subdivide(side, cuts),
            EdgeEdit::MoveVertex { number, dx, dy } => {
                self.division(side)?.move_vertex(frame, number, (dx, dy))
            }
            EdgeEdit::MoveSegment { number, dx, dy } => {
                self.division(side)?.move_segment(frame, number, (dx, dy))
            }
            EdgeEdit::DeleteSegment(n) => self.division(side)?.change_gap(n, true, held),
            EdgeEdit::RestoreSegment(n) => self.division(side)?.change_gap(n, false, held),
            EdgeEdit::Reset if held && !self.division(side)?.removed.is_empty() => {
                Err("The stroke is locked. Unlock it before resetting a gap.")
            }
            EdgeEdit::Reset => self
                .divisions
                .remove(&side)
                .map(|_| ())
                .ok_or("This side has no cuts."),
        }
    }

    fn division(&mut self, side: Side) -> ResultOf<&mut Division> {
        self.divisions
            .get_mut(&side)
            .ok_or("Subdivide this side first.")
    }

    fn subdivide(&mut self, side: Side, cuts: u16) -> ResultOf<()> {
        if cuts == 0 {
            return Err("Choose at least one cut. Reset the side to remove all cuts.");
        }
        let previous = self.divisions.get(&side);
        if previous.is_some_and(|side| side.cuts == cuts) {
            return Ok(());
        }
        if previous.is_some_and(|side| !side.moved.is_empty() || !side.removed.is_empty()) {
            return Err("This side has edits. Reset the side before replacing its cuts.");
        }
        // Keep the four corners and all cuts inside the Shapes path point budget.
        let other_cuts: u32 = self
            .divisions
            .iter()
            .filter(|&(&key, _)| key != side)
            .map(|(_, division)| u32::from(division.cuts))
            .sum();
        if other_cuts.saturating_add(u32::from(cuts)) > 65_532 {
            return Err("Use fewer cuts. A box can have up to 65,532 added vertices.");
        }
        self.divisions.insert(
            side,
            Division {
                cuts,
                ..Division::default()
            },
        );
        Ok(())
    }
}

impl Division {
    fn change_gap(&mut self, number: u16, delete: bool, held: bool) -> ResultOf<()> {
        if held {
            return Err("The stroke is locked. Unlock it before changing a gap.");
        }
        if number == 0 || number > self.cuts.saturating_add(1) {
            return Err("Choose a segment on this side, starting at 1.");
        }
        if delete && !self.removed.insert(number) {
            return Err("This segment has already been deleted.");
        }
        if !delete && !self.removed.remove(&number) {
            return Err("Choose a missing segment to restore.");
        }
        Ok(())
    }
}
