//! Standalone alignment uses the page trim. Edges constrain one axis and
//! corners constrain both in the same request. No asset pixels are discarded.
//! Used by: the trial property reader and the page anchor resolver.
use super::{Align, Axis, Check, Edge, Edit, PageAnchor, Property, Request, geometry::SCALE};
use crate::code::{Diagnostic, tokens::Reader};
use verity_document::Identity;
use verity_numbers::{
    length::Length, ratio::Ratio, refusal::Refusal, rounding::Rounded, unrounded::UnroundedLength,
};

impl Edge {
    pub(super) fn place(
        self,
        span: Length,
        size: Length,
        point: Align,
    ) -> Result<Rounded<Length>, Refusal> {
        let origin = match self {
            Self::Start => Length::ZERO,
            Self::End => span,
        };
        let extent = UnroundedLength::new(size.negate());
        let offset = match point {
            Align::Start => UnroundedLength::new(Length::ZERO),
            Align::Center => extent.scale(Ratio::new(1, 2)?)?,
            Align::End => extent,
        };
        offset.round(origin, SCALE)
    }
}

#[derive(Clone, Copy)]
struct Side {
    axis: Axis,
    edge: Edge,
}

impl Side {
    fn read(input: &mut Reader<'_>) -> Check<Self> {
        let (axis, edge) = match input.next.text {
            "left" => (Axis::Horizontal, Edge::Start),
            "right" => (Axis::Horizontal, Edge::End),
            "top" => (Axis::Vertical, Edge::Start),
            "bottom" => (Axis::Vertical, Edge::End),
            _ => return Err(input.error("Choose left, right, top or bottom. For a corner, name both sides, such as top right.")),
        };
        input.take();
        Ok(Self { axis, edge })
    }

    fn anchor(self, contact: Contact) -> Property {
        let point = match (contact, self.edge) {
            (Contact::Middle, _) => Align::Center,
            (Contact::Matching, Edge::Start) => Align::Start,
            (Contact::Matching, Edge::End) => Align::End,
        };
        Property::Anchor(self.axis, PageAnchor::Edge(self.edge, point))
    }
}

#[derive(Clone, Copy)]
enum Contact {
    Matching,
    Middle,
}

fn sides(input: &mut Reader<'_>) -> Check<(Side, Option<Side>)> {
    let corner = input.eat("corner");
    let edge = !corner && input.eat("edge");
    let first = Side::read(input)?;
    let another = matches!(input.next.text, "left" | "right" | "top" | "bottom")
        && !input.starts_with(input.next.text, ":");
    if !corner && !input.eat("-") && !another {
        if !edge {
            input.eat("edge");
        }
        return Ok((first, None));
    }
    if edge {
        return Err(input.error("Choose one side for an edge, or name a corner."));
    }
    if corner {
        input.eat("-");
    }
    let span = input.next.span.clone();
    let second = Side::read(input)?;
    if first.axis == second.axis {
        return Err(Diagnostic::at(
            input.source,
            span,
            "A corner needs one horizontal and one vertical side.",
        ));
    }
    if !corner {
        input.eat("corner");
    }
    Ok((first, Some(second)))
}

impl Request<'_> {
    pub(super) fn alignment(&mut self, input: &mut Reader<'_>, id: Identity) -> Check<()> {
        input.need(":")?;
        let start = input.next.span.start;
        let contact = if input.eat("middle") {
            input.need("to")?;
            Contact::Middle
        } else {
            Contact::Matching
        };
        let (first, second) = sides(input)?;
        let span = start..input.end;
        let edit = if input.eat("locked") {
            Edit::SetLocked
        } else {
            Edit::Set
        };
        self.add(id, edit(first.anchor(contact)), span.clone())?;
        if let Some(side) = second {
            self.add(id, edit(side.anchor(contact)), span)?;
        }
        Ok(())
    }
}
