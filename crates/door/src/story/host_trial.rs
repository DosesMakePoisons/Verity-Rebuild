//! Retain the first binding displaced by a frame drag in this editing session.
use super::{Error, Stamp, Story};
use std::borrow::Cow;

/// A reversible series of host changes on one draft. Dropping it keeps the last preview.
/// Used by: the desktop frame tool while a linked layout is private.
pub struct HostTrial<'a> {
    expected: Stamp,
    original: Option<Cow<'a, crate::Pages>>,
}

impl<'a> Story<'a> {
    /// Reserve a return path before the first change. No text or history is copied.
    /// # Errors
    /// A linked handle cannot exchange its native chain.
    pub fn host_trial(&self) -> Result<HostTrial<'a>, Error> {
        if self.linked.is_some() {
            return Err(Error::Stale);
        }
        Ok(HostTrial {
            expected: self.stamp(),
            original: None,
        })
    }
}

impl<'a> HostTrial<'a> {
    /// Keep the original pages through any number of checked previews.
    /// # Errors
    /// Refuses intervening edits, another session or an incompatible preview.
    pub fn show(&mut self, story: &mut Story<'a>, preview: Story<'a>) -> Result<(), Error> {
        story.check(&self.expected)?;
        story.check_hosts(&preview)?;
        let old = std::mem::replace(&mut story.pages, preview.pages);
        self.original.get_or_insert(old);
        story.stamp.epoch = std::sync::Arc::new(());
        self.expected = story.stamp();
        Ok(())
    }

    /// Whether a checked preview has actually displaced the original pages.
    pub fn changed(&self) -> bool {
        self.original.is_some()
    }

    /// Restore the retained pages directly, even if rebuilding a binding failed.
    /// # Errors
    /// Refuses a different draft or session, retaining the evidence on refusal.
    pub fn restore(&mut self, story: &mut Story<'a>) -> Result<(), Error> {
        story.check(&self.expected)?;
        if let Some(pages) = self.original.take() {
            story.pages = pages;
            story.stamp.epoch = std::sync::Arc::new(());
        }
        Ok(())
    }
}
