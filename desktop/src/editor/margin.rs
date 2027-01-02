//! Quiet marks beside paragraphs whose lines were not set the way the author asked, and the
//! sentence each shows when it is pointed at. Painting a page hands its marks back and never
//! draws them, so no page that is printed, exported or previewed has them.
//! Used by: `Editor::guides`, `editor/painting.rs`, `window.rs`, `pointer.rs`,
//! `book/painting.rs`, `book/scroll.rs`.
use super::*;
use resize::bounds;
use verity_door::story::{self, measure::Fallback, placement::LineView};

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
pub(crate) struct Mark {
    pub(crate) left: i64,
    pub(crate) top: i64,
    fallback: Fallback,
}

impl Mark {
    /// Whether any of the dot is right of `x`.
    pub(crate) fn passes(&self, x: i64) -> bool {
        self.left + DOT > x
    }

    /// The same mark on a canvas that starts `by` pixels further up.
    pub(crate) fn lowered(self, by: i64) -> Self {
        Self {
            top: self.top + by,
            ..self
        }
    }
}

/// What the pointer is over. `frame` and `mark` are places in a list: the frames, and the marks
/// of the story being edited. `at` is where the pointer stands, for finding the marks of the
/// other stories once they have been painted.
#[derive(Clone, Copy)]
pub struct Hover {
    pub frame: Option<usize>,
    pub mark: Option<usize>,
    pub at: (i64, i64),
}

/// Finds the marks of one page while its lines are read in order: one for each paragraph in each
/// frame where any of its lines has a fallback, level with its first line there.
pub(super) struct Finder<'a> {
    view: View,
    frames: &'a [Frame<'a>],
    source: story::View<'a>,
    block: Option<(NonZeroU64, usize)>,
    unmarked: Option<i64>,
    pub(super) marks: Vec<Mark>,
}

impl<'a> Finder<'a> {
    pub(super) fn new(view: View, frames: &'a [Frame<'a>], source: story::View<'a>) -> Self {
        Self {
            view,
            frames,
            source,
            block: None,
            unmarked: None,
            marks: vec![],
        }
    }

    pub(super) fn read(&mut self, line: &LineView<'_>) -> Result<(), String> {
        let here = (line.first.frame, line.first.source.0);
        if self.block.replace(here) != Some(here) {
            self.unmarked = Some(line.first.point.y.count());
        }
        let Some(fallback) = line.row.run.fallback else {
            return Ok(());
        };
        let Some(baseline) = self.unmarked.take() else {
            return Ok(());
        };
        let frame = self.frames.iter().find(|f| f.key == here.0);
        let edge = bounds(frame.ok_or("Frame")?)[0];
        let size = ok(self.source.measure(here.1))?.formats().size.count();
        // A quarter of the type size is about the middle of its small letters.
        let (left, middle) = self.view.screen(edge, baseline - size / 4);
        self.marks.push(Mark {
            left: left - OUT,
            top: middle - DOT / 2,
            fallback,
        });
        Ok(())
    }
}

/// The marks of the page being edited, in reading order.
pub(super) fn margin_marks(editor: &Editor<'_>, v: View) -> Result<Vec<Mark>, String> {
    let ui = editor.current()?;
    let source = ok(editor.story.read(&editor.story.stamp()))?;
    let mut finder = Finder::new(v, editor.plan.frames(), source);
    for line in ui.layout().page_lines(editor.page) {
        finder.read(&ok(line)?)?;
    }
    Ok(finder.marks)
}

/// The mark under the pointer, by its place among `marks`. Nothing outside the view is found.
pub(crate) fn mark_near(marks: &[Mark], v: View, (x, y): (i64, i64)) -> Option<usize> {
    let (width, height) = (i64::from(v.size.0), i64::from(v.size.1));
    if !(0..width).contains(&x) || !(0..height).contains(&y) {
        return None;
    }
    let near = |from: i64, at: i64| (from - REACH..from + DOT + REACH).contains(&at);
    marks
        .iter()
        .position(|mark| near(mark.left, x) && near(mark.top, y))
}

pub(crate) fn draw_marks((v, out): (View, &mut [u32]), marks: &[Mark]) {
    for &Mark { left, top, .. } in marks {
        v.rect(out, [left + 1, top, left + DOT - 1, top + DOT], COLOR);
        v.rect(out, [left, top + 1, left + DOT, top + DOT - 1], COLOR);
    }
}

impl Editor<'_> {
    /// The mark under the pointer, by its place among the marks of the page being edited.
    pub(crate) fn mark_at(&self, v: View, at: (i64, i64)) -> Option<usize> {
        mark_near(&margin_marks(self, v).ok()?, v, at)
    }

    pub(super) fn paint_marks(&self, v: View, out: &mut [u32]) {
        draw_marks((v, out), &margin_marks(self, v).unwrap_or_default());
    }

    /// Draws the sentence of the mark pointed at on the page being edited.
    pub(crate) fn paint_sentence(&self, (v, out): (View, &mut [u32]), mark: Option<usize>) {
        let Some(index) = mark else { return };
        let marks = margin_marks(self, v).unwrap_or_default();
        if let Some(mark) = marks.get(index) {
            self.label_mark((v, out), mark);
        }
    }

    /// Draws a mark's sentence, over two lines so that it fits between the side panels. It is
    /// drawn after every page, so the next page of a spread cannot cover it.
    pub(crate) fn label_mark(&self, (v, out): (View, &mut [u32]), mark: &Mark) {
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
