//! X and Y placement in a third. The axis identifies the row or column and
//! the size it may fill. Only the placement follows subsequent page changes.
//! Used by: the trial reader and visual Fill third requests.
use super::{Axis, Check, Edit, Field, Property, Request, Sizing, Third, read};
use crate::code::tokens::Reader;
use verity_document::Identity;
use verity_numbers::length::Length;

impl Axis {
    pub(super) fn size(self, length: Length) -> Property {
        match self {
            Self::Horizontal => Property::Width(length),
            Self::Vertical => Property::Height(length),
        }
    }

    pub(super) fn other_size(self) -> Field {
        match self {
            Self::Horizontal => Field::Height,
            Self::Vertical => Field::Width,
        }
    }

    fn dimension(self) -> &'static str {
        match self {
            Self::Horizontal => "width",
            Self::Vertical => "height",
        }
    }

    fn sizing(self, input: &mut Reader<'_>) -> Check<Sizing> {
        if input.eat("&") {
            self.exclusion(input)?;
            return Ok(Sizing::KeepOther);
        }
        Ok(Sizing::FollowResize)
    }

    fn exclusion(self, input: &mut Reader<'_>) -> Check<()> {
        input.need("!")?;
        input.need(match self {
            Self::Horizontal => "height",
            Self::Vertical => "width",
        })
    }
}

impl Request<'_> {
    pub(super) fn fill_size(
        &self,
        axis: Axis,
        third: Third,
        sizing: Sizing,
    ) -> Result<Edit, &'static str> {
        let page = self
            .next
            .page
            .ok_or("Choose a page size before filling a third.")?;
        let extent = match axis {
            Axis::Horizontal => page.width,
            Axis::Vertical => page.height,
        };
        let (start, end) = third.bounds(extent)?;
        let size = end
            .result()
            .minus(start.result())
            .map_err(|_| "This third is too large.")?;
        Ok(match sizing {
            Sizing::FollowResize => Edit::Set(axis.size(size)),
            Sizing::KeepOther => Edit::SizeOnly(axis, size),
        })
    }

    pub(super) fn group(&mut self, input: &mut Reader<'_>, id: Identity, name: &str) -> Check<()> {
        let axis = match name {
            "x" | "width" => Axis::Horizontal,
            "y" | "height" => Axis::Vertical,
            _ => return Err(input.error("Start a group with x, y, width or height.")),
        };
        input.need("&")?;
        let (edit, start) = if name == axis.dimension() {
            axis.exclusion(input)?;
            input.need(":")?;
            let start = input.next.span.start;
            let field = match axis {
                Axis::Horizontal => Field::Width,
                Axis::Vertical => Field::Height,
            };
            let size = self.distance(input, id, field)?;
            (Edit::SizeOnly(axis, size), start)
        } else {
            input.need(axis.dimension())?;
            let sizing = axis.sizing(input)?;
            input.need(":")?;
            let start = input.next.span.start;
            let (area, align) = read::third(input, axis)?;
            (Edit::FillThird(axis, area, align, sizing), start)
        };
        if input.next.text == "locked" {
            return Err(
                input.error("Lock each field separately so it is clear what stays protected.")
            );
        }
        self.add(id, edit, start..input.end)
    }
}
