//! Separate choices on a shared pair. Each axis can hold an offset or an edge gap.
//! A gap takes precedence where the frames are separated. The other axis can
//! retain its offset. An omitted axis stays independent.
//! The first picture supplies starting values. Both ends can change shared values.
//! Link.Placement&Gap&!Y: asset 1 & 2 keeps X and leaves Y free.
//! Link.Color&Size&Rotate: @a & @b shares a swatch, both dimensions and a turn.
//! Follow.Color: @a -> @b lets only the first picture drive the color.
//! Lock.Color protects the relationship while color edits still travel.
//! Unlock.Color removes protection. Unlink.Color ends the relationship.
//! Used by: Docket links and visual pair commands.
mod changes;
mod condition;
pub use condition::{Comparison, Condition, LockReading, LockRule};
mod read;
mod words;
pub use words::{RELATIONS, RelationshipTerm};

use super::{Axis, Check, Diagnostic, Draft, Field, Picture, Preview, Request, Resize, missing};
use std::collections::BTreeSet;
use verity_document::Identity;
use verity_numbers::length::Length;

/// Choices that may share a single Link instruction. Used by: property selection and reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Relation {
    /// Keep the relative placement on the specified axes.
    Placement,
    /// Keep the clear distance between separated visible edges.
    Gap,
    /// Share one color, starting with the first picture's color.
    Color,
    /// Share the inside color of the frames.
    Fill,
    /// Share the outline color, including the choice of no stroke.
    Stroke,
    /// Share outline thickness independently of color.
    StrokeWidth,
    /// Match both visible dimensions.
    Size,
    /// Share the proportions while allowing independent sizes.
    Ratio,
    /// Match the rotation angle.
    Rotate,
}

/// Explicit relationship changes. Used by: link controls and Docket requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkAction {
    /// Share the selected values both ways.
    Link,
    /// Send changes from the first picture to the second only.
    Follow,
    /// Protect the selected relationships while allowing their values to change.
    Lock,
    /// Remove protection and continue to share or follow.
    Unlock,
    /// End the selected relationships at their current values.
    Unlink,
    /// Protect one active placement axis and its gap.
    LockAxis(Axis),
    /// Remove protection on one axis without disconnecting it.
    UnlockAxis(Axis),
    /// End the relationship on one axis.
    UnlinkAxis(Axis),
}

/// One pair request. Used by: visual and text link previews.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// First placement.
    pub leader: Identity,
    /// Second placement.
    pub follower: Identity,
    /// Establish, protect or end a relationship.
    pub action: LinkAction,
    /// Checked together regardless of order.
    pub properties: BTreeSet<Relation>,
    /// Leave this axis free for placement and gap.
    pub except: Option<Axis>,
    /// Add protection when establishing a Link or Follow.
    pub locked: bool,
}

/// How the two frames meet along one axis. Used by: inspection and placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spacing {
    /// Signed start-to-start offset for placement.
    Offset(Length),
    /// Gap from the follower's end to the leader's start.
    Before(Length),
    /// Gap from the leader's end to the follower's start.
    After(Length),
}

impl Spacing {
    fn capture(
        first: (Length, Length),
        second: (Length, Length),
        properties: &BTreeSet<Relation>,
    ) -> Result<Option<Self>, &'static str> {
        let (start, size) = first;
        let (other, extent) = second;
        let range = "These pictures are too far apart.";
        let end = start.plus(size).map_err(|_| range)?;
        let far = other.plus(extent).map_err(|_| range)?;
        let gap = properties.contains(&Relation::Gap);
        if gap && end <= other {
            return Ok(Some(Self::After(other.minus(end).map_err(|_| range)?)));
        }
        if gap && far <= start {
            return Ok(Some(Self::Before(start.minus(far).map_err(|_| range)?)));
        }
        if properties.contains(&Relation::Placement) {
            return Ok(Some(Self::Offset(other.minus(start).map_err(|_| range)?)));
        }
        Ok(None)
    }

    fn place(self, start: Length, size: Length, extent: Length) -> Result<Length, &'static str> {
        match self {
            Self::Offset(delta) => start.plus(delta),
            Self::Before(gap) => start.minus(gap).and_then(|edge| edge.minus(extent)),
            Self::After(gap) => start.plus(size).and_then(|edge| edge.plus(gap)),
        }
        .map_err(|_| "The linked position is outside the grid.")
    }

    pub(super) fn keeps_edge(self, resize: Resize) -> bool {
        match self {
            Self::Before(_) => resize == Resize::CropLeft,
            Self::After(_) | Self::Offset(_) => resize == Resize::CropRight,
        }
    }
}

