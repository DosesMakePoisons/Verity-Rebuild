//! Keep insertion reversible until all pages, previews and native changes validate.
use super::*;
#[cfg(test)]
use crate::book::regression::page_baseline::acceptance::{self as audit, Step as At};
use crate::editing::acceptance::Failure;
#[cfg(test)]
use art::insert_probes::{self as probe, Fault as Stop};
mod parts;
mod pictures;
mod placement;
use parts::{remove_part, upsert};
const INVALID: &str = "Could not verify the insert. Please apply again.";
type Pictures = Vec<((image::RgbaImage, assets::Info), typeset::Print)>;
impl<'a> Book<'a> {
    pub(super) fn install_trial(
        &mut self,
        e: &Editor<'a>,
        (model, group): (Model, String),
        pictures: Pictures,
    ) -> R<()> {
        self.guard_publication()?;
        if self.has_input(e) || self.has_proposal(e) {
            return Err("Finish the pending edit before starting an insert".into());
        }
        #[cfg(test)]
        audit::trial::enter(self, e)?;
        #[cfg(test)]
        audit::trial::pagination::start(self, e)?;

        if self.art.observed != self.doc.pages
            || self.live.slots.len() != self.doc.pages.len()
            || pictures.is_empty()
        {
            return Err(INVALID.into());
        }
        let live = self.live.clone();
        let inline = self.inline.clone();
        let focus = (self.page, self.active);
        let stories = self.doc.stories.clone();
        let order = self.paging.order.clone();
        let art = self.art.clone();
        let positions = self.paging.positions.clone();
        let dirty = (self.changes.dirty, self.changes.history_dirty);
        let mut keys = Vec::new();
        let browse = self.viewing.browse;
        let old_error = self.paging.overflow_error.clone();
        let pagination = self.paging.inputs.clone();
        let warned = self.refused.warned_close;
        let result = self
            .apply_parts(e, (model, group.clone(), pictures), &mut keys)
            .and_then(|after| {
                self.protect_tables(&order, Some(&group))?;
                Ok(after)
            });
        let failure = match result {
            Ok(after)
                if self.doc.stories.starts_with(&stories)
                    && self.inline == inline
                    && self.live.slots.starts_with(&live.slots)
                    && (self.page, self.active) == focus
                    && self.viewing.browse == browse =>
            {
                let selected = self.doc.pages[self.page]
                    .objects
                    .iter()
                    .position(|o| Some(&o.id) == after.as_ref());
                self.leave_select();
                self.select_art(selected);
                return Ok(());
            }
            Ok(_) => Failure::from(INVALID.to_owned()),
            Err(failure) => failure,
        };
        self.live = live;
        self.art = art;
        self.paging.order = order;
        self.doc.pages.clone_from(&self.art.observed);
        self.inline = inline;
        (self.page, self.active) = focus;
        self.doc.stories = stories;
        self.editors.truncate(self.doc.stories.len());
        self.invalidate_page_order();
        self.pictures.prints.0.get_mut().clear();
        for k in keys {
            self.pictures.images.remove(&k);
            self.pictures.metadata.remove(&k);
            self.doc.assets.remove(&k);
        }
        self.paging.positions = positions;
        self.viewing.browse = browse;
        self.paging.inputs = pagination;
        self.refused.warned_close = warned;
        self.paging.overflow_error = old_error;
        (self.changes.dirty, self.changes.history_dirty) = dirty;
        Err(failure.withdraw(&mut self.refused.failed_input))
    }
    fn apply_parts(
        &mut self,
        e: &Editor<'a>,
        (model, group, pictures): (Model, String, Pictures),
        keys: &mut Vec<String>,
    ) -> Result<Option<String>, Failure> {
        let mut parts = self.insert_parts(&group);
        if parts.is_empty() {
            parts.push((0, model.table_start(self, pictures.len())?))
        }
        model.check_start(self, (&group, &parts), pictures.len())?;
        let before = self.selected_id();
        let focus = self.page;
        #[cfg(test)]
        audit::trial::preparation::begin(self, e)?;
        let plan = placement::Placement::prepare(self, &mut parts, pictures.len())?;
        #[cfg(test)]
        audit::trial::candidate(self, At::Grown)?;
        let mut expected = plan.baseline(self)?;
        for &(_, n) in parts.iter().skip(pictures.len()) {
            remove_part(&mut expected[n], &group, &self.doc)?;
            self.doc.pages[n].clone_from(&expected[n]);
        }
        #[cfg(test)]
        probe::stop(Stop::Removed)?;
        let mut after = None;
        let mut stored = Vec::with_capacity(pictures.len());
        for (index, ((image, info), p)) in pictures.into_iter().enumerate() {
            let n = parts[index].1;
            let picture = pictures::Stored::append(self, keys, (image, info), p.png)?;
            let part = Part {
                group: group.clone(),
                index,
                model: model.clone(),
            };
            let i = upsert(&mut expected[n], part, picture.key.clone(), p.h);
            after = (n == focus)
                .then(|| expected[n].objects[i].id.clone())
                .or(after);
            self.doc.pages[n].clone_from(&expected[n]);
            stored.push(picture);
        }
        #[cfg(test)]
        probe::placed(self, &stored.last().ok_or_else(|| INVALID.to_string())?.key)?;
        let entry = self.art.begin_install(
            &expected,
            plan.growth.clone(),
            (focus, [before, after.clone()]),
        )?;
        self.invalidate_page_order();
        self.pictures.prints.0.get_mut().clear();
        self.publish_candidate(e, None)?;
        self.check_overflow()?;
        #[cfg(test)]
        audit::trial::candidate(self, At::Published)?;
        entry.accept(self)?;
        plan.verify(self)?;
        model.verify_table(self, &parts[..stored.len()])?;
        if self.page != focus
            || self.visible_page() != focus
            || !self.paging.order.contains(&focus)
            || !self.doc.pages.starts_with(&expected)
            || self.art.observed != self.doc.pages
            || !self.changes.dirty
            || !self.changes.history_dirty
            || !stored.iter().all(|s| s.matches(self))
        {
            return Err(INVALID.to_string().into());
        }
        #[cfg(test)]
        audit::hit(At::Grouped);
        Ok(after)
    }
}

#[cfg(test)]
impl<'a> Book<'a> {
    // Empty pictures suffice here. A refused edit must stop before trial entry.
    pub(in crate::book) fn check_trial_entry(&mut self, e: &Editor<'a>) -> R<()> {
        self.install_trial(e, (Model::new("Table"), uid()), vec![])
    }
}
