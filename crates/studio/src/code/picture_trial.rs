//! One private trial for pictures and basic shapes on a single page.
//! A fresh draft gives each placement its own identity, even for repeated artwork.
//! Nothing here loads, saves or applies a change to a document.
//! Used by: Studio picture trials.
mod alignment;
mod anchors;
mod appearance;
mod authored;
/// Page-edge decorations in the D14 trial. Used by: visual and written border controls.
pub mod border;
mod dimensions;
mod draft;
mod edges;
mod geometry;
mod grouped;
mod links;
mod movement;
mod palette;
mod read;
mod references;
mod regions;
mod resolve;
mod shapes;
mod sharing;
mod words;

use super::Diagnostic;
pub use authored::AuthoredPictures;
pub use draft::Preview;
pub use edges::{CutControl, EdgeEdit, Segment, Side, Vertex};
pub use links::{
    Comparison, Condition, Link, LinkAction, Links, LockReading, LockRule, RELATIONS, Relation,
    RelationshipTerm, Spacing,
};
pub use palette::{Paint, Swatch};
pub use references::{Reference, ReferenceKind, ReferenceMenu};
pub use regions::{
    Area, BezierHandles, Boolean, Cell, Clearance, Combination, Compound, Connection, HandleEnd,
    HandleMode, JoinedEdge, JoinedOutline, JoinedStyle, JoinedVertex, Measure, OutlineEdit,
    PartSelection, PendingConnection, Region, Scope, ShapePart, Space,
};
use resolve::position;
pub use shapes::{SHAPE_FIELDS, ShapeKind};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use verity_document::{Identity, IdentityCounter, PageSize};
use verity_numbers::{length::Length, ratio::Ratio, rounding::Rounded};
pub use words::{
    Align, Axis, Command, Edge, Edit, FIELDS, Field, Gap, PageAnchor, Property, Resize, Sizing,
    Term, Third,
};

type Check<T> = Result<T, Diagnostic>;
type Fields = BTreeMap<Field, (Property, Range<usize>)>;

/// Current visible box and its authored instructions. Used by: read-only inspection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Resolved horizontal position, including any gap.
    pub left: Length,
    /// Distance from the top edge.
    pub top: Length,
    /// Width after cropping.
    pub width: Length,
    /// Visible height.
    pub height: Length,
    /// Exact height per unit of width while sharing proportions, independent of grid rounding.
    pub shared_ratio: Option<Ratio>,
    /// Rule for the next size edit.
    pub resize: Resize,
    /// Persistent link, independent of the measured position.
    pub follows: Option<Gap>,
    /// Relationships to the first placement, held by identity.
    pub link: Option<Links>,
    /// Selected color, if supplied by the author.
    pub color: Option<verity_document::publication::ColorSpec>,
    /// A reusable color reference, independent of its current RGB value.
    pub color_swatch: Option<Identity>,
    /// Inside of the frame. Kept separate from the picture color.
    pub fill: Option<verity_document::publication::ColorSpec>,
    /// A reusable fill reference.
    pub fill_swatch: Option<Identity>,
    /// The current outline. Imported pictures have no shape type.
    pub shape: Option<ShapeKind>,
    /// Authored corner radius, retained when the outline changes.
    pub corner: Length,
    // The original frame remains the anchor for sizing and placement.
    divisions: BTreeMap<Side, edges::Division>,
    /// Outline paint, independent of the interior.
    pub stroke: Option<verity_document::publication::ColorSpec>,
    /// A live palette reference for the stroke.
    pub stroke_swatch: Option<Identity>,
    /// Stroke thickness, retained while the stroke is off.
    pub stroke_width: Length,
    /// Clockwise turn about the center. Placement stays on the upright frame.
    pub rotation: verity_numbers::angle::Angle,
    /// Horizontal relationship to the page, separate from the measured left edge.
    pub horizontal: Option<PageAnchor>,
    /// Vertical relationship to the page, separate from the measured top edge.
    pub vertical: Option<PageAnchor>,
    /// Hidden fractions of the original artwork, from the left and right respectively.
    pub hidden: (Ratio, Ratio),
    /// Protected instructions. A protected link still follows its target.
    pub locked: BTreeSet<Field>,
}

/// An immutable, checked group of pictures. Used by: private Docket comparisons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    page: Option<PageSize>,
    border: Option<border::Border>,
    names: BTreeMap<String, Identity>,
    pictures: BTreeMap<Identity, Picture>,
    compounds: BTreeMap<Identity, Compound>,
    pending: Option<PendingConnection>,
    counter: IdentityCounter,
    palette: palette::Palette,
}

