//! Role effects of confirmed host edits. Search and navigation only resolve targets.
use crate::pages::commands;
use verity_document::{Change, Document, Identity, Own, PageRole, Refusal};

/// A persistent reference names either a page or content independent of its host.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    /// A particular live page.
    Page(Identity),
    /// A story irrespective of frame placement.
    Story(Identity),
    /// A paragraph irrespective of line breaks.
    Paragraph(Identity),
    /// Stable artwork key verified by its host.
    Object(String),
}

impl Target {
    /// Recheck a captured desktop page key and obtain its native ID from the same slot.
    ///
    /// # Errors
    /// Rejects stale positions and missing or non-page rows.
    pub fn page(
        doc: &Document,
        captured: &commands::Target<String>,
        at: impl FnOnce(usize) -> Option<(String, Identity)>,
    ) -> Result<Self, &'static str> {
        let (key, id) = at(captured.position).ok_or("Missing page")?;
        captured.resolve(|_| Some(key))?;
        doc.page_format(id).map_err(Refusal::sentence)?;
        Ok(Self::Page(id))
    }

    /// Resolve a story key and optional serial using the host's native identity mapping.
    ///
    /// # Errors
    /// Rejects stale keys, unknown serials and paragraphs outside the named story.
    pub fn content(
        doc: &Document,
        (key, serial): (&str, Option<u64>),
        story: Identity,
        paragraph: impl FnOnce(u64) -> Option<Identity>,
    ) -> Result<Self, &'static str> {
        let Some(Own::Story(row)) = doc.row(story).map(|r| &r.own) else {
            return Err("Missing story");
        };
        if row.key != key {
            return Err("Story changed");
        }
        let Some(n) = serial else {
            return Ok(Self::Story(story));
        };
        let id = paragraph(n)
            .filter(|p| row.paragraphs.contains(p))
            .ok_or("Missing paragraph")?;
        Ok(Self::Paragraph(id))
    }
}

/// Host intent after validation and no-op filtering. Document handles moves and format links.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Intent {
    /// The author placed independent artwork.
    PlaceObject(Identity),
    /// Explicitly retain generated space.
    Keep(Identity),
    /// A page-specific override, distinct from changing docket policy.
    OverrideFolio(Identity),
    /// Create a persistent link, distinct from visiting the destination.
    Reference(Target),
    /// A generator updated its own part or frame.
    Reflow {
        /// Host page.
        page: Identity,
        /// Durable generator.
        owner: Identity,
    },
}

impl Intent {
    /// Include the returned change in the initiating proposal before publication.
    ///
    /// # Errors
    /// Rejects stale native targets and foreign generator assignments.
    pub fn protection(&self, doc: &Document) -> Result<Option<Change>, Refusal> {
        let require = |id| doc.row(id).map(|r| &r.own).ok_or(Refusal::NoSuchThing(id));
        match self {
            Self::PlaceObject(p)
            | Self::Keep(p)
            | Self::OverrideFolio(p)
            | Self::Reference(Target::Page(p)) => doc.promotion(*p),
            Self::Reference(Target::Story(id)) if !matches!(require(*id)?, Own::Story(_)) => {
                Err(Refusal::WrongKind(*id))
            }
            Self::Reference(Target::Paragraph(id))
                if !matches!(require(*id)?, Own::Paragraph(_)) =>
            {
                Err(Refusal::WrongKind(*id))
            }
            Self::Reference(Target::Story(_) | Target::Paragraph(_) | Target::Object(_)) => {
                Ok(None)
            }
            Self::Reflow { page, owner } => reflow(doc, *page, *owner),
        }
    }
}

fn reflow(doc: &Document, page: Identity, owner: Identity) -> Result<Option<Change>, Refusal> {
    let require = |id| doc.row(id).map(|r| &r.own).ok_or(Refusal::NoSuchThing(id));
    if !matches!(require(owner)?, Own::Story(_)) {
        return Err(Refusal::WrongKind(owner));
    }
    let Own::Page(facts) = require(page)? else {
        return Err(Refusal::WrongKind(page));
    };
    if facts.role != PageRole::Authored && !super::allocation::assigned(&facts.role, owner) {
        return Err(Refusal::PageProtected(page));
    }
    Ok(None)
}
