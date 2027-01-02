//! Check that each fallback reaches a placed page, and where and when its mark is drawn. Pages are
//! built as a saved file is, so every line comes through real placement.
use super::margin::margin_marks;
use super::*;
use crate::book::{ParagraphData, Room, Text};
use verity_door::story::measure::Fallback;

type R<T> = Result<T, String>;

const DOT: u32 = 0x8a7fb0;
const LONG: &str = "a floccinaucinihilipilification it";

/// Composition, alignment, size, leading, start, end, first, before, after.
type Style = [i64; 9];
/// Knuth-Plass text at a size that makes the smallest frame narrow.
const LARGE: Style = [2, 0, 40, 40, 0, 0, 0, 0, 0];

fn paragraph(text: &str, style: Style) -> ParagraphData {
    ParagraphData {
        rules: None,
        serial: 0,
        origins: vec![],
        text: text.into(),
        style,
        runs: vec![(text.len(), 0, 0, 0, 0, 0)],
        heights: vec![],
        advance: vec![],
    }
}

fn page<'a>(cap: &'a Capture, rects: &[[i64; 4]], parts: &[(&str, Style)]) -> R<Editor<'a>> {
    let room = |(i, rect): (usize, &[i64; 4])| Room {
        id: format!("body{i}"),
        page: 0,
        rect: *rect,
        anchor: None,
    };
    let text = Text {
        id: "story".into(),
        frames: rects.iter().enumerate().map(room).collect(),
        paragraphs: parts
            .iter()
            .map(|(t, style)| paragraph(t, *style))
            .collect(),
    };
    Editor::restore(cap, &text)
}

fn fallbacks(e: &Editor<'_>) -> R<Vec<Option<Fallback>>> {
    let ui = e.current()?;
    let rows = ui.layout().rows().iter();
    Ok(rows.map(|row| row.run.fallback).collect())
}

#[test]
fn every_fallback_reaches_a_placed_page() -> R<()> {
    let cap = crate::capture()?;
    let search = "i ".repeat(2040);
    let small = [2, 3, 8, 8, 0, 0, 0, 0, 0];
    // The first line has nearly the whole frame, and lines after it would have less than none.
    let indented = [2, 0, 8, 8, 340, 0, -330, 0, 0];
    for (words, width, style, cause) in [
        (&search[..], 500, small, Fallback::OutOfBudget),
        (LONG, 200, LARGE, Fallback::NoLegalAnswer),
        ("Tide", 336, indented, Fallback::NoPlan),
        ("WWW", 104, LARGE, Fallback::PlanRanOver),
    ] {
        for composition in 0..3 {
            let mut style = style;
            style[0] = composition;
            let e = page(&cap, &[[60, 60, width, 700]], &[(words, style)])?;
            let first = fallbacks(&e)?[0];
            let expected = (composition == 2).then_some(cause);
            assert_eq!(first, expected, "{} in {composition}", cause.name());
            assert_eq!(margin_marks(&e, VIEW)?.len(), usize::from(composition == 2));
        }
    }
    Ok(())
}

const VIEW: View = View {
    paper_size: (640, 840),
    size: (700, 900),
    scale: 100,
    offset: (30, 30),
};

fn guided(e: &Editor<'_>, visible: bool) -> Vec<u32> {
    let mut out = vec![0; 700 * 900];
    e.guides((VIEW, &mut out), visible, None);
    out
}

fn dots(pixels: &[u32]) -> usize {
    pixels.iter().filter(|&&pixel| pixel == DOT).count()
}

// A paragraph that runs on into a second frame has a mark in each, level with its first line there.
#[test]
fn a_paragraph_has_one_mark_in_each_frame() -> R<()> {
    let cap = crate::capture()?;
    let rects = [[60, 60, 200, 90], [340, 60, 200, 400]];
    let mut e = page(&cap, &rects, &[(LONG, LARGE), ("Tide", LARGE)])?;
    let marks = margin_marks(&e, VIEW)?;
    let places: Vec<_> = marks.iter().map(|mark| (mark.left, mark.top)).collect();
    // The frame's edge less 24, and the first baseline less a quarter of the size and half a dot.
    let top = 30 + 60 + 40 - 10 - 3;
    assert_eq!(places, [(30 + 60 - 24, top), (30 + 340 - 24, top)]);
    let dot = 7 * 7 - 4;
    assert_eq!(dots(&guided(&e, true)), 2 * dot);
    assert!(guided(&e, false).iter().all(|&pixel| pixel == 0));
    // The line height knobs stand on the same side and leave both dots whole.
    e.mode(Mode::Gap);
    assert_eq!(dots(&guided(&e, true)), 2 * dot);
    let mut text = vec![0; 700 * 900];
    e.paint((VIEW, &mut text), false, false)?;
    assert_eq!(dots(&text), 0, "the mark is part of the page");
    Ok(())
}

#[test]
fn the_sentence_shows_only_for_the_mark_pointed_at() -> R<()> {
    let cap = crate::capture()?;
    let e = page(&cap, &[[60, 60, 200, 400]], &[(LONG, LARGE)])?;
    let mark = margin_marks(&e, VIEW)?[0];
    let plain = guided(&e, true);
    let shown = |p| {
        let mut out = plain.clone();
        e.paint_sentence((VIEW, &mut out), e.mark_at(VIEW, p));
        out
    };
    let pointed = shown((mark.left + 3, mark.top + 3));
    assert!(pointed.contains(&0xf6f4fb), "no box");
    assert!(shown((mark.left + 12, mark.top + 3)) == plain, "box beside");
    assert!(shown((mark.left + 3, mark.top + 12)) == plain, "box below");
    Ok(())
}
