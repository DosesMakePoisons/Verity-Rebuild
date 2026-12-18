//! Paint toolbar buttons, icons and editing controls.
use super::*;

pub(super) fn paint_buttons(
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
pub(super) fn legacy_tools(e: &Editor, (v, out): (View, &mut [u32]), w: i64) -> Result<(), String> {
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
