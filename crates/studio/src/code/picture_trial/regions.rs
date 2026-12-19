//! Named Boolean results share the draft's identity space. Each live definition
//! can use earlier results, so creation order is also evaluation order.
//! Used by: shape tools, measurements and the D14 command trial.
mod connect;
pub use super::palette::JoinedStyle;
pub use connect::{Connection, PendingConnection};
mod geometry;
mod measure;
mod read;
use super::{Check, Diagnostic, Draft, Field, Preview, Request};
pub use geometry::{
    BezierHandles, Cell, HandleEnd, HandleMode, JoinedEdge, JoinedOutline, JoinedVertex,
    OutlineEdit, PartSelection, Region, ShapePart,
};
pub use measure::{Area, Clearance, Measure, Scope, Space};
use verity_document::Identity;

pub(super) const LIVE_EDIT: &str = "This result follows its sources. Apply it to edit its outline, or merge a copy to keep the original live.";

type ResultOf<T> = Result<T, &'static str>;

/// Which part of two closed shapes to keep. Used by: the Boolean tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boolean {
    /// Everything covered by either shape.
    Union,
    /// Only the overlap.
    Intersect,
    /// Cut the second shape out of the first.
    Subtract,
    /// Everything covered by exactly one shape.
    Exclude,
}

/// A live relationship in source order. Used by: visual and written requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Combination {
    /// How to combine the shapes.
    pub operation: Boolean,
    /// First shape, retained in subtraction.
    pub first: Identity,
    /// Second shape, removed in subtraction.
    pub second: Identity,
}

/// A named geometric result, including any holes. Used by: inspection and further combinations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compound {
    /// Live sources. A merged copy has no dependency on its sources.
    pub definition: Option<Combination>,
    /// Paint inherited from the first source on confirming a bridge.
    pub style: Option<JoinedStyle>,
    /// Editable outer edges and hole boundaries, including bridge and cut junctions.
    pub outline: Option<JoinedOutline>,
    /// Resolved, disjoint area. A live intersection can temporarily be empty.
    pub region: Region,
}

impl Draft {
    /// Read the definition and current shape. Used by: compound selection.
    pub fn compound(&self, id: Identity) -> Option<&Compound> {
        self.compounds.get(&id)
    }

    /// Read the geometry inside the outline, regardless of stroke and paint.
    /// Rotation is about the center of the original placement box, including
    /// when a vertex extends past its side. Each live cut uses the current angle.
    /// Used by: inspection, shape combinations and negative space.
    /// # Errors
    /// Refuse unsupported outlines instead of measuring their enclosing boxes.
    pub fn region(&self, id: Identity) -> ResultOf<Region> {
        if let Some(compound) = self.compound(id) {
            return Ok(compound.region.clone());
        }
        Region::frame(self.picture(id).ok_or("Choose a shape in this draft.")?)
    }

    // A photograph repeats its visible crop rectangle, including its turn.
    // The actual artwork stays on the referenced placement.
    pub(super) fn border_art(&self, id: Identity) -> ResultOf<Region> {
        if let Some(picture) = self.picture(id)
            && picture.shape.is_none()
        {
            let mut frame = picture.clone();
            frame.shape = Some(super::ShapeKind::Rectangle);
            return Region::frame(&frame);
        }
        self.region(id)
    }

    /// Preview the geometry without adding an object. Used by: Boolean comparisons.
    /// # Errors
    /// Refuse invalid sources or a result too complex to preview.
    pub fn evaluate(&self, combination: Combination) -> ResultOf<Region> {
        let first = self.region(combination.first)?;
        let second = self.region(combination.second)?;
        first.combine(combination.operation, &second)
    }

    /// Give a live result its own name. Used by: Combine, Intersect, Subtract and Exclude.
    /// # Errors
    /// Reject duplicate names, invalid sources or an exhausted identity counter.
    pub fn combine(&self, name: &str, combination: Combination) -> Check<Preview> {
        let region = self.evaluate(combination).map_err(error)?;
        self.add_result(
            name,
            Compound {
                definition: Some(combination),
                style: None,
                outline: None,
                region,
            },
        )
    }

    /// Convert a basic shape to an editable path with the same identity and paint.
    /// Used by: Convert to Path and the one-time `path: name` command.
    /// # Errors
    /// Refuse to discard locks, placement rules, linked properties, gaps or pending picks.
    pub fn convert_to_path(&self, id: Identity) -> Check<Preview> {
        let shape = self
            .picture(id)
            .ok_or_else(|| error("Choose a basic shape to convert."))?;
        if !shape.locked.is_empty()
            || shape.horizontal.is_some()
            || shape.vertical.is_some()
            || shape.leader().is_some()
            || self.pictures.values().any(|p| p.leader() == Some(id))
        {
            return Err(error(
                "This shape has locks or relationships. Merge a copy to edit its path.",
            ));
        }
        if shape.has_stroke_gap() {
            return Err(error(
                "Restore missing segments before converting this shape to a path.",
            ));
        }
        if self.pending.as_ref().is_some_and(|pick| {
            pick.selection.first.object == id || pick.selection.second.object == id
        }) {
            return Err(error(
                "Finish or cancel this connection before converting its source.",
            ));
        }
        let region = self.region(id).map_err(error)?;
        let path = JoinedOutline::merged(self, &[id], &region).map_err(error)?;
        let mut draft = self.clone();
        draft.pictures.remove(&id);
        draft.compounds.insert(
            id,
            Compound {
                definition: None,
                style: self.join_style(id),
                outline: Some(path),
                region,
            },
        );
        draft.result_preview(self, id)
    }

