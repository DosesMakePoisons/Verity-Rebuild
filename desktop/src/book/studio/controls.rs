//! Draw and activate inspector controls and the selection rail.
use super::*;

pub(super) fn description(book: &Book, object: Option<&Object>, t: &Text) -> String {
    if let Some(o) = object {
        if let Some(info) = book.info(o) {
            format!(
                "{} × {} px   /   {:.0} ppi",
                info.size.0,
                info.size.1,
                info.ppi(o)
            )
        } else {
            o.kind.clone()
        }
    } else {
        let words: usize = t
            .paragraphs
            .iter()
            .map(|p| p.text.split_whitespace().count())
            .sum();
        format!(
            "{words} words   ·   {} {}",
            t.frames.len(),
            if t.frames.len() == 1 {
                "frame"
            } else {
                "linked frames"
            }
        )
    }
}
pub(super) fn image_controls(e: &Editor, (v, out): (View, &mut [u32]), x: i64, fit: bool) {
    label(e, (v, out), ("Image placement", (x + 20, 212)), (16, true));
    for (i, name) in ["Fit", "Fill"].iter().enumerate() {
        let a = x + 20 + i as i64 * 104;
        v.rect(
            out,
            [a, 236, a + 98, 270],
            if fit == (i == 0) { 0xbce8df } else { 0xe5ebef },
        );
        label(e, (v, out), (name, (a + 36, 258)), (14, true));
    }
    label(
        e,
        (v, out),
        ("Fit keeps the whole picture.", (x + 20, 302)),
        (14, false),
    );
    label(
        e,
        (v, out),
        ("Fill crops to the frame.", (x + 20, 326)),
        (14, false),
    );
}
pub(super) fn colour_controls(
    e: &Editor,
    (v, out): (View, &mut [u32]),
    x: i64,
    object: Option<&Object>,
) -> R<()> {
    let color = if let Some(o) = object {
        o.color
    } else {
        COLORS[e.state()?.0.color as usize]
    };
    label(
        e,
        (v, out),
        (
            if object.is_some() {
                "Fill colour"
            } else {
                "Text colour"
            },
            (x + 20, 212),
        ),
        (16, true),
    );
    label(
        e,
        (v, out),
        (&format!("#{color:06X}"), (x + 152, 212)),
        (13, false),
    );
    for (i, c) in COLORS.iter().enumerate() {
        let (a, b) = chip(x, i);
        if *c == color {
            v.rect(out, [a - 3, b - 3, a + 47, b + 29], 0x00786d);
            v.rect(out, [a - 1, b - 1, a + 45, b + 27], 0xffffff);
        }
        v.rect(out, [a, b, a + 44, b + 26], *c);
    }
    Ok(())
}
pub(super) fn art_buttons(book: &Book, e: &Editor, (v, out): (View, &mut [u32]), x: i64) {
    for (i, name) in ["Undo artwork", "Redo artwork"].iter().enumerate() {
        let a = x + 20 + i as i64 * 104;
        let enabled = book.work.art.available(i == 1);
        v.rect(
            out,
            [a, 552, a + 98, 586],
            if enabled { 0xcbeee7 } else { 0xe5ebef },
        );
        label(e, (v, out), (name, (a + 7, 574)), (13, enabled));
    }
}

impl App<'_> {
    pub(super) fn apply_swatch(&mut self, n: usize) -> R<()> {
        let Some(b) = &mut self.book else {
            return Ok(());
        };
        if let Some(i) = b.selected()
            && b.check_object(i, ObjectAction::Fill).is_ok()
        {
            b.work.doc.pages[b.page].objects[i].color = COLORS[n];
        } else if b.selected().is_none() {
            self.tool(Tool::Set(Format::Color(n as u8)))?;
        }
        Ok(())
    }
}

