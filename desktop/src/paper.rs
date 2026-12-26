//! Magazine version 1 stores raw page counts. No physical scale is recorded.
use std::num::NonZeroU64;
use verity_document::{Identity, PageSize};
use verity_door::story::placement::{Frame, Point, Size};
use verity_numbers::length::Length;

pub(crate) const VERSION: u8 = 1;
pub(crate) const SIZE: (u32, u32) = (640, 840);
/// Smallest text frame as (width, height) in raw page counts.
pub(crate) const TEXT_MINIMUM: (i64, i64) = (48, 28);

pub(crate) fn counts() -> (i64, i64) {
    (i64::from(SIZE.0), i64::from(SIZE.1))
}

fn length(count: i64) -> Result<Length, String> {
    Length::new(count).map_err(|e| format!("{e:?}"))
}

pub(crate) fn page_size() -> Result<PageSize, String> {
    let (width, height) = counts();
    Ok(PageSize {
        width: length(width)?,
        height: length(height)?,
    })
}

pub(crate) fn fits([x, y, w, h]: [i64; 4], (min_w, min_h): (i64, i64)) -> bool {
    let (width, height) = counts();
    (min_w..=width).contains(&w)
        && (min_h..=height).contains(&h)
        && (0..=width - w).contains(&x)
        && (0..=height - h).contains(&y)
}

// Measurement uses the native row identity. The editor numbers occurrences from one.
pub(crate) fn text_frame(
    key: u64,
    page: Identity,
    rect: [i64; 4],
) -> Result<Frame<'static>, String> {
    if !fits(rect, TEXT_MINIMUM) {
        return Err("Invalid text frame".into());
    }
    let [x, y, w, h] = rect;
    Ok(Frame {
        key: NonZeroU64::new(key).ok_or("Invalid frame")?,
        page,
        origin: Point::new(length(x)?, length(y)?),
        size: Size::new(length(w)?, length(h)?).map_err(|e| format!("{e:?}"))?,
        obstacles: &[],
    })
}
