//! The filled outline is a flat sequence of shapes and Boolean choices.
//! A merged copy retains its curves and vertices independently of its sources.
//! Used by: page hit testing, further combinations and movement.
use super::{
    Boolean, Cell, Region, ResultOf, Run, combine_runs, sampling::pair_crossings, section::Edge,
};
use verity_numbers::length::Length;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Cells(Vec<Cell>),
    Boundary(Vec<Edge>),
    Apply(Boolean),
}

impl Part {
    fn size(&self) -> usize {
        match self {
            Self::Apply(_) => 1,
            Self::Cells(cells) => cells.len().saturating_add(1),
            Self::Boundary(edges) => edges.len().saturating_add(1),
        }
    }

    fn test(&self, x: Length, y: Length, stack: &mut Vec<bool>) -> bool {
        match self {
            Self::Cells(cells) => cells
                .iter()
                .any(|cell| x >= cell.left && x < cell.right && y >= cell.top && y < cell.bottom),
            Self::Boundary(edges) => edges
                .iter()
                .fold(false, |inside, edge| inside ^ edge.crosses(x, y)),
            Self::Apply(operation) => {
                // join_outlines appends two whole operands before each operation.
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                operation.includes(a, b)
            }
        }
    }

    fn row(&self, y: Length, half_step: bool, stack: &mut Vec<Vec<Run>>) -> ResultOf<Vec<Run>> {
        match self {
            Self::Cells(cells) => Ok(cells
                .iter()
                .filter(|area| area.top <= y && y < area.bottom)
                .map(|area| Run {
                    left: area.left,
                    right: area.right,
                })
                .collect()),
            Self::Boundary(edges) => pair_crossings(
                edges
                    .iter()
                    .filter(|edge| edge.top <= y && y < edge.bottom)
                    .map(|edge| edge.at_row(y, half_step)),
            ),
            Self::Apply(operation) => {
                let why = "This outline needs two shapes.";
                let b = stack.pop().ok_or(why)?;
                let a = stack.pop().ok_or(why)?;
                Ok(combine_runs(&a, &b, *operation))
            }
        }
    }

    fn translate(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        match self {
            Self::Cells(cells) => cells.iter_mut().try_for_each(|cell| cell.translate(dx, dy)),
            Self::Boundary(edges) => edges.iter_mut().try_for_each(|edge| edge.translate(dx, dy)),
            Self::Apply(_) => Ok(()),
        }
    }
}

impl Boolean {
    pub(super) fn includes(self, a: bool, b: bool) -> bool {
        match self {
            Self::Union => a || b,
            Self::Intersect => a && b,
            Self::Subtract => a && !b,
            Self::Exclude => a ^ b,
        }
    }
}

impl Cell {
    pub(super) fn translate(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        let outside = "Moving this outline would leave the grid.";
        self.left = self.left.plus(dx).map_err(|_| outside)?;
        self.right = self.right.plus(dx).map_err(|_| outside)?;
        self.top = self.top.plus(dy).map_err(|_| outside)?;
        self.bottom = self.bottom.plus(dy).map_err(|_| outside)?;
        Ok(())
    }
}

impl Region {
    /// Filled horizontal spans at one page height, from the first included grid
    /// position to the first excluded one. Uses the original edges for Boolean shapes.
    /// Used by: the shape preview and cut edge inspection.
    /// # Errors
    /// Refuse an incomplete crossing pair or an out-of-grid position.
    pub fn spans_at(&self, y: Length) -> ResultOf<Vec<(Length, Length)>> {
        Ok(self
            .row_runs(y, false)?
            .iter()
            .map(|span| (span.left, span.right))
            .collect())
    }

    pub(super) fn row_runs(&self, y: Length, half_step: bool) -> ResultOf<Vec<Run>> {
        let mut stack = Vec::new();
        for part in &self.outline {
            let row = part.row(y, half_step, &mut stack)?;
            stack.push(row);
        }
        Ok(stack.pop().unwrap_or_else(|| self.at(y).to_vec()))
    }

    pub(super) fn inside_outline(&self, x: Length, y: Length) -> bool {
        let mut stack = Vec::new();
        for part in &self.outline {
            let value = part.test(x, y, &mut stack);
            stack.push(value);
        }
        stack.pop().unwrap_or_default()
    }

    pub(super) fn translate_outline(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        self.outline
            .iter_mut()
            .try_for_each(|part| part.translate(dx, dy))
    }

    fn parts(&self) -> Vec<Part> {
        if self.outline.is_empty() {
            return vec![Part::Cells(self.cells().collect())];
        }
        self.outline.clone()
    }

    pub(super) fn join_outlines(&self, operation: Boolean, other: &Self) -> ResultOf<Vec<Part>> {
        if self.outline.is_empty() && other.outline.is_empty() {
            return Ok(Vec::new());
        }
        let mut parts = self.parts();
        parts.extend(other.parts());
        parts.push(Part::Apply(operation));
        if parts.iter().map(Part::size).sum::<usize>() > 262_144 {
            return Err("This outline has too many edges to preview. Select fewer shapes.");
        }
        Ok(parts)
    }
}