    /// Keep the current result under its existing name, release its source relationship
    /// and expose its edges and vertices for editing. Used by: Apply and Docket.
    /// # Errors
    /// Refuse an empty result, an unsupported outline or a shape that is already independent.
    pub fn apply_boolean(&self, id: Identity) -> Check<Preview> {
        let live = self
            .compound(id)
            .filter(|item| item.definition.is_some())
            .ok_or_else(|| error("Choose a live Boolean result to apply."))?;
        if live.region.bounds().is_none() {
            return Err(error(
                "There is no filled area to apply. Adjust the source shapes first.",
            ));
        }
        let outline = JoinedOutline::merged(self, &[id], &live.region).map_err(error)?;
        // Geometry and identity stay the same, so existing users of the result
        // (including a pending connection) keep their current positions.
        let mut draft = self.clone();
        let item = draft.compounds.get_mut(&id).ok_or_else(super::missing)?;
        item.definition = None;
        item.outline = Some(outline);
        draft.result_preview(self, id)
    }

    /// Make an independent copy of one result or the union of several shapes.
    /// Used by: Merge. Source objects stay in the private draft.
    /// # Errors
    /// Refuse an empty area, invalid input, repeated name or exhausted identity counter.
    pub fn merge(&self, name: &str, sources: &[Identity]) -> Check<Preview> {
        let region = match sources {
            [id] => self.region(*id),
            _ => self.coverage(sources),
        }
        .map_err(error)?;
        if region.bounds().is_none() {
            return Err(error("Select at least one shape with area to merge."));
        }
        let outline = JoinedOutline::merged(self, sources, &region).map_err(error)?;
        self.add_result(
            name,
            Compound {
                definition: None,
                style: None,
                outline: Some(outline),
                region,
            },
        )
    }

    fn coverage(&self, sources: &[Identity]) -> ResultOf<Region> {
        let mut area = Region::default();
        for &id in sources {
            area = area.combine(Boolean::Union, &self.region(id)?)?;
        }
        Ok(area)
    }

    pub(super) fn move_compound(
        &self,
        id: Identity,
        dx: verity_numbers::length::Length,
        dy: verity_numbers::length::Length,
    ) -> Check<Preview> {
        let mut request = Request::new(self, "");
        let item = request
            .next
            .compounds
            .get_mut(&id)
            .ok_or_else(super::missing)?;
        if item.definition.is_some() {
            return Err(error(
                "This result follows its sources. Move the sources or merge an independent copy.",
            ));
        }
        item.region.translate(dx, dy).map_err(error)?;
        if let Some(outline) = &mut item.outline {
            outline.translate(dx, dy).map_err(error)?;
        }
        request.finish()
    }

    fn add_result(&self, name: &str, compound: Compound) -> Check<Preview> {
        let mut draft = self.clone();
        let id = draft.reserve_name(name).map_err(error)?;
        draft.compounds.insert(id, compound);
        draft.result_preview(self, id)
    }

    fn result_preview(self, before: &Self, id: Identity) -> Check<Preview> {
        self.check_border(before)?;
        Ok(Preview {
            border_changed: self.border_changed(before, &[id]),
            border_losses: Vec::new(),
            draft: self,
            changed: vec![id],
            bridge_changed: false,
            bridge_width_loss: None,
            removed: Vec::new(),
            proportions_changed: Vec::new(),
            losses: Vec::new(),
        })
    }
}

fn error(why: &'static str) -> Diagnostic {
    Diagnostic::at("", 0..0, why)
}

impl Request<'_> {
    fn live_source(&self, id: Identity) -> Check<Region> {
        let fields = self.changes.get(&id);
        let field = [Field::Rotate, Field::Corner, Field::Type]
            .into_iter()
            .find(|key| fields.is_some_and(|list| list.contains_key(key)))
            .unwrap_or(Field::Type);
        self.next
            .region(id)
            .map_err(|why| self.problem(id, field, why))
    }

    fn resolve_region(&self, recipe: Combination) -> Check<Region> {
        self.live_source(recipe.first)?
            .combine(recipe.operation, &self.live_source(recipe.second)?)
            .map_err(|why| self.problem(recipe.first, Field::Width, why))
    }

    pub(super) fn refresh_compounds(&mut self) -> Check<()> {
        self.next.resolve_joined_styles()?;
        let live = self
            .base
            .compounds
            .iter()
            .filter_map(|(&id, compound)| compound.definition.map(|recipe| (id, recipe)));
        for (id, recipe) in live {
            let region = self.resolve_region(recipe)?;
            self.next
                .compounds
                .get_mut(&id)
                .ok_or_else(super::missing)?
                .region = region;
        }
        Ok(())
    }
}