impl Draft {
    /// Ask for current bounds, crop, link and locks without issuing an edit.
    /// Used by: the inspector and comparison cases.
    pub fn picture(&self, id: Identity) -> Option<&Picture> {
        self.pictures.get(&id)
    }

    /// Try the selected picture's properties together, in any order.
    /// Used by: buttons and gestures.
    /// # Errors
    /// Reject duplicate or conflicting fields, protected edits and invalid followers.
    pub fn preview(&self, id: Identity, edits: &[Edit]) -> Check<Preview> {
        if edits.is_empty() {
            return Err(Diagnostic::at(
                "",
                0..0,
                "Choose a picture property to change.",
            ));
        }
        let mut request = Request::new(self, "");
        for &edit in edits {
            request.add(id, edit, 0..0)?;
        }
        request.finish()
    }

    /// Try a property list such as `resize: crop left width: 60mm` on the selection.
    /// Used by: the Docket field trial.
    /// # Errors
    /// Report syntax and preview conflicts in the supplied fragment.
    pub fn preview_text(&self, id: Identity, source: &str) -> Check<Preview> {
        let mut request = Request::new(self, source);
        request.read_selection(id)?;
        request.finish()
    }

    /// Try swatches, named shape declarations and existing picture blocks together.
    /// Used by: whole-example comparisons in the Docket trial.
    /// # Errors
    /// Reject missing or repeated selections, syntax errors and invalid final geometry.
    pub fn preview_images(&self, source: &str) -> Check<Preview> {
        self.blocks(source)
    }

    // Only walk a checked draft here. Proposed links can still contain cycles.
    fn chain(&self, start: Identity) -> impl Iterator<Item = Identity> + '_ {
        std::iter::successors(Some(start), |&id| self.picture(id)?.leader())
    }

    /// Try one explicit command. Only its result survives in the proposed draft.
    /// Used by: lock and gap buttons.
    /// # Errors
    /// Reject missing selections, impossible gaps and protected changes.
    pub fn command(&self, id: Identity, command: Command) -> Check<Preview> {
        let mut request = Request::new(self, "");
        let picture = request.next.pictures.get_mut(&id).ok_or_else(missing)?;
        let blocked = |message| Diagnostic::at("", 0..0, message);
        match command {
            Command::Lock(field) | Command::Unlock(field) if picture.controlled(field) => {
                return Err(blocked(
                    "This field is linked. Use the pair controls to release the link or change the lock on the first picture.",
                ));
            }
            Command::Lock(field) if !picture.active(field) => {
                return Err(blocked("Choose a field that applies to this selection."));
            }
            Command::Lock(field) => {
                picture.locked.insert(field);
            }
            Command::Unlock(field) => {
                picture.locked.remove(&field);
            }
            Command::FreezePage(axis) => picture.freeze_page(axis).map_err(blocked)?,
            Command::FreezeHere | Command::SetGapOnce(_)
                if picture.locked.contains(&Field::Left) =>
            {
                return Err(blocked("Unlock the left position before changing the gap."));
            }
            Command::FreezeHere if picture.follows.is_none() => {
                return Err(blocked("Choose a picture that follows another picture."));
            }
            Command::FreezeHere => {
                picture.follows = None;
            }
            Command::SetGapOnce(_) if picture.linked(Axis::Horizontal) => {
                return Err(blocked(
                    "Release the placement link before setting a gap once.",
                ));
            }
            Command::SetGapOnce(_) if picture.horizontal.is_some() => {
                return Err(blocked(
                    "Freeze the horizontal page position before setting a gap.",
                ));
            }
            Command::SetGapOnce(gap) if gap.distance < Length::ZERO => {
                return Err(blocked("Use a gap of zero or more."));
            }
            Command::SetGapOnce(gap) if self.chain(gap.after).any(|target| target == id) => {
                return Err(blocked(
                    "Choose a reference picture that stays put when this one moves.",
                ));
            }
            Command::SetGapOnce(gap) => {
                let target = self.picture(gap.after).ok_or_else(missing)?;
                picture.left = target.beyond(gap.distance).map_err(blocked)?;
                picture.follows = None;
            }
        }
        request.finish()
    }
}

fn missing() -> Diagnostic {
    Diagnostic::at("", 0..0, "Select a picture in this draft.")
}

struct Request<'a> {
    // Base includes new shapes with their initial sizes. Opening is the untouched selection.
    opening: &'a Draft,
    base: &'a Draft,
    next: Draft,
    source: &'a str,
    changes: BTreeMap<Identity, Fields>,
    keep: BTreeMap<Identity, Field>,
    size_sources: BTreeMap<Identity, Identity>,
    losses: Vec<(Identity, Field, Rounded<Length>)>,
}

impl<'a> Request<'a> {
    fn new(base: &'a Draft, source: &'a str) -> Self {
        Self::seeded(base, base, source)
    }

