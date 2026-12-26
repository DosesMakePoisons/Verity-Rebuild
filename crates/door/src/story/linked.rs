//! Bind a placement plan to the native occurrence chain before measurement.
use super::{Capture, Error, Identity, PlaceError, Stamp, Story, TextError, placement};
use std::sync::Arc;
use verity_document::{Document, Own, Refusal};

#[derive(PartialEq, Eq)]
pub(super) struct Chain {
    generator: Identity,
    frames: Vec<(Identity, Identity)>,
}

/// A stamp-checked view of the publication used to place a single linked story.
#[derive(Debug)]
pub struct Hosts<'a> {
    /// Use this revision for allocation.
    pub document: &'a Document,
    /// Durable Story ID for demand.
    pub generator: Identity,
    /// Docket of the editing session.
    pub docket: Identity,
    /// Ordered native frame IDs and host pages, including repeated pages.
    pub frames: &'a [(Identity, Identity)],
}

impl Chain {
    fn resolve(doc: &Document, generator: Identity) -> Result<(Identity, Self), Refusal> {
        let row = doc.row(generator).ok_or(Refusal::NoSuchThing(generator))?;
        let Own::Story(story) = &row.own else {
            return Err(Refusal::WrongKind(generator));
        };
        let first = *story
            .frames
            .first()
            .ok_or(Refusal::PlaceOutOfRange(generator))?;
        let Some(Own::Frame(frame)) = doc.row(first).map(|r| &r.own) else {
            return Err(Refusal::WrongKind(first));
        };
        let docket = doc.page_place(frame.page)?.docket;
        let frames = doc.story_hosts(generator, docket)?;
        // Door places a whole draft in one docket. Studio can also request a local run.
        if frames.len() != story.frames.len() {
            return Err(Refusal::PlaceOutOfRange(generator));
        }
        Ok((docket, Self { generator, frames }))
    }

    pub(super) fn check(&self, plan: &placement::Plan<'_>) -> Result<(), PlaceError> {
        let expected = self.frames.iter().map(|(id, page)| (id.value(), *page));
        if plan
            .frames()
            .iter()
            .map(|f| (f.key.get(), f.page))
            .ne(expected)
        {
            return Err(PlaceError::Page);
        }
        Ok(())
    }
}

impl Capture {
    /// Start a linked draft with host-supplied text. Plan keys must be native frame IDs.
    /// # Errors
    /// Requires a complete capture and a nonempty ordered chain within one docket.
    pub fn linked_story(
        &self,
        doc: Arc<Document>,
        generator: Identity,
        text: &str,
    ) -> Result<Story<'_>, Error> {
        let (docket, chain) =
            Chain::resolve(&doc, generator).map_err(|e| Error::Text(TextError::Document(e)))?;
        let mut story = self.publication_story(doc, docket, text)?;
        story.linked = Some(chain);
        Ok(story)
    }
}

impl Story<'_> {
    /// Adopt the checked host pages of a newly composed desktop preview.
    /// Linked handles remain bound to their exact native chain.
    /// # Errors
    /// Refuses foreign dockets, unowned captures and linked handles.
    pub fn adopt_hosts(&mut self, preview: &Self) -> Result<(), Error> {
        self.check_hosts(preview)?;
        self.pages.clone_from(&preview.pages);
        self.stamp.epoch = Arc::new(());
        Ok(())
    }

    pub(super) fn check_hosts(&self, preview: &Self) -> Result<(), Error> {
        if self.linked.is_some()
            || preview.linked.is_some()
            || self.stamp.owner != preview.stamp.owner
            || self.stamp.base != preview.stamp.base
            || !matches!(preview.pages, std::borrow::Cow::Owned(_))
        {
            return Err(Error::Stale);
        }
        Ok(())
    }

    /// Resolve the generator separately from the stamp's docket at this draft epoch.
    /// # Errors
    /// Refuses stale stamps and drafts without a native chain.
    pub fn hosts(&self, expected: &Stamp) -> Result<Hosts<'_>, PlaceError> {
        self.check(expected).map_err(|_| PlaceError::Stale)?;
        let chain = self.linked.as_ref().ok_or(PlaceError::Page)?;
        Ok(Hosts {
            document: self.pages.document(),
            generator: chain.generator,
            docket: expected.owner(),
            frames: &chain.frames,
        })
    }
}
