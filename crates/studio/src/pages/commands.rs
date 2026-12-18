//! Commands shared by the Pages panel, menus, keyboard and search.
use super::Row;
use verity_document::{Document, Facing, Identity, Own};

/// Persistent identity paired with a position in the reading order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target<I> {
    /// Identity at capture time.
    pub id: I,
    /// Zero-based reading position.
    pub position: usize,
}
impl<I: PartialEq> Target<I> {
    /// Recheck the item occupying the captured position.
    ///
    /// # Errors
    /// Refuses moved, replaced or missing items.
    pub fn resolve(&self, at: impl FnOnce(usize) -> Option<I>) -> Result<usize, &'static str> {
        if at(self.position).as_ref() == Some(&self.id) {
            Ok(self.position)
        } else {
            Err("Reading order changed. Choose the target again.")
        }
    }
}

/// Reading sequence edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit<I = usize> {
    /// Insert a blank page.
    Add,
    /// Copy the visible page.
    Duplicate,
    /// Remove the visible page.
    Delete,
    /// Source, destination and whether to insert after it.
    Move(I, I, bool),
}
impl<I> Edit<I> {
    /// Commands offered by both dock and search.
    pub const BUTTONS: [Self; 3] = [Self::Add, Self::Duplicate, Self::Delete];
    /// Short caption and full command label.
    pub const fn labels(&self) -> (&'static str, &'static str) {
        match self {
            Self::Add => ("Add", "Add page"),
            Self::Duplicate => ("Duplicate", "Duplicate page"),
            Self::Delete => ("Delete", "Delete page"),
            Self::Move(..) => ("Move", "Move page"),
        }
    }
    /// Check before publishing or changing the sequence.
    ///
    /// # Errors
    /// Returns the reason an edit is unavailable.
    pub fn check(
        &self,
        dragging: bool,
        library_source: bool,
        keeps_page: bool,
    ) -> Result<(), &'static str> {
        if dragging {
            return Err("Finish the drag first");
        }
        match self {
            Self::Delete if library_source => {
                Err("Unlink library sources before deleting this page")
            }
            Self::Delete if !keeps_page => Err("Keep at least one page"),
            Self::Add | Self::Duplicate | Self::Delete | Self::Move(..) => Ok(()),
        }
    }
}

/// Navigation within a docket or legacy publication.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Page Up.
    Previous,
    /// Page Down.
    Next,
}
impl Step {
    /// Caption and keyboard hint.
    pub const fn labels(self) -> (&'static str, &'static str) {
        match self {
            Self::Previous => ("Previous", "Page Up"),
            Self::Next => ("Next", "Page Down"),
        }
    }
    /// First reading position of the adjacent spread, if present.
    pub fn destination(self, facing: Facing, position: usize, count: usize) -> Option<usize> {
        if position >= count {
            return None;
        }
        let row = facing.spread_index(position);
        let next = match self {
            Self::Previous => row.checked_sub(1)?,
            Self::Next => row.checked_add(1)?,
        };
        Some(facing.spread_pages(next, count)?.0)
    }
}

/// Header commands available to the headless Pages view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocketAction {
    /// Collapse or expand the view.
    Toggle,
    /// Insert after this docket.
    Add,
    /// Edit the name.
    Rename,
    /// Change docket pagination.
    Pagination,
    /// Change project order.
    Move,
    /// Remove an empty docket.
    Delete,
}
impl DocketAction {
    /// Label for the current header state.
    pub const fn label(self, collapsed: bool) -> &'static str {
        match self {
            Self::Toggle if collapsed => "Expand docket",
            Self::Toggle => "Collapse docket",
            Self::Add => "Add docket",
            Self::Rename => "Rename docket",
            Self::Pagination => "Docket pagination",
            Self::Move => "Move docket",
            Self::Delete => "Delete docket",
        }
    }
    /// Check a desktop command without enabling publication edits.
    ///
    /// # Errors
    /// Refuses stale targets, invalid deletions and unsupported desktop changes.
    pub fn check(self, row: &Row<'_>, doc: &Document) -> Result<Identity, &'static str> {
        let target = self.resolve(row, doc)?;
        if self == Self::Toggle {
            Ok(target.id)
        } else {
            Err("Page growth and Undo cannot yet preserve docket edits")
        }
    }

    pub(super) fn resolve(
        self,
        row: &Row<'_>,
        doc: &Document,
    ) -> Result<Target<Identity>, &'static str> {
        let Row::Header {
            docket,
            facts,
            position,
            ..
        } = row
        else {
            return Err("Choose a docket header");
        };
        let target = Target {
            id: *docket,
            position: *position,
        };
        target.resolve(|i| doc.dockets().nth(i))?;
        let owner = doc.row(*docket).ok_or("Docket removed")?;
        if !matches!(&owner.own, Own::Docket(now) if now == *facts) {
            return Err("Docket changed. Choose the target again.");
        }
        match self {
            Self::Delete if owner.order().next().is_some() => {
                Err("Empty the docket before deleting it")
            }
            Self::Delete if doc.dockets().nth(1).is_none() => Err("Keep at least one docket"),
            Self::Move if doc.dockets().nth(1).is_none() => Err("No other docket to move past"),
            Self::Toggle
            | Self::Add
            | Self::Rename
            | Self::Pagination
            | Self::Move
            | Self::Delete => Ok(target),
        }
    }
}

impl Row<'_> {
    /// Resolve a page selected on this spread against a later revision.
    ///
    /// # Errors
    /// Refuses a different spread, a moved docket or a changed page slot.
    pub fn resolve_page(
        &self,
        id: Identity,
        doc: &Document,
    ) -> Result<verity_document::PagePlace, &'static str> {
        let Self::Spread {
            docket,
            position,
            first,
            second,
        } = self
        else {
            return Err("Choose a page");
        };
        let page = [Some(first), second.as_ref()]
            .into_iter()
            .flatten()
            .find(|p| p.id == id)
            .ok_or("Choose a page on this spread")?;
        Target {
            id: *docket,
            position: *position,
        }
        .resolve(|i| doc.dockets().nth(i))?;
        let owner = doc.row(*docket).ok_or("Docket removed")?;
        let position = Target {
            id,
            position: page.position,
        }
        .resolve(|i| owner.order().nth(i))?;
        if &doc
            .page_facts(id)
            .map_err(verity_document::Refusal::sentence)?
            .role
            != page.role
        {
            return Err("Page protection changed. Choose the page again.");
        }
        Ok(verity_document::PagePlace {
            docket: *docket,
            position,
        })
    }
}
