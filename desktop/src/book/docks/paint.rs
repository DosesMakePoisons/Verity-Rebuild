use super::*;
use studio::label;
use transform::context::Choice;
type Row = (String, Option<Do>);
fn action(s: &str, a: Do) -> Row {
    (s.into(), Some(a))
}
fn heading(s: &str) -> Row {
    (s.into(), None)
}
impl Book<'_> {
    pub(in crate::book) fn draw_docks(&self, e: &Editor, target: (View, &mut [u32])) -> R<()> {
        let (v, out) = target;
        for group in &self.docks.layout().groups {
            self.panel(e, (v, out), group)?;
        }
        if let Some(d) = &self.docks.drag
            && d.moved()
        {
            drop_hint(e, (v, out), d);
        }
        Ok(())
    }
    fn panel(&self, e: &Editor, (v, out): (View, &mut [u32]), g: &Stack) -> R<()> {
        let a = g.area(v);
        v.rect(out, [a.x - 1, a.y, a.x + a.w + 1, a.y + a.h + 2], 0x9aaeb6);
        v.rect(out, a.rect(), 0xf8fafb);
        if let Some(id) = g.open {
            let count = self.panel_count(id);
            let source = g.source(v, count);
            let mut pixels = vec![0xf8fafb; (source.size.0 * source.size.1) as usize];
            self.content(e, (source, &mut pixels), id)?;
            let origin = g.origin(v, self.docks.scroll[id as usize], count);
            copy((v, out), a, origin, &pixels);
            sheets::paint(self, e, (v, out), (g, origin, source));
            scrollbar((v, out), a, a.y - origin.1, g.content_height(v, count));
        }
        for (id, tab) in g.tabs(a) {
            tab_label(e, (v, out), tab, (id, g.open == Some(id)));
        }
        Ok(())
    }
    fn content(&self, e: &Editor, (v, out): (View, &mut [u32]), id: Panel) -> R<()> {
        if id == Assets && !self.docks.library {
            assets::paint(self, e, (v, out));
            return Ok(());
        }
        if id == Pages {
            return studio::navigator(self, e, (v, out));
        }
        if id == Inspect {
            return self.inspector(e, (v, out));
        }
        for (i, (text, cmd)) in self.rows(id, e)?.iter().enumerate() {
            let cols = i64::from(v.size.0) / 244;
            let y = 48 + i as i64 / cols * 30;
            let x = (i as i64 % cols) * 244;
            v.rect(
                out,
                [x + 18, y, x + 226, y + 26],
                [0xf8fafb, 0xe6eef1][usize::from(cmd.is_some())],
            );
            label(e, (v, out), (text, (x + 23, y + 18)), (14, cmd.is_none()));
        }
        Ok(())
    }
    pub(super) fn rows(&self, id: Panel, e: &Editor) -> R<Vec<Row>> {
        use Do::Deselect;
        let text = !self.transform.enabled && self.selected().is_none();
        let mut rows = vec![];
        match id {
            Assets => return Ok(self.library_rows()),
            Type if text => {
                let (ink, f) = e.state()?;
                rows.push(heading(&format!(
                    "{}    /    {}",
                    crate::font::FAMILIES[ink.family as usize].0,
                    bar::mode_name(f.composition)
                )));
                rows.extend(type_rows());
            }
            Type => rows.push(action("Return to type", Deselect)),
            Arrange => rows.extend(arrange_rows()),
            Story => {
                let t = &self.doc.stories[self.active];
                rows.push(heading("Story thread"));
                rows.push(heading(&format!(
                    "{} paragraphs    {} frames",
                    t.paragraphs.len(),
                    t.frames.len()
                )));
                rows.extend(
                    t.frames
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| self.order.contains(&f.page))
                        .map(|p| frame_row(self, p)),
                );
            }
            Output => return self.output_rows(e),
            _ => {}
        }
        Ok(rows)
    }
    fn story_overflow(&self, i: usize, e: &Editor) -> R<bool> {
        match &self.editors[i] {
            Some(item) => item.overset(),
            None => e.overset(),
        }
    }
    fn output_rows(&self, e: &Editor) -> R<Vec<Row>> {
        let missing = self
            .doc
            .pages
            .iter()
            .flat_map(|p| &p.objects)
            .filter_map(|o| o.asset.as_ref())
            .filter(|id| !self.images.contains_key(*id))
            .count();
        let mut rows = vec![
            heading("Publication checks"),
            heading(&format!(
                "{} pages    {} images",
                self.total(),
                self.images.len()
            )),
            heading(&format!("Missing images    {missing}")),
        ];
        rows.extend(asset_warnings(self));
        rows.extend(page_warnings(self));
        let mut count = 0;
        let mut overset = vec![];
        for i in 0..self.editors.len() {
            overset.push(
                self.doc.stories[i]
                    .frames
                    .iter()
                    .any(|f| self.order.contains(&f.page))
                    && self.story_overflow(i, e)?,
            );
        }
        for (i, _) in overset.iter().enumerate().filter(|(_, v)| **v) {
            let n = self.doc.stories[i]
                .frames
                .iter()
                .rev()
                .find(|f| self.order.contains(&f.page))
                .ok_or("No frame")?
                .page;
            rows.push(action(
                &format!("Overset    /    Page {}", self.number(n)),
                Do::Visit(n),
            ));
            count += 1;
        }
        if count == 0 {
            rows.push(heading("No overset stories"));
        }
        rows.extend([
            action("Preview publication", Do::Preview),
            heading("PNG    /    1280 x 1680"),
            action("Export all pages", Do::Export),
            action("Save a copy...", Do::SaveAs),
        ]);
        Ok(rows)
    }
}
pub(in crate::book) fn type_rows() -> Vec<Row> {
    use verity_door::story::Alignment::*;
    vec![
        action("Line gap and height", Do::Tool(Tool::Mode(Mode::Gap))),
        action("Paragraph leading", Do::Tool(Tool::Mode(Mode::Paragraph))),
        action("Cycle story composer", Do::Cycle),
        action("Indent first line", Do::Indent(false)),
        action("Outdent first line", Do::Indent(true)),
        action("Reset indents", Do::Tool(Tool::Set(Format::ResetIndents))),
        heading("Paragraph alignment"),
        action("Align text left", Do::Tool(Tool::Set(Format::Align(Start)))),
        action("Center text", Do::Tool(Tool::Set(Format::Align(Centre)))),
        action("Align text right", Do::Tool(Tool::Set(Format::Align(End)))),
        action(
            "Justify text",
            Do::Tool(Tool::Set(Format::Align(Justified))),
        ),
        action("Justify story", Do::Justify),
        action("Fit title", Do::FitTitle),
    ]
}
pub(in crate::book) fn arrange_rows() -> Vec<Row> {
    let mut rows = vec![
        heading("Transform selection"),
        action("Select tool", Do::Pick(transform::Pick::Select)),
        action("Box select", Do::Pick(transform::Pick::Box)),
        action("Rotate...", Do::Transform(Choice::Rotate)),
        action("Rotate 90 clockwise", Do::Transform(Choice::Turn(900))),
        action(
            "Rotate 90 counterclockwise",
            Do::Transform(Choice::Turn(-900)),
        ),
        action("Reset rotation", Do::Transform(Choice::Straighten)),
        heading("Align to selection or page"),
    ];
    for (i, name) in [
        "Align left",
        "Center horizontally",
        "Align right",
        "Align top",
        "Center vertically",
        "Align bottom",
    ]
    .iter()
    .enumerate()
    {
        rows.push(action(name, Do::Transform(Choice::Align(i))));
    }
    rows
}
fn tab_label(e: &Editor, (v, out): (View, &mut [u32]), a: Area, (id, on): (Panel, bool)) {
    let [l, t, r, b] = a.rect();
    v.rect(
        out,
        [l, t, r - 1, b - 1],
        if on { 0xc8eee6 } else { 0xe1eaee },
    );
    if on {
        v.rect(out, [l, b - 3, r - 1, b], 0x008679);
    }
    let name = id.name();
    let width = e.font.width(
        name,
        11,
        Ink {
            family: 1,
            flags: 1,
            ..Ink::default()
        },
    );
    label(
        e,
        (v, out),
        (name, (l + (a.w - width) / 2, t + a.h / 2 + 5)),
        (13, true),
    );
}
fn copy((v, out): (View, &mut [u32]), a: Area, (x, y): Pt, pixels: &[u32]) {
    let left = x.max(a.x).max(0);
    let stride = a.w.max(244);
    let right = (x + stride).min(a.x + a.w).min(i64::from(v.size.0));
    if right <= left {
        return;
    }
    for row in a.y + 40..(a.y + a.h).min(i64::from(v.size.1)) {
        let start = (row * i64::from(v.size.0) + left) as usize;
        let from = ((row - y) * stride + left - x) as usize;
        let n = (right - left) as usize;
        out[start..start + n].copy_from_slice(&pixels[from..from + n]);
    }
}
fn scrollbar((v, out): (View, &mut [u32]), a: Area, scroll: i64, height: i64) {
    if a.h >= height {
        return;
    }
    let x = a.x + a.w - 5;
    let top = a.y + 40 + scroll * (a.h - 40) / (height - 40);
    v.rect(
        out,
        [x, top, x + 3, top + (a.h - 40).pow(2) / (height - 40)],
        0x7eabb1,
    );
}
fn drop_hint(e: &Editor, (v, out): (View, &mut [u32]), d: &Drag) {
    let (w, h) = (i64::from(v.size.0), i64::from(v.size.1));
    let (x, y) = d.at;
    let (area, name) = match d.destination(v) {
        Left => ([62, 0, 306, h], "Dock left"),
        Right => ([w - 244, 0, w, h], "Dock right"),
        Bottom => ([w / 2 - 122, h - 255, w / 2 + 122, h], "Dock below"),
        Float(_) => ([x - 80, y - 18, x + 80, y + 18], "Float panel"),
    };
    let [l, t, r, b] = area;
    v.rect(out, [l, t, r, t + 36], 0x9ce8d6);
    v.rect(out, [l, t, l + 3, b], 0x008679);
    label(e, (v, out), (name, (l + 14, t + 24)), (15, true));
}