const TOOLS: [(&str, Mode); 5] = [
    ("Type", Mode::Text),
    ("Move", Mode::Grab),
    ("Resize", Mode::Extend),
    ("Lines", Mode::Gap),
    ("Leading", Mode::Paragraph),
];
pub(super) fn rail(e: &Editor, (v, out): (View, &mut [u32]), mode: Option<transform::Pick>) {
    let select = mode.is_some();
    v.rect(out, [0, 0, 62, i64::from(v.size.1)], 0xe6edef);
    selection_tools(e, (v, out), mode);
    for (i, (name, mode)) in TOOLS.iter().enumerate() {
        let t = i as i64 * 62 + 7;
        let on = !select && e.tools.mode == *mode;
        if on {
            v.rect(out, [5, t, 57, t + 57], 0xb4e5da);
            v.rect(out, [0, t, 3, t + 57], 0x008679);
        }
        icon(v, out, t, *mode);
        label(
            e,
            (v, out),
            (
                name,
                (
                    31 - e.font.width(
                        name,
                        12,
                        Ink {
                            family: 1,
                            flags: u8::from(on),
                            ..Ink::default()
                        },
                    ) / 2,
                    t + 49,
                ),
            ),
            (12, on),
        );
    }
}
fn icon(v: View, out: &mut [u32], y: i64, m: Mode) {
    let rects: &[[i64; 4]] = match m {
        Mode::Text => &[
            [21, 11, 41, 14],
            [30, 14, 33, 31],
            [26, 30, 37, 32],
            [21, 14, 23, 18],
            [39, 14, 41, 18],
        ],
        Mode::Grab => &[
            [30, 10, 32, 33],
            [20, 20, 42, 22],
            [27, 12, 35, 14],
            [27, 29, 35, 31],
            [22, 17, 24, 25],
            [38, 17, 40, 25],
        ],
        Mode::Extend => &[
            [20, 12, 42, 14],
            [20, 29, 42, 31],
            [20, 13, 22, 30],
            [40, 13, 42, 30],
            [18, 10, 24, 16],
            [38, 27, 44, 33],
        ],
        Mode::Gap => &[
            [20, 11, 42, 13],
            [20, 30, 42, 32],
            [30, 16, 32, 27],
            [27, 16, 35, 18],
            [27, 25, 35, 27],
        ],
        Mode::Paragraph => &[
            [20, 11, 42, 13],
            [20, 16, 37, 18],
            [20, 25, 42, 27],
            [20, 30, 34, 32],
        ],
    };
    for &[l, t, r, b] in rects {
        v.rect(out, [l, t + y, r, b + y], 0x18434a);
    }
}
impl App<'_> {
    pub(super) fn rail_click(&mut self, y: i64) -> R<bool> {
        if let Some((_, cmd)) = insert::TOOLS.get((y - 443).div_euclid(36) as usize) {
            self.execute(*cmd)?;
            return Ok(true);
        }
        if let Some(tool) = rail_pick(y) {
            self.execute(workspace::Do::Pick(tool))?;
            return Ok(true);
        }
        if let Some((_, mode)) = TOOLS.get((y - 7).div_euclid(62) as usize) {
            self.execute(workspace::Do::Tool(Tool::Mode(*mode)))?;
            self.refresh("Frame tools");
        }
        Ok(true)
    }
}

pub(super) fn inspector_field(p: (i64, i64), x: i64) -> Option<usize> {
    (0..4).find(|&i| {
        inside(
            p,
            (x + 15 + (i % 2) as i64 * 105, 61 + (i / 2) as i64 * 36),
            97,
            30,
        )
    })
}

const SELECT_TOOLS: [(transform::Pick, &str); 3] = [
    (transform::Pick::Select, "Select"),
    (transform::Pick::Box, "Box"),
    (transform::Pick::Rotate, "Rotate"),
];
fn rail_pick(y: i64) -> Option<transform::Pick> {
    let i = (y - 321).div_euclid(36) as usize;
    SELECT_TOOLS.get(i).map(|t| t.0)
}

fn selection_tools(e: &Editor, (v, out): (View, &mut [u32]), mode: Option<transform::Pick>) {
    for (i, (name, _)) in insert::TOOLS.iter().enumerate() {
        let y = 443 + 36 * i as i64;
        v.rect(out, [4, y, 58, y + 33], 0xc8eee6);
        label(e, (v, out), (name, (8, y + 21)), (12, true));
    }
    for (i, (tool, name)) in SELECT_TOOLS.into_iter().enumerate() {
        let t = 321 + i as i64 * 36;
        let active = Some(tool) == mode;
        v.rect(
            out,
            [4, t, 58, t + 33],
            if active { 0xa5ead8 } else { 0xd2e0e5 },
        );
        let x = 31
            - e.font.width(
                name,
                13,
                Ink {
                    family: 1,
                    flags: 1,
                    ..Ink::default()
                },
            ) / 2;
        label(e, (v, out), (name, (x, t + 22)), (13, true));
    }
}
