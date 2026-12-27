//! Editable, publication-local technical blocks with retained print previews.
use super::*;
mod commands;
mod continuity;
mod runs;
use continuity::Placement;
#[cfg(test)]
pub(super) mod controls;
mod dialog;
mod formula;
mod grid;
pub(super) use grid::Grid;
mod series;
pub(super) use series::DataProof;
mod session;
mod submission;
mod target;
mod trial;
mod typeset;
const MIN_WIDTH: u32 = 20;
const MAX_WIDTH: u32 = 2000;

pub(super) use commands::{Kind, TOOLS, commands, shortcut};
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Part {
    group: String,
    index: usize,
    model: Model,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Model {
    kind: String,
    #[serde(default, skip_serializing_if = "Placement::legacy")]
    placement: Placement,
    pub(super) rows: Vec<Vec<String>>,
    widths: Vec<u32>,
    header: bool,
    borders: bool,
    color: String,
    size: u32,
    padding: u32,
    merges: Vec<[usize; 4]>,
    code: String,
    chart: String,
    #[serde(default)]
    show_data: bool,
}
fn plot() -> Model {
    let mut m = Model::new("Graph");
    m.chart = "Line".into();
    m.rows = vec![vec!["Angle".into(), "cos + sin".into()]];
    for i in 0..=18 {
        let j = i + 2;
        m.rows
            .push(vec![(5 * i).to_string(), format!("=COSD(A{j})+SIND(A{j})")]);
    }
    m
}
impl Model {
    pub(super) fn new(kind: &str) -> Self {
        if kind == "Plot" {
            return plot();
        }
        let data = if kind == "Graph" {
            vec![
                vec!["Month", "Total"],
                vec!["Jan", "12"],
                vec!["Feb", "24"],
                vec!["Mar", "18"],
            ]
        } else {
            vec![
                vec!["Item", "Count", "Rate", "Total"],
                vec!["Design", "3", "80", "=B2*C2"],
                vec!["Print", "4", "25", "=B3*C3"],
                vec!["Total", "", "", "=sum(D2:D3)"],
            ]
        };
        let widths = vec![140; data[0].len()];
        Self {
            kind: kind.into(),
            placement: if kind == "Table" {
                Placement::Together
            } else {
                Placement::Legacy
            },
            rows: data
                .into_iter()
                .map(|row| row.into_iter().map(String::from).collect())
                .collect(),
            widths,
            header: true,
            borders: true,
            color: "116966".into(),
            size: if kind == "Equation" { 22 } else { 14 },
            padding: 6,
            merges: vec![],
            code: match kind {
                "Equation" => "1/2 rho v^2",
                "Callout" => "Key finding",
                _ => "",
            }
            .into(),
            chart: "Bar".into(),
            show_data: false,
        }
    }
    fn check(&self) -> R<()> {
        let w = self.widths.len();
        let h = self.rows.len();
        if !(1..=26).contains(&w) || !(1..=500).contains(&h) {
            return Err("Use 1 to 26 columns and 1 to 500 rows".into());
        }
        if self.rows.iter().any(|r| r.len() != w) {
            return Err(format!("Use {w} cells in every row"));
        }
        if self.rows.iter().flatten().any(|cell| cell.len() > 4096) {
            return Err("Shorten each cell to 4096 bytes or less".into());
        }
        if self.code.len() > 16384 {
            return Err("Shorten the insert text to 16384 bytes or less".into());
        }
        if let Some(i) = self
            .widths
            .iter()
            .position(|w| !(MIN_WIDTH..=MAX_WIDTH).contains(w))
        {
            let column = char::from(b'A' + i as u8);
            return Err(format!(
                "Column {column} width must be {MIN_WIDTH} to {MAX_WIDTH}"
            ));
        }
        if self.color.len() != 6
            || !self.color.bytes().all(|b| b.is_ascii_hexdigit())
            || !(6..=48).contains(&self.size)
            || self.padding > 24
        {
            return Err("Check insert formatting".into());
        }
        validate_merges(self, h, w)?;
        Ok(())
    }
}

impl Part {
    fn count_start<'a>(&'a self, groups: &mut BTreeMap<&'a str, (&'a Model, usize)>) -> R<()> {
        let (model, starts) = groups.entry(&self.group).or_insert((&self.model, 0usize));
        if *model != &self.model {
            return Err("Inconsistent insert parts".into());
        }
        *starts += usize::from(self.index == 0);
        Ok(())
    }
    pub(super) fn reading_source(&self) -> Option<(&str, &str)> {
        (self.index == 0).then_some((&self.model.kind, &self.model.code))
    }
    pub(super) fn is_bar(&self) -> bool {
        self.model.chart == "Bar"
    }
    pub(super) fn reading_grid(&self) -> R<Grid> {
        Grid::legacy(&self.model)
    }
    pub(super) fn is_equation(&self) -> bool {
        self.model.kind == "Equation" && self.index == 0
    }
    pub(super) fn separate(&mut self) {
        self.group = uid();
        self.index = 0;
    }
}
impl<'a> Book<'a> {
    fn page_inserts(&self, page: usize) -> impl Iterator<Item = &Part> {
        self.work.doc.pages[page]
            .objects
            .iter()
            .filter_map(|o| o.insert.as_deref())
    }
    // The first part supplies every row. Other parts are print continuations.
    pub(super) fn check_reading_parts(&self, pages: &[usize]) -> R<()> {
        let mut groups = BTreeMap::new();
        for part in pages.iter().flat_map(|&page| self.page_inserts(page)) {
            part.count_start(&mut groups)?;
        }
        if self
            .work
            .paging
            .order
            .iter()
            .filter(|p| !pages.contains(p))
            .flat_map(|&page| self.page_inserts(page))
            .any(|part| groups.contains_key(part.group.as_str()))
        {
            return Err("Include the entire multi-page insert".into());
        }
        if groups.values().any(|(_, starts)| *starts != 1) {
            return Err("Missing or ambiguous first insert part".into());
        }
        Ok(())
    }
    pub(super) fn insert_parts(&self, group: &str) -> Vec<(usize, usize)> {
        let mut parts = self
            .work
            .paging
            .order
            .iter()
            .flat_map(|&n| {
                self.work.doc.pages[n]
                    .objects
                    .iter()
                    .filter_map(move |o| Some((n, o.insert.as_ref()?)))
            })
            .filter(|(_, p)| p.group == group)
            .map(|(n, p)| (p.index, n))
            .collect::<Vec<_>>();
        parts.sort_unstable();
        parts
    }
    pub(super) fn insert_selected(&self) -> bool {
        self.object_target(ObjectAction::EditInsert).is_ok()
    }
}
// A short per-book cache keeps zoomed tables legible without resampling on every caret blink.
type Raster = BTreeMap<String, image::RgbaImage>;
#[derive(Default)]
pub(super) struct Preview(std::cell::RefCell<std::collections::VecDeque<(u32, u32, Raster)>>);
impl Preview {
    fn scaled<'a>(
        &'a self,
        (all, id): (&'a Raster, &str),
        [x, y, w, h]: [i64; 4],
        v: View,
    ) -> R<std::cell::Ref<'a, Raster>> {
        let img = all.get(id).ok_or("Lost technical insert preview")?;
        let (l, t) = v.screen(x, y);
        let (r, b) = v.screen(x + w, y + h);
        let scale = ((r - l) as f64 / img.width() as f64)
            .min((b - t) as f64 / img.height() as f64)
            .min(1.);
        let width = ((img.width() as f64 * scale).round() as u32).max(1);
        let height = ((img.height() as f64 * scale).round() as u32).max(1);
        let hit = self
            .0
            .borrow()
            .iter()
            .position(|(w, h, images)| *w == width && *h == height && images.contains_key(id));
        let index = hit.unwrap_or_else(|| {
            let preview = image::imageops::thumbnail(img, width, height);
            let mut cache = self.0.borrow_mut();
            cache.truncate(5);
            cache.push_front((width, height, BTreeMap::from([(id.to_owned(), preview)])));
            0
        });
        Ok(std::cell::Ref::map(self.0.borrow(), |items| {
            &items[index].2
        }))
    }
}
pub(super) fn foreground(
    b: &Book,
    target: (View, &mut [u32]),
    n: usize,
    interactive: bool,
) -> R<()> {
    let (v, out) = target;
    let page = &b.work.doc.pages[n];
    let selected = b.selected();
    for (i, o) in page
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.insert.is_some())
    {
        let key = o.asset.as_ref().ok_or("Missing insert")?;
        let scaled = b
            .pictures
            .prints
            .scaled((&b.pictures.images, key), o.rect, v)?;
        let cmd = crate::display::Command::Image {
            asset: key.clone(),
            rect: o.rect,
            fit: true,
        };
        paint_artwork(
            cmd,
            (v, out),
            &scaled,
            (
                interactive && selected == Some(i),
                transform::angle(page, &o.id, false),
            ),
        )?;
    }
    Ok(())
}
fn validate_merges(m: &Model, h: usize, w: usize) -> R<()> {
    let mut seen = std::collections::BTreeSet::new();
    for &[r, c, y, x] in &m.merges {
        if y == 0
            || x == 0
            || r.saturating_add(y) > h
            || c.saturating_add(x) > w
            || (m.header && r == 0 && y > 1)
        {
            return Err("Split merged cells before changing header or grid size".into());
        }
        if (r..r + y).any(|i| (c..c + x).any(|j| !seen.insert((i, j)))) {
            return Err("Overlapping merges".into());
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(super) fn proof(m: &Model) -> R<Vec<(Vec<u8>, i64)>> {
    Ok(typeset::compose(m)?
        .into_iter()
        .map(|p| (p.png, p.h))
        .collect())
}
