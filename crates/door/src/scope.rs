//! Restricted answers carry their scope without exposing a capture or its report.
//! Used by: trusted hosts lending a view of one docket's format users.

use super::{Capture, ReadError, Replay, Revision, query};
use std::collections::BTreeSet;
use verity_document::{Identity, LiveRow, Own, Refusal};

/// Extent requested by a caller or covered by an answer.
/// Used by: callers distinguishing a local absence from a project-wide absence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// All dockets. A single docket grant cannot answer this request.
    /// Used by: callers asking for a project total.
    Project,
    /// Only this docket's page order.
    /// Used by: callers inspecting a single docket.
    Docket(Identity),
}

/// Explicit metadata selection supplied by the trusted host.
/// Used by: `Capture::docket_view`.
#[derive(Clone, Copy)]
pub struct DocketGrant<'a> {
    /// Docket whose matching page identities may be returned.
    /// Used by: scoped format queries.
    pub docket: Identity,
    /// Working formats the caller may ask about, including unused ones.
    /// Used by: subject checks before any restricted read.
    pub formats: &'a [Identity],
}

/// Read access pinned to the checked revision and the host's subject set.
/// Used by: callers that may inspect format users in just one docket.
pub struct DocketView<'a> {
    capture: &'a Capture,
    owner: &'a LiveRow,
    formats: BTreeSet<Identity>,
}

/// All matching pages in one docket, tied to the view that produced the answer.
/// Used by: callers presenting scoped results.
pub struct DocketUsers<'a> {
    view: &'a DocketView<'a>,
    subjects: &'a [Identity],
    users: Vec<(Identity, Identity)>,
}

impl Capture {
    /// Bind the host's grant once to the expected state and replay policy.
    /// Only the host supplies the grant and receives its validation diagnostics.
    ///
    /// # Errors
    /// Refuses a different base, disallowed prefix, invalid docket or invalid format.
    /// Used by: trusted hosts creating restricted readers.
    pub fn docket_view(
        &self,
        expected: Revision,
        replay: Replay,
        grant: DocketGrant<'_>,
    ) -> Result<DocketView<'_>, ReadError> {
        self.check_read(expected, replay)?;
        let document = self.pages.document();
        let owner = document
            .row(grant.docket)
            .ok_or(ReadError::Document(Refusal::NoSuchThing(grant.docket)))?;
        if !matches!(owner.own, Own::Docket(_)) {
            return Err(ReadError::Document(Refusal::WrongKind(grant.docket)));
        }
        let formats =
            query::working_formats(document, grant.formats).map_err(ReadError::Document)?;
        Ok(DocketView {
            capture: self,
            owner,
            formats,
        })
    }
}

impl DocketView<'_> {
    /// Read in page order, with each matching page returned once.
    ///
    /// # Errors
    /// Refuses the entire request if its scope or any subject exceeds the grant.
    /// Used by: restricted callers asking about one or more working formats.
    pub fn format_users<'a>(
        &'a self,
        scope: Scope,
        subjects: &'a [Identity],
    ) -> Result<DocketUsers<'a>, ReadError> {
        if scope != Scope::Docket(self.owner.id) {
            return Err(ReadError::OutsideGrant);
        }
        let wanted: BTreeSet<_> = subjects.iter().copied().collect();
        if !wanted.is_subset(&self.formats) {
            return Err(ReadError::OutsideGrant);
        }
        let users = query::format_users(&self.capture.pages, Some(self.owner), &wanted)
            .map_err(ReadError::Document)?;
        Ok(DocketUsers {
            view: self,
            subjects,
            users,
        })
    }
}

impl DocketUsers<'_> {
    /// Scope in which even a zero-match answer is exhaustive at the applied state.
    /// Used by: callers interpreting a local result.
    pub fn complete_in(&self) -> Scope {
        Scope::Docket(self.view.owner.id)
    }

    /// Whether replay reached the end of the capture, independent of local completeness.
    /// Used by: restricted callers showing prefix status.
    pub fn replay_complete(&self) -> bool {
        self.view.capture.replay_complete()
    }

    /// Original requested formats, including duplicates and formats without users.
    /// Used by: callers checking what was requested.
    pub fn subjects(&self) -> &[Identity] {
        self.subjects
    }

    /// Page and working format pairs in the granted docket's order.
    /// Used by: restricted callers reading the result.
    pub fn users(&self) -> &[(Identity, Identity)] {
        &self.users
    }
}
