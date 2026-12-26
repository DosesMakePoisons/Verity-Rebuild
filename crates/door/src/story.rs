//! One volatile story on a complete capture. Only the host holds Story.
//! Used by: text callers. A format grant does not confer text access.

mod measurement;
pub use measurement::{Measurement, Reflow};
mod host_trial;
pub use host_trial::HostTrial;
mod linked;
pub use linked::Hosts;
mod selection;
pub use selection::{Placement, Selection, Span};

use crate::{Capture, ReadError, Replay, Revision};
use std::{num::NonZeroU8, sync::Arc};
use verity_document::BaseStyle;
/// The same commands and facts used by Document. No conversion through a wire format.
/// Used by: native and headless story clients.
pub use verity_document::story::{
    Action, Attachment, BreakBefore, Composition, Error as TextError, Ink, Overrides, Paragraph,
    ParagraphRules, Position, Role, StoredError,
};
use verity_document::story::{Draft, Session};
/// Native page and docket names for story hosts.
/// Used by: drawing callers.
pub use verity_document::{Alignment, Identity};

/// Failed evidence checks or a typed Document refusal.
/// Used by: story clients.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// A different project or an incomplete replay.
    Base(ReadError),
    /// Invalid owner or editing request.
    Text(TextError),
    /// A draft handle expired or came from another story.
    Stale,
    /// Editing requires at least one explicit target.
    EmptySelection,
    /// Two requests overlap or share an ambiguous insertion point.
    Overlap,
}

/// Opaque in-process evidence for one version of a particular draft.
/// Used by: clients retaining requests between reads.
#[derive(Clone, Debug)]
pub struct Stamp {
    base: Revision,
    owner: Identity,
    epoch: Arc<()>,
}

impl Stamp {
    /// The captured native revision. It does not advance during draft edits.
    pub fn base(&self) -> Revision {
        self.base
    }
    /// Docket to which the host attached the draft.
    pub fn owner(&self) -> Identity {
        self.owner
    }
}

/// One trusted editing handle. It has no write path to the captured file.
/// Used by: hosts which supply the initial unsaved text.
pub struct Story<'a> {
    pages: std::borrow::Cow<'a, crate::Pages>,
    linked: Option<linked::Chain>,
    family: Arc<()>,
    stamp: Stamp,
    cache: placement::Cache<'a>,
    session: Session<'a>,
}

/// Borrowed text and computed answers. No capture, document or edit access.
/// Used by: inspectors and preview panes.
#[derive(Clone, Copy)]
pub struct View<'a> {
    draft: &'a Draft<'a>,
}

impl Capture {
    /// Begin an unsaved story at a checked docket with host-supplied text.
    /// This does not imply that any referenced asset bytes are available.
    /// # Errors
    /// Requires complete replay before checking owner and paragraph text.
    pub fn story(
        &self,
        expected: Revision,
        owner: Identity,
        text: &str,
    ) -> Result<Story<'_>, Error> {
        self.check_read(expected, Replay::Complete)
            .map_err(Error::Base)?;
        let draft = Draft::new(self.pages.document(), owner, text).map_err(Error::Text)?;
        Ok(Self::begin(
            expected,
            draft,
            std::borrow::Cow::Borrowed(&self.pages),
        ))
    }

    /// Bind a desktop story to its publication's actual page and docket identities.
    ///
    /// # Errors
    /// Requires complete capture evidence and a valid owner in the supplied revision.
    pub fn publication_story(
        &self,
        doc: Arc<verity_document::Document>,
        owner: Identity,
        text: &str,
    ) -> Result<Story<'_>, Error> {
        let expected = self
            .revision()
            .ok_or(Error::Base(ReadError::IncompleteReplay))?;
        self.check_read(expected, Replay::Complete)
            .map_err(Error::Base)?;
        let pages = crate::Pages::Walk((*doc).clone());
        let draft = Draft::shared(doc, owner, text).map_err(Error::Text)?;
        Ok(Self::begin(expected, draft, std::borrow::Cow::Owned(pages)))
    }

    fn begin<'a>(
        expected: Revision,
        draft: Draft<'a>,
        pages: std::borrow::Cow<'a, crate::Pages>,
    ) -> Story<'a> {
        Story {
            pages,
            linked: None,
            family: Arc::new(()),
            stamp: Stamp {
                base: expected,
                owner: draft.owner(),
                epoch: Arc::new(()),
            },
            cache: placement::Cache::default(),
            session: Session::new(draft),
        }
    }
}

impl Story<'_> {
    /// Retain evidence before preparing requests.
    pub fn stamp(&self) -> Stamp {
        self.stamp.clone()
    }

    fn check(&self, expected: &Stamp) -> Result<(), Error> {
        if Arc::ptr_eq(&self.stamp.epoch, &expected.epoch) {
            Ok(())
        } else {
            Err(Error::Stale)
        }
    }

    /// Lend a read-only view of this story at the specified epoch.
    /// # Errors
    /// Rejects another story or an expired epoch, including after Undo.
    pub fn read(&self, expected: &Stamp) -> Result<View<'_>, Error> {
        self.check(expected)?;
        Ok(View {
            draft: self.session.current(),
        })
    }
}

