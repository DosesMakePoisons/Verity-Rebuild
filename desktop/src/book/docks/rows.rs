//! Dock content and commands, shared with command search and pointer input.
use super::*;
use transform::context::Choice;
type Row = (String, Option<Do>);
fn action(s: &str, a: Do) -> Row {
    (s.into(), Some(a))
}
fn heading(s: &str) -> Row {
    (s.into(), None)
}
impl Book<'_> {
    pub(super) fn body(&self, id: Panel, (e, docks): (&Editor, &Workspace), a: Area) -> R<Body> {
        use Do::Deselect;
        let text = !self.transform.enabled && self.selected().is_none();
        let mut rows = vec![];
        match id {
            Pages => return Ok(Body::Sheets(sheets::height(self, docks))),
            Assets if !docks.library => {
                return Ok(Body::Images(self.work.placements()));
            }
            Inspect => return Ok(Body::Inspector),
            Assets => rows = self.library_rows(),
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
                let t = &self.work.doc.stories[self.active];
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
                        .filter(|(_, f)| self.work.paging.order.contains(&f.page))
                        .map(|p| frame_row(self, p)),
                );
            }
            Output => rows = self.output_rows(e)?,
        }
        Ok(Body::Rows(verity_studio::PanelRows::new(
            rows,
            a.w,
            a.h,
            docks.scroll[id as usize],
        )))
    }
    fn story_overflow(&self, i: usize, e: &Editor) -> R<bool> {
        match &self.editors[i] {
            Some(item) => item.overset(),
            None => e.overset(),
        }
    }
    fn output_rows(&self, e: &Editor) -> R<Vec<Row>> {
        let missing = self
            .work
            .doc
            .pages
            .iter()
            .flat_map(|p| &p.objects)
            .filter_map(|o| o.asset.as_ref())
            .filter(|id| !self.pictures.images.contains_key(*id))
            .count();
        let mut rows = vec![
            heading("Publication checks"),
            heading(&format!(
                "{} pages    {} images",
                self.work.total(),
                self.pictures.images.len()
            )),
            heading(&format!("Missing images    {missing}")),
        ];
        rows.extend(asset_warnings(self));
        rows.extend(page_warnings(self));
        let mut count = 0;
        let mut overset = vec![];
        for i in 0..self.editors.len() {
            overset.push(
                self.work.doc.stories[i]
                    .frames
                    .iter()
                    .any(|f| self.work.paging.order.contains(&f.page))
                    && self.story_overflow(i, e)?,
            );
        }
        for (i, _) in overset.iter().enumerate().filter(|(_, v)| **v) {
            let n = self.work.doc.stories[i]
                .frames
                .iter()
                .rev()
                .find(|f| self.work.paging.order.contains(&f.page))
                .ok_or("No frame")?
                .page;
            rows.push(action(
                &format!("Overset    /    Page {}", self.work.number(n)),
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
        // Stored dockets are independent of the legacy artwork reading sequence.
        rows.push(heading("Dockets (read only)"));
        for entry in verity_studio::pages::dockets::ordered(&self.work.live.document) {
            let (_, facts) = entry.map_err(|reason| reason.sentence())?;
            let ink = Ink {
                family: 1,
                flags: 1,
                color: 10,
                ..Ink::default()
            };
            rows.push((assets::short(e, (12, ink), &facts.name, 198), None));
        }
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
fn frame_row(book: &Book, (i, f): (usize, &Room)) -> Row {
    action(
        &format!("Frame {}    /    Page {}", i + 1, book.work.number(f.page)),
        Do::Story(i),
    )
}

pub(in crate::book) fn page_warnings(b: &Book) -> Vec<Row> {
    let mut warnings = vec![];
    for (i, t) in b.work.doc.stories.iter().enumerate() {
        let Some(n) = t
            .frames
            .iter()
            .find(|f| b.work.paging.order.contains(&f.page))
            .map(|f| f.page)
        else {
            continue;
        };
        if b.work.shared_link(i).is_some() && b.projection(i).is_err() {
            warnings.push(action(
                &format!("Check linked text   /   {}", b.work.number(n)),
                Do::Visit(n),
            ))
        }
        let broken = t
            .frames
            .iter()
            .any(|f| !b.work.paging.order.contains(&f.page));
        let link = matches!(
            b.work.role(t),
            Some(
                fields::Role::Equation(_)
                    | fields::Role::Reference(..)
                    | fields::Role::Paragraph(..)
                    | fields::Role::Running
            )
        ) || b.work.has_inline(i);
        if link && b.field(i).is_err() {
            warnings.push(action(
                &format!("Check reference   /   {}", b.work.number(n)),
                Do::Visit(n),
            ))
        }
        if broken {
            warnings.push(action(
                &format!("Thread page removed   /   {}", b.work.number(n)),
                Do::Visit(n),
            ))
        }
    }
    warnings
}

fn asset_warnings(b: &Book) -> Vec<Row> {
    b.work
        .placements()
        .into_iter()
        .filter_map(|(n, i)| {
            let o = &b.work.doc.pages[n].objects[i];
            let ppi = b.info(o)?.ppi(o);
            (ppi < 300.).then(|| {
                action(
                    &format!("Low PPI   /   {:.0}   ·   Page {}", ppi, b.work.number(n)),
                    Do::Asset(assets::Action::Jump(n, i)),
                )
            })
        })
        .collect()
}

pub(super) enum Body {
    Rows(verity_studio::PanelRows<Do>),
    Sheets(i64),
    Images(Vec<(usize, usize)>),
    Inspector,
}
impl Body {
    pub(super) fn height(&self) -> i64 {
        match self {
            Self::Rows(grid) => grid.content_height(),
            Self::Sheets(h) => *h,
            Self::Images(list) => assets::height(list.len()),
            Self::Inspector => 610,
        }
    }
    // Row panels draw only the visible lines. Other panels scroll a full bitmap.
    pub(super) fn buffer_height(&self) -> i64 {
        if matches!(self, Self::Rows(_)) {
            0
        } else {
            self.height()
        }
    }
}
