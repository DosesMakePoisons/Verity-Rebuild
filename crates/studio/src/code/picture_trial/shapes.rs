//! A named shape starts with a visible outline. A change of type keeps its box,
//! styles, locks and identity. The draft holds geometry, the host draws it.
//! Used by: shape buttons and the D14 property reader.
use super::{
    Check, Diagnostic, Draft, Edit, Field, Fields, Picture, Preview, Request, Resize, Term,
    appearance,
};
use crate::code::{
    measure,
    tokens::{Reader, name},
};
use std::{borrow::Cow, collections::BTreeSet};
use verity_document::Identity;
use verity_numbers::length::Length;

/// Outline choices for a named shape. Used by: creation, type changes and inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    /// A box with optional rounded corners.
    Rectangle,
    /// A box with equal sides.
    Square,
    /// A round outline with equal dimensions.
    Circle,
    /// An oval, also spelled ellipse.
    Ellipse,
}

/// Extra properties of shapes. Used by: the trial reader and inspector examples.
pub const SHAPE_FIELDS: &[Term] = &[
    Term {
        field: Field::Type,
        name: "type",
        label: "Shape type",
        search: &["outline shape"],
        help: "Keep the same box. Unequal sides turn a square into a rectangle and a circle into an oval.",
        example: "type: oval",
    },
    Term {
        field: Field::Radius,
        name: "radius",
        label: "Circle radius",
        search: &["circle size"],
        help: "Set both dimensions to twice this distance. Use width and height for an oval.",
        example: "radius: 15mm",
    },
    Term {
        field: Field::Corner,
        name: "corner",
        label: "Corner radius",
        search: &["round corners"],
        help: "Round the corners of a rectangle or square. Enter 0mm for sharp corners.",
        example: "corner: 3mm",
    },
];

impl ShapeKind {
    /// Name of the resolved outline. Used by: the inspector and reference list.
    pub fn name(self) -> &'static str {
        match self {
            Self::Rectangle => "rectangle",
            Self::Square => "square",
            Self::Circle => "circle",
            Self::Ellipse => "oval",
        }
    }

    pub(super) fn read(input: &mut Reader<'_>) -> Check<Self> {
        let kind = match input.next.text {
            "rectangle" => Self::Rectangle,
            "square" => Self::Square,
            "circle" => Self::Circle,
            "ellipse" | "oval" => Self::Ellipse,
            _ => return Err(input.error("Choose rectangle, square, circle, oval or ellipse.")),
        };
        input.take();
        Ok(kind)
    }

    fn round(self) -> bool {
        matches!(self, Self::Circle | Self::Ellipse)
    }
}

impl Draft {
    fn insert_shape(&mut self, text: &str, kind: ShapeKind) -> Result<Identity, &'static str> {
        let height = measure("20mm")?.placement.result();
        let width = match kind {
            ShapeKind::Rectangle | ShapeKind::Ellipse => measure("30mm")?.placement.result(),
            ShapeKind::Square | ShapeKind::Circle => height,
        };
        let id = self.insert(text, width, height)?;
        let item = self
            .pictures
            .get_mut(&id)
            .ok_or("Choose a shape in this draft.")?;
        item.shape = Some(kind);
        item.stroke = Some(appearance::srgb([0; 3]));
        Ok(id)
    }

    /// Add a named shape with optional starting properties. Used by: visual shape tools.
    /// # Errors
    /// Reject duplicate names, invalid dimensions and conflicts without reserving an identity.
    pub fn create_shape(&self, text: &str, kind: ShapeKind, edits: &[Edit]) -> Check<Preview> {
        let mut seed = self.clone();
        let id = seed
            .insert_shape(text, kind)
            .map_err(|why| Diagnostic::at("", 0..0, why))?;
        let mut request = Request::seeded(self, &seed, "");
        for &edit in edits {
            request.add(id, edit, 0..0)?;
        }
        request.finish()
    }

    // Reserve names first so a gap can refer to a later block. Each reader remembers
    // its place in the original source, including comments and multibyte characters.
    pub(super) fn blocks(&self, source: &str) -> Check<Preview> {
        let mut input = Reader::new(source);
        if source.len() > 65_536 || input.next.text.is_empty() {
            return Err(input.error("Enter a short group of pictures, shapes or swatches."));
        }
        let mut seed = Cow::Borrowed(self);
        if input.next.text == "color" {
            seed.to_mut().definitions(&mut input)?;
        }
        let mut blocks = Vec::new();
        let border = collect(self, &mut input, &mut seed, &mut blocks)?;
        let mut request = Request::seeded(self, &seed, source);
        for (id, mut body) in blocks {
            request.properties(&mut body, id)?;
            body.need("}")?;
        }
        let losses = border.map(|body| request.read_border(body)).transpose()?;
        let mut result = request.finish()?;
        result.border_losses = losses.unwrap_or_default();
        Ok(result)
    }

    fn header(
        &self,
        input: &mut Reader<'_>,
        draft: &mut Cow<'_, Draft>,
        selected: &mut BTreeSet<Identity>,
    ) -> Check<(Identity, bool)> {
        let kind = if input.eat("image") {
            None
        } else {
            Some(ShapeKind::read(input)?)
        };
        input.extend_name();
        if input.next.span.start == input.end || !name(input.next.text) {
            return Err(input.error("Add a name after a space, for example rectangle box { }."));
        }
        let text = input.next.text;
        let id = match kind {
            Some(kind) => draft
                .to_mut()
                .insert_shape(text, kind)
                .map_err(|why| input.error(why))?,
            None => self
                .id(text)
                .ok_or_else(|| input.error(format!("I can’t find {text} in this draft.")))?,
        };
        if !selected.insert(id) {
            return Err(input.error("Put each object's properties in one block."));
        }
        input.take();
        input.need("{")?;
        Ok((id, kind.is_some()))
    }
}

