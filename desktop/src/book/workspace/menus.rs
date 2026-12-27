//! Build command rows and the quick toolbar.
use super::*;

pub(super) fn commands(b: &Book, docks: &Workspace, width: i64) -> Vec<Item> {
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
    if let Some(label) = edit_status::retry_control(b) {
        button(label, 98, Do::RetryEdit, true);
        if b.can_withdraw() {
            button("Undo pending edit  F4", 166, Do::UndoPending, true);
        }
    } else if let Some(visit) = &b.viewing.missed_visit {
        use pages::Choice::*;
        let action = |choice| Do::FollowUp(visit.request, choice);
        button("Visit page again", 130, action(Again), true);
        button("Stay here", 85, action(Stay), false);
        if visit
            .undo
            .as_ref()
            .is_some_and(|proof| proof.available(&b.work.art))
        {
            button("Undo page addition", 148, action(Undo), false);
        }
        button("Save", 60, Do::Save, false);
        return list;
    } else {
        button("Find  Ctrl+K", 98, Do::Palette(Picker::Commands("")), false);
    }
    for (i, name) in docks::NAMES.iter().enumerate() {
        let w = if compact {
            [65, 44, 56, 69, 71, 61][i]
        } else {
            [81, 60, 72, 81, 83, 74][i]
        };
        button(name, w, Do::Preset(i), docks.active() == i);
    }
    button(
        if docks.locked() { "Unlock" } else { "Lock" },
        58,
        Do::Lock,
        docks.locked(),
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
            on: matches!(action, Do::Spreads) && docks.facing,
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
        on: !docks.panels_hidden,
    });
    list.push(Item {
        x: width - 119,
        w: 103,
        text: "Export PNG".into(),
        action: Do::Export,
        on: true,
    });
    if b.docket_access() == crate::editing::docket::Access::CancelOnly {
        // Hide Retry without moving a different action under the pointer.
        list.retain(|item| !matches!(item.action, Do::RetryEdit));
    }
    list
}
pub(super) fn footer(b: &Book, docks: &Workspace, e: &Editor) -> Vec<Item> {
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
            _ => (40, 76, b.folio(docks)),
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
        on: docks.facing,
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
        on: docks.docket_open,
    });
    list
}

pub(super) fn row_at(a: &App, b: &Book, y: i64) -> Option<Vec<Item>> {
    let width = i64::from(a.view.size.0);
    if y < i64::from(bar::STRIP) {
        return Some(a.bar.proof.map_or_else(
            || commands(b, &a.docks, width),
            |n| proof_row(b, &a.docks, n),
        ));
    }
    if y >= i64::from(a.view.size.1 + bar::MAGAZINE_HEIGHT) {
        return Some(footer(b, &a.docks, &a.editor));
    }
    let i = b.selected()?;
    Some(if (82..122).contains(&y) {
        object_row(b, i)
    } else {
        vec![]
    })
}
pub(super) fn object_row(b: &Book, i: usize) -> Vec<Item> {
    use ObjectAction::*;
    let mut actions = vec![
        (
            "Undo artwork",
            Do::Artwork(false),
            b.work.art.available(false),
        ),
        (
            "Redo artwork",
            Do::Artwork(true),
            b.work.art.available(true),
        ),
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
            b.work.doc.pages[b.page].objects[i].picture(),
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

pub(super) fn quick(b: &Book, width: i64) -> Vec<(i64, Item)> {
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
pub(super) fn draw_quick(
    b: &Book,
    e: &Editor,
    (v, out): (View, &mut [u32]),
    hover: Option<(i64, i64)>,
) {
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
