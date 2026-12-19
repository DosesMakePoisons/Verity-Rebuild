//! Keep the exact author input apart from a temporary appearance or relationship.
//! Used by: D14 match, reference and revert comparisons. No history or save operations.
use super::{Check, Draft, EdgeEdit, Edit, Preview, Side};
use verity_document::Identity;

/// One checked picture source with a disposable preview. Used by: Docket wording trials.
pub struct AuthoredPictures<'a> {
    source: &'a str,
    written: Draft,
    temporary: Option<Preview>,
}

impl Draft {
    /// Bind this source once, preserving its names, comments and whitespace.
    /// Used by: trials with a temporary change over authored picture blocks.
    /// # Errors
    /// Reject invalid color declarations and picture edits.
    pub fn read_pictures<'a>(&self, source: &'a str) -> Check<AuthoredPictures<'a>> {
        let written = self.preview_images(source)?.draft;
        Ok(AuthoredPictures {
            source,
            written,
            temporary: None,
        })
    }
}

impl AuthoredPictures<'_> {
    /// The original words, including bare and explicit references. Used by: the source view.
    pub fn source(&self) -> &str {
        self.source
    }

    /// Current visible state. Used by: inspection and linked field previews.
    pub fn current(&self) -> &Draft {
        self.temporary
            .as_ref()
            .map_or(&self.written, |change| &change.draft)
    }

    /// Try a visual change from the authored state. Used by: the swatch and match controls.
    /// # Errors
    /// A refused change leaves the current preview intact.
    pub fn preview(&mut self, id: Identity, edits: &[Edit]) -> Check<()> {
        self.temporary = Some(self.written.preview(id, edits)?);
        Ok(())
    }

    /// Try a property change from the authored state. Used by: Docket properties.
    /// # Errors
    /// A refused change leaves the current preview intact.
    pub fn preview_text(&mut self, id: Identity, source: &str) -> Check<()> {
        self.temporary = Some(self.written.preview_text(id, source)?);
        Ok(())
    }

    /// Change the number of cuts or preview a drag from the original selection.
    /// Used by: edge tool comparisons and cancel.
    /// # Errors
    /// A refused change leaves the last good preview intact.
    pub fn preview_edge(&mut self, id: Identity, side: Side, edit: EdgeEdit) -> Check<()> {
        self.temporary = Some(self.written.edit_edge(id, side, edit)?);
        Ok(())
    }

    /// Try a temporary pair rule from the authored state. Used by: relationship previews.
    /// # Errors
    /// A refused change leaves the current preview intact.
    pub fn preview_link(&mut self, source: &str) -> Check<()> {
        self.temporary = Some(self.written.preview_link(source)?);
        Ok(())
    }

    /// Restore the exact original references and their values. Used by: Revert and Cancel.
    pub fn revert(&mut self) {
        self.temporary = None;
    }
}
