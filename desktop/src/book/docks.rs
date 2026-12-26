//! Personal workspace state is independent of the publication and its history.
use super::*;
mod input;
mod paint;
pub(super) mod rows;
use rows::Body;
use verity_studio::panel::TABS;
const COLUMN: i64 = verity_studio::panel::COLUMN as i64;
mod sheets;
use workspace::Do;
type Pt = (i64, i64);
pub(super) const NAMES: [&str; 6] = [
    "General",
    "Type",
    "Design",
    "Dynamic",
    "Preflight",
    "Custom",
];
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) enum Panel {
    Pages,
    Inspect,
    Type,
    Arrange,
    Story,
    Output,
    Assets,
}
use Panel::*;
pub(super) const ALL: [Panel; 7] = [Pages, Inspect, Type, Arrange, Story, Output, Assets];
impl Panel {
    pub(super) fn name(self) -> &'static str {
        match self {
            Pages => "Pages",
            Inspect => "Inspect",
            Type => "Type",
            Arrange => "Align",
            Story => "Links",
            Output => "Output",
            Assets => "Assets",
        }
    }
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
enum Place {
    Left,
    Right,
    Bottom,
    Float(Pt),
}
use Place::*;
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
struct Stack {
    place: Place,
    tabs: Vec<Panel>,
    open: Option<Panel>,
}
impl Stack {
    fn remove(&mut self, id: Panel) {
        self.tabs.retain(|p| *p != id);
        if self.open == Some(id) {
            self.open = self.tabs.first().copied();
        }
    }

