//! Controls share their rectangles with hit testing. The document retains keyboard focus.
use crate::{
    editor::{Editor, Format},
    font::{COLORS, FAMILIES},
    view::View,
};
use verity_door::story::{Alignment, Composition, Ink, measure::Length};
pub const HEIGHT: u32 = 148;
pub const STRIP: u32 = 40;
pub const FOOT: u32 = 40;
pub const MAGAZINE_HEIGHT: u32 = STRIP + 84;
pub fn footer(magazine: bool) -> u32 {
    if magazine { FOOT } else { 0 }
}
pub fn header_height(magazine: bool) -> u32 {
    if magazine { MAGAZINE_HEIGHT } else { HEIGHT }
}
#[derive(Default)]
pub struct Bar {
    pub proof: Option<usize>,
    pub menu: Option<Menu>,
    pub hover: Option<(i64, i64)>,
    pub message: String,
    pub report: String,
    pub preedit: String,
    pub hide_frames: bool,
    pub selected: bool,
    pub field: Option<(u8, String)>,
    /// The open search box. It takes every key and click until it closes.
    pub(crate) palette: Option<crate::book::Palette>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Font,
    Color,
    Size,
    Composer,
}
#[derive(Clone, Copy, Debug)]
pub enum Action {
    Set(Format),
    Open(Menu),
    Undo,
    Frames,
    Mode(crate::editor::Mode),
    Snap(u8),
    Redo,
    Zoom(i8),
    Input(u8),
    None,
}
struct Button {
    rect: [i64; 4],
    label: String,
    action: Action,
    active: bool,
}
impl Button {
    fn contains(&self, (x, y): (i64, i64)) -> bool {
        let [l, t, r, b] = self.rect;
        x >= l && x < r && y >= t && y < b
    }
}
fn button((x, y, w): (i64, i64, i64), label: &str, action: Action, active: bool) -> Button {
    Button {
        rect: [x, y, x + w, y + 31],
        label: label.to_string(),
        action,
        active,
    }
}
impl Bar {
    fn items(&self, editor: &Editor<'_>, view: View) -> Result<Vec<Button>, String> {
        toolbar(self, editor, view)
    }
    pub fn click(&mut self, e: &Editor<'_>, v: View, p: (i64, i64)) -> Result<Action, String> {
        let items = self.items(e, v)?;
        let hit = items
            .iter()
            .rev()
            .find(|b| b.contains(p))
            .map_or(Action::None, |b| b.action);
        let label = || {
            items
                .iter()
                .rev()
                .find(|b| b.contains(p))
                .map(|b| b.label.trim_start_matches("Track ").to_string())
                .unwrap_or_default()
        };
        self.selected = true;
        self.field = match hit {
            Action::Input(n) => Some((n, label())),
            Action::Open(Menu::Size) if self.menu != Some(Menu::Size) => Some((7, label())),
            _ => Option::None,
        };
        self.menu = match hit {
            Action::Open(m) if self.menu != Some(m) => Some(m),
            _ => None,
        };
        Ok(hit)
    }
    pub fn paint(&self, e: &Editor<'_>, view: View, out: &mut [u32]) -> Result<(), String> {
        let skip = if e.is_magazine() { STRIP } else { 0 };
        let out = &mut out[skip as usize * view.size.0 as usize..];
        let w = i64::from(view.size.0);
        let v = View {
            paper_size: (816, 560),
            size: (
                view.size.0,
                view.size.1 + header_height(e.is_magazine()) - skip,
            ),
            scale: 100,
            offset: (0, 0),
        };
        let (mid, end, base, cap) = if e.is_magazine() {
            (37, 83, 24, 49)
        } else {
            (52, 107, 33, 67)
        };
        v.rect(out, [0, 0, w, mid], 0xffffff);
        v.rect(out, [0, mid, w, end], 0xf6f8fa);
        if !e.is_magazine() {
            legacy_tools(e, (v, out), w)?;
        }
        for y in [mid - 1, end] {
            v.rect(out, [0, y, w, y + 1], 0xd2d9e1);
        }
        for x in [85, 197, 489, 954] {
            v.rect(out, [x, 7, x + 1, mid - 6], 0xe0e5eb)
        }
        e.font.label(
            (v, out),
            (
                if e.is_magazine() { "Select" } else { "Verity" },
                (16, base),
            ),
            (
                if e.is_magazine() { 16 } else { 20 },
                Ink {
                    flags: 1,
                    color: 3,
                    ..Ink::default()
                },
            ),
        );
        let caption = |out: &mut [u32], x, txt: &str| {
            e.font.label(
                (v, out),
                (txt, (x, cap)),
                (
                    12,
                    Ink {
                        family: 1,
                        color: 1,
                        ..Ink::default()
                    },
                ),
            );
        };
        caption(out, 20, "Alignment");
        for (i, title) in [
            "Leading",
            "First indent",
            "Left indent",
            "Right indent",
            "Space before",
            "Space after",
        ]
        .into_iter()
        .enumerate()
        {
            let x = 164 + i as i64 * 100;
            caption(out, x, title);
            v.rect(out, [x - 1, cap + 3, x + 95, end - 3], 0xd6dfe6);
            v.rect(out, [x, cap + 4, x + 94, end - 4], 0xffffff);
        }
        let count = e.paragraph_count();
        caption(
            out,
            770,
            &if count == 1 {
                "1 paragraph".into()
            } else {
                format!("{count} paragraphs")
            },
        );
        caption(out, 876, "View");
        caption(out, w - 155, "Line breaking");
        paint_buttons(self, e, (v, out), self.items(e, view)?)?;
        if e.is_magazine() {
            return Ok(());
        }
        let status_top = i64::from(header_height(e.is_magazine()));
        let report = if self.preedit.is_empty() {
            &self.report
        } else {
            &self.preedit
        };
        if self.message.is_empty() && !report.is_empty() && self.menu.is_none() {
            v.rect(out, [0, status_top, w, status_top + 26], 0xe3f4f0);
            e.font.label(
                (v, out),
                (report, (16, status_top + 18)),
                (
                    14,
                    Ink {
                        family: 1,
                        color: 3,
                        ..Ink::default()
                    },
                ),
            );
        }
        if !self.message.is_empty() {
            v.rect(out, [0, status_top, w, status_top + 29], 0xffebce);
            e.font.label(
                (v, out),
                (&self.message, (16, status_top + 20)),
                (
                    14,
                    Ink {
                        family: 1,
                        color: 5,
                        ..Ink::default()
                    },
                ),
            );
        }
        Ok(())
    }
}
const SIZES: [i64; 15] = [8, 10, 11, 12, 14, 16, 18, 20, 22, 24, 28, 32, 36, 48, 60];
pub fn mode_name(m: Composition) -> &'static str {
    match m {
        Composition::Greedy => "Greedy",
        Composition::Balanced => "Balanced",
        Composition::KnuthPlass => "Knuth-Plass",
    }
}
pub fn tool_hint(e: &Editor<'_>) -> Result<&'static str, String> {
    let hint = if !e.visible_selection() {
        "Empty frame   |   Edit previous page"
    } else if e.tools.adjusting() {
        "Release to apply   |   Esc cancels"
    } else if e.active_frame().is_some() {
        match e.tools.lock {
            1 => "X locked   |   Alt bypasses snap",
            2 => "Y locked   |   Alt bypasses snap",
            _ => "X / Y lock   |   Alt bypasses snap",
        }
    } else if e.tools.spacing() {
        match e.tools.mode {
            crate::editor::Mode::Gap => "Top green = gap    /    Bottom orange = height",
            _ => "Drag a divider for paragraph leading",
        }
    } else if e.tools.edge.is_some() {
        "G moves edge   |   Esc clears"
    } else {
        match e.tools.mode {
            crate::editor::Mode::Text if e.is_magazine() && e.is_title().unwrap_or(false) => {
                "Ctrl-drag corner to fit title"
            }
            crate::editor::Mode::Text if e.at_continuation()? => {
                "Continued line   |   Ctrl+Tab for tab"
            }
            crate::editor::Mode::Text => "Double-click a frame edge",
            crate::editor::Mode::Grab => "Drag a frame   |   X / Y lock",
            _ => "Drag an edge or corner",
        }
    };
    Ok(hint)
}

mod buttons;
use buttons::toolbar;
mod icons;
use icons::{legacy_tools, paint_buttons};
