//! A Size link shares both dimensions. Ratio connects sizes that can scale independently.
//! Keep the exact proportion through grid rounding. Only a deliberate change of shape
//! (stretch, crop or holding a dimension) proposes a new ratio for the group.
//! Used by: private picture resolution before anchors and spacing.
use super::{
    Check, Diagnostic, Field, Fields, Picture, Relation, Request, Resize,
    geometry::{SCALE, lost},
    missing, position,
};
use std::collections::{BTreeMap, BTreeSet};
use verity_document::Identity;
use verity_numbers::{length::Length, ratio::Ratio};

#[derive(Clone, Copy)]
struct Group {
    size: Identity,
    shape: Identity,
    follows_size: bool,
    follows_shape: bool,
}

#[derive(Default)]
struct Groups {
    members: BTreeMap<Identity, Group>,
    ratios: BTreeSet<Identity>,
}

impl Groups {
    // The first picture in a link has already been visited, even for reverse references.
    fn include(&mut self, id: Identity, picture: &Picture) -> Check<()> {
        let mut group = Group {
            size: id,
            shape: id,
            follows_size: false,
            follows_shape: false,
        };
        let Some(link) = &picture.link else {
            self.members.insert(id, group);
            return Ok(());
        };
        let parent = self.group(link.leader)?;
        if picture.controlled(Field::Width) {
            group.size = parent.size;
            group.follows_size = parent.follows_size || link.one_way.contains(&Relation::Size);
        }
        if picture.controlled(Field::Height) {
            group.shape = parent.shape;
            group.follows_shape = parent.follows_shape
                || group.follows_size
                || link.one_way.contains(&Relation::Ratio);
        }
        if picture.follows_ratio() {
            self.ratios.insert(group.shape);
        }
        self.members.insert(id, group);
        Ok(())
    }