impl<'a> View<'a> {
    /// All paragraphs in authored order, including empty and offscreen ones.
    pub fn paragraphs(self) -> &'a [Arc<Paragraph>] {
        self.draft.paragraphs()
    }

    /// Borrow a paragraph without copying its text.
    /// # Errors
    /// The zero-based position must exist.
    pub fn paragraph(self, index: usize) -> Result<&'a Paragraph, Error> {
        self.paragraphs()
            .get(index)
            .map(Arc::as_ref)
            .ok_or(Error::Text(TextError::MissingParagraph))
    }

    /// Semantic headings in authored order, independent of typography.
    pub fn headings(self) -> impl Iterator<Item = (NonZeroU8, &'a Paragraph)> {
        self.draft.headings()
    }

    /// Effective formatting, including level defaults and local exceptions.
    /// # Errors
    /// Refuses a missing paragraph or an invalid style.
    pub fn resolved(self, index: usize) -> Result<BaseStyle, Error> {
        self.draft.resolved(index).map_err(Error::Text)
    }
}
mod editing;
pub use editing::{Pending, Plan};
mod observed;
pub use observed::{Dependency, Observation};

/// Provisional measurement vocabulary shared with the text seam.
/// Used by: read-only story inspectors.
pub use verity_text_seam as measure;

impl<'a> View<'a> {
    /// Measure one resolved paragraph, including those outside the window.
    /// # Errors
    /// Returns the same missing paragraph and formatting errors as a direct read.
    pub fn measure(self, index: usize) -> Result<measure::Question<'a>, Error> {
        measure::Question::new(self.draft, index).map_err(Error::Text)
    }
}

impl View<'_> {
    /// Inspect extra spacing before a paragraph in this view.
    /// # Errors
    /// Refuses missing paragraphs or unrepresentable sums.
    pub fn spacing(
        self,
        index: usize,
        boundary: measure::Boundary,
    ) -> Result<measure::Spacing, measure::SpacingError> {
        measure::spacing(self.draft, index, boundary)
    }
}

impl<'a> View<'a> {
    /// Borrow this immutable version for horizontal text composition.
    /// # Errors
    /// Rejects invalid room dimensions or excessive room counts.
    pub fn flow(
        self,
        rooms: &'a [measure::Room],
        direction: measure::Direction,
    ) -> Result<measure::Flow<'a>, measure::Failure> {
        measure::Flow::new(self.draft, rooms, direction)
    }
}

/// Provisional page placement types for trusted hosts.
/// Used by: keyboard and offscreen placement reads.
pub use verity_placement as placement;

/// A placement request can fail before the engine sees any content.
/// Used by: host adapters.
#[derive(Debug, PartialEq, Eq)]
pub enum PlaceError {
    /// Revoked by a change to the story.
    Stale,
    /// Missing page, wrong kind or outside the selected docket.
    Page,
    /// No source advanced in the available frames. The first unplaced item is retained.
    NoProgress(Position),
    /// Measurement or placement failure.
    Layout(placement::Error),
}

impl<'doc> Story<'doc> {
    /// Place a current story only into ordinary pages of its own docket.
    /// # Errors
    /// Check freshness and all page identities before invoking the engine.
    pub fn place<'a>(
        &'a self,
        expected: &Stamp,
        plan: &'a placement::Plan<'_>,
        engine: &impl measure::Engine,
    ) -> Result<placement::Placed<'a>, PlaceError> {
        self.validate_plan(expected, plan)?;
        plan.place_cached(self.session.current(), engine, &self.cache)
            .map_err(PlaceError::Layout)
    }

    /// Place a proposed edit without accepting it or changing history.
    /// # Errors
    /// Refuses an expired or foreign proposal, wrong pages or failed composition.
    pub fn trial_place<'a>(
        &'a self,
        edit: &'a Plan<'doc>,
        plan: &'a placement::Plan<'_>,
        engine: &impl measure::Engine,
    ) -> Result<placement::Placed<'a>, PlaceError> {
        self.validate_plan(&edit.expected, plan)?;
        plan.place_cached(edit.draft(), engine, &self.cache)
            .map_err(PlaceError::Layout)
    }

    fn validate_plan(
        &self,
        expected: &Stamp,
        plan: &placement::Plan<'_>,
    ) -> Result<(), PlaceError> {
        self.check(expected).map_err(|_| PlaceError::Stale)?;
        if let Some(chain) = &self.linked {
            return chain.check(plan);
        }
        let ids = plan.frames().iter().map(|f| f.page).collect::<Vec<_>>();
        let facts = crate::query::resolve(crate::Question::Locate(&ids), &self.pages)
            .map_err(|_| PlaceError::Page)?;
        let crate::Facts::Places(places) = facts else {
            return Err(PlaceError::Page);
        };
        if places
            .iter()
            .any(|(_, place)| place.docket != expected.owner())
        {
            return Err(PlaceError::Page);
        }
        Ok(())
    }
}

impl Story<'_> {
    /// Compose once for all selected ranges, preserving group boundaries.
    /// # Errors
    /// Rejects the whole request on stale selections, bad pages or invisible endpoints.
    pub fn highlights(
        &self,
        selection: &Selection,
        plan: &placement::Plan<'_>,
        engine: &impl measure::Engine,
    ) -> Result<Vec<Vec<placement::Highlight>>, PlaceError> {
        let placed = self.place(&selection.stamp, plan, engine)?;
        selection
            .ranges()
            .iter()
            .map(|&Span(a, b)| placed.highlights(a, b).map_err(PlaceError::Layout))
            .collect()
    }
}
