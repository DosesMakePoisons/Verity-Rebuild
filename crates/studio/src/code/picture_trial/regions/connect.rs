//! A bridge in progress has no name or document identity. Moving either source
//! rebuilds just the preview. Confirmation turns the union into one object.
//! Used by: the D14 Connect control and its Docket equivalent.
#[path = "connect_read.rs"]
mod read;
use super::{
    Boolean, Check, Compound, Draft, Field, PartSelection, Preview, Region, Request, ResultOf,
    ShapePart, error,
};
use crate::code::tokens::{bare, name};
use verity_document::Identity;
use verity_numbers::length::Length;

const EMPTY: &str = "Choose two different parts to connect.";
const MISSING: &str = "Start a connection first.";

/// A pair of selections in either order. Used by: Connect and bridge adjustment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connection {
    /// The first object supplies the default result name and identity.
    pub first: PartSelection,
    /// Another part on the same object or on a second object.
    pub second: PartSelection,
    /// A fixed width between midpoints. Without it, span selected lines in
    /// full and use a one-point strip between two individual points.
    pub width: Option<Length>,
}

/// A temporary bridge in page coordinates. Used by: preview and confirmation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingConnection {
    /// Authored source references.
    pub selection: Connection,
    /// Additional geometry only. May temporarily collapse while dragging.
    pub bridge: Region,
}

fn renumbered(pick: PartSelection, before: &Draft, after: &Draft) -> bool {
    if let ShapePart::JoinedEdge(n) = pick.part {
        let ends = |draft: &Draft| {
            draft
                .joined_outline(pick.object)?
                .edge(n)
                .map(|e| (e.start, e.end))
        };
        return ends(before) != ends(after);
    }
    let (ShapePart::Segment(side, _) | ShapePart::Vertex(side, _)) = pick.part else {
        return false;
    };
    let cuts = |draft: &Draft| draft.picture(pick.object).map(|p| p.cuts_on(side));
    cuts(before) != cuts(after)
}

impl Connection {
    fn resolve(self, draft: &Draft) -> Result<PendingConnection, (PartSelection, &'static str)> {
        let a = self
            .first
            .resolve(draft, self.second)
            .map_err(|why| (self.first, why))?;
        let b = self
            .second
            .resolve(draft, self.first)
            .map_err(|why| (self.second, why))?;
        let bridge = Region::bridge(a, b, self.width).map_err(|why| (self.second, why))?;
        Ok(PendingConnection {
            selection: self,
            bridge,
        })
    }

    fn includes(self, id: Identity) -> bool {
        self.first.object == id || self.second.object == id
    }

    // A new cut count changes the meaning of a numbered part. Never
    // redirect a live pick to a different point with the old number.
    fn check_numbering(self, before: &Draft, after: &Draft) -> ResultOf<()> {
        if renumbered(self.first, before, after) || renumbered(self.second, before, after) {
            return Err("Cancel this connection before changing the number of cuts on its side.");
        }
        Ok(())
    }

    fn can_join(self, draft: &Draft) -> ResultOf<()> {
        if draft
            .pictures
            .iter()
            .any(|(&id, p)| self.includes(id) && !p.locked.is_empty())
        {
            return Err("Unlock the selected fields before making these parts one object.");
        }
        if draft.pictures.iter().any(|(&id, p)| {
            p.leader()
                .is_some_and(|leader| self.includes(id) || self.includes(leader))
        }) {
            return Err(
                "Release the placement or property relationship before joining these objects.",
            );
        }
        let mut live = draft
            .compounds
            .iter()
            .filter_map(|(&id, item)| item.definition.map(|recipe| (id, recipe)));
        if live.any(|(id, recipe)| {
            !self.includes(id) && (self.includes(recipe.first) || self.includes(recipe.second))
        }) {
            return Err("A live shape uses these parts. Connect independent copies instead.");
        }
        Ok(())
    }
}

impl Draft {
    /// The current bridge before confirmation. Used by: temporary rendering and inspection.
    pub fn pending_connection(&self) -> Option<&PendingConnection> {
        self.pending.as_ref()
    }

    /// Try connecting two selected parts without moving either object.
    /// Used by: Connect, its width control and Docket commands.
    /// # Errors
    /// Reject missing parts, conflicting previews and repeated picks.
    pub fn connect(&self, selection: Connection) -> Check<Preview> {
        self.try_bridge(selection).map_err(|(_, why)| error(why))
    }