    fn seeded(opening: &'a Draft, base: &'a Draft, source: &'a str) -> Self {
        Self {
            opening,
            base,
            next: base.clone(),
            source,
            changes: BTreeMap::new(),
            keep: BTreeMap::new(),
            size_sources: BTreeMap::new(),
            losses: Vec::new(),
        }
    }

    fn add(&mut self, id: Identity, edit: Edit, span: Range<usize>) -> Check<()> {
        let (value, lock) = match edit {
            Edit::Match(paint, source) => {
                let rgb = self
                    .opening
                    .sample(source, paint)
                    .map_err(|why| Diagnostic::at(self.source, span.clone(), why))?;
                (paint.literal(rgb), false)
            }
            Edit::Set(value) => (value, false),
            Edit::SetLocked(value) => (value, true),
            Edit::SizeOnly(axis, length) => {
                self.keep.insert(id, axis.other_size());
                (axis.size(length), false)
            }
            Edit::FillThird(axis, third, align, sizing) => {
                let anchor = Edit::Set(Property::Anchor(axis, PageAnchor::Third(third, align)));
                self.add(id, anchor, span.clone())?;
                let size = self
                    .fill_size(axis, third, sizing)
                    .map_err(|reason| Diagnostic::at(self.source, span.clone(), reason))?;
                return self.add(id, size, span);
            }
        };
        let picture = self.next.pictures.get_mut(&id).ok_or_else(missing)?;
        let field = value.field();
        let fields = self.changes.entry(id).or_default();
        if let Some((_, first)) = fields.get(&field) {
            let line = Diagnostic::at(self.source, first.clone(), "").line;
            return Err(Diagnostic::at(
                self.source,
                span,
                format!("Choose one value for this field. The first is on line {line}."),
            ));
        }
        picture
            .check_edit(field, fields, lock)
            .map_err(|reason| Diagnostic::at(self.source, span.clone(), reason))?;
        fields.insert(field, (value, span));
        if lock {
            picture.locked.insert(field);
        }
        Ok(())
    }

    fn check_precision(&self, id: Identity, field: Field) -> Check<()> {
        let before = self.base.picture(id).ok_or_else(missing)?;
        let size = matches!(field, Field::Width | Field::Height);
        let radius_locked = size && before.locked.contains(&Field::Radius);
        let dimension_locked = field == Field::Radius
            && (before.locked.contains(&Field::Width) || before.locked.contains(&Field::Height));
        if before.locked.contains(&field) || radius_locked || dimension_locked {
            let span = self
                .changes
                .get(&id)
                .map_or(0..0, |fields| position(fields, field));
            return Err(Diagnostic::at(
                self.source,
                span,
                "This would round a locked measurement. Use the exact value or unlock it.",
            ));
        }
        Ok(())
    }

    fn finish(mut self) -> Check<Preview> {
        self.share_inputs()?;
        for (&id, fields) in &self.changes {
            let before = self.base.picture(id).ok_or_else(missing)?;
            let picture = self.next.pictures.get_mut(&id).ok_or_else(missing)?;
            let error =
                |(field, reason)| Diagnostic::at(self.source, position(fields, field), reason);
            let size = geometry::SizeEdit {
                creating: self.opening.picture(id).is_none(),
                keep: self.keep.get(&id).copied(),
            };
            let loss = picture.change(before, fields, size).map_err(error)?;
            resolve::check_locks(self.source, fields, before, picture)?;
            self.losses
                .extend(loss.map(|(field, rounded)| (id, field, rounded)));
        }
        self.resolve()?;
        self.refresh_compounds()?;
        self.refresh_connection()?;
        let mut changed: Vec<_> = self
            .next
            .pictures
            .iter()
            .filter_map(|(&id, picture)| (self.opening.picture(id) != Some(picture)).then_some(id))
            .collect();
        changed.extend(self.next.compounds.iter().filter_map(|(&id, compound)| {
            (self.opening.compounds.get(&id) != Some(compound)).then_some(id)
        }));
        changed.sort_unstable();
        let proportions_changed = self
            .keep
            .keys()
            .copied()
            .filter(|&id| {
                let old = self.base.picture(id);
                let new = self.next.picture(id);
                old.zip(new)
                    .is_some_and(|(a, b)| a.width != b.width || a.height != b.height)
            })
            .collect();
        self.next.check_border(self.opening)?;
        Ok(Preview {
            border_changed: self.next.border_changed(self.opening, &changed),
            border_losses: Vec::new(),
            bridge_changed: self.next.pending != self.opening.pending,
            bridge_width_loss: None,
            removed: Vec::new(),
            draft: self.next,
            proportions_changed,
            changed,
            losses: self.losses,
        })
    }
}
