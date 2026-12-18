//! Checked docket edits on detached Document revisions.
use super::{Row, commands::DocketAction};
use verity_document::{Change, DocketFacts, Document, LiveRow, Outcome, Own, Refusal};

/// Read headers in project order without walking pages or interpreting desktop artwork.
///
/// # Errors
/// An inconsistent project member yields its missing or wrong-kind refusal.
pub fn ordered(doc: &Document) -> impl Iterator<Item = Result<(&LiveRow, &DocketFacts), Refusal>> {
    doc.dockets().map(|id| {
        let owner = doc.row(id).ok_or(Refusal::NoSuchThing(id))?;
        let Own::Docket(facts) = &owner.own else {
            return Err(Refusal::WrongKind(id));
        };
        Ok((owner, facts))
    })
}

/// Inputs for one author command. Row references come from the opened Pages view.
#[derive(Debug)]
pub enum DocketEdit<'a> {
    /// Insert immediately after the selected header.
    AddAfter(DocketFacts),
    /// Replace the selected name.
    Rename(String),
    /// Replace the resolved header’s authored options.
    Pagination(verity_document::DocketPagination),
    /// Take the destination header's current ordinal as the final position.
    MoveTo(&'a Row<'a>),
    /// Remove the selected empty docket.
    Delete,
}

/// Keep command targeting failures distinct from authored value refusals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditError {
    /// The selection or requested operation is unavailable.
    Unavailable(&'static str),
    /// Document rejected the requested value or transition.
    Refused(Refusal),
}

impl DocketEdit<'_> {
    /// The matching command for labels and availability.
    pub fn action(&self) -> DocketAction {
        match self {
            Self::AddAfter(_) => DocketAction::Add,
            Self::Pagination(_) => DocketAction::Pagination,
            Self::Rename(_) => DocketAction::Rename,
            Self::MoveTo(_) => DocketAction::Move,
            Self::Delete => DocketAction::Delete,
        }
    }

    /// Recheck both ends of a move and return Document's revision, writes and reads.
    /// The caller retains the input document and decides whether to keep the result.
    ///
    /// # Errors
    /// Refuses unavailable or stale headers and preserves Document's typed refusals.
    pub fn apply(self, header: &Row<'_>, doc: &Document) -> Result<Outcome, EditError> {
        let target = self
            .action()
            .resolve(header, doc)
            .map_err(EditError::Unavailable)?;
        let change = match self {
            Self::AddAfter(facts) => {
                let at = target
                    .position
                    .checked_add(1)
                    .ok_or(EditError::Refused(Refusal::WorkingFault))?;
                Change::AddDocket(facts, at)
            }
            Self::Pagination(p) => Change::SetPagination(target.id, p),
            Self::Rename(name) => Change::RenameDocket(target.id, name),
            Self::MoveTo(destination) => {
                let to = DocketAction::Move
                    .resolve(destination, doc)
                    .map_err(EditError::Unavailable)?;
                Change::MoveDocket(target.id, to.position)
            }
            Self::Delete => Change::DeleteDocket(target.id),
        };
        doc.apply(change).map_err(EditError::Refused)
    }
}
