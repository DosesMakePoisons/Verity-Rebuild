//! Trial entry points for selected fields and named picture blocks.
//! Used by: private Docket previews. No fallback to another dialect.
use super::{
    Align, Axis, Check, Diagnostic, Edit, FIELDS, Field, Gap, PageAnchor, Paint, Property, Request,
    Resize, SHAPE_FIELDS, ShapeKind, Third, geometry,
};
use crate::code::{PhysicalUnit, measure, tokens::Reader, units};
use verity_document::Identity;
use verity_numbers::{
    length::Length, measure::UNITS_PER_MILLIMETRE, ratio::Ratio, rounding::Rounded,
};

impl Request<'_> {
    pub(super) fn read_selection(&mut self, id: Identity) -> Check<()> {
        let mut input = Reader::new(self.source);
        if self.source.len() > 65_536 {
            return Err(input.error("Select a smaller group of picture properties."));
        }
        self.properties(&mut input, id)?;
        if !input.next.text.is_empty() {
            return Err(input.error("Remove the extra text after the properties."));
        }
        Ok(())
    }

    fn picture_name(&self, input: &mut Reader<'_>) -> Check<Identity> {
        input.extend_name();
        if input.end == input.next.span.start || !crate::code::tokens::name(input.next.text) {
            return Err(input.error("Give the picture a name like @cove after a space."));
        }
        let name = input.next.text;
        let id = self.base.id(name).ok_or_else(|| {
            input.error(format!(
                "I can’t find {name}. Choose a picture in this draft."
            ))
        })?;
        input.take();
        Ok(id)
    }

    pub(super) fn properties(&mut self, input: &mut Reader<'_>, id: Identity) -> Check<()> {
        self.property(input, id)?;
        while !matches!(input.next.text, "" | "}") {
            self.property(input, id)?;
        }
        Ok(())
    }

    fn copy_paint(&mut self, input: &mut Reader<'_>, id: Identity) -> Check<()> {
        let start = input.next.span.start;
        let source = self
            .base
            .id(input.next.text)
            .ok_or_else(|| input.error("Choose a picture in this draft to match."))?;
        input.take();
        input.need(".")?;
        let paint = match input.next.text {
            "color" => Paint::Color,
            "fill" => Paint::Fill,
            "stroke" => Paint::Stroke,
            _ => return Err(input.error("Choose color, fill or stroke to match.")),
        };
        input.take();
        let span = start..input.end;
        input.need(":")?;
        input.need("match")?;
        self.add(id, Edit::Match(paint, source), span)
    }

    fn property(&mut self, input: &mut Reader<'_>, id: Identity) -> Check<()> {
        input.extend_name();
        if input.starts_with(input.next.text, ".") {
            return self.copy_paint(input, id);
        }
        if input.eat("align") {
            return self.alignment(input, id);
        }
        let name = input.next.text;
        let canonical = match name {
            "left" => "x",
            "top" => "y",
            other => other,
        };
        let term = FIELDS
            .iter()
            .chain(SHAPE_FIELDS)
            .find(|term| term.name == canonical)
            .ok_or_else(|| unknown_field(input))?;
        input.take();
        if input.next.text == "&" {
            return self.group(input, id, name);
        }
        input.need(":")?;
        let start = input.next.span.start;
        let value = self.value(input, id, (name, term.field))?;
        let span = start..input.end;
        let edit = if input.eat("locked") {
            Edit::SetLocked(value)
        } else {
            Edit::Set(value)
        };
        self.add(id, edit, span)
    }

    fn value(
        &mut self,
        input: &mut Reader<'_>,
        id: Identity,
        (name, field): (&str, Field),
    ) -> Check<Property> {
        Ok(match field {
            Field::Type => Property::Type(ShapeKind::read(input)?),
            Field::Corner => Property::Corner(self.distance(input, id, field)?),
            Field::Radius => Property::Radius(self.distance(input, id, field)?),
            Field::Stroke => self.next.paint(input, Paint::Stroke)?,
            Field::StrokeWidth => Property::StrokeWidth(self.distance(input, id, field)?),
            Field::Color => self.next.paint(input, Paint::Color)?,
            Field::Fill => self.next.paint(input, Paint::Fill)?,
            Field::Rotate => super::appearance::rotation(input)?,
            Field::Resize => Property::Resize(resize(input)?),
            Field::Left if name == "x" && is_third(input) => placement(input, Axis::Horizontal)?,
            Field::Top if name == "y" && is_third(input) => placement(input, Axis::Vertical)?,
            Field::Horizontal => placement(input, Axis::Horizontal)?,
            Field::Vertical => placement(input, Axis::Vertical)?,
            Field::Right => Property::Anchor(
                Axis::Horizontal,
                PageAnchor::Inset(self.distance(input, id, field)?),
            ),
            Field::Bottom => Property::Anchor(
                Axis::Vertical,
                PageAnchor::Inset(self.distance(input, id, field)?),
            ),
            Field::Left => {
                let distance = self.distance(input, id, Field::Left)?;
                self.left(input, distance)?
            }
            Field::Top => Property::Top(self.distance(input, id, Field::Top)?),
            Field::Width => Property::Width(self.distance(input, id, Field::Width)?),
            Field::Height => Property::Height(self.distance(input, id, Field::Height)?),
        })
    }

    pub(super) fn distance(
        &mut self,
        input: &mut Reader<'_>,
        id: Identity,
        field: Field,
    ) -> Check<Length> {
        let start = input.next.span.start;
        let placed = length(input)?;
        // A small negative number can land on zero. Check its sign before accepting it.
        let gap = field == Field::Left && input.starts_with("right", "of");
        if (gap || field == Field::Corner)
            && placed.result() == Length::ZERO
            && matches!(placed.lost(), verity_numbers::rounding::Loss::Exact(loss) if loss.top() > 0)
        {
            let why = "Use a length of zero or more here.";
            return Err(Diagnostic::at(self.source, start..input.end, why));
        }
        if geometry::lost(placed) {
            self.losses.push((id, field, placed));
        }
        Ok(placed.result())
    }

    fn left(&self, input: &mut Reader<'_>, distance: Length) -> Check<Property> {
        // A following ‘right:’ begins another property. Only ‘right of’ names a gap.
        if !input.starts_with("right", "of") {
            return Ok(Property::Left(distance));
        }
        input.take();
        input.take();
        Ok(Property::RightOf(Gap {
            after: self.picture_name(input)?,
            distance,
        }))
    }
}

