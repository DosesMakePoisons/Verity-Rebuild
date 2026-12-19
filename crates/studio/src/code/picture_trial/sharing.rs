//! A link has a stable starting picture, but shared values can be edited from either end.
//! Collect requests before resolving so conflicting inputs cannot win by document order.
//! Used by: visual and text property previews.
use super::{Check, Diagnostic, Field, Fields, Picture, Relation, Request, missing};
use std::collections::BTreeMap;
use verity_document::Identity;

impl Picture {
    fn shares_appearance(&self, field: Field) -> bool {
        matches!(
            field,
            Field::Color | Field::Fill | Field::Stroke | Field::StrokeWidth | Field::Rotate
        ) && self.controlled(field)
            && !self.follows_appearance(field)
    }

    fn follows_appearance(&self, field: Field) -> bool {
        let Some(link) = &self.link else { return false };
        field == Field::Color && link.one_way.contains(&Relation::Color)
            || field == Field::Fill && link.one_way.contains(&Relation::Fill)
            || field == Field::Stroke && link.one_way.contains(&Relation::Stroke)
            || field == Field::StrokeWidth && link.one_way.contains(&Relation::StrokeWidth)
            || field == Field::Rotate && link.one_way.contains(&Relation::Rotate)
    }
}

impl Request<'_> {
    fn collect_inputs(
        &self,
        combined: &mut BTreeMap<Identity, Fields>,
        id: Identity,
        fields: Fields,
    ) -> Check<()> {
        for (field, input) in fields {
            let target = self.shared_target(id, field, input.1.clone())?;
            merge(
                combined.entry(target).or_default(),
                field,
                input,
                self.source,
            )?;
        }
        Ok(())
    }

    fn shared_target(
        &self,
        id: Identity,
        field: Field,
        span: std::ops::Range<usize>,
    ) -> Check<Identity> {
        let target = self
            .base
            .chain(id)
            .find(|&key| {
                self.base
                    .picture(key)
                    .is_some_and(|picture| !picture.shares_appearance(field))
            })
            .ok_or_else(missing)?;
        if self
            .base
            .picture(target)
            .ok_or_else(missing)?
            .follows_appearance(field)
        {
            return Err(Diagnostic::at(
                self.source,
                span,
                "This property follows another picture. Edit the source or unlink this property.",
            ));
        }
        Ok(target)
    }

    pub(super) fn share_inputs(&mut self) -> Check<()> {
        let mut combined: BTreeMap<Identity, Fields> = BTreeMap::new();
        for (id, fields) in std::mem::take(&mut self.changes) {
            self.collect_inputs(&mut combined, id, fields)?;
        }
        self.changes = combined;
        Ok(())
    }
}

fn merge(
    fields: &mut Fields,
    field: Field,
    (value, span): (super::Property, std::ops::Range<usize>),
    source: &str,
) -> Check<()> {
    if let Some((other, first)) = fields.get(&field)
        && *other != value
    {
        let conflict = if first.start > span.start {
            first.clone()
        } else {
            span
        };
        return Err(Diagnostic::at(
            source,
            conflict,
            "These pictures share this property. Choose one value or unlink this property.",
        ));
    }
    fields.insert(field, (value, span));
    Ok(())
}
