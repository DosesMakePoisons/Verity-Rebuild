//! Build the text formatting toolbar and its menus.
use super::*;

pub(super) fn toolbar(bar: &Bar, editor: &Editor<'_>, view: View) -> Result<Vec<Button>, String> {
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
            b.label.clone_from(&label);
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
