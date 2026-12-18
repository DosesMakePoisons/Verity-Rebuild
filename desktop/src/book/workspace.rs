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
fn commands(b: &Book, width: i64) -> Vec<Item> {
    let mut list = vec![];
    let mut x = 148;
    let compact = width < 1260;
    let mut button = |name: &str, w: i64, action, on| {
        list.push(Item {
            x,
            w,
            text: name.into(),
            action,
            on,
        });
        x += 3 + w;
    };
    button("File", 46, Do::Palette(Picker::File), false);
    button("Find  Ctrl+K", 98, Do::Palette(Picker::Commands("")), false);
    for (i, name) in docks::NAMES.iter().enumerate() {
        let w = if compact {
            [65, 44, 56, 69, 71, 61][i]
        } else {
            [81, 60, 72, 81, 83, 74][i]
        };
        button(name, w, Do::Preset(i), b.docks.active() == i);
    }
    button(
        if b.docks.locked() { "Unlock" } else { "Lock" },
        58,
        Do::Lock,
        b.docks.locked(),
    );
    button("Reset", 50, Do::Reset, false);
    if width >= 1240 {
        button("Save layout", 90, Do::SaveLayout, false);
    }
    use docks::Panel::*;
    for (label, panel) in [
        ("Pages", Pages),
        ("Inspect", Inspect),
        ("Type panel", Type),
        ("Align", Arrange),
        ("Links", Story),
        ("Output", Output),
        ("Assets", Assets),
    ] {
        let left = list.last().map_or(0, |item| item.x + item.w + 5);
        if left + 83 > width - 298 {
            break;
        }
        list.push(Item {
            x: left,
            w: 83,
            text: label.into(),
            action: Do::Show(panel),
            on: false,
        });
    }
    let start = list.last().unwrap().x + list.last().unwrap().w + 12;
    for (i, (name, action)) in [
        ("Open", Do::Open),
        ("Save", Do::Save),
        ("Save as", Do::SaveAs),
        ("Outline", Do::Palette(Picker::Commands("outline"))),
        ("Spreads", Do::Spreads),
        ("Fit page", Do::Tool(Tool::Zoom(0))),
    ]
    .into_iter()
    .enumerate()
    {
        let x = start + 76 * i as i64;
        if x + 72 > width - 298 {
            break;
        }
        list.push(Item {
            x,
            w: 72,
            text: name.into(),
            action,
            on: matches!(action, Do::Spreads) && b.facing,
        });
    }
    list.push(Item {
        x: width - 288,
        w: 80,
        text: "Preview".into(),
        action: Do::Preview,
        on: false,
    });
    list.push(Item {
        x: width - 206,
        w: 78,
        text: "Panels".into(),
        action: Do::Panels,
        on: !b.panels_hidden,
    });
    list.push(Item {
        x: width - 119,
        w: 103,
        text: "Export PNG".into(),
        action: Do::Export,
        on: true,
    });
    list
}
fn footer(b: &Book, e: &Editor) -> Vec<Item> {
    let mut list = vec![];
    for (i, name) in ["<", "", ">"].iter().enumerate() {
        let action = match i {
            0 => Do::Step(Step::Previous),
            2 => Do::Step(Step::Next),
            _ => Do::Visit(b.visible_page()),
        };
        let (x, w, text) = match i {
            0 => (10, 30, name.to_string()),
            2 => (116, 30, name.to_string()),
            _ => (40, 76, b.folio()),
        };
        list.push(Item {
            x,
            w,
            text,
            action,
            on: i != 1,
        });
    }
    for (i, (text, bit)) in [
        ("Snap", 1),
        ("Edge", 2),
        ("Vertex", 4),
        ("Center", 8),
        ("Grid", 16),
    ]
    .into_iter()
    .enumerate()
    {
        list.push(Item {
            x: 164 + i as i64 * 62,
            w: 60,
            text: text.into(),
            action: Do::Tool(Tool::Snap(bit)),
            on: e.tools.enabled(1) && e.tools.enabled(bit),
        });
    }
    list.push(Item {
        x: 482,
        w: 88,
        text: "Spreads".into(),
        action: Do::Spreads,
        on: b.facing,
    });
    list.push(Item {
        x: 576,
        w: 72,
        text: "Fields".into(),
        action: Do::Palette(Picker::Fields),
        on: false,
    });
    list.push(Item {
        x: 654,
        w: 88,
        text: "Docket  F6".into(),
        action: Do::Docket,
        on: b.docket.open,
    });
    list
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
impl App<'_> {
    pub(crate) fn chrome_click(&mut self, (x, y): (i64, i64)) -> R<bool> {
        let Some(b) = self.book.as_ref() else {
            return Ok(false);
        };
        if self.bar.proof.is_none()
            && let Some(item) = quick(b, i64::from(self.view.size.0))
                .into_iter()
                .find(|(t, c)| (*t..*t + 27).contains(&y) && c.contains(x))
        {
            self.execute(item.1.action)?;
            return Ok(true);
        }
        if !b.transform.enabled && (43..75).contains(&y) && x < 84 && b.selected().is_none() {
            self.enter_select();
            return Ok(true);
        }
        if b.transform.enabled && (40..i64::from(bar::MAGAZINE_HEIGHT)).contains(&y) {
            self.transform_click((x, y))?;
            return Ok(true);
        }
        let Some(row) = row_at(self, b, y) else {
            return Ok(false);
        };
        let Some(item) = row.into_iter().find(|c| c.contains(x)) else {
            return Ok(true);
        };
        self.execute(item.action)?;
        Ok(true)
    }
    pub(super) fn execute(&mut self, action: Do) -> R<()> {
        if matches!(action, Do::PageColor | Do::AddText) {
            self.activate_center()?;
        }
        let b = self.book.as_mut().ok_or("Open a publication")?;
        match action {
            Do::Palette(kind) => self.open_palette(kind)?,
            Do::Object(action) => self.object_action(action)?,
            Do::Insert(kind) => self.technical(Some(kind))?,
            Do::Library(cmd) => self.library_action(cmd)?,
            Do::Asset(cmd) => self.asset_action(cmd)?,
            Do::Page(cmd) => self.page_action(cmd)?,
            Do::Assign(action) => self.assign(action)?,
            Do::Mark(n) => self.mark_paragraph(n)?,
            Do::Jump(d) => self.jump_dest(d)?,
            Do::Inline(d) => self.insert_link(d)?,
            Do::Outline(i) => self.jump_heading(i)?,
            Do::Spreads => self.toggle_spreads()?,
            Do::Docket => self.toggle_docket()?,
            Do::Preset(_) | Do::Lock | Do::Reset | Do::SaveLayout | Do::Show(_) => {
                self.change_layout(action)?
            }
            Do::Pick(tool) => self.pick_tool(tool),
            Do::Transform(cmd) => self.selection_action(cmd)?,
            Do::Cycle => self.compose(None)?,
            Do::Indent(back) => self.indent(back)?,
            Do::Story(slot) => self.jump_slot(slot)?,

            Do::Open => open_dialog(b, &mut self.editor, &mut self.view)?,
            Do::Save | Do::SaveAs => {
                save_dialog(b, &self.editor, matches!(action, Do::SaveAs), &mut self.bar)?
            }
            Do::Export => export_dialog(b, &self.editor, &mut self.bar)?,
            Do::AddText => {
                b.add_text(&mut self.editor)?;
                b.publish(&self.editor)?;
                self.feedback.click = None;
                self.drag = false;
            }
            Do::PageColor => {
                choose_color(&mut b.doc.pages[b.page].paper)?;
                b.publish(&self.editor)?;
            }
            Do::Justify | Do::FitTitle if b.selected().is_some() || b.transform.enabled => {
                return Err("Select text first".into());
            }
            Do::Justify => {
                self.reveal_editor();
                let slot = self.editor.slot_index();
                self.editor.justify_story()?;
                self.sync_page(slot)?;
                self.bar.report = "Knuth-Plass · Justified story".into();
            }
            Do::FitTitle => {
                self.reveal_editor();
                let slot = self.editor.slot_index();
                self.bar.report = format!("Title fitted at {}", self.editor.title_size(None)?);
                self.sync_page(slot)?;
            }
            Do::Artwork(redo) => b.object_history(&mut self.editor, redo)?,
            Do::Deselect => self.set_mode(Mode::Text),
            Do::Visit(i) => self.visit(i)?,
            Do::Step(step) => self.navigate(step)?,
            Do::ProofPage(n) => self.bar.proof = Some(n),
            Do::Preview => self.bar.proof = self.bar.proof.is_none().then_some(b.visible_page()),
            Do::Tool(t) => self.tool(t)?,
            Do::Panels => {
                let old = b.fitted(self.view.size);
                b.panels_hidden = !b.panels_hidden;
                b.refit(&mut self.view, old);
            }
        }
        self.refresh("Studio");
        Ok(())
    }
}

