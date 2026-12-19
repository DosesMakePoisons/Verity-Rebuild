//! Author colors live in the draft. Standard colors are literals and never shadowed.
//! Used by: the trial reader, swatch picker and appearance previews.
use super::{
    Check, Diagnostic, Draft, Field, Picture, Preview, Property, Request,
    appearance::{hex, srgb},
    missing,
};
use crate::code::tokens::{Reader, bare, name};
use std::collections::{BTreeMap, BTreeSet};
use verity_document::{
    Identity,
    publication::{ColorSpec, RgbSpace},
};

/// Editable paint targets. Used by: swatch choices and one-time matching.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paint {
    /// The picture's own color.
    Color,
    /// The frame's interior.
    Fill,
    /// The outline of a shape or picture frame.
    Stroke,
}

impl Paint {
    pub(super) fn field(self) -> Field {
        match self {
            Self::Color => Field::Color,
            Self::Fill => Field::Fill,
            Self::Stroke => Field::Stroke,
        }
    }

    pub(super) fn literal(self, rgb: [u8; 3]) -> Property {
        match self {
            Self::Color => Property::Color(rgb),
            Self::Fill => Property::Fill(rgb),
            Self::Stroke => Property::Stroke(rgb),
        }
    }

    fn swatch(self, picture: &Picture) -> Option<Identity> {
        match self {
            Self::Color => picture.color_swatch,
            Self::Fill => picture.fill_swatch,
            Self::Stroke => picture.stroke_swatch,
        }
    }

    // A lock protects the reference. Editing the swatch can still change the paint.
    pub(super) fn check_lock(self, before: &Picture, after: &Picture) -> Result<(), String> {
        let key = self.swatch(before);
        if key == self.swatch(after) && (key.is_some() || self.value(before) == self.value(after)) {
            return Ok(());
        }
        Err(match self {
            Self::Color => "The picture color is locked.",
            Self::Fill => "The frame fill is locked.",
            Self::Stroke => "The stroke is locked.",
        }
        .into())
    }

    fn value(self, picture: &Picture) -> Option<&ColorSpec> {
        match self {
            Self::Color => picture.color.as_ref(),
            Self::Fill => picture.fill.as_ref(),
            Self::Stroke => picture.stroke.as_ref(),
        }
    }
}

impl Picture {
    pub(super) fn set_color(&mut self, target: Paint, rgb: Option<[u8; 3]>) {
        let (swatch, value) = match target {
            Paint::Color => (&mut self.color_swatch, &mut self.color),
            Paint::Fill => (&mut self.fill_swatch, &mut self.fill),
            Paint::Stroke => (&mut self.stroke_swatch, &mut self.stroke),
        };
        *swatch = None;
        *value = rgb.map(srgb);
    }
}

/// One reusable sRGB color. Used by: draft swatches, references and completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Swatch {
    /// Stable while the RGB value changes.
    pub id: Identity,
    /// The name without the optional @.
    pub name: String,
    /// Red, green and blue bytes.
    pub rgb: [u8; 3],
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Palette {
    names: BTreeMap<String, Identity>,
    colors: BTreeMap<Identity, Swatch>,
}

impl Draft {
    /// Find a user swatch by either spelling. Used by: the trial picker.
    pub fn swatch(&self, text: &str) -> Option<&Swatch> {
        if !name(text) {
            return None;
        }
        let id = self.palette.names.get(bare(text))?;
        self.palette.colors.get(id)
    }

    /// List authored swatches in creation order. Used by: the @ reference menu.
    pub fn swatches(&self) -> impl Iterator<Item = &Swatch> {
        self.palette.colors.values()
    }

    /// Add a named color or change its value without breaking existing references.
    /// Used by: color picker comparisons.
    /// # Errors
    /// Reject invalid names or exhausted draft identities.
    pub fn define_color(&self, text: &str, rgb: [u8; 3]) -> Check<Preview> {
        let mut request = Request::new(self, "");
        request
            .next
            .put_color(text, rgb)
            .map_err(|why| Diagnostic::at("", 0..0, why))?;
        request.finish()
    }

    fn put_color(&mut self, text: &str, rgb: [u8; 3]) -> Result<(), &'static str> {
        if !name(text) {
            return Err("Name the color, for example brand-blue.");
        }
        let key = bare(text);
        let id = if let Some(id) = self.palette.names.get(key) {
            *id
        } else {
            self.counter = self
                .counter
                .reserve(1)
                .map_err(verity_document::Refusal::sentence)?;
            let next = Identity::new(self.counter.value()).ok_or("No more swatch identities.")?;
            self.palette.names.insert(key.to_owned(), next);
            next
        };
        self.palette.colors.insert(
            id,
            Swatch {
                id,
                name: key.to_owned(),
                rgb,
            },
        );
        Ok(())
    }

    pub(super) fn sample(&self, id: Identity, paint: Paint) -> Result<[u8; 3], &'static str> {
        let picture = self
            .picture(id)
            .ok_or("Choose an existing picture to match.")?;
        let Some(ColorSpec::Rgb(RgbSpace::Srgb, channels)) = paint.value(picture) else {
            return Err("Choose a picture with a color set for this field.");
        };
        // The trial expands each byte into two identical bytes for Document.
        let rgb = channels.map(|v| v.to_be_bytes()[0]);
        if srgb(rgb) != ColorSpec::Rgb(RgbSpace::Srgb, *channels) {
            return Err("This color cannot be copied exactly as six digits.");
        }
        Ok(rgb)
    }

    pub(super) fn paint(&self, input: &mut Reader<'_>, paint: Paint) -> Check<Property> {
        input.extend_name();
        if paint == Paint::Fill && input.eat("none") {
            return Ok(Property::NoFill);
        }
        if paint == Paint::Stroke && input.eat("none") {
            return Ok(Property::NoStroke);
        }
        if input.next.text == "#" {
            return Ok(paint.literal(hex(input)?));
        }
        let word = input.next.text;
        let selected = if let Some(rgb) = standard(word) {
            paint.literal(rgb)
        } else if let Some(swatch) = self.swatch(word) {
            Property::Swatch(paint, swatch.id)
        } else if word.starts_with('@') {
            return Err(
                input.error("I can’t find that swatch. Type @ to choose one of your colors.")
            );
        } else {
            return Err(input
                .error("Choose a standard color, a saved swatch or six digits such as #ADD8E6."));
        };
        input.take();
        Ok(selected)
    }
    pub(super) fn definitions(&mut self, input: &mut Reader<'_>) -> Check<()> {
        let mut seen = BTreeSet::new();
        while input.eat("color") {
            let token = declaration(input, &mut seen)?;
            input.need("=")?;
            let rgb = literal(input)?;
            self.put_color(token.text, rgb)
                .map_err(|why| Diagnostic::at(input.source, token.span, why))?;
        }
        Ok(())
    }
}

