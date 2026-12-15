//! A trusted caller's private construction work. Dropping it abandons every change.
//! Used by: native builders before review or publication.

use super::{
    Capture, Facts, Question, ReadError, Replay, Revision,
    query::{self, Pages},
};
use std::sync::Arc;
use verity_document::{
    Change, DocketFacts, Document, Identity, Outcome, PageFormat, PageSize, ProjectStart, Refusal,
    Write,
};

/// A private revision. Only a real change advances it. A new project has no saved base.
/// Used by: callers retaining the exact state that answered a preview.
#[derive(Clone, Debug)]
pub struct WorkingState {
    base: Option<Revision>,
    owner: Arc<()>,
    done: usize,
}

impl PartialEq for WorkingState {
    fn eq(&self, other: &Self) -> bool {
        self.done == other.done && Arc::ptr_eq(&self.owner, &other.owner)
    }
}
impl Eq for WorkingState {}

impl WorkingState {
    /// The saved revision at opening, if any. It never identifies draft content.
    /// Used by: callers distinguishing new projects from edits.
    pub fn base(&self) -> Option<Revision> {
        self.base
    }

    /// Members that changed the document, excluding no-ops.
    /// Used by: hosts comparing working states within this draft.
    pub fn done(&self) -> usize {
        self.done
    }
}

/// A reference issued by one draft. Clones keep only its unique token and identity.
/// Used by: later members referencing an opening row or an earlier creation.
#[derive(Clone, Debug)]
pub struct DraftItem {
    owner: Arc<()>,
    id: Identity,
}