    fn try_bridge(&self, selection: Connection) -> Result<Preview, (PartSelection, &'static str)> {
        let invalid = |why| (selection.second, why);
        if let Some(old) = &self.pending
            && (old.selection.first != selection.first || old.selection.second != selection.second)
        {
            return Err(invalid(
                "Confirm or cancel the pending bridge before starting another.",
            ));
        }
        if selection.first == selection.second {
            return Err(invalid(EMPTY));
        }
        let pending = selection.resolve(self)?;
        if selection.first.object == selection.second.object && pending.bridge.bounds().is_none() {
            return Err(invalid(EMPTY));
        }
        Ok(self.bridge_preview(Some(pending)))
    }

    fn bridge_preview(&self, pending: Option<PendingConnection>) -> Preview {
        let mut draft = self.clone();
        draft.pending = pending;
        Preview {
            bridge_changed: draft.pending != self.pending,
            bridge_width_loss: None,
            border_changed: false,
            border_losses: Vec::new(),
            draft,
            changed: Vec::new(),
            removed: Vec::new(),
            losses: Vec::new(),
            proportions_changed: Vec::new(),
        }
    }

    /// Release the pending picks and retain all intervening source edits.
    /// Used by: Cancel Connection.
    /// # Errors
    /// Refuse when no connection is pending.
    pub fn cancel_connection(&self) -> Check<Preview> {
        self.pending.as_ref().ok_or_else(|| error(MISSING))?;
        Ok(self.bridge_preview(None))
    }

    /// Join the current outlines and bridge into one independent shape.
    /// The first shape supplies its identity, fill and stroke. Touching parts
    /// need no extra material. Used by: Confirm Connection.
    /// # Errors
    /// Refuse a duplicate name, a collapsed bridge or loss of a protected relationship.
    pub fn confirm_connection(&self, result: Option<&str>) -> Check<Preview> {
        let pending = self.pending.as_ref().ok_or_else(|| error(MISSING))?;
        let picks = pending.selection;
        if picks.first.object == picks.second.object && pending.bridge.bounds().is_none() {
            return Err(error(EMPTY));
        }
        picks.can_join(self).map_err(error)?;
        if picks.first.object != picks.second.object
            && self
                .border()
                .is_some_and(|rule| rule.repeat == picks.second.object)
        {
            return Err(error(
                "This would remove the border artwork. Change the repeat or select that object first.",
            ));
        }
        let first = picks.first.object;
        let second = picks.second.object;
        let mut region = self.region(first).map_err(error)?;
        if second != first {
            region = region
                .combine(Boolean::Union, &self.region(second).map_err(error)?)
                .map_err(error)?;
        }
        region = region
            .combine(Boolean::Union, &pending.bridge)
            .map_err(error)?;
        let outline = super::JoinedOutline::trace(self, pending, &region).map_err(error)?;
        let mut preview = self.bridge_preview(None);
        let draft = &mut preview.draft;
        draft.join_names(picks, result).map_err(error)?;
        draft.pictures.remove(&first);
        if second != first {
            draft.pictures.remove(&second);
            draft.compounds.remove(&second);
            preview.removed.push(second);
        }
        draft.compounds.insert(
            first,
            Compound {
                definition: None,
                style: self.join_style(first),
                outline: Some(outline),
                region,
            },
        );
        preview.changed.push(first);
        draft.check_border(self)?;
        preview.border_changed = draft.border_changed(self, &preview.changed);
        Ok(preview)
    }

    fn join_names(&mut self, picks: Connection, result: Option<&str>) -> ResultOf<()> {
        let first = picks.first.object;
        let Some(text) = result else {
            self.names
                .retain(|_, id| *id == first || !picks.includes(*id));
            return Ok(());
        };
        if !name(text) || self.id(text).is_some_and(|id| !picks.includes(id)) {
            return Err("Give the joined shape an unused name or keep a source name.");
        }
        self.names.retain(|_, id| !picks.includes(*id));
        self.names.insert(format!("@{}", bare(text)), first);
        Ok(())
    }
}

impl Request<'_> {
    pub(in super::super) fn refresh_connection(&mut self) -> Check<()> {
        let Some(pending) = &self.base.pending else {
            return Ok(());
        };
        let selection = pending.selection;
        selection
            .check_numbering(self.base, &self.next)
            .map_err(error)?;
        let updated = selection.resolve(&self.next).map_err(|(pick, why)| {
            let fields = self.changes.get(&pick.object);
            let field = [Field::Type, Field::Corner, Field::Rotate]
                .into_iter()
                .find(|key| fields.is_some_and(|items| items.contains_key(key)))
                .unwrap_or(Field::Width);
            self.problem(pick.object, field, why)
        })?;
        self.next.pending = Some(updated);
        Ok(())
    }
}