/// The first shape's appearance carried into one connected outline.
/// Used by: the trial inspector and palette refresh after confirmation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinedStyle {
    /// Interior paint, including an empty fill.
    pub fill: Option<ColorSpec>,
    /// Original fill reference, if present.
    pub fill_swatch: Option<Identity>,
    /// Outline paint, including a hidden stroke.
    pub stroke: Option<ColorSpec>,
    /// Original stroke reference, if present.
    pub stroke_swatch: Option<Identity>,
    /// Thickness of the outer stroke and any cut edges.
    pub stroke_width: verity_numbers::length::Length,
}

impl Draft {
    pub(super) fn join_style(&self, id: Identity) -> Option<JoinedStyle> {
        if let Some(old) = self.compound(id) {
            return old.style.clone();
        }
        let source = self.picture(id)?;
        Some(JoinedStyle {
            fill: source.fill.clone(),
            stroke: source.stroke.clone(),
            fill_swatch: source.fill_swatch,
            stroke_swatch: source.stroke_swatch,
            stroke_width: source.stroke_width,
        })
    }

    pub(super) fn resolve_joined_styles(&mut self) -> Check<()> {
        let palette = &self.palette;
        for style in self
            .compounds
            .values_mut()
            .filter_map(|item| item.style.as_mut())
        {
            palette.refresh(style.fill_swatch, &mut style.fill)?;
            palette.refresh(style.stroke_swatch, &mut style.stroke)?;
        }
        Ok(())
    }
}

impl Palette {
    fn refresh(&self, reference: Option<Identity>, paint: &mut Option<ColorSpec>) -> Check<()> {
        let Some(key) = reference else {
            return Ok(());
        };
        let swatch = self
            .colors
            .get(&key)
            .ok_or_else(|| Diagnostic::at("", 0..0, "Choose a swatch in this draft."))?;
        *paint = Some(srgb(swatch.rgb));
        Ok(())
    }
}

impl Request<'_> {
    pub(super) fn resolve_swatches(&mut self, id: Identity) -> Check<()> {
        let picture = self.next.pictures.get_mut(&id).ok_or_else(missing)?;
        let palette = &self.next.palette;
        palette.refresh(picture.color_swatch, &mut picture.color)?;
        palette.refresh(picture.fill_swatch, &mut picture.fill)?;
        palette.refresh(picture.stroke_swatch, &mut picture.stroke)
    }
}

fn declaration<'a>(
    input: &mut Reader<'a>,
    seen: &mut BTreeSet<String>,
) -> Check<crate::code::tokens::Token<'a>> {
    input.extend_name();
    let token = input.next.text;
    if input.next.span.start == input.end || !name(token) {
        return Err(input.error("Give the color a name after a space."));
    }
    if !seen.insert(bare(token).to_owned()) {
        return Err(input.error("Define this swatch only once."));
    }
    Ok(input.take())
}

fn literal(input: &mut Reader<'_>) -> Check<[u8; 3]> {
    if input.next.text == "#" {
        return hex(input);
    }
    input.extend_name();
    let rgb = standard(input.next.text)
        .ok_or_else(|| input.error("Give the swatch a standard color or a value like #446688."))?;
    input.take();
    Ok(rgb)
}

// Only bare standard names win over an authored name. @ always means a reference.
fn standard(word: &str) -> Option<[u8; 3]> {
    match word.to_ascii_lowercase().as_str() {
        "black" => Some([0, 0, 0]),
        "white" => Some([255, 255, 255]),
        "gray" | "grey" => Some([128, 128, 128]),
        "red" => Some([255, 0, 0]),
        "green" => Some([0, 128, 0]),
        "blue" => Some([0, 0, 255]),
        "navy" => Some([0, 0, 128]),
        "light-blue" => Some([173, 216, 230]),
        "yellow" => Some([255, 255, 0]),
        "orange" => Some([255, 165, 0]),
        "purple" => Some([128, 0, 128]),
        "teal" => Some([0, 128, 128]),
        "cyan" => Some([0, 255, 255]),
        "magenta" => Some([255, 0, 255]),
        _ => None,
    }
}
