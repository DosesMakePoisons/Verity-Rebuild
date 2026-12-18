//! Page links, editable formats and read-only imported originals (Document 9a).
//!
//! Used by: Document commands, Record and page consumers.

use crate::{Document, Identity, Own, PageFacts, PageFormat, Refusal, Row, Write};

impl Document {
    /// Returns the identity of the linked working format, or `None` for an unlinked page.
    /// Use `page_definition` for the format properties.
    ///
    /// # Errors
    /// Refuses an absent identity or a thing other than a page.
    /// Used by: `Document::page_definition` and page-link readers.
    pub fn page_format(&self, page: Identity) -> Result<Option<Identity>, Refusal> {
        Ok(self.page_facts(page)?.working)
    }

    /// Returns the authored properties used to publish a page.
    ///
    /// # Errors
    /// A missing identity gives `NoSuchThing` and a non-page gives `WrongKind`. An unlinked
    /// page gives `Ok(None)`. A validated linked page yields its working definition.
    /// Used by: publishing callers and the format cases.
    pub fn page_definition(&self, page: Identity) -> Result<Option<PageFormat>, Refusal> {
        self.page_format(page)?
            .map(|id| self.working(id).map(|(_, definition)| definition))
            .transpose()
    }

    /// Borrow page settings for the Pages panel and checked edits.
    ///
    /// # Errors
    /// Refuses missing identities and non-page rows.
    pub fn page_facts(&self, id: Identity) -> Result<&PageFacts, Refusal> {
        let row = self.row(id).ok_or(Refusal::NoSuchThing(id))?;
        let Own::Page(page) = &row.own else {
            return Err(Refusal::WrongKind(id));
        };
        Ok(page)
    }

    pub(crate) fn working(&self, id: Identity) -> Result<(Option<Identity>, PageFormat), Refusal> {
        let row = self.row(id).ok_or(Refusal::NoSuchThing(id))?;
        let Own::Format {
            original,
            definition,
        } = row.own
        else {
            return Err(Refusal::WrongKind(id));
        };
        Ok((original, definition))
    }

    pub(crate) fn fresh(&self, count: u64) -> Result<Identity, Refusal> {
        Identity::new(self.counter.reserve(count)?.value()).ok_or(Refusal::WorkingFault)
    }

    pub(crate) fn add_asset(
        &self,
        fingerprint: [u8; 32],
        label: String,
    ) -> Result<Vec<Write>, Refusal> {
        let id = self.fresh(1)?;
        let asset = Own::Asset { fingerprint, label };
        if let Some(error) = asset.value_refusal(None) {
            return Err(error);
        }
        let mut rows = Vec::new();
        self.rows.ordered(&mut rows);
        let existing = rows.into_iter().find(
            |row| matches!(&row.own, Own::Asset {fingerprint: held, ..} if *held == fingerprint),
        );
        if let Some(row) = existing {
            return Err(Refusal::BytesAlreadyHeld(row.id));
        }
        Ok(vec![made(id, asset)])
    }

    pub(crate) fn import_format(
        &self,
        asset: Identity,
        definition: PageFormat,
    ) -> Result<Vec<Write>, Refusal> {
        let row = self.row(asset).ok_or(Refusal::NoSuchThing(asset))?;
        if !matches!(row.own, Own::Asset { .. }) {
            return Err(Refusal::WrongKind(asset));
        }
        let working = self.fresh(2)?;
        let original = self.fresh(1)?;
        valid_width(definition, None)?;
        Ok(vec![
            made(
                original,
                Own::Original {
                    asset,
                    hidden: false,
                },
            ),
            made(
                working,
                Own::Format {
                    original: Some(original),
                    definition,
                },
            ),
        ])
    }

    pub(crate) fn make_format(&self, definition: PageFormat) -> Result<Vec<Write>, Refusal> {
        let id = self.fresh(1)?;
        valid_width(definition, None)?;
        Ok(vec![made(
            id,
            Own::Format {
                original: None,
                definition,
            },
        )])
    }

