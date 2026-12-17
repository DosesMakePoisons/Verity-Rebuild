use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use editor::Editor;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use verity_door::{Capture, story::Ink};
use verity_record::fingerprint;
type R<T> = Result<T, String>;
fn ok<T, E: std::fmt::Display>(r: Result<T, E>) -> R<T> {
    r.map_err(|e| e.to_string())
}
#[derive(Serialize, Deserialize, Clone)]
pub struct ParagraphData {
    pub text: String,
    pub style: [i64; 9],
    pub runs: Vec<(usize, u8, u8, u8, u8, i8)>,
    pub advance: Vec<(usize, u8)>,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Room {
    pub id: String,
    pub page: usize,
    pub rect: [i64; 4],
    pub anchor: Option<String>,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Text {
    pub id: String,
    pub paragraphs: Vec<ParagraphData>,
    pub frames: Vec<Room>,
}
#[derive(Serialize, Deserialize, Clone)]
struct Object {
    id: String,
    rect: [i64; 4],
    kind: String,
    color: u32,
    asset: Option<String>,
    fit: bool,
}
#[derive(Serialize, Deserialize)]
struct Page {
    id: String,
    name: String,
    paper: u32,
    objects: Vec<Object>,
}
#[derive(Serialize, Deserialize)]
struct Issue {
    version: u8,
    pages: Vec<Page>,
    stories: Vec<Text>,
    assets: BTreeMap<String, String>,
}
pub struct Book<'a> {
    cap: &'a Capture,
    doc: Issue,
    editors: Vec<Option<Editor<'a>>>,
    images: BTreeMap<String, image::RgbaImage>,
    active: usize,
    pub page: usize,
    clean: [u8; 32],
    file: Option<PathBuf>,
    pub selected: Option<usize>,
    gesture: Option<((i64, i64), [i64; 4], bool)>,
    undo: Vec<(usize, usize, Object)>,
    redo: Vec<(usize, usize, Object)>,
}
fn decode(bytes: &[u8]) -> R<image::RgbaImage> {
    let mut reader =
        ok(image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(192 * 1024 * 1024);
    reader.limits(limits);
    let img = ok(reader.decode())?;
    if img.width() > 2400 || img.height() > 2400 {
        Ok(img.thumbnail(2400, 2400).to_rgba8())
    } else {
        Ok(img.to_rgba8())
    }
}
const MAGIC: &[u8] = b"Verity-C11-1\n";
impl<'a> Book<'a> {
    pub fn load(cap: &'a Capture, file: Option<PathBuf>) -> R<(Self, Editor<'a>)> {
        let bytes;
        let body = if let Some(path) = &file {
            bytes = ok(fs::read(path))?;
            let (seal, data) = bytes
                .strip_prefix(MAGIC)
                .and_then(|v| v.split_at_checked(32))
                .ok_or("Choose a C11 magazine file")?;
            if fingerprint(data) != seal {
                return Err("Damaged publication. Try the backup.".into());
            }
            data
        } else {
            include_bytes!("../tideline.json").as_slice()
        };
        let doc: Issue = ok(serde_json::from_slice(body))?;
        if doc.version != 1 || doc.pages.len() != 8 || doc.stories.is_empty() {
            return Err("Invalid magazine".into());
        }
        let mut images = BTreeMap::new();
        for (k, v) in &doc.assets {
            images.insert(k.clone(), decode(&ok(STANDARD.decode(v))?)?);
        }
        let mut editors = Vec::new();
        for (i, t) in doc.stories.iter().enumerate() {
            if t.frames.is_empty()
                || t.frames.iter().any(|f| f.page >= 8)
                || t.paragraphs.is_empty()
            {
                return Err("Invalid story".into());
            }
            let e = Editor::restore(cap, t).map_err(|err| {
                format!(
                    "Story {i} on {} {:?}: {err}",
                    doc.pages[t.frames[0].page].name,
                    t.paragraphs[0].text.chars().take(30).collect::<String>()
                )
            })?;
            editors.push(Some(e));
        }
        for (i, p) in doc.pages.iter().enumerate() {
            if !doc
                .stories
                .iter()
                .any(|s| s.frames.iter().any(|r| r.page == i))
            {
                return Err("Missing page content".into());
            }
            for o in &p.objects {
                let [x, y, w, h] = o.rect;
                if !(1..=640).contains(&w)
                    || !(1..=840).contains(&h)
                    || !(0..=640 - w).contains(&x)
                    || !(0..=840 - h).contains(&y)
                    || o.asset.as_ref().is_some_and(|k| !images.contains_key(k))
                {
                    return Err("Invalid object".into());
                }
            }
        }
        let active = doc
            .stories
            .iter()
            .position(|s| s.frames[0].page == 0)
            .ok_or("Cover")?;
        let editor = editors[active].take().ok_or("Story")?;
        let mut book = Self {
            cap,
            doc,
            editors,
            images,
            active,
            page: 0,
            clean: [0; 32],
            file,
            selected: None,
            gesture: None,
            undo: vec![],
            redo: vec![],
        };
        book.clean = fingerprint(&book.serialize(&editor)?);
        Ok((book, editor))
    }
    fn serialize(&mut self, e: &Editor) -> R<Vec<u8>> {
        for (i, t) in self.doc.stories.iter_mut().enumerate() {
            match &self.editors[i] {
                Some(editor) => editor.snapshot(t)?,
                None => e.snapshot(t)?,
            }
        }
        ok(serde_json::to_vec(&self.doc))
    }
    fn write(&mut self, e: &Editor, path: &Path) -> R<()> {
        let data = self.serialize(e)?;
        let hash = fingerprint(&data);
        if self.file.as_deref() == Some(path) {
            let disk = ok(fs::read(path))?;
            if disk
                .strip_prefix(MAGIC)
                .and_then(|d| d.split_at_checked(32))
                .is_none_or(|(seal, body)| seal != self.clean || fingerprint(body) != self.clean)
            {
                return Err("File changed on disk. Use Save as.".into());
            }
        }
        let mut temp = path.as_os_str().to_owned();
        temp.push(format!(".{}.tmp", uid()));
        let mut f = ok(fs::File::create_new(&temp))?;
        for chunk in [MAGIC, &hash, &data] {
            ok(f.write_all(chunk))?
        }
        ok(f.sync_all())?;
        drop(f);
        if ok(fs::read(&temp))? != [MAGIC, &hash, &data].concat() {
            return Err("Save verification failed".into());
        }
        if path.exists() {
            let mut backup = path.as_os_str().to_owned();
            backup.push(".bak");
            ok(fs::copy(path, backup))?;
        }
        ok(fs::rename(temp, path))?;
        self.clean = hash;
        self.file = Some(path.into());
        Ok(())
    }
    fn focus(&mut self, e: &mut Editor<'a>, page: usize, i: usize) -> R<()> {
        let mode = e.tools.mode;
        let disabled = e.tools.disabled;
        if i != self.active {
            let other = self.editors[i].take().ok_or("Story not available")?;
            self.editors[self.active] = Some(std::mem::replace(e, other));
            self.active = i;
        }
        self.page = page;
        self.selected = None;
        e.mode(mode);
        e.tools.disabled = disabled;
        e.tools.edge = None;
        for (j, t) in self.doc.stories.iter().enumerate() {
            if let Some(slot) = t.frames.iter().position(|r| r.page == page) {
                if j == i {
                    e.show_slot(slot)?
                } else if let Some(item) = &mut self.editors[j] {
                    item.show_slot(slot)?;
                }
            }
        }
        Ok(())
    }
    fn go(&mut self, e: &mut Editor<'a>, page: usize) -> R<()> {
        let i = self
            .doc
            .stories
            .iter()
            .position(|s| s.frames.iter().any(|r| r.page == page))
            .ok_or("No text frame")?;
        self.focus(e, page, i)
    }
    fn add_text(&mut self, e: &mut Editor<'a>) -> R<()> {
        let t = Text {
            id: uid(),
            frames: vec![Room {
                id: uid(),
                page: self.page,
                rect: [85, 305, 450, 150],
                anchor: None,
            }],
            paragraphs: vec![ParagraphData {
                text: "Type here".into(),
                style: [2, 0, 26, 32, 0, 0, 0, 0, 0],
                runs: vec![(9, 0, 0, 0, 0, 0)],
                advance: vec![],
            }],
        };
        let item = Editor::restore(self.cap, &t)?;
        self.doc.stories.push(t);
        self.editors.push(Some(item));
        self.focus(e, self.page, self.editors.len() - 1)?;
        e.mode(Mode::Text);
        e.select_all()
    }
    fn import(&mut self, data: &[u8]) -> R<()> {
        let image = decode(data)?;
        let key = uid();
        let objects = &mut self.doc.pages[self.page].objects;
        if let Some(i) = self.selected {
            self.undo.push((self.page, i, objects[i].clone()));
            objects[i].kind = "Image".into();
            objects[i].asset = Some(key.clone());
        } else {
            self.selected = Some(objects.len());
            objects.push(Object {
                id: uid(),
                kind: "Image".into(),
                asset: Some(key.clone()),
                rect: [110, 260, 420, 320],
                fit: true,
                color: 0,
            });
        }
        self.redo.clear();
        self.images.insert(key.clone(), image);
        self.doc.assets.insert(key, STANDARD.encode(data));
        Ok(())
    }
    pub fn proxy(&self, e: &Editor) -> R<Editor<'a>> {
        let mut t = self.doc.stories[self.active].clone();
        e.snapshot(&mut t)?;
        if t.paragraphs.len() != 1 {
            return Err("Use Ctrl-drag for single paragraph titles".into());
        }
        Editor::restore(self.cap, &t)
    }
    pub fn paint(&self, e: &Editor, v: View, out: &mut [u32], active: bool, caret: bool) -> R<()> {
        v.paper(out)?;
        let page = &self.doc.pages[self.page];
        let (l, t) = v.offset;
        let (r, b) = v.screen(640, 840);
        v.rect(out, [l, t, r, b], page.paper);
        for (i, obj) in page.objects.iter().enumerate() {
            obj.paint(v, out, &self.images, self.selected == Some(i));
        }
        for (i, t) in self.doc.stories.iter().enumerate() {
            if t.frames.iter().any(|f| f.page == self.page) {
                if let Some(item) = &self.editors[i] {
                    item.paint(v, out, false, false)?
                } else {
                    e.paint(v, out, active && self.selected.is_none(), caret)?
                }
            }
        }
        Ok(())
    }
}
fn uid() -> String {
    format!(
        "{:x}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ) + &std::sync::atomic::AtomicU64::fetch_add(&COUNTER, 1, std::sync::atomic::Ordering::Relaxed)
        .to_string()
}
static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
impl Object {
    fn paint(
        &self,
        v: View,
        out: &mut [u32],
        images: &BTreeMap<String, image::RgbaImage>,
        selected: bool,
    ) {
        let [x, y, w, h] = self.rect;
        let (l, t) = v.screen(x, y);
        let (r, b) = v.screen(x + w, y + h);
        let (pw, ph) = v.screen(640, 840);
        let pic = self.asset.as_ref().and_then(|k| images.get(k));
        let (dw, dh) = ((r - l).max(1) as f64, (b - t).max(1) as f64);
        let (sw, sh) = pic
            .map(|im| (im.width() as f64, im.height() as f64))
            .unwrap_or((1., 1.));
        let k = if self.fit {
            (dw / sw).min(dh / sh)
        } else {
            (dw / sw).max(dh / sh)
        };
        for yy in t.max(0).max(v.offset.1)..b.min(v.size.1 as i64).min(ph) {
            let dy = (yy - t) as f64 + 0.5 - dh / 2.;
            for xx in l.max(0).max(v.offset.0)..r.min(v.size.0 as i64).min(pw) {
                let dx = (xx - l) as f64 + 0.5 - dw / 2.;
                let dest = &mut out[yy as usize * v.size.0 as usize + xx as usize];
                if let Some(im) = pic {
                    let u = dx / k + sw / 2.;
                    let z = dy / k + sh / 2.;
                    if u >= 0. && u < sw && z >= 0. && z < sh {
                        let [red, g, blue, a] = im.get_pixel(u as u32, z as u32).0;
                        let alpha = u32::from(a);
                        let mix = |c: u8, n: u32| {
                            ((u32::from(c) * alpha + ((*dest >> n) & 255) * (255 - alpha)) / 255)
                                << n
                        };
                        *dest = mix(red, 16) | mix(g, 8) | mix(blue, 0)
                    }
                } else if self.kind != "Circle" || (dx / dw).powi(2) + (dy / dh).powi(2) <= 0.25 {
                    *dest = self.color
                }
            }
        }
        if selected {
            for rect in [
                [l, t, r, t + 2],
                [l, t, l + 2, b],
                [r - 2, t, r, b],
                [l, b - 2, r, b],
                [r - 10, b - 10, r, b],
            ] {
                v.rect(out, rect, 0x007df2)
            }
        }
    }
}

fn dialog(mode: &str) -> R<String> {
    use std::os::windows::process::CommandExt;
    let script = match mode {
        "save" => {
            "$d=[Windows.Forms.SaveFileDialog]::new();$d.Filter='Verity magazine|*.v11';$d.FileName='Tideline.v11'"
        }
        "open" => {
            "$d=[Windows.Forms.OpenFileDialog]::new();$d.Filter='Verity magazine|*.v11;*.v11.bak'"
        }
        "image" => {
            "$d=[Windows.Forms.OpenFileDialog]::new();$d.Filter='Pictures|*.jpg;*.jpeg;*.png;*.bmp'"
        }
        "color" => "$d=[Windows.Forms.ColorDialog]::new();$d.FullOpen=$true",
        _ => "",
    };
    let tail = match mode {
        "remove" => {
            r#"[Windows.Forms.MessageBox]::Show($owner,'Remove this frame? This cannot be undone.','Verity','YesNo','Question','Button2').ToString()"#
        }
        "close" => {
            r#"[Windows.Forms.MessageBox]::Show($owner,'Save changes to this magazine?','Verity','YesNoCancel','Question').ToString()"#
        }
        "color" => "if($d.ShowDialog($owner) -eq 'OK'){($d.Color.ToArgb() -band 16777215)}",
        _ => "if($d.ShowDialog($owner) -eq 'OK'){$d.FileName}",
    };
    let code = format!(
        "$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);Add-Type -AssemblyName System.Windows.Forms;$owner=[Windows.Forms.Form]::new();$owner.TopMost=$true;$owner.ShowInTaskbar=$false;$owner.Opacity=0;$owner.Show();{script};{tail};$owner.Dispose()"
    );
    let res = ok(std::process::Command::new("powershell.exe")
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-STA", "-Command", &code])
        .output())?;
    if !res.status.success() {
        return Err(String::from_utf8_lossy(&res.stderr).into_owned());
    }
    Ok(ok(String::from_utf8(res.stdout))?.trim().into())
}
impl<'a> Book<'a> {
    pub fn title(&self) -> String {
        let name = self
            .file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|p| p.to_str())
            .unwrap_or("Tideline");
        format!(
            "{name}   |   {} / 8   {} ",
            self.page + 1,
            self.doc.pages[self.page].name
        )
    }
    fn save(&mut self, e: &Editor, choose: bool) -> R<bool> {
        let file = if let Some(p) = self
            .file
            .clone()
            .filter(|p| !choose && !p.to_string_lossy().ends_with(".bak"))
        {
            p
        } else {
            let name = dialog("save")?;
            if name.is_empty() {
                return Ok(false);
            }
            PathBuf::from(name)
        };
        self.write(e, &file)?;
        Ok(true)
    }
    pub fn close(&mut self, e: &Editor) -> R<bool> {
        if fingerprint(&self.serialize(e)?) == self.clean {
            return Ok(true);
        }
        match dialog("close")?.as_str() {
            "Yes" => self.save(e, false),
            "No" => Ok(true),
            _ => Ok(false),
        }
    }
    fn buttons(&self) -> Vec<(i64, i64, String)> {
        let mut buttons = vec![];
        let mut x = 12;
        for (name, width) in [
            ("Open", 63),
            ("Save", 61),
            ("Save as", 79),
            ("+ Text", 74),
            (
                if self.selected.is_some() {
                    "Replace"
                } else {
                    "+ Image"
                },
                86,
            ),
            (
                if self.selected.is_some() {
                    "Fill"
                } else {
                    "Paper"
                },
                67,
            ),
            ("Fit", 49),
            ("Remove", 75),
        ] {
            buttons.push((x, x + width, name.to_string()));
            x += width + 5;
        }
        for n in 1..=8 {
            buttons.push((x, x + 33, n.to_string()));
            x += 37;
        }
        buttons.push((x, x + 105, "Justify story".into()));
        buttons.push((x + 110, x + 192, "Fit title".into()));
        buttons
    }
    pub fn strip(&self, e: &Editor, v: View, out: &mut [u32]) {
        let top = HEIGHT as i64;
        let ui = View {
            scale: 100,
            offset: (0, 0),
            size: (v.size.0, v.size.1 + bar::MAGAZINE_HEIGHT),
            paper_size: v.paper_size,
        };
        ui.rect(
            out,
            [0, top, v.size.0 as i64, i64::from(bar::MAGAZINE_HEIGHT)],
            0x17383e,
        );
        for (i, (l, r, text)) in self.buttons().into_iter().enumerate() {
            let on = i == self.page + 8;
            ui.rect(
                out,
                [l, top + 6, r, top + 34],
                if on { 0x9be2cc } else { 0x2c5055 },
            );
            let ink = Ink {
                family: 1,
                color: if on { 0 } else { 11 },
                flags: 1,
                ..Ink::default()
            };
            let x = (l + r - e.font.width(&text, 14, ink)) / 2;
            e.font.label(ui, out, &text, (x, top + 25), 14, ink);
        }
        if v.size.0 < 1280 {
            return;
        }
        let continuation = self.doc.stories[self.active]
            .frames
            .iter()
            .position(|r| r.page == self.page)
            .and_then(|i| i.checked_sub(1))
            .map(|i| {
                format!(
                    "From page {}",
                    self.doc.stories[self.active].frames[i].page + 1
                )
            });
        e.font.label(
            ui,
            out,
            continuation
                .as_ref()
                .unwrap_or(&self.doc.pages[self.page].name),
            (1105, top + 26),
            16,
            Ink {
                family: 1,
                color: 11,
                ..Ink::default()
            },
        );
    }
    pub fn on_page(
        &mut self,
        e: &mut Editor<'a>,
        v: View,
        pos: (i64, i64),
        p: (u32, u32),
    ) -> R<bool> {
        if self.selected.is_none()
            && (e.hover_frame(v, pos, true).is_some() || e.edge_at(v, pos).is_some())
        {
            return Ok(false);
        }
        if let Some((i, _)) = self.editors.iter().enumerate().rev().find(|(i, item)| {
            self.doc.stories[*i]
                .frames
                .iter()
                .any(|f| f.page == self.page)
                && item
                    .as_ref()
                    .is_some_and(|ed| ed.hover_frame(v, pos, true).is_some())
        }) {
            self.focus(e, self.page, i)?;
            return Ok(false);
        }
        if e.frame_at(v, pos, false).is_some() {
            self.selected = None;
            return Ok(false);
        }
        let (x, y) = (i64::from(p.0), i64::from(p.1));
        let objects = &self.doc.pages[self.page].objects;
        self.selected = objects.iter().rposition(|obj| {
            let [l, t, w, h] = obj.rect;
            x >= l && x < l + w && y >= t && y < t + h
        });
        if let Some(i) = self.selected {
            let rect = objects[i].rect;
            let [l, t, w, h] = rect;
            self.gesture = Some((pos, rect, x >= l + w - 16 && y >= t + h - 16));
            return Ok(true);
        }
        Ok(false)
    }
    pub fn object_input(&mut self, e: &mut Editor, v: View, event: &Event) -> R<bool> {
        let (Some(i), Some((start, orig, resize))) = (self.selected, self.gesture) else {
            return Ok(false);
        };
        let object = &mut self.doc.pages[self.page].objects[i];
        match event {
            Event::CursorMoved { position, .. } => {
                let dx = (position.x as i64 - start.0) * 100 / v.scale as i64;
                let dy = (position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT) - start.1) * 100
                    / v.scale as i64;
                let [x, y, w, h] = orig;
                object.rect = if resize {
                    [x, y, (w + dx).clamp(1, 640 - x), (h + dy).clamp(1, 840 - y)]
                } else {
                    [(x + dx).clamp(0, 640 - w), (y + dy).clamp(0, 840 - h), w, h]
                };
            }
            Event::MouseInput { state, .. } if !state.is_pressed() => {
                if object.rect != orig {
                    self.undo.push((
                        self.page,
                        i,
                        Object {
                            rect: orig,
                            ..object.clone()
                        },
                    ));
                    self.redo.clear();
                }
                self.gesture = None;
                let (dx, dy, id) = (
                    object.rect[0] - orig[0],
                    object.rect[1] - orig[1],
                    object.id.clone(),
                );
                self.anchor(e, &id, dx, dy)?;
            }
            Event::Focused(false) | Event::CursorLeft { .. } | Event::Resized(_) => {
                object.rect = orig;
                self.gesture = None;
                return Ok(false);
            }
            Event::KeyboardInput { event, .. } if event.logical_key == K::Named(N::Escape) => {
                object.rect = orig;
                self.gesture = None;
            }
            Event::ModifiersChanged(_) => return Ok(false),
            _ => {}
        }
        Ok(true)
    }
    pub fn object_history(&mut self, e: &mut Editor, redo: bool) -> R<()> {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some((page, index, old)) = from.pop() {
            let dest = &mut self.doc.pages[page].objects[index];
            let (dx, dy, id) = (
                old.rect[0] - dest.rect[0],
                old.rect[1] - dest.rect[1],
                old.id.clone(),
            );
            to.push((page, index, std::mem::replace(dest, old)));
            self.anchor(e, &id, dx, dy)?;
            if page == self.page {
                self.selected = Some(index)
            }
        }
        Ok(())
    }
    pub fn follow(&mut self, e: &mut Editor<'a>) -> R<()> {
        let target = self.doc.stories[self.active].frames[e.slot_index()].page;
        if target != self.page {
            self.focus(e, target, self.active)?
        }
        Ok(())
    }
}
impl<'a> App<'a> {
    pub fn command(&mut self, n: usize) -> R<()> {
        let Some(b) = &mut self.book else {
            return Ok(());
        };
        let e = &mut self.editor;
        match n {
            0 => {
                if b.close(e)? {
                    let path = dialog("open")?;
                    if !path.is_empty() {
                        let (new, ed) = Book::load(b.cap, Some(path.into()))?;
                        *b = new;
                        *e = ed;
                        self.view = View::portrait(self.view.size);
                    }
                }
            }
            1 | 2 => {
                if b.save(e, n == 2)? {
                    self.bar.report = "Magazine saved".into();
                }
            }
            3 => b.add_text(e)?,
            4 => {
                let path = dialog("image")?;
                if !path.is_empty() {
                    b.import(&ok(fs::read(path))?)?;
                }
            }
            5 => {
                let s = dialog("color")?;
                if !s.is_empty() {
                    let color = ok(s.parse())?;
                    let page = &mut b.doc.pages[b.page];
                    if let Some(i) = b.selected {
                        let obj = &mut page.objects[i];
                        if obj.asset.is_some() {
                            return Err("Use Replace for pictures".into());
                        }
                        b.undo.push((b.page, i, obj.clone()));
                        b.redo.clear();
                        obj.color = color
                    } else {
                        page.paper = color
                    }
                }
            }
            6 => {
                if let Some(i) = b.selected {
                    let obj = &mut b.doc.pages[b.page].objects[i];
                    b.undo.push((b.page, i, obj.clone()));
                    b.redo.clear();
                    obj.fit = !obj.fit;
                } else {
                    self.view = View::portrait(self.view.size)
                }
            }
            7 => {
                if dialog("remove")? != "Yes" {
                    return Ok(());
                }
                if let Some(i) = b.selected.take() {
                    let id = b.doc.pages[b.page].objects.remove(i).id;
                    for room in b.doc.stories.iter_mut().flat_map(|s| &mut s.frames) {
                        if room.anchor.as_ref() == Some(&id) {
                            room.anchor = None
                        }
                    }
                    b.undo.clear();
                    b.redo.clear();
                } else {
                    let available = b
                        .doc
                        .stories
                        .iter()
                        .enumerate()
                        .find(|(i, s)| *i != b.active && s.frames.iter().any(|f| f.page == b.page))
                        .map(|(i, _)| i)
                        .ok_or("Keep one story on each page")?;
                    if b.doc.stories[b.active].frames.len() != 1 {
                        return Err("Linked story is protected".into());
                    }
                    let old = b.active;
                    b.focus(e, b.page, available)?;
                    b.editors.remove(old);
                    b.doc.stories.remove(old);
                    if old < b.active {
                        b.active -= 1;
                    }
                }
            }
            8..=15 => b.go(e, n - 8)?,
            16 | 17 if b.selected.is_some() => return Err("Select text first".into()),
            16 => {
                let previous = e.slot_index();
                e.justify_story()?;
                self.sync_page(previous)?;
                self.bar.report = "Knuth-Plass · Justified story".into();
            }
            17 => {
                let size = e.title_size(None)?;
                self.bar.report = format!("Title fitted at {size}");
            }
            _ => {}
        }
        self.feedback.click = None;
        self.drag = false;
        self.refresh("Ctrl+S saves   |   Page Up / Down");
        Ok(())
    }
    pub fn strip_click(&mut self, x: i64) -> R<()> {
        if let Some(b) = &self.book
            && let Some(i) = b.buttons().iter().position(|(l, r, _)| x >= *l && x < *r)
        {
            self.command(i)?
        }
        Ok(())
    }
    pub fn history(&mut self, redo: bool) -> R<()> {
        if let Some(b) = &mut self.book
            && b.selected.is_some()
        {
            b.object_history(&mut self.editor, redo)
        } else {
            self.editor.history(redo)
        }
    }
}

impl Book<'_> {
    pub fn peers(&self, e: &mut Editor) {
        let mut peers = Vec::new();
        for (i, t) in self.doc.stories.iter().enumerate() {
            if t.frames.iter().any(|f| f.page == self.page)
                && let Some(other) = &self.editors[i]
            {
                peers.extend(other.rectangles())
            }
        }
        for obj in &self.doc.pages[self.page].objects {
            let [x, y, w, h] = obj.rect;
            peers.push([x, y, x + w, y + h]);
        }
        e.tools.peers = peers;
    }
    fn anchor(&mut self, e: &mut Editor, id: &str, dx: i64, dy: i64) -> R<()> {
        for (i, t) in self.doc.stories.iter().enumerate() {
            if t.frames[0].anchor.as_deref() == Some(id) {
                if let Some(ed) = &mut self.editors[i] {
                    ed.translate(dx, dy)?
                } else {
                    e.translate(dx, dy)?
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod regression;

#[cfg(test)]
mod tests;
mod verification;