/// Resolved relationships on one follower. Used by: inspection and private resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Links {
    /// Stable placement identity. The typed number is never consulted again.
    pub leader: Identity,
    /// Relationships still active.
    pub properties: BTreeSet<Relation>,
    /// Properties that only accept changes from the first picture.
    pub one_way: BTreeSet<Relation>,
    /// Protected relationships. Placement and gap carry their own locks on each axis.
    pub locks: BTreeSet<(Relation, Option<Axis>)>,
    /// Horizontal constraint.
    pub x: Option<Spacing>,
    /// Vertical constraint.
    pub y: Option<Spacing>,
}

impl Links {
    pub(super) fn position(
        &self,
        first: &Picture,
        second: &Picture,
    ) -> Result<(Length, Length), (Field, &'static str)> {
        let left = match self.x {
            Some(rule) => rule
                .place(first.left, first.width, second.width)
                .map_err(|why| (Field::Left, why))?,
            None => second.left,
        };
        let top = match self.y {
            Some(rule) => rule
                .place(first.top, first.height, second.height)
                .map_err(|why| (Field::Top, why))?,
            None => second.top,
        };
        if second.horizontal.is_some() && left != second.left {
            return Err((
                Field::Left,
                "The page anchor conflicts with linked X Placement. Release one of them.",
            ));
        }
        if second.vertical.is_some() && top != second.top {
            return Err((
                Field::Top,
                "The page anchor conflicts with linked Y Placement. Release one of them.",
            ));
        }
        Ok((left, top))
    }
}

impl Picture {
    pub(super) fn leader(&self) -> Option<Identity> {
        self.link
            .as_ref()
            .map(|link| link.leader)
            .or_else(|| self.follows.map(|gap| gap.after))
    }

    pub(super) fn linked(&self, axis: Axis) -> bool {
        self.link.as_ref().is_some_and(|link| match axis {
            Axis::Horizontal => link.x.is_some(),
            Axis::Vertical => link.y.is_some(),
        })
    }

    pub(super) fn follows_ratio(&self) -> bool {
        self.link
            .as_ref()
            .is_some_and(|link| link.properties.contains(&Relation::Ratio))
    }

    pub(super) fn controlled(&self, field: Field) -> bool {
        let Some(link) = self.link.as_ref() else {
            return false;
        };
        match field {
            Field::Color => link.properties.contains(&Relation::Color),
            Field::Fill => link.properties.contains(&Relation::Fill),
            Field::Stroke => link.properties.contains(&Relation::Stroke),
            Field::StrokeWidth => link.properties.contains(&Relation::StrokeWidth),
            Field::Rotate => link.properties.contains(&Relation::Rotate),
            Field::Width => link.properties.contains(&Relation::Size),
            Field::Height | Field::Radius => {
                link.properties.contains(&Relation::Size) || self.follows_ratio()
            }
            Field::Resize | Field::Type | Field::Corner => false,
            Field::Horizontal | Field::Left | Field::Right => link.x.is_some(),
            Field::Vertical | Field::Top | Field::Bottom => link.y.is_some(),
        }
    }
}

impl Draft {
    /// Preview a relationship selection. Used by: pair controls and the Link reader.
    /// # Errors
    /// Reject cycles, incompatible links, field locks and invalid final geometry.
    pub fn link(&self, change: &Link) -> Check<Preview> {
        let error = |reason: &'static str| Diagnostic::at("", 0..0, reason);
        let first = self.picture(change.leader).ok_or_else(missing)?;
        let second = self.picture(change.follower).ok_or_else(missing)?;
        if !change.action.creates()
            && first
                .link
                .as_ref()
                .is_some_and(|link| link.leader == change.follower)
        {
            let mut existing = change.clone();
            std::mem::swap(&mut existing.leader, &mut existing.follower);
            return self.link(&existing);
        }
        if self.chain(change.leader).any(|id| id == change.follower) {
            return Err(error("These pictures would follow one another in a loop."));
        }
        if second.leader().is_some_and(|id| id != change.leader) {
            return Err(error(
                "Choose the existing pair or unlink the previous picture first.",
            ));
        }
        if !change.action.creates() && second.link.is_none() {
            return Err(error("These pictures have no relationship to change."));
        }
        let mut links = second.link.clone().unwrap_or(Links {
            leader: change.leader,
            properties: BTreeSet::new(),
            one_way: BTreeSet::new(),
            locks: BTreeSet::new(),
            x: None,
            y: None,
        });
        links.update(change, first, second).map_err(error)?;
        let mut request = Request::new(self, "");
        let picture = request
            .next
            .pictures
            .get_mut(&change.follower)
            .ok_or_else(missing)?;
        picture.link = (!links.properties.is_empty()).then_some(links);
        if picture.follows.is_some() && picture.linked(Axis::Horizontal) {
            return Err(error(
                "Freeze the existing horizontal gap before linking placement.",
            ));
        }
        if picture
            .locked
            .iter()
            .any(|&field| picture.controlled(field))
        {
            return Err(error(
                "A locked field would be replaced by this link. Unlock that field first.",
            ));
        }
        request.finish()
    }
}