fn collect<'a>(
    draft: &Draft,
    input: &mut Reader<'a>,
    seed: &mut Cow<'_, Draft>,
    blocks: &mut Vec<(Identity, Reader<'a>)>,
) -> Check<Option<Reader<'a>>> {
    let mut border = None;
    let mut selected = BTreeSet::new();
    while !input.next.text.is_empty() {
        if input.next.text == "border" {
            border = Some(border_block(input, border.is_some())?);
            continue;
        }
        let (id, new) = draft.header(input, seed, &mut selected)?;
        blocks.extend(read_body(input, new)?.map(|body| (id, body)));
    }
    Ok(border)
}

fn border_block<'a>(input: &mut Reader<'a>, already: bool) -> Check<Reader<'a>> {
    if already {
        return Err(input.error("Use one border per page."));
    }
    let block = input.clone();
    input.take();
    if input.eat(":") {
        input.need("none")?;
    } else {
        input.need("{")?;
        read_body(input, false)?;
    }
    Ok(block)
}

fn read_body<'a>(input: &mut Reader<'a>, new: bool) -> Check<Option<Reader<'a>>> {
    if new && input.eat("}") {
        return Ok(None);
    }
    let body = input.clone();
    while !matches!(input.next.text, "" | "{" | "}") {
        input.take();
    }
    input.need("}")?;
    Ok(Some(body))
}

type Failure = (Field, &'static str);

impl Picture {
    pub(super) fn shape_field_active(&self, field: Field) -> bool {
        self.shape.is_some_and(|kind| {
            field == Field::Type
                || field == Field::Radius && kind == ShapeKind::Circle
                || field == Field::Corner && !kind.round()
        })
    }

    pub(super) fn set_radius(&mut self, radius: Length) -> Result<(), Failure> {
        if !self.shape.is_some_and(ShapeKind::round) {
            return Err((
                Field::Radius,
                "Choose a circle or oval before setting a radius.",
            ));
        }
        if radius <= Length::ZERO {
            return Err((Field::Radius, "Choose a positive circle radius."));
        }
        let diameter = radius
            .plus(radius)
            .map_err(|_| (Field::Radius, "This circle is too large."))?;
        self.width = diameter;
        self.height = diameter;
        self.shape = Some(ShapeKind::Circle);
        Ok(())
    }

    pub(super) fn check_shape_fields(&self, before: &Self, fields: &Fields) -> Result<(), Failure> {
        if fields.contains_key(&Field::Radius)
            && (fields.contains_key(&Field::Height) || fields.contains_key(&Field::Width))
        {
            return Err((
                Field::Radius,
                "Use a radius or width and height for this shape. Choose one.",
            ));
        }
        if fields.contains_key(&Field::Radius)
            && self.resize == Resize::Proportional
            && before.width != before.height
            && before.locked.contains(&Field::Resize)
        {
            return Err((
                Field::Radius,
                "The proportions are locked. Unlock resize before making this oval a circle.",
            ));
        }
        if fields.contains_key(&Field::Corner) && !self.shape_field_active(Field::Corner) {
            return Err((
                Field::Corner,
                "Choose a rectangle or square to round the corners.",
            ));
        }
        if self.corner < Length::ZERO {
            return Err((Field::Corner, "Use a corner radius of zero or more."));
        }
        if self.stroke_width <= Length::ZERO {
            return Err((
                Field::StrokeWidth,
                "Use a positive stroke width. To hide it, choose stroke: none.",
            ));
        }
        if self.shape.is_some() && !matches!(self.resize, Resize::Proportional | Resize::Stretch) {
            return Err((
                Field::Resize,
                "Crop works on pictures. Choose proportional or stretch for a shape.",
            ));
        }
        Ok(())
    }

    fn check_corner(&self) -> Result<(), Failure> {
        let limit = self.width.min(self.height);
        if self
            .corner
            .plus(self.corner)
            .is_ok_and(|diameter| diameter <= limit)
        {
            return Ok(());
        }
        Err((
            Field::Corner,
            "The corner radius must fit twice across the shorter side.",
        ))
    }

    // Check after shared dimensions settle. An outline must describe the final box.
    pub(super) fn fit_outline(&mut self) -> Result<(), Failure> {
        if self.width != self.height {
            self.shape = match self.shape {
                Some(ShapeKind::Circle) => Some(ShapeKind::Ellipse),
                Some(ShapeKind::Square) => Some(ShapeKind::Rectangle),
                None | Some(ShapeKind::Rectangle | ShapeKind::Ellipse) => self.shape,
            };
        }
        if self.shape_field_active(Field::Corner) {
            self.check_corner()?;
        }
        Ok(())
    }
}
