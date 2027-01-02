//! Draw text, frames and guides.
use super::*;
use margin::Finder;

pub(super) fn paint_guides(
    ed: &Editor,
    (v, out): (View, &mut [u32]),
    visible: bool,
    hover: Option<usize>,
) -> Option<(usize, i64, i64, i64)> {
    let mut badge = None;
    for (i, [l, t, r, b]) in ed.frame_rects(v) {
        let selected = ed.tools.edge.filter(|e| e.0 == i);
        let hot = ed.active_frame().or(hover) == Some(i)
            && ed.tools.edge.is_none()
            && !ed.tools.spacing();

        if visible {
            draw_frame((v, out), [l, t, r, b], hot, selected.map(|(_, axis)| axis));
        }
        if hot || selected.is_some() {
            badge = Some((i, l, t, b));
        }
    }
    badge
}
fn draw_frame(
    (v, out): (View, &mut [u32]),
    [l, t, r, b]: [i64; 4],
    hot: bool,
    selected: Option<(i64, i64)>,
) {
    let color = if hot { 0x008679 } else { 0x93b6c6 };
    for edge in [
        [l - 1, t - 1, r + 1, t],
        [l - 1, b, r + 1, b + 1],
        [l - 1, t, l, b],
        [r, t, r + 1, b],
    ] {
        v.rect(out, edge, color);
    }
    if let Some((dx, dy)) = selected {
        let x = if dx < 0 { l } else { r };
        let y = if dy < 0 { t } else { b };
        v.rect(
            out,
            if dx == 0 {
                [l, y - 2, r, y + 2]
            } else {
                [x - 2, t, x + 2, b]
            },
            0x008679,
        );
    }
    if hot {
        for (_, _, x, y) in resize::handles([l, t, r, b]) {
            v.rect(out, [x - 4, y - 4, x + 5, y + 5], 0x008679);
            v.rect(out, [x - 3, y - 3, x + 4, y + 4], 0xffffff);
        }
    }
}
/// Draws one page's text and hands back its margin marks, undrawn.
pub(super) fn paint_text(
    ed: &Editor,
    (v, out): (View, &mut [u32]),
    (active, blink): (bool, bool),
    page: Identity,
) -> Result<Vec<Mark>, String> {
    if !ed.is_magazine() {
        v.paper(out)?;
        // A sample page rule in the gap between the two frame bands.
        let (l, t) = v.screen(366, 135);
        let (r, b) = v.screen(450, 137);
        if ed.rule_clear() {
            v.rect(out, [l, t, r, b], 0x92724a);
        }
    }
    let ui = ed.current()?;
    let source = ok(ed.story.read(&ed.story.stamp()))?;
    let moves = ed.gap_actions()?;
    let trial = if moves.is_empty() {
        None
    } else {
        ed.story.preview(&ed.story.stamp(), moves).ok()
    };
    let preview = trial
        .as_ref()
        .and_then(|edit| ed.story.trial_place(edit, &ed.plan, &ed.font).ok())
        .filter(|placed| placed.remainder().is_none());
    let layout = preview.as_ref().unwrap_or_else(|| ui.layout());
    let marks = if !active && ed.is_magazine() {
        vec![]
    } else {
        ok(layout.highlights(ed.selection.0.source, ed.selection.1.source))?
    };
    let selection = if active { 0x88baff } else { 0xcdd3dc };
    let mut finder = Finder::new(v, ed.plan.frames(), source);
    for line in layout.page_lines(page) {
        let l = ok(line)?;
        finder.read(&l)?;
        let size = ok(source.measure(l.first.source.0))?.formats().size.count();
        let paragraph = ok(source.paragraph(l.first.source.0))?;
        let stored = paragraph.height_at(l.first.source.1);
        let vertical = if preview.is_some() {
            ed.preview_scale(l.first.source, stored)
        } else {
            stored
        };
        let scaled = |n: i64| (n * i64::from(vertical) + 50) / 100;
        let extent = paragraph.ink()[l.first.source.1..l.last.source.1]
            .iter()
            .map(|s| effective_size(*s, size))
            .max()
            .unwrap_or(size);
        let extent = scaled(extent);
        let y = l.first.point.y.count();

        let top = v.screen(0, y - extent * 4 / 5).1;
        let bottom = v.screen(0, y + extent / 5).1;
        if bottom < 0 || top >= i64::from(v.size.1) {
            continue;
        }
        if let Some(m) = marks.iter().find(|m| m.from.line == l.first.line) {
            let left = v.screen(m.from.point.x.count(), 0).0;
            let right = v
                .screen(m.to.point.x.count() + 4 * i64::from(m.separator), 0)
                .0;
            v.rect(out, [left, top, right, bottom], selection);
        }
        ed.font.draw(
            (v, out),
            (&l, ok(source.paragraph(l.first.source.0))?),
            (
                size,
                marks
                    .iter()
                    .find(|m| m.from.line == l.first.line)
                    .map(|m| (m.from.source.1, m.to.source.1)),
                vertical,
            ),
        )?;
        if blink && active && ed.collapsed() && ui.focus().line == l.first.line {
            let at = v.screen(ui.focus().point.x.count(), 0).0;
            let ink = ed.state()?.0;
            let em = scaled(effective_size(ink, size));
            let top = v.screen(0, y - em * 4 / 5).1;
            let bottom = v.screen(0, y + em / 5).1;
            v.rect(out, [at, top, at + 2, bottom], 0x0039b8);
        }
    }
    Ok(finder.marks)
}
fn effective_size(ink: Ink, size: i64) -> i64 {
    if ink.size == 0 {
        size
    } else {
        i64::from(ink.size)
    }
}
