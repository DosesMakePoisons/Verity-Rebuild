//! Personal workspace state is independent of the publication and its history.
use super::*;
mod input;
pub(super) mod paint;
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
pub(super) struct Workspace {
    pub(super) library: bool,
    prefs: Prefs,
    path: Option<PathBuf>,
    drag: Option<Drag>,
    pub(in crate::book) sheet: Option<sheets::SheetDrag>,
    scroll: [i64; 7],
    pub(super) palette: Option<workspace::Palette>,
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
    pub(super) fn top_assets(&mut self) {
        self.scroll[Assets as usize] = 0;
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
        if let Some(b) = &mut self.book
            && let Err(err) = b
                .docks
                .load(PathBuf::from(path).join("Verity").join("workspace.json"))
        {
            b.docks.path = None;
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
    fn contains(self, (x, y): Pt) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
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
            ((w - 612) / 244).clamp(1, 3) * 244
        } else if self.place == Left && self.open == Some(Pages) {
            158
        } else {
            216
        };
        let bottom = match self.open {
            None => 40,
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
            h: if self.open.is_none() { 40 } else { height },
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
                        y: a.y + row * 40 / rows,
                        w: a.x + (col + 1) * a.w / cols - x,
                        h: 40 / rows,
                    },
                )
            })
            .collect()
    }
    fn content_height(&self, v: View, count: usize) -> i64 {
        if self.open == Some(Output) {
            return 48 + 30 * (12 + count as i64);
        }
        if self.open == Some(Assets) {
            return assets::height(count);
        }
        if self.open == Some(Pages) && count > 8 {
            return 92 + 114 * (count as i64 / 2 + 1);
        }
        if self.open == Some(Story) && self.area(v).w >= 488 {
            return 144;
        }
        if self.area(v).w > 244 {
            return 48 + 30 * (15 / (self.area(v).w / 244) + 1);
        }
        if self.open == Some(Pages) { 457 } else { 610 }
    }
    fn source(&self, v: View, count: usize) -> View {
        let a = self.area(v);
        View {
            size: (
                a.w.max(244) as u32,
                a.h.max(self.content_height(v, count)) as u32,
            ),
            offset: (0, 0),
            scale: 100,
            ..v
        }
    }
    fn origin(&self, v: View, scroll: i64, count: usize) -> Pt {
        let a = self.area(v);
        let x = if self.open == Some(Pages) {
            a.x + (a.w - 182) / 2 - 62
        } else {
            a.x - (244 - a.w).max(0) / 2
        };
        (
            x,
            a.y - scroll.clamp(0, (self.content_height(v, count) - a.h).max(0)),
        )
    }
}

impl Book<'_> {
    pub(super) fn canvas_height(&self, v: View) -> u32 {
        if self.panels_hidden || v.size.0 < 1090 {
            return v.size.1;
        }
        self.docks
            .layout()
            .groups
            .iter()
            .find(|g| g.place == Bottom)
            .map_or(v.size.1, |g| g.area(v).y as u32)
    }
    pub(crate) fn fitted(&self, size: (u32, u32)) -> View {
        let h = self.canvas_height(View::portrait(size));
        let mut result = View::portrait((size.0, h));
        result.size = size;
        if self.facing {
            let inset = [568, 36][usize::from(self.panels_hidden)];
            let horizontal = size.0.saturating_sub(inset) * 100 / 1280;
            result.scale = result.scale.min(horizontal.max(30));
            self.center(&mut result);
        }
        result
    }
    pub(super) fn refit(&self, v: &mut View, old: View) {
        if old.scale == v.scale && old.offset == v.offset {
            *v = self.fitted(v.size);
        }
    }
    pub(super) fn center(&self, v: &mut View) {
        let h = v.size.1;
        v.size.1 = self.canvas_height(*v);
        v.center_sheet();
        if self.facing {
            v.offset.0 = self.centered_x(*v);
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
impl Book<'_> {
    fn panel_count(&self, id: Panel) -> usize {
        if id == Assets && self.docks.library {
            return self.library_rows().len() * 30 / 54;
        }
        if matches!(id, Assets | Output) {
            self.placements().len()
        } else {
            self.total()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assets_previous_layout_upgrade() {
        let mut layout = preset(0);
        layout.take(Assets);
        let old = layout.clone();
        upgrade(&mut layout);
        upgrade(&mut layout);
        assert!(layout.valid());
        layout.take(Assets);
        assert_eq!(layout, old);
    }
    #[test]
    fn dock_validates_and_reorders() {
        let mut layout = preset(0);
        layout.dock(Inspect, Right, Some(Output));
        assert_eq!(layout.groups[1].tabs, vec![Type, Arrange, Inspect, Output]);
        assert!(layout.valid());
        layout.groups[0].tabs.push(Inspect);
        assert!(!layout.valid());
        let mut layout = preset(1);
        layout.groups[0].open = Some(Output);
        assert!(!layout.valid());
    }
}
