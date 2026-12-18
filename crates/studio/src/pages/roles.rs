//! Explicit page protection commands for a captured spread.
use super::{Page, Row, dockets::EditError};
use crate::pagination::protection::Intent;
use verity_document::{Change, Document, Identity, Outcome, PageRole};

impl Page<'_> {
    /// Explain the live protection without inventing a history of earlier customizations.
    pub fn protection(&self) -> String {
        match self.role {
            PageRole::Authored => "Authored page. Kept until explicitly deleted.".into(),
            PageRole::Continuation { owner } => format!(
                "Continuation for story #s{}. Keep this page to prevent automatic removal.",
                owner.value()
            ),
            PageRole::Reserved {
                purpose,
                allowed_owner,
            } => {
                let assignment = allowed_owner.map_or_else(
                    || "Unassigned".into(),
                    |id| format!("Assigned to story #s{}", id.value()),
                );
                let label = purpose.as_deref().unwrap_or("Reserved space");
                format!("Reserved page. {label}. {assignment}.")
            }
        }
    }
}

/// Each command changes only the role on the chosen page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageEdit {
    /// Promote a continuation with the same rule as automatic protection.
    Keep,
    /// Reserve a page or edit its purpose, preserving any assignment.
    Reserve(Option<String>),
    /// Assign or reassign an existing reservation to a live story.
    Assign(Identity),
    /// Retain the reservation but remove its assignment.
    Unassign,
    /// End a reservation and keep the page as authored.
    Release,
}

impl PageEdit {
    /// Caption for a menu or search result.
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Keep => "Keep page",
            Self::Reserve(_) => "Reserve page",
            Self::Assign(_) => "Assign story",
            Self::Unassign => "Clear assignment",
            Self::Release => "Release reservation",
        }
    }

    /// Prepare the command for the same revision's pagination session.
    ///
    /// # Errors
    /// Rejects stale spreads, unsupported transitions and incompatible frame owners.
    /// Document validates the purpose when applying the proposal.
    pub fn change(
        self,
        row: &Row<'_>,
        page: Identity,
        doc: &Document,
    ) -> Result<Option<Change>, EditError> {
        use PageRole::{Authored, Continuation, Reserved};
        row.resolve_page(page, doc)
            .map_err(EditError::Unavailable)?;
        let current = &doc.page_facts(page).map_err(EditError::Refused)?.role;
        let role = match (self, current) {
            (Self::Keep, Reserved { .. }) => {
                return Err(EditError::Unavailable(
                    "Release the reservation to keep this page as authored.",
                ));
            }
            (Self::Keep, _) => {
                return Intent::Keep(page)
                    .protection(doc)
                    .map_err(EditError::Refused);
            }
            (Self::Reserve(purpose), role) => Reserved {
                purpose,
                allowed_owner: match role {
                    Authored => None,
                    Continuation { owner } => Some(*owner),
                    Reserved { allowed_owner, .. } => *allowed_owner,
                },
            },
            (Self::Assign(owner), Reserved { purpose, .. }) => Reserved {
                purpose: purpose.clone(),
                allowed_owner: Some(owner),
            },
            (Self::Unassign, Reserved { purpose, .. }) => Reserved {
                purpose: purpose.clone(),
                allowed_owner: None,
            },
            (Self::Release, Reserved { .. }) => Authored,
            (Self::Assign(_) | Self::Unassign | Self::Release, _) => {
                return Err(EditError::Unavailable("Choose a reserved page."));
            }
        };
        if &role == current {
            return Ok(None);
        }
        if let Reserved { allowed_owner, .. } = &role {
            doc.check_page_frames(page, *allowed_owner)
                .map_err(EditError::Refused)?;
        }
        Ok(Some(Change::SetPageRole(page, role)))
    }

    /// Apply privately and return the existing reversible Document outcome.
    ///
    /// # Errors
    /// Preserves targeting failures and typed Document refusals.
    pub fn apply(
        self,
        row: &Row<'_>,
        page: Identity,
        doc: &Document,
    ) -> Result<Outcome, EditError> {
        let Some(change) = self.change(row, page, doc)? else {
            return Ok(Outcome::NothingToDo);
        };
        doc.apply(change).map_err(EditError::Refused)
    }
}