fn proof_row(b: &Book, n: usize) -> Vec<Item> {
    [
        ("Back to edit", Do::Preview),
        (
            Step::Previous.labels().0,
            Do::ProofPage(b.step_from(n, Step::Previous)),
        ),
        (
            Step::Next.labels().0,
            Do::ProofPage(b.step_from(n, Step::Next)),
        ),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (name, action))| Item {
        x: 160 + i as i64 * 110,
        w: 105,
        text: name.into(),
        action,
        on: i == 0,
    })
    .collect()
}
impl App<'_> {
    pub(crate) fn proof_click(&mut self) -> R<bool> {
        if let Some(raw) = self.bar.hover
            && raw.1 < i64::from(bar::STRIP)
        {
            self.chrome_click(raw)?;
        } else {
            self.proof_link()?;
        }
        Ok(true)
    }
}
impl Book<'_> {
    fn proof(
        &self,
        e: &Editor,
        (v, out): (View, &mut [u32]),
        (n, hover): (usize, Option<(i64, i64)>),
    ) -> R<()> {
        let (w, h) = v.size;
        let full = h + bar::MAGAZINE_HEIGHT + bar::FOOT;
        let preview = View::portrait((w, full - bar::STRIP - bar::FOOT));
        let page = &mut out[(w * bar::STRIP) as usize..(w * (full - bar::FOOT)) as usize];
        let proof = self
            .check_overflow()
            .and_then(|_| self.proof_sheet(e, (preview, page), n));
        if proof.is_err() {
            page.fill(0xf8fafb);
        }
        let mut ui = Chrome {
            v: View {
                size: (w, full),
                scale: 100,
                offset: (0, 0),
                ..v
            },
            e,
            out,
            hover,
        };
        let y = i64::from(full - bar::FOOT);
        ui.v.rect(ui.out, [0, 0, i64::from(w), 40], NIGHT);
        ui.v.rect(ui.out, [0, y, i64::from(w), y + 40], NIGHT);
        ui.text("Preview", (20, 27), (20, 11, true));
        ui.row(proof_row(self, n), 0);
        ui.text(
            &format!(
                "{}     {}",
                self.folio_for(n),
                self.section(n).chars().take(45).collect::<String>()
            ),
            (520, 26),
            (15, 11, true),
        );
        if let Err(err) = proof {
            ui.text(
                &format!("Preview unavailable   /   {err}"),
                (24, 105),
                (18, 10, true),
            );
        }
        ui.text("Click contents to jump   /   Click a folio to return   /   Arrow keys to navigate   /   Esc to edit",(20,y+26),(14,11,false));
        Ok(())
    }
}

