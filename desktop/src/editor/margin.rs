//! Quiet marks beside paragraphs whose lines were not set the way the author asked, and the
//! sentence each shows when it is pointed at. They belong to the guides, so no page that is
//! printed, exported or previewed has them.
//! Used by: `Editor::guides`, `window.rs`, `pointer.rs`, `book/scroll.rs`.
use super::*;
use resize::bounds;
use verity_door::story::measure::Fallback;

/// The dot's width and height in window pixels.
const DOT: i64 = 7;
/// From the frame's edge to the dot's left side. The line height knobs take the first 14 pixels.
const OUT: i64 = 24;
/// How far outside the dot the pointer still finds it.
const REACH: i64 = 4;
const COLOR: u32 = 0x8a7fb0;
const PAPER: u32 = 0xf6f4fb;

/// One paragraph's mark in one frame. `left` and `top` are the dot's corner in window pixels.
#[derive(Clone, Copy)]
pub(super) struct Mark {
    pub(super) left: i64,
    pub(super) top: i64,
    fallback: Fallback,
}

/// What the pointer is over. Both are places in a list: the frames, and the marks as drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Hover {
    pub frame: Option<usize>,
    pub mark: Option<usize>,
}

/// The marks of the page being edited, in reading order: one for each paragraph in each frame
/// where any of its lines has a fallback, level with its first line there.
pub(super) fn margin_marks(editor: &Editor<'_>, v: View) -> Result<Vec<Mark>, String> {
    let ui = editor.current()?;
    let read = ok(editor.story.read(&editor.story.stamp()))?;
    let mut marks = vec![];
    let mut block = None;
    let mut unmarked = None;
    for line in ui.layout().page_lines(editor.page) {
        let line = ok(line)?;
        let here = (line.first.frame, line.first.source.0);
        if block.replace(here) != Some(here) {
            unmarked = Some(line.first.point.y.count());
        }
        let Some(fallback) = line.row.run.fallback else {
            continue;
        };
        let Some(baseline) = unmarked.take() else {
            continue;
        };
        let frames = editor.plan.frames();
        let frame = frames.iter().find(|f| f.key == here.0).ok_or("Frame")?;
        let size = ok(read.measure(here.1))?.formats().size.count();
        // A quarter of the type size is about the middle of its small letters.
        let (left, middle) = v.screen(bounds(frame)[0], baseline - size / 4);
        marks.push(Mark {
            left: left - OUT,
            top: middle - DOT / 2,
            fallback,
        });
    }
    Ok(marks)
}

impl Editor<'_> {
    /// The mark under the pointer, by its place among the marks.
    pub(crate) fn mark_at(&self, v: View, (x, y): (i64, i64)) -> Option<usize> {
        let (width, height) = (i64::from(v.size.0), i64::from(v.size.1));
        if !(0..width).contains(&x) || !(0..height).contains(&y) {
            return None;
        }
        let near = |from: i64, at: i64| (from - REACH..from + DOT + REACH).contains(&at);
        let marks = margin_marks(self, v).ok()?;
        marks
            .iter()
            .position(|mark| near(mark.left, x) && near(mark.top, y))
    }

    pub(super) fn paint_marks(&self, v: View, out: &mut [u32]) {
        for Mark { left, top, .. } in margin_marks(self, v).unwrap_or_default() {
            v.rect(out, [left + 1, top, left + DOT - 1, top + DOT], COLOR);
            v.rect(out, [left, top + 1, left + DOT, top + DOT - 1], COLOR);
        }
    }

    /// Draws the sentence of the mark pointed at, over two lines so that it fits between the
    /// side panels. It is drawn after every page, so the next page of a spread cannot cover it.
    pub(crate) fn paint_sentence(&self, (v, out): (View, &mut [u32]), mark: Option<usize>) {
        let Some(index) = mark else { return };
        let marks = margin_marks(self, v).unwrap_or_default();
        let Some(mark) = marks.get(index) else { return };
        let ink = Ink {
            family: 1,
            color: 1,
            ..Ink::default()
        };
        let lines = halves(mark.fallback.sentence());
        let text = lines.map(|line| self.font.width(line, 13, ink));
        let (width, height) = (text[0].max(text[1]) + 18, 42);
        let x = mark.left.clamp(0, (i64::from(v.size.0) - width).max(0));
        let above = mark.top - height - REACH;
        let y = if above >= 0 {
            above
        } else {
            mark.top + DOT + REACH
        };
        let y = y.clamp(0, (i64::from(v.size.1) - height).max(0));
        v.rect(out, [x, y, x + width, y + height], COLOR);
        v.rect(out, [x + 1, y + 1, x + width - 1, y + height - 1], PAPER);
        for (line, baseline) in lines.into_iter().zip([y + 17, y + 34]) {
            self.font
                .label((v, out), (line, (x + 9, baseline)), (13, ink));
        }
    }
}

/// The sentence parted at the space nearest its middle.
fn halves(sentence: &str) -> [&str; 2] {
    let middle = sentence.len() / 2;
    let spaces = sentence.match_indices(' ').map(|(at, _)| at);
    let at = spaces.min_by_key(|at| at.abs_diff(middle)).unwrap_or(0);
    let (first, rest) = sentence.split_at(at);
    [first, rest.trim_start()]
}