    pub(crate) fn hide_original(&self, id: Identity, hidden: bool) -> Result<Vec<Write>, Refusal> {
        let row = self.row(id).ok_or(Refusal::NoSuchThing(id))?;
        let Own::Original { asset, .. } = row.own else {
            return Err(Refusal::WrongKind(id));
        };
        Ok(replace(id, &row.own, Own::Original { asset, hidden })
            .into_iter()
            .collect())
    }

    pub(crate) fn set_format(
        &self,
        id: Identity,
        definition: PageFormat,
    ) -> Result<Vec<Write>, Refusal> {
        let (original, earlier) = self.working(id)?;
        valid_width(definition, Some(id))?;
        Ok(replace(
            id,
            &Own::Format {
                original,
                definition: earlier,
            },
            Own::Format {
                original,
                definition,
            },
        )
        .into_iter()
        .collect())
    }

    pub(crate) fn link_format(
        &self,
        pages: Vec<Identity>,
        working: Option<Identity>,
    ) -> Result<Vec<Write>, Refusal> {
        let pages = self.selected_pages(pages, working)?;
        Ok(page_links(pages, working))
    }

    pub(crate) fn vary_format(
        &self,
        working: Identity,
        pages: Vec<Identity>,
        definition: PageFormat,
    ) -> Result<Vec<Write>, Refusal> {
        let pages = self.selected_pages(pages, Some(working))?;
        let (original, _) = self.working(working)?;
        if pages.is_empty() {
            valid_width(definition, None)?;
            return Ok(Vec::new());
        }
        let variation = self.fresh(1)?;
        valid_width(definition, None)?;
        if let Some((id, _)) = pages.iter().find(|(_, page)| page.working != Some(working)) {
            return Err(Refusal::FormatNotUsed(*id));
        }
        let mut writes = page_links(pages, Some(variation));
        writes.push(made(
            variation,
            Own::Format {
                original,
                definition,
            },
        ));
        Ok(writes)
    }

    fn selected_pages(
        &self,
        mut pages: Vec<Identity>,
        working: Option<Identity>,
    ) -> Result<Vec<(Identity, PageFacts)>, Refusal> {
        pages.sort_unstable();
        pages.dedup();
        let mut selected = Vec::with_capacity(pages.len());
        let mut errors = Vec::new();
        errors.extend(working.and_then(|id| self.working(id).err()));
        for id in pages {
            match self.page_facts(id) {
                Ok(page) => selected.push((id, page.clone())),
                Err(error) => errors.push(error),
            }
        }
        match errors
            .into_iter()
            .min_by_key(|error| (error.priority(), error.thing()))
        {
            Some(error) => Err(error),
            None => Ok(selected),
        }
    }
}

fn page_links(pages: Vec<(Identity, PageFacts)>, working: Option<Identity>) -> Vec<Write> {
    pages
        .into_iter()
        .filter_map(|(id, before)| {
            if before.working == working {
                return None;
            }
            let mut after = before.clone();
            after.working = working;
            if let Some(role) = before.role.promotion() {
                after.role = role;
            }
            replace(id, &Own::Page(before), Own::Page(after))
        })
        .collect()
}

fn made(id: Identity, own: Own) -> Write {
    Write::Made(Row {
        id,
        own,
        order: Vec::new(),
    })
}

pub(crate) fn replace(id: Identity, before: &Own, after: Own) -> Option<Write> {
    (before != &after).then(|| Write::Own {
        id,
        earlier: before.clone(),
        new: after,
    })
}

fn valid_width(definition: PageFormat, id: Option<Identity>) -> Result<(), Refusal> {
    if definition.border_width.count() < 0 {
        Err(Refusal::FormatOutOfRange(id))
    } else {
        Ok(())
    }
}
