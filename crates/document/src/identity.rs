//! Project-wide names and the greatest one spent (Document Idn 1–4, Gen 11).
//!
//! Used by: the Document change and snapshot interfaces.

use crate::Refusal;

const LAST_IDENTITY: u64 = 9_007_199_254_740_991;

/// The stable number of a thing. Its presence and kind are checked in the document.
///
/// Used by: saved thing rows, references and writes.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Identity(u64);

/// The largest identity spent in a project, even when the thing has been deleted.
///
/// Used by: Record snapshots and candidate Document changes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IdentityCounter(u64);

impl Identity {
    /// The project entry. No allocation hands out this number.
    /// Used by: project creation, project edits and stored-state validation.
    pub const PROJECT: Self = Self(0);
    /// The ordinary docket created with the project.
    /// Used by: project creation and stored identity validation.
    pub const STARTING_DOCKET: Self = Self(1);
    /// The base style created with the project.
    /// Used by: project creation and base-style validation.
    pub const BASE_STYLE: Self = Self(2);

    /// Reads a project-wide identity from 0 through 9,007,199,254,740,991 inclusive.
    /// Returns `None` above that ceiling.
    ///
    /// Used by: Document inputs and saved-state validation.
    pub const fn new(value: u64) -> Option<Self> {
        if value <= LAST_IDENTITY {
            Some(Self(value))
        } else {
            None
        }
    }

    /// Returns the exact whole number for references and saved rows.
    ///
    /// Used by: Record and the Document cases.
    pub const fn value(self) -> u64 {
        self.0
    }
}

impl IdentityCounter {
    /// A new project has spent the starting docket and base style identities.
    /// Used by: `Document::new`, `IdentityCounter::from_saved`.
    pub const START: Self = Self(Identity::BASE_STYLE.0);

    /// Reads a saved ceiling from 2 through 9,007,199,254,740,991 inclusive.
    /// Returns `None` for every other `u64`. The ceiling may exceed the largest live identity.
    ///
    /// Used by: the Document snapshot reader.
    pub const fn from_saved(value: u64) -> Option<Self> {
        if value >= Self::START.0 && value <= LAST_IDENTITY {
            Some(Self(value))
        } else {
            None
        }
    }

    /// Returns the value kept alongside entry zero in a snapshot.
    ///
    /// Used by: Record and the Document cases.
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Reserves a whole change's identities on a candidate, leaving this counter intact.
    ///
    /// # Errors
    ///
    /// Returns `identities_used_up` when fewer than `count` legal identities remain.
    ///
    /// Used by: Document commands that make things.
    pub fn reserve(self, count: u64) -> Result<Self, Refusal> {
        if count > LAST_IDENTITY.saturating_sub(self.0) {
            return Err(Refusal::IdentitiesUsedUp);
        }
        Ok(Self(self.0.saturating_add(count)))
    }

    /// Raises the ceiling when a historical creation restores a higher identity.
    ///
    /// Used by: replay after a made write has fitted.
    #[must_use]
    pub fn including(self, made: Identity) -> Self {
        Self(self.0.max(made.0))
    }
}