    fn new(place: Place, tabs: Vec<Panel>) -> Self {
        Self {
            place,
            open: tabs.first().copied(),
            tabs,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
struct Layout {
    groups: Vec<Stack>,
}
fn preset(i: usize) -> Layout {
    let (mut left, right, bottom) = match i {
        1 => (
            vec![Pages, Arrange],
            vec![Type, Inspect, Output],
            vec![Story],
        ),
        2 => (
            vec![Arrange, Pages, Story],
            vec![Inspect, Type, Output],
            vec![],
        ),
        3 => (
            vec![Pages, Type],
            vec![Story, Inspect, Arrange],
            vec![Output],
        ),
        4 => (
            vec![Pages, Arrange],
            vec![Output, Inspect, Type],
            vec![Story],
        ),
        _ => (
            vec![Pages, Story],
            vec![Inspect, Type, Arrange, Output],
            vec![],
        ),
    };
    left.push(Assets);
    let mut groups = vec![Stack::new(Left, left), Stack::new(Right, right)];
    if !bottom.is_empty() {
        groups.push(Stack::new(Bottom, bottom));
    }
    Layout { groups }
}
impl Layout {
    fn valid(&self) -> bool {
        let all: Vec<_> = self.groups.iter().flat_map(|g| g.tabs.iter()).collect();
        let valid = |g: &Stack| {
            !g.tabs.is_empty()
                && g.open.is_none_or(|id| g.tabs.contains(&id))
                && (matches!(g.place, Float(_))
                    || self.groups.iter().filter(|s| s.place == g.place).count() == 1)
        };
        all.len() == ALL.len()
            && ALL.iter().all(|p| all.contains(&p))
            && self.groups.iter().all(valid)
    }
    fn take(&mut self, id: Panel) {
        for g in &mut self.groups {
            g.remove(id);
        }
        self.groups.retain(|g| !g.tabs.is_empty());
    }
    fn dock(&mut self, id: Panel, place: Place, before: Option<Panel>) {
        self.take(id);
        if let Some(g) = self
            .groups
            .iter_mut()
            .find(|g| g.place == place && !matches!(place, Float(_)))
        {
            let i = g
                .tabs
                .iter()
                .position(|p| Some(*p) == before)
                .unwrap_or(g.tabs.len());
            g.tabs.insert(i, id);
            g.open = Some(id);
        } else {
            self.groups.push(Stack::new(place, vec![id]));
        }
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
struct Prefs {
    active: usize,
    locked: bool,
    layouts: [Layout; 6],
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            active: 0,
            locked: false,
            layouts: std::array::from_fn(preset),
        }
    }
}
#[derive(Default)]
pub(crate) struct Workspace {
    /// Panels are put away and the page has the whole window.
    pub(super) panels_hidden: bool,
    /// Pages are shown in facing pairs.
    pub(super) facing: bool,
    /// The Docket panel is showing.
    pub(super) docket_open: bool,
    pub(super) library: bool,
    prefs: Prefs,
    path: Option<PathBuf>,
    drag: Option<Drag>,
    pub(in crate::book) sheet: Option<sheets::SheetDrag>,
    scroll: [i64; 7],
}
struct Drag {
    start: Pt,
    at: Pt,
    id: Panel,
    grab: Pt,
}
impl Drag {
    fn moved(&self) -> bool {
        self.start
            .0
            .abs_diff(self.at.0)
            .max(self.start.1.abs_diff(self.at.1))
            >= 5
    }
}
impl Workspace {
    pub(crate) fn dragging(&self) -> bool {
        self.drag.is_some() || self.sheet.is_some()
    }
    pub(super) fn top_assets(&mut self) {
        self.scroll[Assets as usize] = 0;
    }
    /// The height left for pages above a bottom panel.
    pub(super) fn canvas_height(&self, v: View) -> u32 {
        if self.panels_hidden || v.size.0 < 1090 {
            return v.size.1;
        }
        self.layout()
            .groups
            .iter()
            .find(|g| g.place == Bottom)
            .map_or(v.size.1, |g| g.area(v).y as u32)
    }
    fn layout(&self) -> &Layout {
        &self.prefs.layouts[self.prefs.active]
    }
    fn layout_mut(&mut self) -> &mut Layout {
        &mut self.prefs.layouts[self.prefs.active]
    }
    pub(super) fn active(&self) -> usize {
        self.prefs.active
    }
    pub(super) fn locked(&self) -> bool {
        self.prefs.locked
    }
    pub(super) fn load(&mut self, path: PathBuf) -> R<()> {
        self.path = Some(path.clone());
        if !path.exists() {
            return Ok(());
        }
        let mut prefs: Prefs = ok(serde_json::from_slice(&ok(fs::read(&path))?))?;
        for layout in &mut prefs.layouts {
            upgrade(layout);
        }
        if prefs.active >= 6 || !prefs.layouts.iter().all(Layout::valid) {
            return Err("Invalid workspace".into());
        }
        self.prefs = prefs;
        Ok(())
    }
    fn save(&self) -> R<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let folder = path.parent().ok_or("No workspace directory")?;
        ok(fs::create_dir_all(folder))?;
        let tmp = folder.join(format!("workspace-{}.tmp", uid()));
        ok(fs::write(&tmp, ok(serde_json::to_vec_pretty(&self.prefs))?))?;
        ok(fs::rename(tmp, path))
    }
}
impl App<'_> {
    pub(crate) fn load_workspace(&mut self) {
        let Some(path) = std::env::var_os("LOCALAPPDATA") else {
            return;
        };
        if self.book.is_some()
            && let Err(err) = self
                .docks
                .load(PathBuf::from(path).join("Verity").join("workspace.json"))
        {
            self.docks.path = None;
            self.bar.message = format!("Workspace preferences ignored   {err}");
        }
    }
}
#[derive(Clone, Copy)]
struct Area {
    x: i64,
    y: i64,
    w: i64,
    h: i64,
}
impl Area {
    fn contains(self, p: Pt) -> bool {
        verity_studio::panel::contains(self.rect(), p)
    }
    fn rect(self) -> [i64; 4] {
        [self.x, self.y, self.x + self.w, self.y + self.h]
    }
}
impl Stack {
    fn area(&self, v: View) -> Area {
        let (w, h) = (i64::from(v.size.0), i64::from(v.size.1));
        let width = if self.place == Bottom && !matches!(self.open, Some(Pages | Inspect | Assets))
        {
            ((w - 612) / COLUMN).clamp(1, 3) * COLUMN
        } else if self.place == Left && self.open == Some(Pages) {
            158
        } else {
            216
        };
        let bottom = match self.open {
            None => TABS,
            Some(Story) => 124,
            _ => 220,
        };
        let (x, y, height) = match self.place {
            Left => (62, 0, h),
            Right => (w - width, 0, h),
            Bottom => ((w - width) / 2, h - h.min(bottom), h.min(bottom)),
            Float((x, y)) => {
                let height = h.min(530);
                (
                    x.clamp(0, (w - width).max(0)),
                    y.clamp(0, (h - height).max(0)),
                    height,
                )
            }
        };
        Area {
            x,
            y,
            w: width,
            h: if self.open.is_none() { TABS } else { height },
        }
    }
    fn tabs(&self, a: Area) -> Vec<(Panel, Area)> {
        let rows = if self.tabs.len() > 3 { 2 } else { 1 };
        let cols = (self.tabs.len() as i64 + rows - 1) / rows;
        self.tabs
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let col = i as i64 % cols;
                let row = i as i64 / cols;
                let x = a.x + col * a.w / cols;
                (
                    *p,
                    Area {
                        x,
                        y: a.y + row * TABS / rows,
                        w: a.x + (col + 1) * a.w / cols - x,
                        h: TABS / rows,
                    },
                )
            })
            .collect()
    }
    fn source(&self, v: View, height: i64) -> View {
        let a = self.area(v);
        View {
            size: (a.w.max(COLUMN) as u32, a.h.max(height) as u32),
            offset: (0, 0),
            scale: 100,
            ..v
        }
    }
    fn origin(&self, v: View, scroll: i64, height: i64) -> Pt {
        let a = self.area(v);
        let x = if self.open == Some(Pages) {
            a.x + (a.w - 182) / 2 - 62
        } else {
            a.x - (COLUMN - a.w).max(0) / 2
        };
        (x, a.y - scroll.clamp(0, (height - a.h).max(0)))
    }
}

