//! Keep insertion reversible until all pages, previews and native changes validate.
use super::*;
type Pictures = Vec<((image::RgbaImage, assets::Info), typeset::Print)>;
impl<'a> Book<'a> {
    pub(super) fn install_trial(
        &mut self,
        e: &Editor<'a>,
        (model, group): (Model, String),
        pictures: Pictures,
    ) -> R<()> {
        let live = self.live.clone();
        let pages = self.doc.pages.clone();
        let stories = self.doc.stories.clone();
        let order = self.order.clone();
        let art = self.art.clone();
        let positions = self.positions.clone();
        let dirty = (self.dirty, self.history_dirty);
        let assets = self
            .doc
            .assets
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>();
        let browse = self.browse;
        let old_error = self.overflow_error.clone();
        let result = self.apply_parts(e, (model, group), pictures);
        if result.is_err() {
            self.live = live;
            self.art = art;
            self.order = order;
            self.doc.pages = pages;
            self.doc.stories = stories;
            self.editors.truncate(self.doc.stories.len());
            self.previews.borrow_mut().truncate(self.doc.pages.len());
            self.previews.borrow_mut().fill(None);
            self.doc.assets.retain(|k, _| assets.contains(k));
            self.metadata.retain(|k, _| assets.contains(k));
            self.images.retain(|k, _| assets.contains(k));
            self.positions = positions;
            self.destinations.take();
            self.browse = browse;
            self.pagination = None;
            self.overflow_error = old_error;
            (self.dirty, self.history_dirty) = dirty;
        }
        result
    }
    fn apply_parts(
        &mut self,
        e: &Editor<'a>,
        (model, group): (Model, String),
        pictures: Pictures,
    ) -> R<()> {
        let mut parts = self.insert_parts(&group);
        let start = parts.first().map_or(self.page, |p| p.1);
        if parts.is_empty() {
            parts.push((0, start))
        }
        let before = self.selected_id();
        let growth = self.grow_parts(e, &mut parts, pictures.len())?;
        for &(_, n) in parts.iter().skip(pictures.len()) {
            remove_part(&mut self.doc.pages[n], &group)
        }
        let mut selected = None;
        for (index, ((image, info), p)) in pictures.into_iter().enumerate() {
            let n = parts[index].1;
            let key = uid();
            self.images.insert(key.clone(), image);
            self.metadata.insert(key.clone(), info);
            self.doc.assets.insert(key.clone(), STANDARD.encode(p.png));
            let part = Part {
                group: group.clone(),
                index,
                model: model.clone(),
            };
            let i = upsert(&mut self.doc.pages[n], part, key, p.h);
            selected = (n == self.page).then_some(i).or(selected);
        }
        self.previews.borrow_mut().fill(None);
        self.publish(e)?;
        self.check_overflow()?;
        let after = selected.map(|i| self.doc.pages[self.page].objects[i].id.clone());
        self.group_insert(growth, [before, after])?;
        self.leave_select();
        self.select_art(selected);
        Ok(())
    }
    fn grow_parts(
        &mut self,
        e: &Editor<'a>,
        parts: &mut Vec<(usize, usize)>,
        count: usize,
    ) -> R<Vec<native::Growth>> {
        if parts.len() >= count {
            return Ok(vec![]);
        }
        let mut seq = self.sequence();
        let mut last = parts.last().ok_or("Missing first part")?.1;
        let mut growth = vec![];
        let mut at = self.insertion(&seq, last, true);
        while parts.len() < count {
            let new = self.create_page(e, last, false)?;
            growth.push(self.live.growth(new, last)?);
            last = new;
            seq.pages.insert(at, new);
            at += 1;
            parts.push((parts.len(), new));
        }
        self.doc.pages[0].sequence = Some(seq);
        self.reset_order()?;
        Ok(growth)
    }
}