fn row_at(a: &App, b: &Book, y: i64) -> Option<Vec<Item>> {
    let width = i64::from(a.view.size.0);
    if y < i64::from(bar::STRIP) {
        return Some(
            a.bar
                .proof
                .map_or_else(|| commands(b, width), |n| proof_row(b, n)),
        );
    }
    if y >= i64::from(a.view.size.1 + bar::MAGAZINE_HEIGHT) {
        return Some(footer(b, &a.editor));
    }
    let i = b.selected()?;
    Some(if (82..122).contains(&y) {
        object_row(b, i)
    } else {
        vec![]
    })
}
fn object_row(b: &Book, i: usize) -> Vec<Item> {
    use ObjectAction::*;
    let mut actions = vec![
        ("Undo artwork", Do::Artwork(false), b.art.available(false)),
        ("Redo artwork", Do::Artwork(true), b.art.available(true)),
    ];
    actions.extend(
        b.object_actions(i)
            .map(|a| (a.label(), Do::Object(a), a != Remove)),
    );
    actions.extend([
        ("Back to type", Do::Deselect, true),
        (
            "Assets",
            Do::Show(docks::Panel::Assets),
            b.doc.pages[b.page].objects[i].picture(),
        ),
        ("Fit page", Do::Tool(Tool::Zoom(0)), false),
        ("Zoom out", Do::Tool(Tool::Zoom(-1)), false),
        ("Zoom in", Do::Tool(Tool::Zoom(1)), false),
    ]);
    actions
        .into_iter()
        .enumerate()
        .map(|(j, (name, action, on))| Item {
            x: 14 + j as i64 * 118,
            w: 116,
            text: name.into(),
            action,
            on,
        })
        .collect()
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
fn quick(b: &Book, width: i64) -> Vec<(i64, Item)> {
    let mut buttons = vec![];
    let left = if b.transform.enabled || b.selected().is_some() {
        1072
    } else {
        967
    };
    let mut group = |top: i64, items: &[(&str, Do)]| {
        let mut x = left;
        for &(name, action) in items {
            let w = name.len() as i64 * 7 + 25;

            buttons.push((
                top,
                Item {
                    x,
                    w,
                    text: name.into(),
                    action,
                    on: false,
                },
            ));
            x += w + 5;
        }
    };
    if b.transform.enabled {
        group(
            45,
            &[
                ("Rotate…", Do::Transform(Choice::Rotate)),
                ("90° left", Do::Transform(Choice::Turn(-900))),
                ("90° right", Do::Transform(Choice::Turn(900))),
                ("Straighten", Do::Transform(Choice::Straighten)),
                ("Fields", Do::Palette(Picker::Fields)),
            ],
        );
    } else if b.selected().is_none() {
        group(
            45,
            &[
                ("Fields", Do::Palette(Picker::Fields)),
                ("Inline link", Do::Palette(Picker::Commands("inline"))),
                ("Cross-reference", Do::Palette(Picker::References)),
                ("Outline", Do::Palette(Picker::Commands("outline"))),
                ("Heading", Do::Palette(Picker::Commands("heading"))),
                ("Contents", Do::Palette(Picker::Commands("contents"))),
                ("Line gap", Do::Tool(Tool::Mode(Mode::Gap))),
                ("Leading", Do::Tool(Tool::Mode(Mode::Paragraph))),
                ("Indent", Do::Indent(false)),
                ("Outdent", Do::Indent(true)),
                ("Fit title", Do::FitTitle),
                ("Justify story", Do::Justify),
            ],
        );
    }
    group(
        92,
        &[
            ("+ Text frame", Do::AddText),
            ("Place image", Do::Asset(assets::Action::Place)),
            ("Insert /", Do::Palette(Picker::Inserts)),
            ("Table", Do::Insert(insert::Kind::Table)),
            ("Page colour", Do::PageColor),
            ("Select", Do::Pick(transform::Pick::Select)),
            ("Box select", Do::Pick(transform::Pick::Box)),
            ("Rotate", Do::Pick(transform::Pick::Rotate)),
            (Step::Previous.labels().0, Do::Step(Step::Previous)),
            (Step::Next.labels().0, Do::Step(Step::Next)),
            ("Spreads", Do::Spreads),
            ("Zoom in", Do::Tool(Tool::Zoom(1))),
            ("Zoom out", Do::Tool(Tool::Zoom(-1))),
        ],
    );
    buttons.retain(|(_, item)| item.x + item.w <= width - 180);
    buttons
}
fn draw_quick(b: &Book, e: &Editor, (v, out): (View, &mut [u32]), hover: Option<(i64, i64)>) {
    for (y, c) in quick(b, v.size.0.into()) {
        let hot = hover.is_some_and(|(x, t)| c.contains(x) && (y..y + 27).contains(&t));
        v.rect(
            out,
            [c.x, y, c.x + c.w, y + 27],
            if hot { MINT } else { 0xe7eff1 },
        );
        let ink = Ink {
            family: 1,
            flags: 1,
            color: 10,
            ..Default::default()
        };
        let w = e.font.width(&c.text, 12, ink);
        e.font.label(
            (v, out),
            (&c.text, (c.x + (c.w - w) / 2, y + 18)),
            (12, ink),
        );
    }
}

impl App<'_> {
    fn toggle_spreads(&mut self) -> R<()> {
        self.activate_center()?;
        let b = self.book.as_mut().unwrap();
        b.facing = !b.facing;
        self.view = b.fitted(self.view.size);
        self.feedback.scroll = [0.; 3];
        Ok(())
    }
}
