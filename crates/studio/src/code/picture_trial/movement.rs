//! A drag moves the pair on held axes and just the selection on free axes.
//! Used by: private movement previews.
use super::{
    Axis, Check, Diagnostic, Draft, Edit, PageAnchor, Preview, Property, Relation, Request, missing,
};
use verity_document::Identity;
use verity_numbers::length::Length;

impl Draft {
    /// Move a selection by a signed distance. A drag away from an unlocked page edge
    /// leaves the other axis anchored. Used by: linked movement comparisons.
    /// # Errors
    /// Reject a conflict or overflow on either axis without applying the other half.
    pub fn move_by(&self, id: Identity, dx: Length, dy: Length) -> Check<Preview> {
        if self.compounds.contains_key(&id) {
            return self.move_compound(id, dx, dy);
        }
        self.picture(id).ok_or_else(missing)?;
        let mut request = Request::new(self, "");
        request.drag(id, Axis::Horizontal, dx)?;
        request.drag(id, Axis::Vertical, dy)?;
        request.finish()
    }
}

fn follows_position(picture: &super::Picture, axis: Axis) -> bool {
    picture.linked(axis)
        && picture.link.as_ref().is_some_and(|link| {
            link.one_way.contains(&Relation::Placement) || link.one_way.contains(&Relation::Gap)
        })
}

impl Request<'_> {
    fn drag(&mut self, id: Identity, axis: Axis, distance: Length) -> Check<()> {
        if distance == Length::ZERO {
            return Ok(());
        }
        let target = self
            .base
            .chain(id)
            .find(|&key| {
                self.base
                    .picture(key)
                    .is_some_and(|picture| !picture.linked(axis) || follows_position(picture, axis))
            })
            .ok_or_else(missing)?;
        let picture = self.next.pictures.get_mut(&target).ok_or_else(missing)?;
        let error = |why| Diagnostic::at("", 0..0, why);
        if follows_position(picture, axis) {
            return Err(error(
                "This position follows another picture. Move the source or unlink this axis.",
            ));
        }
        if matches!(picture.page_anchor(axis), Some(PageAnchor::Edge(_, _))) {
            picture.freeze_page(axis).map_err(error)?;
        }
        let movement = match axis {
            Axis::Horizontal => picture.left.plus(distance).map(Property::Left),
            Axis::Vertical => picture.top.plus(distance).map(Property::Top),
        }
        .map_err(|_| error("This move is outside the page grid."))?;
        self.add(target, Edit::Set(movement), 0..0)
    }
}
