//! Shared geometry for the native studio and the saved screen proof.
use super::*;
use transform::context::Choice;
use verity_studio::pages::commands::Step;
mod search;
pub(super) use search::Palette;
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
impl Chrome<'_, '_> {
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
    fn draw(&mut self, b: &Book, bar: &Bar) -> R<()> {
        let width = i64::from(self.v.size.0);
        let y = i64::from(self.v.size.1 - bar::FOOT);
        self.v.rect(self.out, [0, 0, width, 40], NIGHT);
        self.v.rect(self.out, [0, y, width, y + 40], NIGHT);
        self.text("Verity", (17, 27), (19, 11, true));
        self.text("STUDIO", (87, 26), (13, 12, true));
        self.row(commands(b, width), 0);
        self.row(footer(b, self.e), y);
        let state = if b.dirty {
            "Unsaved changes"
        } else if b.file.is_none() {
            "New publication"
        } else {
            "Saved"
        };
        let color = if b.dirty { 12 } else { 11 };
        self.text(state, (width - 142, y + 25), (14, color, true));
        let hint = if b.transform.enabled {
            b.transform.hint()
        } else if b.selected().is_some() {
            "Drag to move   /   Lower right to resize"
        } else {
            bar::tool_hint(self.e)?
        };
        let browse = format!(
            "Editing page {}   /   Click a page to switch",
            b.number(b.page)
        );
        let note = if !bar.preedit.is_empty() {
            &bar.preedit
        } else if !bar.message.is_empty() {
            &bar.message
        } else if b.visible_page() != b.page {
            &browse
        } else if !bar.report.is_empty() {
            &bar.report
        } else {
            hint
        };
        let short = note
            .chars()
            .take(((width - 927).max(0) / 9) as usize)
            .collect::<String>();
        self.text(
            &short,
            (756, y + 25),
            (14, if bar.message.is_empty() { 11 } else { 12 }, false),
        );
        Ok(())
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
        (e, bar): (&Editor, &Bar),
        (v, out): (View, &mut [u32]),
        (active, caret, hover): (bool, bool, Option<usize>),
    ) -> R<()> {
        let (w, h) = v.size;
        if let Some(number) = bar.proof {
            return self.proof(e, (v, out), (number, bar.hover));
        }
        let start = w as usize * bar::MAGAZINE_HEIGHT as usize;
        let page = &mut out[start..start + w as usize * h as usize];
        self.paint_stack(e, (v, page), (active, caret, hover, bar.hide_frames))?;
        self.docket_outline(v, page);
        self.studio(e, v, page)?;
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
        .draw(self, bar)?;
        if self.transform.enabled {
            self.transform_bar(e, (ui, out));
        } else if let Some(i) = self.selected() {
            draw_object(self, (e, bar), (ui, out), i)?;
        } else {
            bar.paint(e, v, out)?;
        }
        if bar.menu.is_none() {
            draw_quick(self, e, (ui, out), bar.hover);
        }
        if bar.menu.is_none() {
            self.draw_docket(e, ui, out);
        }
        self.draw_context(e, (ui, out));
        self.draw_rotation(e, (ui, out));
        self.draw_palette(e, (ui, out));
        Ok(())
    }
}
fn draw_object(
    b: &Book,
    (e, bar): (&Editor, &Bar),
    (v, out): (View, &mut [u32]),
    i: usize,
) -> R<()> {
    let o = &b.doc.pages[b.page].objects[i];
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
    Ok(())
}
impl Book<'_> {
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
