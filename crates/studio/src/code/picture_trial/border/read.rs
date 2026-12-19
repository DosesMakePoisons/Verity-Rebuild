//! Reserve all named objects before resolving the repeat. Field spelling,
//! completion hints and diagnostic locations stay in the trial grammar.
//! Used by: the page border block and the inspector.
use super::super::{geometry::lost, read::length};
use super::{Border, Check, DISTANCE, Diagnostic, Length, Request, SOURCE, Side, TRIM};
use crate::code::tokens::Reader;
use std::collections::BTreeSet;
use verity_document::Identity;
use verity_numbers::rounding::Rounded;

/// Properties of a decorative border. Used by: hints and measurement feedback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BorderField {
    /// One referenced placement.
    Repeat,
    /// Space from one mark to the next.
    Gap,
    /// Distance from page trim.
    Inset,
    /// One edge or all four.
    Edge,
    /// Place or omit the four reserved marks.
    Corners,
}

/// One spelling shared by the trial reader and inspector. Used by: field completion.
#[derive(Debug)]
pub struct BorderTerm {
    /// Operation for the inspector.
    pub field: BorderField,
    /// Canonical Docket spelling.
    pub name: &'static str,
    /// Short visible label.
    pub label: &'static str,
    /// One editable example.
    pub example: &'static str,
}

/// Page border vocabulary. Used by: Docket field names and the border inspector.
pub const BORDER_FIELDS: &[BorderTerm] = &[
    BorderTerm {
        field: BorderField::Repeat,
        name: "repeat",
        label: "Repeat artwork",
        example: "repeat: @diamond",
    },
    BorderTerm {
        field: BorderField::Gap,
        name: "gap",
        label: "Gap between marks",
        example: "gap: 5mm",
    },
    BorderTerm {
        field: BorderField::Inset,
        name: "inset",
        label: "Inset from page edge",
        example: "inset: 7mm",
    },
    BorderTerm {
        field: BorderField::Edge,
        name: "edge",
        label: "Repeat along edge",
        example: "edge: top",
    },
    BorderTerm {
        field: BorderField::Corners,
        name: "corners",
        label: "Shared corners",
        example: "corners: repeat",
    },
];

#[derive(Default)]
struct Fields {
    repeat: Option<Identity>,
    gap: Option<Length>,
    inset: Option<Length>,
    edge: Option<Side>,
    corners: Option<bool>,
    losses: Vec<(BorderField, Rounded<Length>)>,
}

impl Request<'_> {
    pub(in super::super) fn read_border(
        &mut self,
        mut input: Reader<'_>,
    ) -> Check<Vec<(BorderField, Rounded<Length>)>> {
        if self.next.page().is_none() && !input.starts_with("border", ":") {
            return Err(input.error(TRIM));
        }
        input.need("border")?;
        if input.eat(":") {
            input.need("none")?;
            self.next.border = None;
            return Ok(Vec::new());
        }
        input.need("{")?;
        let mut fields = Fields::default();
        let mut seen = BTreeSet::new();
        while input.next.text != "}" {
            let field = property(&mut input, &mut seen)?;
            match field {
                BorderField::Repeat => fields.repeat = Some(self.artwork(&mut input)?),
                BorderField::Gap => fields.gap = Some(fields.distance(&mut input, field)?),
                BorderField::Inset => fields.inset = Some(fields.distance(&mut input, field)?),
                BorderField::Edge => fields.edge = read_edge(&mut input)?,
                BorderField::Corners => fields.corners = Some(corners(&mut input)?),
            }
        }
        let repeat = fields.repeat.ok_or_else(|| {
            input.error("Choose artwork with repeat, for example repeat: @diamond.")
        })?;
        self.next.border = Some(Border {
            repeat,
            edge: fields.edge,
            gap: fields.gap.unwrap_or(Length::ZERO),
            inset: fields.inset.unwrap_or(Length::ZERO),
            corners: fields.corners.unwrap_or(true),
        });
        Ok(fields.losses)
    }

    fn artwork(&self, input: &mut Reader<'_>) -> Check<Identity> {
        input.extend_name();
        let id = self
            .next
            .id(input.next.text)
            .ok_or_else(|| input.error(SOURCE))?;
        input.take();
        Ok(id)
    }
}

fn property(input: &mut Reader<'_>, seen: &mut BTreeSet<BorderField>) -> Check<BorderField> {
    input.extend_name();
    let term = BORDER_FIELDS
        .iter()
        .find(|term| term.name == input.next.text)
        .ok_or_else(|| input.error("Choose repeat, gap, inset, edge or corners."))?;
    if !seen.insert(term.field) {
        return Err(input.error(format!("Enter {} just once in this border.", term.name)));
    }
    input.take();
    input.need(":")?;
    Ok(term.field)
}

impl Fields {
    fn distance(&mut self, input: &mut Reader<'_>, field: BorderField) -> Check<Length> {
        let start = input.next.span.start;
        let negative = input.next.text == "-";
        let reading = length(input)?;
        if reading.result() < Length::ZERO || (negative && lost(reading)) {
            return Err(Diagnostic::at(input.source, start..input.end, DISTANCE));
        }
        if lost(reading) {
            self.losses.push((field, reading));
        }
        Ok(reading.result())
    }
}

fn read_edge(input: &mut Reader<'_>) -> Check<Option<Side>> {
    if input.eat("all") {
        return Ok(None);
    }
    super::super::edges::side(input).map(|(side, _)| Some(side))
}

fn corners(input: &mut Reader<'_>) -> Check<bool> {
    if input.eat("repeat") {
        return Ok(true);
    }
    if input.eat("clear") {
        return Ok(false);
    }
    Err(input.error("Choose repeat or clear for the four corners."))
}
