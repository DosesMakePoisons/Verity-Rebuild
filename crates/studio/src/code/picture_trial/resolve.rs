//! Resolve linked values before aligning or measuring each frame.
//! Used by: all picture previews in identity-independent order.
use super::{Axis, Check, Diagnostic, Field, Fields, Picture, Request, missing};
use std::collections::BTreeSet;
use std::ops::Range;
use verity_document::Identity;

impl Request<'_> {
    // Each picture follows at most one other picture. Settle the head first,
    // then walk back down the chain even when the follower was declared first.
    pub(super) fn resolve(&mut self) -> Check<()> {
        let mut done = BTreeSet::new();
        let mut order = Vec::new();
        for &start in self.base.pictures.keys() {
            resolve_chain(self, start, &mut done, &mut order)?;
        }
        self.share_dimensions(&order)?;
        for &(id, field, _) in &self.losses {
            self.check_precision(id, field)?;
        }
        for id in order {
            self.place(id)?;
        }
        Ok(())
    }

    fn follow_properties(&mut self, id: Identity) -> Check<()> {
        let current = self.next.picture(id).ok_or_else(missing)?;
        let Some(link) = current.link.as_ref() else {
            return Ok(());
        };
        let first = self.next.picture(link.leader).ok_or_else(missing)?;
        let color = current
            .controlled(Field::Color)
            .then(|| first.color.clone());
        let fill = current.controlled(Field::Fill).then(|| first.fill.clone());
        let stroke = current
            .controlled(Field::Stroke)
            .then(|| first.stroke.clone());
        let thickness = current
            .controlled(Field::StrokeWidth)
            .then_some(first.stroke_width);
        let rotation = current.controlled(Field::Rotate).then_some(first.rotation);
        let follower = self.next.pictures.get_mut(&id).ok_or_else(missing)?;
        if let Some(value) = color {
            follower.color_swatch = None;
            follower.color = value;
        }
        if let Some(value) = fill {
            follower.fill_swatch = None;
            follower.fill = value;
        }
        if let Some(value) = stroke {
            follower.stroke_swatch = None;
            follower.stroke = value;
        }
        if let Some(value) = thickness {
            follower.stroke_width = value;
        }
        if let Some(value) = rotation {
            follower.rotation = value;
        }
        Ok(())
    }

    fn place(&mut self, id: Identity) -> Check<()> {
        self.resolve_swatches(id)?;
        self.follow_properties(id)?;
        self.place_anchor(id, Axis::Horizontal)?;
        self.place_anchor(id, Axis::Vertical)?;
        let current = self.next.picture(id).ok_or_else(missing)?;
        if let Some(link) = &current.link {
            let leader = self.next.picture(link.leader).ok_or_else(missing)?;
            let (left, top) = link
                .position(leader, current)
                .map_err(|(field, why)| self.problem(id, field, why))?;
            let follower = self.next.pictures.get_mut(&id).ok_or_else(missing)?;
            follower.left = left;
            follower.top = top;
        }
        if let Some(gap) = self.next.picture(id).ok_or_else(missing)?.follows {
            let left = self
                .next
                .picture(gap.after)
                .ok_or_else(missing)?
                .beyond(gap.distance)
                .map_err(|why| self.problem(id, Field::Left, why))?;
            self.next.pictures.get_mut(&id).ok_or_else(missing)?.left = left;
        }
        let picture = self.next.picture(id).ok_or_else(missing)?;
        picture
            .check_edges()
            .map_err(|(field, why)| self.problem(id, field, why))?;
        picture.left.plus(picture.width).map_err(|_| {
            self.problem(id, Field::Width, "The right edge is outside the page grid.")
        })?;
        picture.top.plus(picture.height).map_err(|_| {
            self.problem(
                id,
                Field::Height,
                "The bottom edge is outside the page grid.",
            )
        })?;
        Ok(())
    }

    pub(super) fn problem(&self, id: Identity, field: Field, why: &str) -> Diagnostic {
        let name = self
            .next
            .names
            .iter()
            .find(|&(_, &key)| key == id)
            .map_or("This picture", |(name, _)| name.as_str());
        let fields = self
            .base
            .chain(id)
            .flat_map(|key| [Some(key), self.size_sources.get(&key).copied()])
            .flatten()
            .filter_map(|key| self.changes.get(&key))
            .find(|fields| {
                fields.contains_key(&field)
                    || fields.contains_key(&Field::Horizontal)
                    || fields.contains_key(&Field::Right)
                    || fields.contains_key(&Field::Left)
                    || fields.contains_key(&Field::Top)
                    || fields.contains_key(&Field::Bottom)
                    || fields.contains_key(&Field::Vertical)
                    || fields.contains_key(&Field::Width)
                    || fields.contains_key(&Field::Height)
                    || fields.contains_key(&Field::Radius)
            })
            .or_else(|| self.changes.get(&id));
        let span = fields.map_or(0..0, |fields| position(fields, field));
        Diagnostic::at(self.source, span, format!("{name} · {why}"))
    }
}

fn resolve_chain(
    request: &Request<'_>,
    start: Identity,
    done: &mut BTreeSet<Identity>,
    order: &mut Vec<Identity>,
) -> Check<()> {
    let mut path = Vec::new();
    let mut seen = BTreeSet::new();
    let mut id = start;
    while !done.contains(&id) {
        if !seen.insert(id) {
            return Err(request.problem(
                id,
                Field::Left,
                "These pictures follow one another in a loop. Break one link.",
            ));
        }
        path.push(id);
        let Some(leader) = request.next.picture(id).ok_or_else(missing)?.leader() else {
            break;
        };
        if request.next.picture(leader).is_none() {
            return Err(request.problem(
                id,
                Field::Left,
                "Choose a picture in this draft to follow.",
            ));
        }
        id = leader;
    }
    for id in path.into_iter().rev() {
        order.push(id);
        done.insert(id);
    }
    Ok(())
}

pub(super) fn check_locks(
    source: &str,
    fields: &Fields,
    before: &Picture,
    picture: &Picture,
) -> Check<()> {
    for &field in &before.locked {
        picture
            .check_lock(before, field)
            .map_err(|reason| Diagnostic::at(source, position(fields, field), reason))?;
    }
    Ok(())
}

// A coupled change can be blocked by an untouched field. Point to the driving edit.
pub(super) fn position(fields: &Fields, field: Field) -> Range<usize> {
    fields
        .get(&field)
        .or_else(|| fields.get(&Field::Width))
        .or_else(|| fields.get(&Field::Height))
        .or_else(|| fields.get(&Field::Radius))
        .or_else(|| fields.get(&Field::Type))
        .or_else(|| fields.values().next())
        .map_or(0..0, |(_, span)| span.clone())
}
