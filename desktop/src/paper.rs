//! The fixed facts of the built-in publication, and the page checks made from them.
//! The book and editor code read these facts here. Some code still repeats the
//! typed indent limit, and sizes that follow from the page, as plain numbers. Magazine
//! version 1 stores raw page counts. No physical scale is recorded. Rectangles are
//! left, top, width, height.
use std::num::NonZeroU64;
use verity_document::{Identity, PageSize};
use verity_door::story::placement::{Frame, Point, Size};
use verity_numbers::length::Length;

pub(crate) const VERSION: u8 = 1;
pub(crate) const SIZE: (u32, u32) = (640, 840);
/// Smallest text frame as (width, height) in raw page counts.
pub(crate) const TEXT_MINIMUM: (i64, i64) = (48, 28);
/// Smallest frame of any other kind as (width, height) in raw page counts.
pub(crate) const OTHER_MINIMUM: (i64, i64) = (1, 1);

/// Fewest pages a publication may have when it is opened.
pub(crate) const PAGE_MINIMUM: usize = 8;
/// Fewest stories a publication may have when it is opened.
pub(crate) const STORY_MINIMUM: usize = 1;
/// Pages in the default reading order, from slot zero. A new publication has this many.
/// An opened publication with no saved order is also read in this default order.
pub(crate) const STARTING_PAGES: usize = 8;

/// Paper colour of every page in a new publication.
pub(crate) const FRESH_PAPER: u32 = 0xffffff;
/// Paper colour of a blank page added to an open publication.
pub(crate) const ADDED_PAPER: u32 = 0xfff8e9;
/// Paper colour of a contents continuation page.
pub(crate) const CONTENTS_PAPER: u32 = 0xfff8e9;

/// A text frame that a page starts with: its place, first text and type size.
#[derive(Debug)]
pub(crate) struct StartingFrame {
    pub(crate) rect: [i64; 4],
    pub(crate) text: &'static str,
    pub(crate) size: i64,
}
/// The body frame of an empty page.
pub(crate) const BODY: StartingFrame = StartingFrame {
    rect: [44, 52, 552, 700],
    text: "",
    size: 18,
};
/// The page number frame of an added blank page and of a contents continuation page.
pub(crate) const FOLIO: StartingFrame = StartingFrame {
    rect: [515, 784, 80, 40],
    text: "00",
    size: 14,
};
/// The heading frame of a contents continuation page.
pub(crate) const CONTENTS_HEADING: StartingFrame = StartingFrame {
    rect: [44, 28, 552, 58],
    text: "Contents   /   continued",
    size: 24,
};
/// The body frame of a contents continuation page.
pub(crate) const CONTENTS_BODY: StartingFrame = StartingFrame {
    rect: [44, 100, 552, 676],
    text: " ",
    size: 16,
};
/// The page name of a contents continuation page.
pub(crate) const CONTENTS_NAME: &str = "Contents continued";

/// Where a picture lands when it is imported without replacing a selected object, or
/// reused from the Assets panel without a Docket.
pub(crate) const PICTURE: [i64; 4] = [110, 260, 420, 320];
/// Where a CAD detail lands, as (left, top).
pub(crate) const DETAIL_ORIGIN: (i64, i64) = (80, 240);
/// Width and height of a CAD detail. The detail's drawing scale depends on it, and a
/// saved detail of any other size fails its scale check.
pub(crate) const DETAIL_SIZE: [i64; 2] = [180, 36];

/// How the indent step command moves a paragraph's first line.
#[derive(Debug)]
pub(crate) struct IndentSteps {
    pub(crate) step: i64,
    /// The furthest a forward step may reach. Typed indents have a separate limit.
    pub(crate) limit: i64,
    /// Where a reverse step from the limit lands.
    pub(crate) back_from_limit: i64,
}
/// Indent steps when the editor's magazine flag is set.
pub(crate) const MAGAZINE_INDENT: IndentSteps = IndentSteps {
    step: 48,
    limit: 120,
    back_from_limit: 96,
};
/// Indent steps when the flag is not set.
pub(crate) const PLAIN_INDENT: IndentSteps = IndentSteps {
    step: 18,
    limit: 120,
    back_from_limit: 102,
};

pub(crate) fn counts() -> (i64, i64) {
    (i64::from(SIZE.0), i64::from(SIZE.1))
}

/// The rectangle that covers the whole page.
pub(crate) fn whole_page() -> [i64; 4] {
    let (width, height) = counts();
    [0, 0, width, height]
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
