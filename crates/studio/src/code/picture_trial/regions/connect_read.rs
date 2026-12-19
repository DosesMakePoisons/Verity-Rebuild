//! One bridge command per request. The two selections are names in this draft.
//! Used by: the private Connect, Confirm and Cancel wording trial.
use super::{Check, Connection, Draft, PartSelection, Preview, ShapePart};
use crate::code::{
    Diagnostic,
    picture_trial::{
        Side,
        edges::{joined_pick, positive, side},
        geometry::lost,
        read::length,
    },
    tokens::Reader,
};
use std::ops::Range;
use verity_numbers::{length::Length, rounding::Rounded};

impl Draft {
    /// Try `connect: a.right line & b.left line`, `confirm: panel` or `cancel`.
    /// Used by: Docket bridge previews and visual comparison tests.
    /// # Errors
    /// Report unavailable parts, conflicting edits and invalid text at their source.
    pub fn preview_connect(&self, source: &str) -> Check<Preview> {
        let mut input = Reader::new(source);
        if source.len() > 65_536 {
            return Err(input.error("Use a shorter connection command."));
        }
        let start = input.next.span.clone();
        match input.next.text.to_ascii_lowercase().as_str() {
            "connect" => {
                input.take();
                input.need(":")?;
                self.read_connection(&mut input)
            }
            "confirm" => self.read_confirm(&mut input),
            "cancel" => {
                input.take();
                finish(&input)?;
                self.cancel_connection()
                    .map_err(|e| Diagnostic::at(source, start, e.reason))
            }
            _ => Err(input.error("Choose connect, confirm or cancel.")),
        }
    }

    fn read_confirm(&self, input: &mut Reader<'_>) -> Check<Preview> {
        let command = input.take();
        let result = input.eat(":").then(|| {
            input.extend_name();
            input.take()
        });
        let span = result
            .as_ref()
            .map_or(command.span, |name| name.span.clone());
        finish(input)?;
        self.confirm_connection(result.map(|name| name.text))
            .map_err(|e| Diagnostic::at(input.source, span, e.reason))
    }

    fn read_connection(&self, input: &mut Reader<'_>) -> Check<Preview> {
        let (first, first_span) = self.pick(input)?;
        input.need("&")?;
        let (second, second_span) = self.pick(input)?;
        let width = width(input)?;
        finish(input)?;
        let selection = Connection {
            first,
            second,
            width: width.map(Rounded::result),
        };
        let mut preview = match self.try_bridge(selection) {
            Ok(preview) => preview,
            Err((pick, why)) if pick == second => {
                return Err(Diagnostic::at(input.source, second_span, why));
            }
            Err((_, why)) => return Err(Diagnostic::at(input.source, first_span, why)),
        };
        preview.bridge_width_loss = width.filter(|v| lost(*v));
        Ok(preview)
    }

    fn pick(&self, input: &mut Reader<'_>) -> Check<(PartSelection, Range<usize>)> {
        input.extend_name();
        let object = self
            .id(input.next.text)
            .ok_or_else(|| input.error("Choose a named shape in this draft."))?;
        input.take();
        input.need(".")?;
        let start = input.next.span.start;
        let part = if let Some(path) = self.joined_outline(object)
            && input.next.text != "face"
        {
            match joined_pick(path, input)? {
                (n, true) => ShapePart::JoinedVertex(n),
                (n, false) => ShapePart::JoinedEdge(n),
            }
        } else {
            part(input)?
        };
        Ok((PartSelection { object, part }, start..input.end))
    }
}

fn width(input: &mut Reader<'_>) -> Check<Option<Rounded<Length>>> {
    if !input.eat("width") {
        return Ok(None);
    }
    input.need(":")?;
    let beginning = input.next.span.start;
    let value = length(input)?;
    if value.result() <= Length::ZERO {
        return Err(Diagnostic::at(
            input.source,
            beginning..input.end,
            "Choose a positive bridge width.",
        ));
    }
    Ok(Some(value))
}

fn part(input: &mut Reader<'_>) -> Check<ShapePart> {
    if input.eat("face") {
        return Ok(ShapePart::Face);
    }
    if input.eat("vertex") {
        return Ok(ShapePart::Corner(positive(input)?));
    }
    let (edge, _) = side(input)?;
    match (edge, input.next.text) {
        (Side::Top, "left") => Ok(corner(input, 1)),
        (Side::Top, "right") => Ok(corner(input, 2)),
        (Side::Bottom, "right") => Ok(corner(input, 3)),
        (Side::Bottom, "left") => Ok(corner(input, 4)),
        (_, "vertex") => {
            input.take();
            Ok(ShapePart::Vertex(edge, positive(input)?))
        }
        (_, "segment") => {
            input.take();
            Ok(ShapePart::Segment(edge, positive(input)?))
        }
        _ => {
            input.eat("line");
            Ok(ShapePart::Line(edge))
        }
    }
}

fn corner(input: &mut Reader<'_>, number: u16) -> ShapePart {
    input.take();
    ShapePart::Corner(number)
}

fn finish(input: &Reader<'_>) -> Check<()> {
    if input.next.text.is_empty() {
        return Ok(());
    }
    Err(input.error("Use one connection command at a time."))
}
