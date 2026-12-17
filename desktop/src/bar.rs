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
fn toolbar(bar: &Bar, editor: &Editor<'_>, view: View) -> Result<Vec<Button>, String> {
    use Action::*;
    use Format::*;
    let (s, p) = editor.state()?;
    let m = editor.mixed()?;
    let size = if s.size == 0 {
        p.size.unwrap_or(Length::ZERO).count()
    } else {
        i64::from(s.size)
    };
    let mut items = vec![
        button((94, 10, 48), "Undo", Undo, false),
        button((143, 10, 48), "Redo", Redo, false),
        button(
            (204, 10, 169),
            if m.font {
                "Mixed fonts"
            } else {
                FAMILIES[s.family as usize].0
            },
            Open(Menu::Font),
            false,
        ),
        button((381, 10, 25), "-", Set(Size(size - 1)), false),
        button(
            (406, 10, 52),
            &if m.size {
                "--".to_string()
            } else {
                size.to_string()
            },
            Open(Menu::Size),
            false,
        ),
        button((458, 10, 25), "+", Set(Size(size + 1)), false),
    ];
    for (i, (t, f)) in [("B", 1), ("I", 2), ("U", 4), ("S", 8), ("Mark", 16)]
        .iter()
        .enumerate()
    {
        items.push(button(
            (497 + 34 * i as i64, 10, if *f == 16 { 50 } else { 32 }),
            t,
            Set(Flag(*f)),
            s.flags & f != 0 && m.flags & f == 0,
        ));
    }
    items.push(button((689, 10, 58), "A", Open(Menu::Color), false));
    let track = i64::from(s.tracking);
    items.push(button((755, 10, 23), "-", Set(Track(track - 1)), false));
    items.push(button(
        (778, 10, 94),
        &if m.track {
            "Track --".to_string()
        } else {
            format!("Track {:.1}", track as f32 / 10.)
        },
        Input(6),
        false,
    ));
    items.push(button((872, 10, 23), "+", Set(Track(track + 1)), false));
    items.push(button((901, 10, 49), "Clear", Set(Clear), false));
    let z = i64::from(view.size.0) - 128;
    items.push(button((z, 10, 27), "-", Zoom(-1), false));
    items.push(button(
        (z + 27, 10, 58),
        &format!("{}%", view.scale),
        Zoom(0),
        false,
    ));
    items.push(button((z + 85, 10, 27), "+", Zoom(1), false));
    for (i, a) in [
        Alignment::Start,
        Alignment::Centre,
        Alignment::End,
        Alignment::Justified,
    ]
    .into_iter()
    .enumerate()
    {
        items.push(button(
            (16 + i as i64 * 35, 71, 33),
            "",
            Set(Align(a)),
            !m.align && p.alignment == Some(a),
        ));
    }
    type Field = (Option<Length>, fn(i64) -> Format, i64);
    let fields: [Field; 6] = [
        (p.leading, Leading, 1),
        (p.first, First, 2),
        (p.start, Left, 2),
        (p.end, Right, 2),
        (p.before, Before, 1),
        (p.after, After, 1),
    ];
    for (i, (value, make, delta)) in fields.into_iter().enumerate() {
        let x = 164 + 100 * i as i64;
        let n = value.unwrap_or(Length::ZERO).count();
        items.push(button((x, 71, 23), "-", Set(make(n - delta)), false));
        items.push(button(
            (x + 23, 71, 48),
            &if m.fields[i] {
                "--".into()
            } else {
                n.to_string()
            },
            Input(i as u8),
            false,
        ));
        items.push(button((x + 71, 71, 23), "+", Set(make(n + delta)), false));
    }
    items.push(button(
        (770, 71, 96),
        "Reset indents",
        Set(ResetIndents),
        false,
    ));
    items.push(button((870, 71, 61), "Frames", Frames, !bar.hide_frames));
    items.push(button(
        (z - 27, 71, 139),
        if m.mode {
            "Mixed"
        } else {
            mode_name(p.composition)
        },
        Open(Menu::Composer),
        false,
    ));
    if editor.is_magazine() {
        for b in &mut items {
            let top = [4, 53][usize::from(b.rect[1] >= 50)];
            b.rect[1] = top;
            b.rect[3] = top + 27;
        }
    } else {
        legacy_items(&mut items, editor);
    }
    if let Some((id, value)) = &bar.field {
        mark_input(&mut items, *id, value, bar.selected);
    }
    if let Some(menu) = bar.menu {
        let (x, w, count) = match menu {
            Menu::Composer => (z - 27, 139, 3),
            Menu::Font => (204, 205, FAMILIES.len()),
            Menu::Size => (404, 82, SIZES.len()),
            Menu::Color => (689, 142, COLORS.len()),
        };
        let top = if menu == Menu::Composer {
            [104, 82][usize::from(editor.is_magazine())]
        } else if editor.is_magazine() {
            33
        } else {
            42
        };
        items.push(Button {
            rect: [x - 3, top, x + w + 3, top + 7 + 31 * count as i64],
            label: String::new(),
            action: None,
            active: false,
        });
        add_menu(&mut items, editor, menu, (x, w, top, count))?;
    }
    Ok(items)
}
fn mark_input(items: &mut [Button], id: u8, value: &str, selected: bool) {
    use Action::*;
    let label = if selected {
        value.to_owned()
    } else {
        format!("{value}|")
    };
    for b in items {
        if matches!(b.action,Input(n) if n==id) || (id == 7 && matches!(b.action, Open(Menu::Size)))
        {
            b.active = true;
            b.label = label.clone();
        }
    }
}
fn add_menu(
    items: &mut Vec<Button>,
    editor: &Editor<'_>,
    menu: Menu,
    (x, w, top, count): (i64, i64, i64, usize),
) -> Result<(), String> {
    use Action::*;
    use Format::*;
    let (s, p) = editor.state()?;
    let m = editor.mixed()?;
    let size = if s.size == 0 {
        p.size.unwrap_or(Length::ZERO).count()
    } else {
        i64::from(s.size)
    };
    for i in 0..count {
        let (label, cmd, on) = match menu {
            Menu::Composer => {
                let mode = [
                    Composition::Greedy,
                    Composition::Balanced,
                    Composition::KnuthPlass,
                ][i];
                (
                    mode_name(mode).to_string(),
                    Compose(mode),
                    !m.mode && mode == p.composition,
                )
            }
            Menu::Font => (
                FAMILIES[i].0.to_string(),
                Family(i as u8),
                i == s.family as usize,
            ),
            Menu::Size => (SIZES[i].to_string(), Size(SIZES[i]), size == SIZES[i]),
            Menu::Color => (
                [
                    "Ink", "Slate", "Blue", "Teal", "Green", "Rust", "Red", "Plum", "Ochre",
                    "Black", "Pine", "Cream", "Apricot", "Coral", "Lagoon", "Peach",
                ][i]
                    .to_string(),
                Color(i as u8),
                i == s.color as usize,
            ),
        };
        items.push(button(
            (x, top + 3 + i as i64 * 31, w),
            &label,
            Set(cmd),
            on,
        ));
    }
    Ok(())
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
fn paint_buttons(
    bar: &Bar,
    e: &Editor<'_>,
    (v, out): (View, &mut [u32]),
    items: Vec<Button>,
) -> Result<(), String> {
    use Action::*;
    use Format::*;
    let (style, _) = e.state()?;
    let mixed = e.mixed()?;
    let swatch = if mixed.color {
        0x9ca8b1
    } else {
        COLORS[style.color as usize]
    };
    for b in items {
        let [l, t, r, d] = b.rect;
        let t = t - i64::from(d - t == 27) * 2;
        let cx = (l + r) / 2;
        let hovered = bar.hover.is_some_and(|(x, y)| {
            b.contains((x, y - i64::from(e.is_magazine()) * i64::from(STRIP)))
        });
        if d - t > 31 {
            v.rect(out, [l - 1, t - 1, r + 2, d + 2], 0xbec8d2);
            v.rect(out, b.rect, 0xffffff);
            continue;
        }
        if b.active || hovered || matches!(b.action, Open(_) | Zoom(0) | Set(ResetIndents)) {
            v.rect(out, b.rect, button_color(b.active, hovered));
        }
        if let Set(Align(a)) = b.action {
            align_icon((v, out), (cx, t), a, b.active);
            continue;
        }
        let mut ink = Ink {
            family: 1,
            color: if b.active { 3 } else { 0 },
            ..Ink::default()
        };
        let mut size = if e.is_magazine() { 12 } else { 14 };
        if let Set(Flag(f)) = b.action {
            (ink, size) = flag_icon((v, out), (&b, f), mixed.flags, (ink, size));
        }
        if let Set(Family(n)) = b.action {
            ink.family = n;
            size = 16;
        }
        if let Open(Menu::Color) = b.action {
            v.rect(out, [l + 9, t + 24, l + 29, t + 27], swatch);
        }
        if let Set(Color(n)) = b.action {
            v.rect(out, [l + 10, t + 7, l + 28, t + 25], COLORS[n as usize]);
        }
        if matches!(b.action, Open(_)) {
            arrow((v, out), r, t);
        }
        if matches!(b.action, None | Input(_)) {
            size = 13;
            ink.color = 1
        }
        if matches!(b.label.as_str(), "+" | "-") {
            size = 18;
            ink.color = 1
        }
        if b.active && bar.selected && matches!(b.action, Input(_) | Open(Menu::Size)) {
            v.rect(out, [l + 3, t + 4, r - 3, d - 4], 0x98cafa);
            ink.color = 0;
        }
        let width = e.font.width(&b.label, size, ink);
        let x = match b.action {
            Set(Color(_)) => l + 38,
            Open(Menu::Font) | Set(Family(_)) => l + 10,
            Open(_) => cx - width / 2 - 8,
            _ => cx - width / 2,
        };
        e.font.label((v, out), (&b.label, (x, t + 21)), (size, ink));
    }
    Ok(())
}
fn button_color(active: bool, hovered: bool) -> u32 {
    if active {
        0xd1eee9
    } else if hovered {
        0xe3edf5
    } else {
        0xeff2f6
    }
}
fn align_icon((v, out): (View, &mut [u32]), (cx, t): (i64, i64), a: Alignment, active: bool) {
    for i in 0..4 {
        let len = if i % 2 == 0 || a == Alignment::Justified {
            19
        } else {
            12
        };
        let x = match a {
            Alignment::Start => cx - 10,
            Alignment::End => cx + 9 - len,
            _ => cx - len / 2,
        };
        let y = t + 8 + i * 5;
        v.rect(
            out,
            [x, y, x + len, y + 2],
            if active { 0x00786d } else { 0x485060 },
        );
    }
}
fn flag_icon(
    (v, out): (View, &mut [u32]),
    (b, f): (&Button, u8),
    flags: u8,
    (mut ink, mut size): (Ink, i64),
) -> (Ink, i64) {
    let [l, t, r, _] = b.rect;
    let cx = (l + r) / 2;
    if flags & f != 0 {
        v.rect(out, [l + 4, t + 1, r - 4, t + 4], 0x00786d)
    }
    if f < 16 {
        ink.family = 0;
        ink.flags = f & 3;
        size = 17
    }
    if f == 4 || f == 8 {
        let y = if f == 4 { t + 24 } else { t + 16 };
        v.rect(out, [cx - 7, y, cx + 7, y + 1], 0x252830);
    }
    if f == 16 {
        v.rect(out, [cx - 15, t + 24, cx + 15, t + 27], 0xedc350)
    }
    (ink, size)
}
fn arrow((v, out): (View, &mut [u32]), r: i64, t: i64) {
    for i in 0..4 {
        v.rect(
            out,
            [r - 16 + i, t + 14 + i, r - 9 - i, t + 15 + i],
            0x536071,
        )
    }
}
fn legacy_tools(e: &Editor, (v, out): (View, &mut [u32]), w: i64) -> Result<(), String> {
    v.rect(out, [0, 108, w, 148], 0xffffff);
    for x in [227, 442, 822] {
        v.rect(out, [x, 114, x + 1, 141], 0xd2d9e1);
    }
    let hint = tool_hint(e)?;
    e.font.label(
        (v, out),
        (hint, (836, 133)),
        (
            13,
            Ink {
                family: 1,
                color: 1,
                ..Ink::default()
            },
        ),
    );
    for y in [147] {
        v.rect(out, [0, y, w, y + 1], 0xd2d9e1)
    }
    Ok(())
}
fn legacy_items(items: &mut Vec<Button>, editor: &Editor) {
    use crate::editor::Mode as M;
    use Action::*;
    for (x, w, label, m) in [
        (14, 56, "Text", M::Text),
        (74, 65, "Grab", M::Grab),
        (143, 76, "Extend", M::Extend),
        (236, 88, "One gap", M::Gap),
        (328, 102, "Paragraph", M::Paragraph),
    ] {
        items.push(button((x, 112, w), label, Mode(m), editor.tools.mode == m));
    }
    for (x, w, label, bit) in [
        (454, 62, "Snap", 1),
        (520, 64, "Edge", 2),
        (588, 75, "Vertex", 4),
        (667, 76, "Center", 8),
        (747, 64, "Grid", 16),
    ] {
        items.push(button(
            (x, 112, w),
            label,
            Snap(bit),
            editor.tools.enabled(bit) && (bit == 1 || editor.tools.enabled(1)),
        ));
    }
}
