//! Links retain their original decimal text and byte offsets. The display
//! label may have a different width, including more than one Roman digit.
use super::*;

impl Book<'_> {
    pub(in crate::book) fn source_byte(
        &self,
        t: &Text,
        (j, at): (usize, usize),
    ) -> Option<(usize, usize)> {
        Some((j, translate(&self.replacements(t, true).ok()?, j, at, true)))
    }
}

// Every interior hit stays inside the same occurrence. Only its trailing
// edge maps to the position after the link. All labels here are ASCII.
pub(super) fn translate(changes: &[Replacement], j: usize, at: usize, inverse: bool) -> usize {
    let mut delta = 0isize;
    for c in changes.iter().filter(|c| c.j == j) {
        let (start, from, to) = if inverse {
            (c.start.saturating_add_signed(-delta), c.new.len(), c.old)
        } else {
            (c.start, c.old, c.new.len())
        };
        if at < start {
            break;
        }
        if at < start + from {
            return start.saturating_add_signed(delta) + (at - start).min(to.saturating_sub(1));
        }
        delta += to as isize - from as isize;
    }
    at.saturating_add_signed(delta)
}
