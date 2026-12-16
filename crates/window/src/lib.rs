//! Processor-only diagnostic drawing. Page coordinates never come back from pixels.
//! Used by: proof cases and offscreen previews.
#![forbid(unsafe_code)]
use std::num::NonZeroU32;
use verity_door::story::{
    Identity, Span,
    measure::{End, Length},
    placement::{Caret, Error as PlacementError, LineView, Page, Placed, Point},
};

mod letters;
mod raster;
use raster::Box2;
pub use raster::Image;

/// The page-space origin is the top left edge of pixel zero.
/// Used by: hosts choosing a crop or zoom.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// Physical top left of the crop.
    pub origin: Point<Page>,
    /// Whole page units per output pixel.
    pub step: NonZeroU32,
    /// Pixel width followed by height. Maximum area is 16 megapixels.
    pub size: (u32, u32),
}

/// One optional drag and insertion occurrence, supplied against this layout.
/// Used by: page views.
#[derive(Default, Debug, Clone, Copy)]
pub struct Marks {
    /// The drag may run in either direction.
    pub selection: Option<Span>,
    /// A visible occurrence with explicit wrap affinity.
    pub cursor: Option<Caret>,
}

/// A failure discards the entire frame buffer.
/// Used by: hosts requesting a fresh image.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Empty or excessive dimensions or insufficient memory.
    Size,
    /// Page absent from the plan.
    Page,
    /// Only the synthetic engine and its first rule set are supported.
    Engine,
    /// Invalid placement or invisible selection endpoint.
    Layout(PlacementError),
    /// The supplied occurrence differs from the layout.
    Cursor,
    /// Page arithmetic failed.
    Range,
}

impl Camera {
    /// Draw one page in flow order. Unknown diagnostic characters have a boxed marker.
    /// # Errors
    /// Rejects invalid geometry, marks or unsupported engines before returning an image.
    pub fn draw(&self, placed: &Placed<'_>, page: Identity, marks: Marks) -> Result<Image, Error> {
        if placed.engine() != ("stand_in", 1) {
            return Err(Error::Engine);
        }
        if placed.page(page).next().is_none() {
            return Err(Error::Page);
        }
        if let Some(c) = marks.cursor
            && !placed.carets(c.source).map_err(Error::Layout)?.contains(&c)
        {
            return Err(Error::Cursor);
        }
        let segments = marks
            .selection
            .map(|Span(a, b)| placed.highlights(a, b))
            .transpose()
            .map_err(Error::Layout)?
            .unwrap_or_default();
        let mut image = Image::new(self.size)?;
        for line in placed.page_lines(page) {
            let l = line.map_err(Error::Layout)?;
            self.paint(&mut image, &l, (&segments, marks.cursor))?;
        }
        Ok(image)
    }

    fn paint(
        &self,
        image: &mut Image,
        l: &LineView<'_>,
        (segments, cursor): (&[verity_door::story::placement::Highlight], Option<Caret>),
    ) -> Result<(), Error> {
        let band = self.band(l)?;
        if let Ok(i) = segments.binary_search_by_key(&l.first.line, |h| h.from.line) {
            let h = segments.get(i).ok_or(Error::Range)?;
            self.highlight(image, band, h)?;
        }
        self.text(image, l, band)?;
        if let Some(c) = cursor.filter(|c| c.line == l.first.line) {
            let mut area = self.area(band, c, c)?;
            area.right = area.right.checked_add(1).ok_or(Error::Range)?;
            image.fill(area, [194, 62, 35])?;
        }
        Ok(())
    }
    fn highlight(
        &self,
        image: &mut Image,
        band: (i64, i64),
        h: &verity_door::story::placement::Highlight,
    ) -> Result<(), Error> {
        let mut area = self.area(band, h.from, h.to)?;
        if h.separator {
            area.right = area.right.checked_add(2).ok_or(Error::Range)?;
        }
        image.fill(area, [186, 224, 244])?;
        Ok(())
    }
    fn pixel(&self, value: Length, origin: Length) -> Result<i64, Error> {
        let distance = i128::from(value.count())
            .checked_sub(i128::from(origin.count()))
            .ok_or(Error::Range)?;
        let px = distance
            .checked_div_euclid(i128::from(self.step.get()))
            .ok_or(Error::Range)?;
        i64::try_from(px).map_err(|_| Error::Range)
    }

    fn band(&self, l: &LineView<'_>) -> Result<(i64, i64), Error> {
        let y = l.first.point.y;
        let height = l
            .row
            .slot
            .baseline
            .minus(l.row.slot.top)
            .map_err(|_| Error::Range)?;
        let top = y.minus(height).map_err(|_| Error::Range)?;
        Ok((
            self.pixel(top, self.origin.y)?,
            self.pixel(y, self.origin.y)?,
        ))
    }

    fn area(&self, (top, bottom): (i64, i64), a: Caret, b: Caret) -> Result<Box2, Error> {
        Ok(Box2 {
            left: self.pixel(a.point.x, self.origin.x)?,
            right: self.pixel(b.point.x, self.origin.x)?,
            top,
            bottom,
        })
    }

    fn text(
        &self,
        image: &mut Image,
        l: &LineView<'_>,
        (top, bottom): (i64, i64),
    ) -> Result<(), Error> {
        let mut from = 0;
        let mut left = self.pixel(l.first.point.x, self.origin.x)?;
        for stop in l.row.run.stops.iter().skip(1) {
            let edge = l
                .first
                .point
                .x
                .plus(stop.advance.result())
                .map_err(|_| Error::Range)?;
            let right = self.pixel(edge, self.origin.x)?;
            let count = stop
                .byte
                .checked_sub(l.first.source.1)
                .ok_or(Error::Range)?;
            let group = l.text.get(from..count).ok_or(Error::Range)?;
            from = count;
            let dash = stop.byte == l.last.source.1 && l.row.run.end == End::Hyphen;
            image.group(
                Box2 {
                    left,
                    right,
                    top,
                    bottom,
                },
                group,
                dash,
            )?;
            left = right;
        }
        Ok(())
    }
}

mod camera;
mod input;
pub use input::{Command, InputError, Interaction, Key, Overflow, Review};