fn frame_row(book: &Book, (i, f): (usize, &Room)) -> Row {
    action(
        &format!("Frame {}    /    Page {}", i + 1, book.number(f.page)),
        Do::Story(i),
    )
}

fn page_warnings(b: &Book) -> Vec<Row> {
    let mut warnings = vec![];
    for (i, t) in b.doc.stories.iter().enumerate() {
        let Some(n) = t
            .frames
            .iter()
            .find(|f| b.order.contains(&f.page))
            .map(|f| f.page)
        else {
            continue;
        };
        if b.shared_link(i).is_some() && b.projection(i).is_err() {
            warnings.push(action(
                &format!("Check linked text   /   {}", b.number(n)),
                Do::Visit(n),
            ))
        }
        let broken = t.frames.iter().any(|f| !b.order.contains(&f.page));
        let link = matches!(
            b.role(t),
            Some(fields::Role::Reference(..) | fields::Role::Paragraph(..) | fields::Role::Running)
        ) || b.has_inline(i);
        if link && b.field(i).is_err() {
            warnings.push(action(
                &format!("Check reference   /   {}", b.number(n)),
                Do::Visit(n),
            ))
        }
        if broken {
            warnings.push(action(
                &format!("Thread page removed   /   {}", b.number(n)),
                Do::Visit(n),
            ))
        }
    }
    warnings
}

fn asset_warnings(b: &Book) -> Vec<Row> {
    b.placements()
        .into_iter()
        .filter_map(|(n, i)| {
            let o = &b.doc.pages[n].objects[i];
            let ppi = b.info(o)?.ppi(o);
            (ppi < 300.).then(|| {
                action(
                    &format!("Low PPI   /   {:.0}   ·   Page {}", ppi, b.number(n)),
                    Do::Asset(assets::Action::Jump(n, i)),
                )
            })
        })
        .collect()
}