    fn group(&self, id: Identity) -> Check<Group> {
        self.members.get(&id).copied().ok_or_else(missing)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Size {
    width: Length,
    height: Length,
}

impl Size {
    fn of(picture: &Picture) -> Self {
        Self {
            width: picture.width,
            height: picture.height,
        }
    }

    // Check the resolved dimensions too. A linked size can arrive without a local edit.
    fn preserves_shape(self, before: &Picture, shared: Option<Ratio>) -> Check<bool> {
        if before.shape.is_none()
            || before.resize != Resize::Proportional
            || !before.locked.contains(&Field::Resize)
        {
            return Ok(true);
        }
        let start = Self::of(before);
        let ratio = before.shared_ratio.unwrap_or(start.ratio()?);
        if let Some(proposed) = shared {
            return Ok(proposed == ratio);
        }
        // A width or a height gesture can round the other side by a fraction of a step.
        let matches_height = self
            .width
            .scale(ratio, SCALE)
            .is_ok_and(|height| height.result() == self.height);
        let matches_width = ratio
            .turn_over()
            .and_then(|inverse| self.height.scale(inverse, SCALE))
            .is_ok_and(|width| width.result() == self.width);
        Ok(self == start || matches_height || matches_width)
    }

    fn ratio(self) -> Check<Ratio> {
        Ratio::new(self.height.count(), self.width.count())
            .map_err(|_| Diagnostic::at("", 0..0, "Choose a positive picture size."))
    }
}

#[derive(Default)]
struct Choices {
    sizes: BTreeMap<Identity, (Size, Identity)>,
    ratios: BTreeMap<Identity, (Ratio, Identity)>,
}

impl Choices {
    fn collect(&mut self, request: &Request<'_>, groups: &Groups, id: Identity) -> Check<()> {
        let group = groups.group(id)?;
        let picture = request.next.picture(id).ok_or_else(missing)?;
        let size = Size::of(picture);
        if group.follows_size {
            return Err(request.problem(
                id,
                Field::Width,
                "This size follows another picture. Resize the source or unlink Size.",
            ));
        }
        if let Some((other, previous)) = self.sizes.insert(group.size, (size, id))
            && other != size
        {
            return Err(request.disagreement(
                id,
                previous,
                "These pictures share their size. Choose one size for both.",
            ));
        }
        if !groups.ratios.contains(&group.shape)
            || (picture.resize == Resize::Proportional
                && !request.keep.contains_key(&id)
                && !request
                    .changes
                    .get(&id)
                    .is_some_and(|fields| fields.contains_key(&Field::Radius)))
        {
            return Ok(());
        }
        let original = request.base.picture(id).ok_or_else(missing)?;
        if size == Size::of(original) {
            return Ok(());
        }
        let ratio = size.ratio()?;
        if group.follows_shape && original.shared_ratio != Some(ratio) {
            return Err(request.problem(
                id,
                Field::Width,
                "These proportions follow another picture. Resize proportionally or unlink Ratio.",
            ));
        }
        if let Some((other, previous)) = self.ratios.insert(group.shape, (ratio, id))
            && other != ratio
        {
            return Err(request.disagreement(
                id,
                previous,
                "These pictures share their proportions. Choose one ratio for both.",
            ));
        }
        Ok(())
    }

    fn aspect(&self, request: &Request<'_>, groups: &Groups, group: Group) -> Check<Option<Ratio>> {
        if !groups.ratios.contains(&group.shape) {
            return Ok(None);
        }
        if let Some(&(ratio, _)) = self.ratios.get(&group.shape) {
            return Ok(Some(ratio));
        }
        let first = request.base.picture(group.shape).ok_or_else(missing)?;
        Ok(Some(first.shared_ratio.unwrap_or(Size::of(first).ratio()?)))
    }

    fn driving_picture(&self, group: Group) -> Option<Identity> {
        self.sizes
            .get(&group.size)
            .map(|&(_, id)| id)
            .or_else(|| self.ratios.get(&group.shape).map(|&(_, id)| id))
    }
}

fn has_size(fields: &Fields) -> bool {
    fields.contains_key(&Field::Width)
        || fields.contains_key(&Field::Height)
        || fields.contains_key(&Field::Radius)
}

impl Request<'_> {
    fn disagreement(&self, id: Identity, previous: Identity, why: &str) -> Diagnostic {
        let span = [id, previous]
            .iter()
            .filter_map(|key| self.changes.get(key))
            .map(|fields| position(fields, Field::Width))
            .max_by_key(|span| span.start)
            .unwrap_or(0..0);
        Diagnostic::at(self.source, span, why)
    }

    pub(super) fn share_dimensions(&mut self, order: &[Identity]) -> Check<()> {
        let mut groups = Groups::default();
        for &id in order {
            groups.include(id, self.next.picture(id).ok_or_else(missing)?)?;
        }
        let mut choices = Choices::default();
        for (&id, _) in self.changes.iter().filter(|(_, fields)| has_size(fields)) {
            choices.collect(self, &groups, id)?;
        }
        for &id in order {
            self.apply_dimensions(id, &groups, &choices)?;
        }
        Ok(())
    }

    fn apply_dimensions(&mut self, id: Identity, groups: &Groups, choices: &Choices) -> Check<()> {
        let group = groups.group(id)?;
        let ratio = choices.aspect(self, groups, group)?;
        let first = self.next.picture(group.size).ok_or_else(missing)?;
        let mut size = Size::of(first);
        let driver = choices.driving_picture(group).unwrap_or(id);
        if driver != id {
            self.size_sources.insert(id, driver);
        }
        if let Some(&(proposed, source)) = choices.sizes.get(&group.size) {
            self.check_shape(choices, group, (proposed, source))?;
            size = proposed;
        } else if let Some(aspect) = ratio
            && group.size == id
            && first.shared_ratio != ratio
        {
            self.match_height((id, driver), &mut size, aspect)?;
        }
        let before = self.base.picture(id).ok_or_else(missing)?;
        if !size.preserves_shape(before, ratio)? {
            return Err(self.problem(
                id,
                Field::Resize,
                "This shape's proportions are locked. Unlock resize before changing the ratio.",
            ));
        }
        let picture = self.next.pictures.get_mut(&id).ok_or_else(missing)?;
        picture.shared_ratio = ratio;
        picture.width = size.width;
        picture.height = size.height;
        if let Err((field, why)) = picture.fit_outline() {
            return Err(self.problem(id, field, why));
        }
        let empty = Fields::new();
        let fields = self.changes.get(&driver).unwrap_or(&empty);
        super::resolve::check_locks(self.source, fields, before, picture)
    }

    fn check_shape(
        &self,
        choices: &Choices,
        group: Group,
        (size, source): (Size, Identity),
    ) -> Check<()> {
        if let Some(&(shape, other)) = choices.ratios.get(&group.shape)
            && size.ratio()? != shape
        {
            return Err(self.disagreement(
                source,
                other,
                "The size conflicts with the shared proportions. Choose one ratio.",
            ));
        }
        Ok(())
    }

    fn match_height(
        &mut self,
        (id, driver): (Identity, Identity),
        size: &mut Size,
        aspect: Ratio,
    ) -> Check<()> {
        let height = size
            .width
            .scale(aspect, SCALE)
            .map_err(|_| self.problem(driver, Field::Height, "The linked height is too large."))?;
        if height.result() <= Length::ZERO {
            return Err(self.problem(
                driver,
                Field::Height,
                "The linked height would be smaller than one grid step.",
            ));
        }
        if lost(height) {
            self.losses.push((id, Field::Height, height));
        }
        size.height = height.result();
        Ok(())
    }
}