/// Construction commands for the first builder. Document owns validation and allocation.
/// Used by: callers applying one member at a time.
pub enum DraftChange<'a> {
    /// Insert a peer docket at a zero-based position.
    AddDocket(DocketFacts, usize),
    /// Insert a page into the named docket.
    AddPage(&'a DraftItem, usize, PageSize),
    /// Move a page within its docket to its final position.
    MovePage(&'a DraftItem, usize),
    /// Create a local working format.
    MakeFormat(PageFormat),
    /// Create an original and its working copy from an existing asset.
    ImportFormat(&'a DraftItem, PageFormat),
    /// Attach pages to one working format, or detach them.
    LinkFormat(&'a [DraftItem], Option<&'a DraftItem>),
}

/// A failed draft operation leaves the saved project untouched.
/// Used by: builders distinguishing local reference errors from Document refusals.
#[derive(Debug, PartialEq, Eq)]
pub enum DraftError {
    /// The read names another draft or a different working revision.
    DifferentState,
    /// A reference belongs to another draft, even if its identity also occurs here.
    ForeignItem,
    /// The requested member is zero or has not run.
    NotEarlier,
    /// The earlier member did not create the requested one-based result.
    NothingThere,
    /// The underlying command or query failed.
    Document(Refusal),
}

/// The first refused change consumes the private draft.
/// Used by: hosts reporting the one-based member and original reason.
#[derive(Debug, PartialEq, Eq)]
pub struct FailedMember {
    /// One-based position including previous no-ops.
    pub number: usize,
    /// Cause of failure.
    pub cause: DraftError,
}

/// Private state, with no file handle, save operation or editing authority.
/// Used by: trusted callers constructing a project or previewing changes.
#[must_use]
pub struct Draft {
    opening: Document,
    pages: Pages,
    state: WorkingState,
    // Offsets into one creation list. Equal adjacent ends mean a member made nothing.
    ends: Vec<usize>,
    created: Vec<Identity>,
}

impl Capture {
    /// Start a private draft on a complete, known revision. Preserve the capture's evidence.
    ///
    /// # Errors
    /// Rejects a different base or incomplete replay.
    /// Used by: trusted hosts trying a change without altering the saved revision.
    pub fn draft(&self, base: Revision) -> Result<Draft, ReadError> {
        self.check_read(base, Replay::Complete)?;
        Ok(Draft::start(self.pages.document().clone(), Some(base)))
    }
}

impl Draft {
    /// Create an unsaved project with the caller's starting docket and style.
    ///
    /// # Errors
    /// Returns Document's original creation refusal.
    /// Used by: headless project builders.
    pub fn new(start: ProjectStart) -> Result<Self, Refusal> {
        Document::new(start).map(|doc| Self::start(doc, None))
    }

    /// Immutable rows share storage. A fresh allocation distinguishes even identical openings.
    /// Used by: both draft constructors.
    fn start(opening: Document, base: Option<Revision>) -> Self {
        Self {
            pages: Pages::Walk(opening.clone()),
            opening,
            state: WorkingState {
                base,
                owner: Arc::new(()),
                done: 0,
            },
            ends: vec![0],
            created: Vec::new(),
        }
    }

    /// Identify this working revision without manufacturing a saved seal.
    /// Used by: draft reads.
    pub fn state(&self) -> WorkingState {
        self.state.clone()
    }

    /// Bind an identity present at opening. A later creation must use its member result.
    ///
    /// # Errors
    /// Returns the missing identity when absent at opening.
    /// Used by: builders selecting a starting docket, existing asset or page.
    pub fn original(&self, id: Identity) -> Result<DraftItem, DraftError> {
        self.opening
            .row(id)
            .ok_or(DraftError::Document(Refusal::NoSuchThing(id)))?;
        Ok(self.item(id))
    }

    /// Look up result N of earlier member L. Both positions start at one.
    ///
    /// # Errors
    /// Refuses unknown members and missing results, including on a no-op.
    /// Used by: builders resolving earlier creations without guessing an identity.
    pub fn made(&self, member: usize, result: usize) -> Result<DraftItem, DraftError> {
        let [start, end] = self
            .ends
            .get(..=member)
            .and_then(|ends| ends.last_chunk())
            .ok_or(DraftError::NotEarlier)?;
        let id = self
            .created
            .get(*start..*end)
            .and_then(|items| result.checked_sub(1).and_then(|n| items.get(n)))
            .ok_or(DraftError::NothingThere)?;
        Ok(self.item(*id))
    }

    /// Keep a reference valid through later members of this draft only.
    /// Used by: original and created references.
    fn item(&self, id: Identity) -> DraftItem {
        DraftItem {
            owner: Arc::clone(&self.state.owner),
            id,
        }
    }

    /// Resolve a local reference for use in a native question.
    ///
    /// # Errors
    /// Rejects any other draft's reference.
    /// Used by: native callers and member translation.
    pub fn resolve(&self, item: &DraftItem) -> Result<Identity, DraftError> {
        if !Arc::ptr_eq(&self.state.owner, &item.owner) {
            return Err(DraftError::ForeignItem);
        }
        Ok(item.id)
    }

    /// Read by identity at the explicit working revision. Return no saved decision evidence.
    ///
    /// # Errors
    /// Rejects stale or foreign states before resolving any subjects.
    /// Used by: the draft opener inspecting earlier changes.
    pub fn ask(
        &self,
        expected: &WorkingState,
        question: Question<'_>,
    ) -> Result<Facts<'_>, DraftError> {
        if expected != &self.state {
            return Err(DraftError::DifferentState);
        }
        query::resolve(question, &self.pages).map_err(DraftError::Document)
    }

    /// Advance the sole private draft, recording creations in Document write order.
    ///
    /// # Errors
    /// A refused member ends the draft. The opening capture remains readable.
    /// Used by: reference builders.
    pub fn apply(mut self, change: DraftChange<'_>) -> Result<Self, FailedMember> {
        let outcome = self
            .translate(change)
            .and_then(|command| {
                self.pages
                    .document()
                    .apply(command)
                    .map_err(DraftError::Document)
            })
            .map_err(|cause| FailedMember {
                number: self.ends.len(),
                cause,
            })?;
        if let Outcome::Done(document, writes, _) = outcome {
            self.created
                .extend(writes.into_iter().filter_map(created_id));
            self.pages = Pages::Walk(document);
            self.state.done = self.state.done.saturating_add(1);
        }
        self.ends.push(self.created.len());
        Ok(self)
    }

    /// Check ownership before Document sees the referenced identities.
    /// Used by: each private member.
    fn translate(&self, change: DraftChange<'_>) -> Result<Change, DraftError> {
        Ok(match change {
            DraftChange::AddDocket(facts, pos) => Change::AddDocket(facts, pos),
            DraftChange::AddPage(docket, pos, size) => {
                Change::AddPage(self.resolve(docket)?, pos, size)
            }
            DraftChange::MovePage(page, pos) => Change::MovePage(self.resolve(page)?, pos),
            DraftChange::MakeFormat(definition) => Change::MakeFormat(definition),
            DraftChange::ImportFormat(asset, definition) => {
                Change::ImportFormat(self.resolve(asset)?, definition)
            }
            DraftChange::LinkFormat(pages, format) => Change::LinkFormat(
                pages
                    .iter()
                    .map(|page| self.resolve(page))
                    .collect::<Result<_, _>>()?,
                format.map(|item| self.resolve(item)).transpose()?,
            ),
        })
    }
}

/// Preserve result order even for an import that creates two things.
/// Used by: the creation list of each draft.
fn created_id(write: Write) -> Option<Identity> {
    match write {
        Write::Made(row) => Some(row.id),
        Write::Own { .. } | Write::List { .. } | Write::Removed(_) => None,
    }
}
