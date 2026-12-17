//! Editable, publication-local technical blocks with retained print previews.
use super::*;
mod formula;
mod typeset;
use workspace::Do;
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Part {
    group: String,
    index: usize,
    model: Model,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Model {
    kind: String,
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
        if !(1..=26).contains(&w)
            || !(1..=500).contains(&h)
            || self.widths.iter().any(|v| !(20..=2000).contains(v))
            || self
                .rows
                .iter()
                .any(|r| r.len() != w || r.iter().any(|s| s.len() > 4096))
            || self.code.len() > 16384
        {
            return Err("Use 1–26 columns and 1–500 rows".into());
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
    pub(super) fn separate(&mut self) {
        self.group = uid();
        self.index = 0;
    }
}
impl Object {
    pub(super) fn picture(&self) -> bool {
        self.insert.is_none() && self.asset.is_some()
    }
}
impl<'a> Book<'a> {
    pub(super) fn insert_parts(&self, group: &str) -> Vec<(usize, usize)> {
        let mut parts = self
            .order
            .iter()
            .flat_map(|&n| {
                self.doc.pages[n]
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
    pub(super) fn install(&mut self, e: &Editor<'a>, model: Model, group: String) -> R<()> {
        let prints = typeset::compose(&model)?;
        let pictures = prints
            .into_iter()
            .map(|p| Ok((decode(&p.png)?, p)))
            .collect::<R<Vec<_>>>()?;
        self.publish(e)?;
        let mut parts = self.insert_parts(&group);
        let start = parts.first().map_or(self.page, |p| p.1);
        if parts.is_empty() {
            parts.push((0, start))
        }
        self.grow_parts(e, &mut parts, pictures.len())?;
        for &(_, n) in parts.iter().skip(pictures.len()) {
            remove_part(&mut self.doc.pages[n], &group)
        }
        self.leave_select();
        self.selected = None;
        for (index, ((image, info), p)) in pictures.into_iter().enumerate() {
            let n = parts[index].1;
            let key = uid();
            self.images.insert(key.clone(), image);
            self.metadata.insert(key.clone(), info);
            self.doc.assets.insert(key.clone(), STANDARD.encode(p.png));
            let part = Part {
                group: group.clone(),
                index,
                model: model.clone(),
            };
            let i = upsert(&mut self.doc.pages[n], part, key, p.h);
            self.selected = (n == self.page).then_some(i).or(self.selected);
        }
        self.previews.borrow_mut().fill(None);
        self.publish(e)
    }
    fn grow_parts(
        &mut self,
        e: &Editor<'a>,
        parts: &mut Vec<(usize, usize)>,
        count: usize,
    ) -> R<()> {
        if parts.len() >= count {
            return Ok(());
        }
        let mut seq = self.sequence();
        let last = parts.last().unwrap().1;
        let mut at = self.insertion(&seq, last, true);
        while parts.len() < count {
            let new = self.create_page(e, last, false)?;
            seq.pages.insert(at, new);
            at += 1;
            parts.push((parts.len(), new));
        }
        self.doc.pages[0].sequence = Some(seq);
        self.reset_order()
    }
    pub(super) fn insert_selected(&self) -> bool {
        self.single_art()
            .is_some_and(|i| self.doc.pages[self.page].objects[i].insert.is_some())
    }
}
fn upsert(page: &mut Page, part: Part, key: String, h: i64) -> usize {
    let objects = &mut page.objects;
    let i = objects
        .iter()
        .position(|o| o.insert.as_ref().is_some_and(|p| p.group == part.group))
        .unwrap_or(objects.len());
    if i == objects.len() {
        objects.push(Object {
            insert: None,
            photo: Default::default(),
            id: uid(),
            kind: part.model.kind.clone(),
            asset: None,
            color: 0,
            fit: true,
            rect: [44, 64, 552, h.max(8)],
        });
    }
    let o = &mut objects[i];
    o.asset = Some(key);
    o.kind.clone_from(&part.model.kind);
    if !page.angles.contains_key(&transform::key(&o.id, false)) {
        o.rect[3] = ((h * o.rect[2] + 551) / 552).clamp(1, (840 - o.rect[1]).max(1))
    }
    o.insert = Some(Box::new(part));
    i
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
    let page = &b.doc.pages[n];
    for (i, o) in page
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.insert.is_some())
    {
        let key = o.asset.as_ref().ok_or("Missing insert")?;
        let scaled = b.prints.scaled((&b.images, key), o.rect, v)?;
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
                interactive && b.selected == Some(i),
                transform::angle(page, &o.id, false),
            ),
        )?;
    }
    Ok(())
}
pub(super) const TOOLS: [(&str, Do); 5] = [
    ("Table", Do::Insert("Table")),
    ("Math", Do::Insert("Equation")),
    ("Graph", Do::Insert("Graph")),
    ("Edit", Do::Insert("Edit")),
    ("Insert /", Do::Inserts),
];
pub(super) fn commands(b: &Book) -> Vec<(String, Do)> {
    let mut rows = vec![];
    if b.insert_selected() {
        rows.push((
            "/edit   Edit selected insert   F2".into(),
            Do::Insert("Edit"),
        ))
    }
    for (s, a) in [
        ("/table      Table     Ctrl+Alt+T", Do::Insert("Table")),
        ("/math     Equation     Alt+M", Do::Insert("Equation")),
        (
            "/eq          Display equation     Ctrl+Shift+M",
            Do::Insert("Equation"),
        ),
        ("/graph    Data chart     Ctrl+Alt+G", Do::Insert("Graph")),
        ("/plot       Function plot", Do::Insert("Plot")),
        (
            "/ref          Cross-reference     Ctrl+Alt+R",
            Do::References,
        ),
        ("/callout   Callout     Ctrl+Alt+B", Do::Insert("Callout")),
        ("/code      Code block     Ctrl+Alt+C", Do::Insert("Code")),
        ("/text        Text frame", Do::Command(3)),
        ("/image    Place image", Do::Command(4)),
        ("/page      Add page", Do::Page(pages::Action::Add)),
        ("/fields     Page numbers and contents", Do::Fields),
        ("/library   Components", Do::Library(library::Action::Open)),
    ] {
        rows.push((s.into(), a))
    }
    rows
}
impl App<'_> {
    pub(super) fn technical(&mut self, kind: &str) -> R<()> {
        self.activate_center()?;
        let b = self.book.as_mut().unwrap();
        let (mut model, group) = if kind == "Edit" {
            let i = b.single_art().ok_or("Select a table or technical insert")?;
            let p = b.doc.pages[b.page].objects[i]
                .insert
                .as_ref()
                .ok_or("Select a technical insert")?;
            (p.model.clone(), p.group.clone())
        } else {
            (Model::new(kind), uid())
        };
        let mut reason = String::new();
        loop {
            model = match dialog(&model, &reason)? {
                Some(m) => m,
                None => return Ok(()),
            };
            reason = match b.install(&self.editor, model.clone(), group.clone()) {
                Ok(()) => break,
                Err(msg) => msg,
            };
        }
        self.enter_select();
        self.bar.report = "Select and press F2 to edit".into();
        self.redraw();
        Ok(())
    }
}
fn dialog(m: &Model, message: &str) -> R<Option<Model>> {
    run_dialog(m, message, include_str!("insert/editor.ps1"))
}
fn run_dialog(m: &Model, message: &str, script: &str) -> R<Option<Model>> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let mut child = ok(Command::new("powershell.exe")
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-STA", "-Command", script])
        .env("VERITY_HINT", message)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn())?;
    ok(child
        .stdin
        .take()
        .unwrap()
        .write_all(STANDARD.encode(ok(serde_json::to_vec(m))?).as_bytes()))?;
    let result = ok(child.wait_with_output())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    if result.stdout.is_empty() {
        return Ok(None);
    }
    ok(serde_json::from_slice(&result.stdout)).map(Some)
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
fn remove_part(p: &mut Page, group: &str) {
    p.objects
        .retain(|o| o.insert.as_ref().is_none_or(|v| v.group != group));
    p.angles.retain(|k, _| {
        !k.starts_with("a/") || p.objects.iter().any(|o| transform::key(&o.id, false) == *k)
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn insert_math_and_charts() -> R<()> {
        for kind in ["Equation", "Callout", "Table", "Graph", "Code"] {
            let mut m = Model::new(kind);
            m.code = "x^2".into();
            assert_eq!(typeset::compose(&m)?.len(), 1);
        }
        typeset::compose(&plot())?;
        let mut m = Model::new("Graph");
        m.show_data = true;
        m.chart = "Line".into();
        typeset::compose(&m)?;
        let mut m = Model::new("Table");
        m.merges.push([1, 0, 1, 2]);
        m.rows[2][0] = "$sqrt(2)$".into();
        typeset::compose(&m)?;
        Ok(())
    }
    #[test]
    fn insert_formulas() -> R<()> {
        let mut m = Model::new("Table");
        assert_eq!(formula::resolve(&m.rows)?[3][3], "340");
        m.rows[3][3] = "=1- (1 - 1/10)^2".into();
        assert_eq!(formula::resolve(&m.rows)?[3][3], "0.19");
        for s in ["=1/0", "=D4", "=D9", "=D3+Z5"] {
            m.rows[3][3] = s.into();
            assert!(formula::resolve(&m.rows).is_err())
        }
        Ok(())
    }
    #[test]
    fn insert_native_editor_roundtrip() -> R<()> {
        for kind in ["Table", "Equation", "Graph", "Code", "Callout"] {
            let mut m = Model::new(kind);
            m.rows[0][0] = "Café".into();
            let test = include_str!("insert/editor.ps1").replace("$f.ShowDialog()", "'OK'");
            let out = run_dialog(&m, "", &test)?.unwrap();
            assert!(out == m, "{kind}");
        }
        Ok(())
    }

    #[test]
    fn insert_csv_and_widths() -> R<()> {
        let m = Model::new("Table");
        let script = include_str!("insert/editor.ps1").replace(
            "if($f.ShowDialog() -eq 'OK')",
            r#"
$g.CurrentCell=$g.Rows[1].Cells[0]
Read-GridText ('"Café, Nord",4,7,=B2*C2'+[Environment]::NewLine+'West,3,4,=B3*C3')
$g.Columns[0].Width=222
$g.ClearSelection()
$g.Rows[3].Cells[0].Selected=$true
$g.Rows[3].Cells[1].Selected=$true
Merge-Cells
if($true)"#,
        );
        let out = run_dialog(&m, "", &script)?.unwrap();
        assert_eq!(out.widths[0], 222);
        assert_eq!(out.rows[1][0], "Café, Nord");
        assert_eq!(out.merges, vec![[3, 0, 1, 2]]);
        assert_eq!(formula::resolve(&out.rows)?[3][3], "40");
        Ok(())
    }
}
