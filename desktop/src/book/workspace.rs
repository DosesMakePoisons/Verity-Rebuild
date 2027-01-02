//! Shared geometry for the native studio and the saved screen proof.
use super::*;
use transform::context::Choice;
use verity_studio::pages::commands::Step;
pub(super) mod edit_status;
mod search;
pub(crate) use search::Palette;
const NIGHT: u32 = 0x172e35;
const MINT: u32 = 0xa5ead8;
#[derive(Clone, Copy)]
pub(super) enum Picker {
    Commands(&'static str),
    File,
    Inserts,
    Slash,
    Fields,
    References,
}
#[derive(Clone, Copy)]
pub(super) enum Do {
    RetryEdit,
    FollowUp(u64, pages::Choice),
    UndoPending,
    Palette(Picker),
    Object(ObjectAction),
    Insert(insert::Kind),
    Library(library::Action),
    Asset(assets::Action),
    Page(pages::Action),
    Outline(usize),
    Mark(u8),
    Jump(threads::Dest),
    Inline(threads::Dest),

    Assign(fields::Action),
    Spreads,
    Docket,
    Preset(usize),
    Lock,
    Reset,
    SaveLayout,
    Show(docks::Panel),
    Transform(Choice),
    Cycle,
    Pick(transform::Pick),
    Indent(bool),
    Story(usize),
    Open,
    Save,
    SaveAs,
    Export,
    AddText,
    PageColor,
    Justify,
    FitTitle,
    Panels,
    Preview,
    ProofPage(usize),
    Visit(usize),
    Step(Step),
    Artwork(bool),
    Deselect,
    Tool(Tool),
}
struct Item {
    x: i64,
    w: i64,
    text: String,
    action: Do,
    on: bool,
}
impl Item {
    fn contains(&self, x: i64) -> bool {
        (self.x..self.x + self.w).contains(&x)
    }
}
struct Chrome<'a, 'b> {
    v: View,
    out: &'a mut [u32],
    e: &'a Editor<'b>,
    hover: Option<(i64, i64)>,
}
fn notice_lines(message: &str, limit: usize) -> Vec<String> {
    let mut lines = vec![];
    let mut line = String::new();
    for word in message.split_whitespace() {
        if !line.is_empty() && line.len() + word.len() + 1 > limit {
            lines.push(std::mem::take(&mut line));
        }
        line.push_str(word);
        line.push(' ');
    }
    lines.push(line);
    lines
}
impl Chrome<'_, '_> {
    // Show the failure and next action together even when the ordinary
    // footer has room for only a few words.
    fn save_banner(&mut self, message: &str, width: i64, y: i64) {
        let limit = ((width - 40) / 9).max(12) as usize;
        let lines = notice_lines(message, limit);
        let top = (y - lines.len() as i64 * 20 - 12).max(0);
        self.v.rect(self.out, [0, top, width, y], NIGHT);
        for (i, line) in lines.iter().enumerate() {
            self.text(line, (18, top + 20 + i as i64 * 20), (14, 12, false));
        }
    }
    fn text(&mut self, s: &str, at: (i64, i64), (size, color, strong): (i64, u8, bool)) {
        self.e.font.label(
            (self.v, self.out),
            (s, at),
            (
                size,
                Ink {
                    family: 1,
                    flags: u8::from(strong),
                    color,
                    ..Ink::default()
                },
            ),
        );
    }
    fn row(&mut self, items: Vec<Item>, y: i64) {
        for item in items {
            let hover = self
                .hover
                .is_some_and(|(x, t)| item.contains(x) && (y..y + 40).contains(&t));
            let (color, ink) = palette(&item, hover);
            self.v
                .rect(self.out, [item.x, y + 6, item.x + item.w, y + 34], color);
            let width = self.e.font.width(
                &item.text,
                12,
                Ink {
                    family: 1,
                    flags: 1,
                    ..Ink::default()
                },
            );
            self.text(
                &item.text,
                (item.x + (item.w - width) / 2, y + 25),
                (12, ink, true),
            );
        }
    }
    fn draw(&mut self, b: &Book, bar: &Bar, docks: &Workspace) -> R<()> {
        let width = i64::from(self.v.size.0);
        let y = i64::from(self.v.size.1 - bar::FOOT);
        self.v.rect(self.out, [0, 0, width, 40], NIGHT);
        self.v.rect(self.out, [0, y, width, y + 40], NIGHT);
        self.text("Verity", (17, 27), (19, 11, true));
        self.text("STUDIO", (87, 26), (13, 12, true));
        self.row(commands(b, docks, width), 0);
        self.row(footer(b, docks, self.e), y);
        self.edit_status(b, bar, (width, y))
    }
}
fn palette(item: &Item, hover: bool) -> (u32, u8) {
    match (item.action, hover, item.on) {
        (Do::Export, true, _) => (0xc3f6eb, 10),
        (Do::Export, _, _) => (MINT, 10),
        (_, true, _) => (0x3e636a, 11),
        (_, _, true) => (0x285258, 11),
        _ => (NIGHT, 11),
    }
}
impl Book<'_> {
    pub(crate) fn workspace(
        &self,
        (e, bar, docks): (&Editor, &Bar, &Workspace),
        (v, out): (View, &mut [u32]),
        (active, caret, hover): (bool, bool, Option<Hover>),
    ) -> R<()> {
        let (w, h) = v.size;
        if let Some(number) = bar.proof {
            self.proof((e, docks), (v, out), (number, bar.hover));
            return Ok(());
        }
        let start = w as usize * bar::MAGAZINE_HEIGHT as usize;
        let page = &mut out[start..start + w as usize * h as usize];
        self.paint_stack(
            (e, docks),
            (v, page),
            (active, caret, hover, bar.hide_frames),
        )?;
        self.docket_outline(v, page);
        self.studio((e, docks), v, page)?;
        let ui = View {
            size: (w, h + bar::MAGAZINE_HEIGHT + bar::FOOT),
            scale: 100,
            offset: (0, 0),
            ..v
        };
        Chrome {
            v: ui,
            out,
            e,
            hover: bar.hover,
        }
        .draw(self, bar, docks)?;
        if self.transform.enabled {
            self.transform_bar(e, (ui, out));
        } else if let Some(i) = self.selected() {
            draw_object(self, (e, bar), (ui, out), i);
        } else {
            bar.paint(e, v, out)?;
        }
        if bar.menu.is_none() {
            draw_quick(self, e, (ui, out), bar.hover);
        }
        if bar.menu.is_none() && docks.docket_open {
            self.draw_docket(e, ui, out);
        }
        self.draw_context(e, (ui, out));
        self.draw_rotation(e, (ui, out));
        if let Some(palette) = &bar.palette {
            palette.draw(e, (ui, out));
        }
        Ok(())
    }
}
fn draw_object(b: &Book, (e, bar): (&Editor, &Bar), (v, out): (View, &mut [u32]), i: usize) {
    let o = &b.work.doc.pages[b.page].objects[i];
    let [x, y, w, h] = o.rect;
    let name = if o.asset.is_some() {
        "Image frame"
    } else {
        &o.kind
    };
    let mut ui = Chrome {
        v,
        out,
        e,
        hover: bar.hover,
    };
    ui.v.rect(
        ui.out,
        [0, 40, i64::from(v.size.0), i64::from(bar::MAGAZINE_HEIGHT)],
        0xf6f8fa,
    );
    ui.text(name, (18, 75), (20, 10, true));
    ui.text(
        &format!("X   {x}      Y   {y}       /       Width   {w}      Height   {h}"),
        (185, 75),
        (15, 1, true),
    );
    ui.text(
        "Drag the lower right handle to resize",
        (655, 75),
        (14, 1, false),
    );
    ui.row(object_row(b, i), 82);
}
impl Book<'_> {
    /// The view the margin marks are drawn in, or none where `frame_guides` leaves them out.
    pub(crate) fn mark_view(&self, docks: &Workspace, mut v: View) -> Option<View> {
        v.size.1 = docks.canvas_height(v);
        let shown =
            !self.transform.enabled && self.selected().is_none() && self.rotated_frame().is_none();
        shown.then_some(v)
    }
    pub(super) fn frame_guides(
        &self,
        e: &Editor,
        (v, page): (View, &mut [u32]),
        (hide, hover): (bool, Option<usize>),
    ) -> R<()> {
        let Some((rect, a)) = self.rotated_frame() else {
            e.guides((v, page), !hide && self.selected().is_none(), hover);
            return Ok(());
        };
        if !hide {
            transform::outline((v, page), rect, a, 0x008679);
        }
        if !e.tools.spacing() {
            return Ok(());
        }
        transform::rotate_text((v, page), (rect, a), |source, out| {
            e.draw_tools(source, out);
            Ok(())
        })
    }
}

// Only complete buttons enter the shared paint and hit list. Leave the
// rightmost 180 pixels for zoom and line breaking at every window width.

mod menus;
use menus::{commands, draw_quick, footer, object_row, quick, row_at};
mod proof;
use proof::proof_row;
mod actions;
mod chrome;
mod resize;

#[cfg(test)]
pub(super) fn button_action(a: &App, label: &str) -> R<Do> {
    commands(
        a.book.as_ref().ok_or("Publication")?,
        &a.docks,
        i64::from(a.view.size.0),
    )
    .into_iter()
    .find(|item| item.text == label)
    .map(|item| item.action)
    .ok_or_else(|| format!("Missing visit action {label}"))
}

#[cfg(test)]
pub(super) fn button_x(a: &App, label: &str) -> R<i64> {
    commands(
        a.book.as_ref().ok_or("Publication")?,
        &a.docks,
        i64::from(a.view.size.0),
    )
    .into_iter()
    .find(|item| item.text == label)
    .map(|item| item.x + item.w / 2)
    .ok_or_else(|| format!("Missing toolbar button {label}"))
}
