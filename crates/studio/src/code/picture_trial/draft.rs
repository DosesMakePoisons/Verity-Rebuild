//! Give each placement a stable draft identity. The @ is a reference hint.
//! Used by: picture selection, page trials and the reference list.
use super::{Draft, Field, Picture, Resize, border::BorderField};
use crate::code::tokens::{bare, name};
use std::collections::{BTreeMap, BTreeSet};
use verity_document::{Identity, IdentityCounter};
use verity_numbers::{length::Length, ratio::Ratio, rounding::Rounded};

/// A disposable comparison with the opening draft. Used by: visual and text previews.
#[derive(Debug, PartialEq, Eq)]
pub struct Preview {
    /// Checked result. Dropping it cancels every change.
    pub draft: Draft,
    /// Changed pictures, shapes and compounds, including followers, in identity order.
    pub changed: Vec<Identity>,
    /// Refresh decorative marks if their rule, page, or referenced artwork changed.
    pub border_changed: bool,
    /// Rounding of typed border measurements, independent of any picture.
    pub border_losses: Vec<(BorderField, Rounded<Length>)>,
    /// Redraw the temporary bridge independently of the objects that changed.
    pub bridge_changed: bool,
    /// Nonzero grid loss for a typed bridge width, separate from either source.
    pub bridge_width_loss: Option<Rounded<Length>>,
    /// Former source identities retired by a confirmed connection.
    pub removed: Vec<Identity>,
    /// Pictures whose proportions changed when one dimension was explicitly held.
    /// Used by: the preview's nonblocking proportion warning.
    pub proportions_changed: Vec<Identity>,
    /// Nonzero losses in grid steps with their typed or scale cause.
    pub losses: Vec<(Identity, Field, Rounded<Length>)>,
}

impl Draft {
    /// Start uncropped at the page origin with the given handles, widths and heights.
    /// Used by: Studio's isolated picture trials.
    /// # Errors
    /// Refuse invalid names, duplicates, nonpositive sizes or exhausted identities.
    pub fn new(
        start: IdentityCounter,
        images: &[(&str, Length, Length)],
    ) -> Result<Self, &'static str> {
        let mut draft = Self {
            page: None,
            border: None,
            names: BTreeMap::new(),
            pictures: BTreeMap::new(),
            compounds: BTreeMap::new(),
            pending: None,
            counter: start,
            palette: super::palette::Palette::default(),
        };
        for &(name, width, height) in images {
            draft.insert(name, width, height)?;
        }
        Ok(draft)
    }

    pub(super) fn insert(
        &mut self,
        name: &str,
        width: Length,
        height: Length,
    ) -> Result<Identity, &'static str> {
        if width <= Length::ZERO || height <= Length::ZERO {
            return Err("Start with a positive picture width and height.");
        }
        let zero = Ratio::new(0, 1).map_err(|_| "Cannot start the picture crop.")?;
        let id = self.reserve_name(name)?;
        self.pictures.insert(
            id,
            Picture {
                left: Length::ZERO,
                top: Length::ZERO,
                width,
                height,
                shared_ratio: None,
                resize: Resize::Proportional,
                follows: None,
                link: None,
                color: None,
                color_swatch: None,
                fill: None,
                fill_swatch: None,
                shape: None,
                corner: Length::ZERO,
                divisions: BTreeMap::new(),
                stroke: None,
                stroke_swatch: None,
                stroke_width: crate::code::measure("1pt")?.placement.result(),
                rotation: verity_numbers::angle::Angle::new_by_whole_turns(0),
                horizontal: None,
                vertical: None,
                hidden: (zero, zero),
                locked: BTreeSet::new(),
            },
        );
        Ok(id)
    }

    pub(super) fn reserve_name(&mut self, text: &str) -> Result<Identity, &'static str> {
        let key = format!("@{}", bare(text));
        if !name(text) || self.names.contains_key(&key) {
            return Err("Give each picture or shape a different name like cove.");
        }
        self.counter = self
            .counter
            .reserve(1)
            .map_err(verity_document::Refusal::sentence)?;
        let id = Identity::new(self.counter.value()).ok_or("No more picture identities.")?;
        self.names.insert(key, id);
        Ok(id)
    }

    /// Resolve a handle in this draft. Used by: selection and the picture reader.
    pub fn id(&self, text: &str) -> Option<Identity> {
        if !name(text) {
            return None;
        }
        self.names.get(&format!("@{}", bare(text))).copied()
    }
}