impl Book<'_> {
    pub(crate) fn fitted(&self, docks: &Workspace, size: (u32, u32)) -> View {
        let h = docks.canvas_height(View::portrait(size));
        let mut result = View::portrait((size.0, h));
        result.size = size;
        if docks.facing {
            let inset = [568, 36][usize::from(docks.panels_hidden)];
            let horizontal = size.0.saturating_sub(inset) * 100 / (2 * crate::paper::SIZE.0);
            result.scale = result.scale.min(horizontal.max(30));
            self.center(docks, &mut result);
        }
        result
    }
    pub(super) fn refit(&self, docks: &Workspace, v: &mut View, old: View) {
        if old.scale == v.scale && old.offset == v.offset {
            *v = self.fitted(docks, v.size);
        }
    }
    pub(super) fn center(&self, docks: &Workspace, v: &mut View) {
        let h = v.size.1;
        v.size.1 = docks.canvas_height(*v);
        v.center_sheet();
        if docks.facing {
            v.offset.0 = self.centered_x(docks, *v);
        }
        v.size.1 = h;
    }
}
fn upgrade(layout: &mut Layout) {
    if layout.groups.iter().any(|g| g.tabs.contains(&Assets)) {
        return;
    }
    if let Some(g) = layout.groups.iter_mut().find(|g| g.tabs.contains(&Pages)) {
        g.tabs.push(Assets)
    }
}
#[cfg(test)]
mod tests;

#[cfg(test)]
impl Book<'_> {
    pub(super) fn export_point(&self, docks: &Workspace, e: &Editor, v: View) -> R<Pt> {
        let g = docks
            .layout()
            .groups
            .iter()
            .find(|g| g.open == Some(Output))
            .ok_or("Output not visible")?;
        let a = g.area(v);
        let body = self.body(Output, (e, docks), a)?;
        let (l, t) = g.origin(v, docks.scroll[Output as usize], body.buffer_height());
        let Body::Rows(grid) = body else {
            return Err("No command rows".into());
        };
        (a.y..a.y + a.h)
            .step_by(5)
            .flat_map(|y| (a.x..a.x + a.w).step_by(16).map(move |x| (x, y)))
            .find(|&(x, y)| matches!(grid.hit((x - l, y - t)), Some(Do::Export)))
            .ok_or_else(|| "Export row not visible".into())
    }
}
