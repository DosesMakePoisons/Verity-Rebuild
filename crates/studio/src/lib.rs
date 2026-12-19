//! Pages, selection and action rules shared by Studio input surfaces.
//! The page supplies drawing order. Membership depends only on typed IDs.

#![deny(clippy::float_arithmetic)]

/// A page item independent of its position in the drawing order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    /// Page artwork by persistent ID.
    Object(String),
    /// A text frame by persistent ID.
    Frame(String),
}
impl Target {
    /// Whether this target identifies a text frame.
    pub fn text(&self) -> bool {
        matches!(self, Self::Frame(_))
    }
}
/// Unique targets on one page.
pub type Selection = std::collections::BTreeSet<Target>;
/// Return the only target when the selection is unambiguous.
pub fn single(ids: &Selection) -> Option<&Target> {
    if ids.len() == 1 { ids.first() } else { None }
}
/// Toggle a hit without disturbing the other selected targets.
pub fn toggle(ids: &mut Selection, hit: Option<&Target>) {
    if let Some(id) = hit
        && !ids.remove(id)
    {
        ids.insert(id.clone());
    }
}

/// An operation on one selected object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectAction {
    /// Open the source editor.
    EditInsert,
    /// Import into an existing frame.
    Replace,
    /// Switch between fitting and filling the picture frame.
    ToggleFit,
    /// Choose a shape colour.
    Fill,
    /// Remove the selected artwork.
    Remove,
}

impl ObjectAction {
    /// Display order for object commands.
    pub const ALL: [Self; 5] = [
        Self::EditInsert,
        Self::Replace,
        Self::ToggleFit,
        Self::Fill,
        Self::Remove,
    ];
    /// Shared menu and search label.
    pub fn label(self) -> &'static str {
        match self {
            Self::EditInsert => "Edit insert    F2",
            Self::Replace => "Replace image",
            Self::ToggleFit => "Toggle Fit / Fill",
            Self::Fill => "Fill colour",
            Self::Remove => "Remove object",
        }
    }
}

/// The editable content of an object.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    /// Artwork with a solid fill.
    Shape,
    /// A placed image.
    Picture,
    /// An editable technical insert with a generated preview.
    Insert,
}
impl ObjectKind {
    /// Check a command again at dispatch.
    ///
    /// # Errors
    /// Returns the reason this object or its library link prevents the action.
    pub fn check(self, linked: bool, action: ObjectAction) -> Result<(), &'static str> {
        use ObjectAction::{EditInsert, Fill, Remove, Replace, ToggleFit};
        match action {
            EditInsert if self != Self::Insert => Err("Select a technical insert"),
            ToggleFit if self != Self::Picture => Err("Select a picture"),
            Replace if self == Self::Insert => Err("Use Edit for a technical insert"),
            Replace if self == Self::Shape && linked => Err("Detach this shape first"),
            Fill if self != Self::Shape => Err("Select a shape"),
            Remove if linked => Err("Detach in Assets / Library first"),
            EditInsert | Replace | ToggleFit | Fill | Remove => Ok(()),
        }
    }
    /// Commands available for this kind of artwork in menu order.
    pub fn actions(self, linked: bool) -> impl Iterator<Item = ObjectAction> {
        ObjectAction::ALL
            .into_iter()
            .filter(move |&a| self.check(linked, a).is_ok())
    }
}

/// Normalize single-line field text and bound its length in Unicode characters.
/// Used by library names and image metadata, including imported values.
pub fn field_text(value: &str, limit: usize) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(limit)
        .collect()
}

pub mod panel;
pub use panel::PanelRows;

pub mod code;
pub mod pages;
pub mod pagination;