fn unknown_field(input: &Reader<'_>) -> Diagnostic {
    let start = input.next.span.start;
    if input
        .source
        .get(start..)
        .is_some_and(|rest| rest.trim_end() == "3/3rd")
    {
        return Diagnostic::at(
            input.source,
            start..input.source.trim_end().len(),
            "Choose the last column or row. Try ‘horizontal: right third of page’ or ‘vertical: bottom third of page’.",
        );
    }
    let names = FIELDS
        .iter()
        .chain(SHAPE_FIELDS)
        .map(|term| term.name)
        .collect::<Vec<_>>()
        .join(", ");
    input.error(format!(
        "Choose a picture or shape property from {names}, align."
    ))
}

pub(super) fn length(input: &mut Reader<'_>) -> Check<Rounded<Length>> {
    let start = input.next.span.start;
    let negative = input.eat("-");
    let fraction = input.eat(".");
    if !input.next.text.starts_with(|ch: char| ch.is_ascii_digit())
        || (fraction && input.next.span.start != input.end)
    {
        return Err(input.error("Enter a length such as 25 mm."));
    }
    let digits = input.take().text;
    let unit = match input.next.text {
        "\"" => "in",
        "m" => "m",
        name if PhysicalUnit::parse(name).is_some() => name,
        _ => return Err(input.error("Use mm, cm, m, in or pt after the number.")),
    };
    input.take();
    let sign = if negative { "-" } else { "" };
    let prefix = if fraction { "0." } else { "" };
    let number = format!("{sign}{prefix}{digits}");
    let result = if unit == "m" {
        metres(&number)
    } else {
        measure(&format!("{number}{unit}")).map(|reading| reading.placement)
    };
    result.map_err(|reason| Diagnostic::at(input.source, start..input.end, reason))
}

// Metres belong to this trial only. Keep one typed rounding even below a grid step.
fn metres(number: &str) -> Result<Rounded<Length>, &'static str> {
    let value = units::decimal(number, true)?;
    Ratio::new(1_000, 1)
        .and_then(|factor| UNITS_PER_MILLIMETRE.multiply(factor))
        .and_then(|steps| value.to_length(steps, units::NEAREST))
        .map_err(|_| "Length exceeds decimal precision or grid range")
}

fn resize(input: &mut Reader<'_>) -> Check<Resize> {
    if input.eat("proportional") {
        return Ok(Resize::Proportional);
    }
    if input.eat("stretch") {
        return Ok(Resize::Stretch);
    }
    if !input.eat("crop") {
        return Err(input.error("Choose proportional, stretch or crop."));
    }
    if input.eat("left") {
        return Ok(Resize::CropLeft);
    }
    if input.eat("right") {
        return Ok(Resize::CropRight);
    }
    if input.eat("both") {
        input.need("sides")?;
        return Ok(Resize::CropBoth);
    }
    Err(input.error("Choose crop left, crop right or crop both sides."))
}

fn is_third(input: &Reader<'_>) -> bool {
    matches!(
        input.next.text,
        "left" | "middle" | "right" | "top" | "bottom"
    ) || input.starts_with(input.next.text, "/")
}

fn placement(input: &mut Reader<'_>, axis: Axis) -> Check<Property> {
    let (area, align) = third(input, axis)?;
    Ok(Property::Anchor(axis, PageAnchor::Third(area, align)))
}

pub(super) fn third(input: &mut Reader<'_>, axis: Axis) -> Check<(Third, Align)> {
    let area = match (axis, input.next.text) {
        (_, "1") | (Axis::Horizontal, "left") | (Axis::Vertical, "top") => Third::First,
        (_, "2" | "middle") => Third::Middle,
        (_, "3") | (Axis::Horizontal, "right") | (Axis::Vertical, "bottom") => Third::Last,
        (Axis::Horizontal, _) => {
            return Err(input.error("Choose the left, middle or right third of the page."));
        }
        (Axis::Vertical, _) => {
            return Err(input.error("Choose the top, middle or bottom third of the page."));
        }
    };
    let part = input.take();
    if matches!(part.text, "1" | "2" | "3") {
        input.need("/")?;
        input.need("3")?;
        input.need("rd")?;
    } else {
        input.need("third")?;
    }
    input.need("of")?;
    input.need("page")?;
    if !input.eat("align") {
        return Ok((area, Align::Center));
    }
    input.eat(":");
    let align = if input.next.text == "middle" {
        input.take();
        input.need("to")?;
        input.need("middle")?;
        Align::Center
    } else {
        let choice = match (axis, input.next.text) {
            (_, "start") | (Axis::Horizontal, "left") | (Axis::Vertical, "top") => Align::Start,
            (_, "center") => Align::Center,
            (_, "end") | (Axis::Horizontal, "right") | (Axis::Vertical, "bottom") => Align::End,
            _ => return Err(input.error("Choose start, center or end within the third.")),
        };
        let word = input.take().text;
        if matches!(word, "left" | "right" | "top" | "bottom") {
            input.eat("seam");
        }
        choice
    };
    Ok((area, align))
}
