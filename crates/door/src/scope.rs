//! Restricted answers carry their scope without exposing a capture or its report.
//! Used by: trusted hosts lending a view of one docket's format users.

use super::{Capture, ReadError, Replay, Revision, query};
use std::{collections::BTreeSet, fmt};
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
pub type DocketUsers<'a> = DocketAnswer<'a, Vec<(Identity, Identity)>>;

/// The total in a granted docket with the same evidence as a page listing.
/// Used by: restricted callers asking for a count.
pub type DocketCount<'a> = DocketAnswer<'a, usize>;

/// Shared subject and scope evidence for either projection.
/// Used by: `DocketUsers` and `DocketCount`.
pub struct DocketAnswer<'a, T> {
    view: &'a DocketView<'a>,
    subjects: &'a [Identity],
    value: T,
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
    /// Expose only the local read. A host that lent a prefix explicitly allowed inspection.
    /// Used by: callers discovering a view without receiving its grant list or capture.
    pub fn operations(&self) -> [super::Operation; 1] {
        [super::Operation::users(Scope::Docket(self.owner.id), true)]
    }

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
        let wanted = self.allowed(scope, subjects)?;
        let value = query::format_users(&self.capture.pages, Some(self.owner), &wanted)
            .map_err(ReadError::Document)?;
        Ok(DocketAnswer {
            view: self,
            subjects,
            value,
        })
    }

    /// Count without returning or collecting matching page identities.
    ///
    /// # Errors
    /// Applies exactly the same scope and subject checks as `Self::format_users`.
    /// Used by: restricted callers requesting a summary.
    pub fn count_format_users<'a>(
        &'a self,
        scope: Scope,
        subjects: &'a [Identity],
    ) -> Result<DocketCount<'a>, ReadError> {
        let wanted = self.allowed(scope, subjects)?;
        let value = query::count_users(&self.capture.pages, Some(self.owner), &wanted)
            .map_err(ReadError::Document)?;
        Ok(DocketAnswer {
            view: self,
            subjects,
            value,
        })
    }

    /// Refuse mixed requests before either projection can inspect the document.
    /// Used by: both restricted reads.
    fn allowed(
        &self,
        scope: Scope,
        subjects: &[Identity],
    ) -> Result<BTreeSet<Identity>, ReadError> {
        if scope != Scope::Docket(self.owner.id) {
            return Err(ReadError::OutsideGrant);
        }
        // Insert as we go. Sorting a copy can double memory for repeated subjects.
        let mut wanted = BTreeSet::new();
        wanted.extend(subjects.iter().copied());
        if !wanted.is_subset(&self.formats) {
            return Err(ReadError::OutsideGrant);
        }
        Ok(wanted)
    }
}

impl<T> DocketAnswer<'_, T> {
    /// Keep revision checks inside Door. Restricted callers cannot take the capture.
    /// Used by: the host's decision evidence.
    pub(super) fn source(&self) -> &Capture {
        self.view.capture
    }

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
}

impl DocketCount<'_> {
    /// Total distinct matching pages.
    /// Used by: restricted callers displaying local counts.
    pub fn count(&self) -> usize {
        self.value
    }
}

impl DocketUsers<'_> {
    /// Page and working format pairs in the granted docket's order.
    /// Used by: restricted callers reading the result.
    pub fn users(&self) -> &[(Identity, Identity)] {
        &self.value
    }
}

// Never format a capture, allowlist, page identity or result through a restricted handle.
impl fmt::Debug for DocketGrant<'_> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.debug_struct("DocketGrant").finish_non_exhaustive()
    }
}

impl fmt::Debug for DocketView<'_> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.debug_struct("DocketView").finish_non_exhaustive()
    }
}

impl<T> fmt::Debug for DocketAnswer<'_, T> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.debug_struct("DocketAnswer").finish_non_exhaustive()
    }
}
