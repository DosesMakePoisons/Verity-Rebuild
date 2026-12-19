//! Relationship direction, protection and membership are independent.
//! Used by: the typed pair operation after selection and identity checks.
use super::{Axis, Link, LinkAction, Links, Picture, Relation, Spacing};
use std::collections::BTreeSet;

type ResultOf<T> = Result<T, &'static str>;
type Selection = BTreeSet<(Relation, Option<Axis>)>;
const LOCKED: &str = "This relationship is locked. Unlock it before changing or unlinking it.";

impl LinkAction {
    pub(super) fn creates(self) -> bool {
        matches!(self, Self::Link | Self::Follow)
    }

    fn axis(self) -> Option<Axis> {
        match self {
            Self::LockAxis(axis) | Self::UnlockAxis(axis) | Self::UnlinkAxis(axis) => Some(axis),
            Self::Link | Self::Follow | Self::Lock | Self::Unlock | Self::Unlink => None,
        }
    }
}

fn motion(properties: &BTreeSet<Relation>) -> bool {
    properties.contains(&Relation::Placement) || properties.contains(&Relation::Gap)
}

impl Links {
    pub(super) fn update(
        &mut self,
        change: &Link,
        first: &Picture,
        second: &Picture,
    ) -> ResultOf<()> {
        if !change.action.creates() && (change.locked || change.except.is_some()) {
            return Err("Only Link and Follow take an axis exclusion or a trailing lock.");
        }
        if change.except.is_some() && !motion(&change.properties) {
            return Err("Axis exclusions apply to placement and gap.");
        }
        if change.action.axis().is_some() != change.properties.is_empty() {
            return Err("Choose one axis or name the relationships to change.");
        }
        match change.action {
            LinkAction::Link | LinkAction::Follow => self.connect(change, first, second)?,
            LinkAction::Lock | LinkAction::LockAxis(_) => {
                self.locks.extend(self.selection(change)?);
            }
            LinkAction::Unlock | LinkAction::UnlockAxis(_) => {
                let selection = self.selection(change)?;
                self.locks.retain(|key| !selection.contains(key));
            }
            LinkAction::Unlink | LinkAction::UnlinkAxis(_) => {
                self.disconnect(change, first, second)?;
            }
        }
        Ok(())
    }

    fn selection(&self, change: &Link) -> ResultOf<Selection> {
        if let Some(axis) = change.action.axis() {
            return self.on_axis(axis);
        }
        if !change.properties.is_subset(&self.properties) {
            return Err("Choose only relationships held by this pair.");
        }
        let mut selection = Selection::new();
        for &property in &change.properties {
            selection.extend(self.keys(property));
        }
        Ok(selection)
    }

    fn keys(&self, property: Relation) -> Selection {
        if !matches!(property, Relation::Placement | Relation::Gap) {
            return BTreeSet::from([(property, None)]);
        }
        [(Axis::Horizontal, self.x), (Axis::Vertical, self.y)]
            .into_iter()
            .filter(|(_, spacing)| match spacing {
                Some(Spacing::Before(_) | Spacing::After(_)) => true,
                Some(Spacing::Offset(_)) => property == Relation::Placement,
                None => false,
            })
            .map(|(axis, _)| (property, Some(axis)))
            .collect()
    }

    fn on_axis(&self, axis: Axis) -> ResultOf<Selection> {
        let selection: Selection = self
            .properties
            .iter()
            .flat_map(|&property| self.keys(property))
            .filter(|&(_, side)| side == Some(axis))
            .collect();
        if selection.is_empty() {
            return Err("This axis is already independent.");
        }
        Ok(selection)
    }

    fn connect(&mut self, change: &Link, first: &Picture, second: &Picture) -> ResultOf<()> {
        let previous = self.clone();
        self.properties.extend(&change.properties);
        if change.action == LinkAction::Follow {
            self.one_way.extend(&change.properties);
        } else {
            self.one_way
                .retain(|property| !change.properties.contains(property));
        }
        self.check_direction(Relation::Placement, Relation::Gap)?;
        self.check_direction(Relation::Size, Relation::Ratio)?;
        if motion(&change.properties) {
            self.capture(change, first, second)?;
        }
        self.respect_locks(&previous)?;
        if change.locked {
            self.locks.extend(self.selection(change)?);
        }
        Ok(())
    }

    fn check_direction(&self, a: Relation, b: Relation) -> ResultOf<()> {
        if self.properties.contains(&a)
            && self.properties.contains(&b)
            && self.one_way.contains(&a) != self.one_way.contains(&b)
        {
            return Err("Use the same direction for placement and gap, and for size and ratio.");
        }
        Ok(())
    }

    fn respect_locks(&self, previous: &Self) -> ResultOf<()> {
        let changed = previous.locks.iter().any(|&(property, axis)| {
            !self.properties.contains(&property)
                || previous.one_way.contains(&property) != self.one_way.contains(&property)
                || !self.keys(property).contains(&(property, axis))
        });
        if changed {
            return Err(LOCKED);
        }
        Ok(())
    }

    fn disconnect(&mut self, change: &Link, first: &Picture, second: &Picture) -> ResultOf<()> {
        if !self.selection(change)?.is_disjoint(&self.locks) {
            return Err(LOCKED);
        }
        let previous = self.clone();
        if let Some(axis) = change.action.axis() {
            self.release(axis);
        } else {
            self.properties
                .retain(|item| !change.properties.contains(item));
        }
        if motion(&change.properties) {
            self.capture(change, first, second)?;
        }
        self.one_way.retain(|item| self.properties.contains(item));
        self.respect_locks(&previous)
    }

    fn capture(&mut self, change: &Link, first: &Picture, second: &Picture) -> ResultOf<()> {
        let remove = change.action == LinkAction::Unlink;
        if change.except != Some(Axis::Horizontal) && (!remove || self.x.is_some()) {
            self.x = Spacing::capture(
                (first.left, first.width),
                (second.left, second.width),
                &self.properties,
            )?;
        }
        if change.except != Some(Axis::Vertical) && (!remove || self.y.is_some()) {
            self.y = Spacing::capture(
                (first.top, first.height),
                (second.top, second.height),
                &self.properties,
            )?;
        }
        if self.properties.contains(&Relation::Gap) && self.keys(Relation::Gap).is_empty() {
            return Err(
                "There is no clear edge gap on the selected axes. Choose Placement or separate the pictures.",
            );
        }
        Ok(())
    }

    fn release(&mut self, axis: Axis) {
        match axis {
            Axis::Horizontal => self.x = None,
            Axis::Vertical => self.y = None,
        }
        if self.x.is_none() && self.y.is_none() {
            self.properties.remove(&Relation::Placement);
        }
        if self.keys(Relation::Gap).is_empty() {
            self.properties.remove(&Relation::Gap);
        }
    }
}
