use super::*;
mod art;
mod assets;
mod docks;
mod fields;
mod insert;
mod library;
mod native;
mod navigation;
mod overflow;
mod pages;
mod scroll;
mod studio;
mod threads;
mod transform;
mod workspace;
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
use verity_record::{RecordSession, fingerprint, magazine};
type R<T> = Result<T, String>;
fn ok<T, E: std::fmt::Display>(r: Result<T, E>) -> R<T> {
    r.map_err(|e| e.to_string())
}
#[derive(Serialize, Deserialize, Clone)]
pub struct ParagraphData {
    #[serde(skip)]
    pub serial: u64,
    #[serde(skip)]
    pub origins: Vec<verity_document::publication::ProvenanceSpan>,
    pub text: String,
    pub style: [i64; 9],
    pub runs: Vec<(usize, u8, u8, u8, u8, i8)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heights: Vec<(usize, u8)>,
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
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
struct Object {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    insert: Option<Box<insert::Part>>,
    #[serde(default, skip_serializing_if = "assets::Photo::empty")]
    photo: assets::Photo,
    id: String,
    rect: [i64; 4],
    kind: String,
    #[serde(with = "crate::display::swatch")]
    color: u32,
    asset: Option<String>,
    fit: bool,
}
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
struct Page {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    shared: BTreeMap<String, library::Link>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sequence: Option<pages::Sequence>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    auto: Option<overflow::Auto>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    levels: BTreeMap<String, BTreeMap<u64, u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    fields: BTreeMap<String, fields::Role>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    angles: BTreeMap<String, i32>,
    id: String,
    name: String,
    #[serde(with = "crate::display::swatch")]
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
    pagination: Option<overflow::Inputs>,
    order: Vec<usize>,
    overflow_error: Option<String>,
    positions: BTreeMap<(usize, u64), usize>,
    inline: Vec<threads::Inline>,
    live: native::Live,
    writer: Option<RecordSession<magazine::Tip>>,
    journal: bool,
    dirty: bool,
    last_bytes: usize,
    pub panels_hidden: bool,
    facing: bool,
    browse: Option<usize>,
    docks: docks::Workspace,
    previews: studio::Previews,
    editors: Vec<Option<Editor<'a>>>,
    metadata: BTreeMap<String, assets::Info>,
    images: BTreeMap<String, image::RgbaImage>,
    prints: insert::Preview,
    active: usize,
    pub page: usize,
    history_dirty: bool,
    saved_pages: Vec<Page>,
    disk_hash: [u8; 32],
    file: Option<PathBuf>,
    pub selected: Option<usize>,
    gesture: Option<((i64, i64), [i64; 4], bool)>,
    art: art::History,
    transform: transform::Session,
}
fn decode(bytes: &[u8]) -> R<(image::RgbaImage, assets::Info)> {
    let mut reader =
        ok(image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(192 * 1024 * 1024);
    reader.limits(limits);
    let format = reader.format().ok_or("Unknown image format")?;
    let img = ok(reader.decode())?;
    let info = assets::Info::new(&img, format, bytes.len());
    if img.width() > 2400 || img.height() > 2400 {
        Ok((img.thumbnail(2400, 2400).to_rgba8(), info))
    } else {
        Ok((img.to_rgba8(), info))
    }
}
const OLD_MAGIC: &[u8] = b"Verity-C11-1\n";
const MAGIC: &[u8] = b"Verity-C11-2\n";
impl<'a> Book<'a> {
    pub fn load(cap: &'a Capture, file: Option<PathBuf>) -> R<(Self, Editor<'a>)> {
        let bytes;
        let mut source = None;
        let body = if let Some(path) = &file {
            bytes = ok(fs::read(path))?;
            file_body(&bytes)?
        } else {
            include_bytes!("../tideline.json").as_slice()
        };
        let mut inline = vec![];
        let mut art = art::History::default();
        let journal = body.starts_with(magazine::MAGIC);
        let (mut doc, history) = if journal {
            let (document, mut parts) = ok(magazine::read(body))?;
            inline = read_stack(&mut parts, "inline")?;
            art.extract(&mut parts)?;
            let result = native::unpack(&document, parts)?;
            source = Some(document);
            result
        } else if body.starts_with(b"VPUB") {
            native::decode(body)?
        } else {
            (ok(serde_json::from_slice(body))?, vec![])
        };
        if doc.version != 1 || doc.pages.len() < 8 || doc.stories.is_empty() {
            return Err("Invalid magazine".into());
        }
        let mut images = BTreeMap::new();
        let mut metadata = BTreeMap::new();
        for (k, v) in &doc.assets {
            let (im, info) = decode(&ok(STANDARD.decode(v))?)?;
            images.insert(k.clone(), im);
            metadata.insert(k.clone(), info);
        }
        if !history.is_empty() && history.len() != doc.stories.len() {
            return Err("History count".into());
        }
        let mut editors = load_editors(cap, &mut doc, &history)?;
        validate_pages(&doc, &images)?;
        library::validate(&doc)?;
        let order = pages::initial(&doc)?;
        let first = order[0];
        let active = doc
            .stories
            .iter()
            .position(|s| s.frames.iter().any(|f| f.page == first))
            .ok_or("Cover")?;
        art.start(&doc)?;
        let live = native::Live::new(cap, &doc, source, history)?;
        let mut editor = editors[active].take().ok_or("Story")?;
        let mut book = Self {
            cap,
            history_dirty: false,
            saved_pages: doc.pages.clone(),
            order,
            previews: vec![None; doc.pages.len()].into(),
            doc,
            pagination: None,

            overflow_error: None,
            positions: Default::default(),
            inline,
            live,
            writer: None,
            journal,
            dirty: false,
            last_bytes: 0,
            panels_hidden: false,
            facing: false,
            browse: None,
            docks: Default::default(),

            editors,
            metadata,
            images,
            prints: Default::default(),
            active,
            page: first,
            disk_hash: fingerprint(body),
            file,
            selected: None,
            gesture: None,
            art,
            transform: Default::default(),
        };
        book.focus(&mut editor, first, active)?;
        book.refresh_positions(&editor)?;

        book.publish(&editor)?;
        if journal && book.dirty {
            return Err("Stored rows do not match the editor projection".into());
        }
        book.paginate();
        book.live.sync(&mut book.doc, &book.editors, &editor)?;
        book.mark_saved();
        Ok((book, editor))
    }
    pub(crate) fn publish(&mut self, e: &Editor) -> R<()> {
        let changed = self.live.sync(&mut self.doc, &self.editors, e)?;
        if changed {
            self.refresh_positions(e)?;
            self.invalidate_shared_text();
        }
        if changed
            && self.doc.pages.iter().any(|p| !p.fields.is_empty())
            && self.live.invalidated.iter().any(|i| {
                self.doc.pages[*i]
                    .fields
                    .values()
                    .any(|r| matches!(r, fields::Role::Heading(_)))
                    || self
                        .doc
                        .stories
                        .iter()
                        .any(|t| t.frames[0].page == *i && navigation::article(t))
            })
        {
            self.invalidate_fields();
        }
        for i in self.live.invalidated.drain(..) {
            self.previews.borrow_mut()[i] = None;
        }
        // Undo may restore identical content with a different durable Redo branch.
        self.history_dirty |= changed;
        let pages_changed =
            self.gesture.is_none() && self.art.capture(&mut self.doc.pages, self.page);
        self.history_dirty |= pages_changed;
        if changed || pages_changed {
            self.paginate();
            self.live.sync(&mut self.doc, &self.editors, e)?;
        }
        self.dirty = self.history_dirty || self.saved_pages != self.doc.pages;
        Ok(())
    }
    fn serialize(&mut self, e: &Editor) -> R<Vec<u8>> {
        self.publish(e)?;
        native::encode(self.cap, &self.doc, vec![])
    }
    fn mark_saved(&mut self) {
        self.dirty = false;
        self.history_dirty = false;
        self.saved_pages = self.doc.pages.clone();
    }
    fn write(&mut self, e: &Editor, path: &Path) -> R<()> {
        if self.transform.drag.is_some() || self.gesture.is_some() || e.active_frame().is_some() {
            return Err("Finish the drag before saving".into());
        }
        self.publish(e)?;
        let mut parts = self.live.parts(self.cap, &self.doc, (&self.editors, e))?;
        store_stack(&mut parts, "inline", &self.inline)?;
        self.art.store(&mut parts)?;
        let same=self.file.as_deref()==Some(path) || self.file.as_ref().is_some_and(|previous|{
            matches!((fs::canonicalize(previous),fs::canonicalize(path)),(Ok(a),Ok(b)) if a==b)
        });
        if same && self.journal {
            self.claim_writer(path)?;
            let writer = self.writer.as_mut().ok_or("Missing writer")?;
            let (hash, added) = ok(writer.save_magazine(&self.live.document, parts))?;
            self.disk_hash = hash;
            self.last_bytes = added;
            self.mark_saved();
            return Ok(());
        }
        let data = ok(magazine::base(&self.live.document, &parts))?;
        let hash = fingerprint(&data);
        if same {
            self.check_legacy(path)?;
        }
        let mut temp = path.as_os_str().to_owned();
        temp.push(format!(".{}.tmp", uid()));
        let mut f = ok(fs::File::create_new(&temp))?;
        ok(f.write_all(&data))?;
        ok(f.sync_all())?;
        drop(f);
        if ok(fs::read(&temp))? != data {
            return Err("Save verification failed".into());
        }
        if path.exists() {
            let mut backup = path.as_os_str().to_owned();
            backup.push(".bak");
            ok(fs::copy(path, backup))?;
        }
        ok(fs::rename(temp, path))?;
        self.writer = None;
        self.journal = true;
        self.last_bytes = data.len();
        self.mark_saved();
        self.disk_hash = hash;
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
        self.transform = Default::default();
        self.browse = None;
        self.page = page;
        self.selected = None;
        e.mode(mode);
        e.tools.disabled = disabled;
        e.tools.edge = None;
        for (j, slot) in self.doc.stories.iter().enumerate().filter_map(|(j, t)| {
            t.frames
                .iter()
                .position(|r| r.page == page)
                .map(|slot| (j, slot))
        }) {
            self.editors[j].as_mut().unwrap_or(e).show_slot(slot)?;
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
                serial: 0,
                origins: vec![],
                text: "Type here".into(),
                style: [2, 0, 26, 32, 0, 0, 0, 0, 0],
                runs: vec![(9, 0, 0, 0, 0, 0)],
                heights: vec![],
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
        self.import_named(data, "Embedded image".into())
    }
    fn import_named(&mut self, data: &[u8], name: String) -> R<()> {
        self.import_photo(data, assets::Photo::new(name))
    }
    fn import_photo(&mut self, data: &[u8], photo: assets::Photo) -> R<()> {
        let p = &self.doc.pages[self.page];
        if self.insert_selected() {
            return Err("Use Edit for a technical insert".into());
        }
        if let Some(i) = self.selected
            && p.objects[i].asset.is_none()
            && p.shared.contains_key(&p.objects[i].id)
        {
            return Err("Detach this shape first".into());
        }
        let (image, info) = decode(data)?;
        let key = uid();
        let objects = &mut self.doc.pages[self.page].objects;
        if let Some(i) = self.selected {
            objects[i].photo = photo.replacing(&objects[i].photo);
            objects[i].kind = "Image".into();
            objects[i].asset = Some(key.clone());
        } else {
            self.selected = Some(objects.len());
            objects.push(Object {
                insert: None,
                photo,
                id: uid(),
                kind: "Image".into(),
                asset: Some(key.clone()),
                rect: [110, 260, 420, 320],
                fit: true,
                color: 0,
            });
        }
        self.history_dirty |= self.art.capture(&mut self.doc.pages, self.page);
        self.metadata.insert(key.clone(), info);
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
    pub fn paint(
        &self,
        e: &Editor,
        (v, out): (View, &mut [u32]),
        (active, caret): (bool, bool),
    ) -> R<()> {
        self.render_page(e, (v, out), (self.page, Some((active, caret))))
    }
    fn render_page(
        &self,
        e: &Editor,
        (v, out): (View, &mut [u32]),
        (number, interaction): (usize, Option<(bool, bool)>),
    ) -> R<()> {
        paint_page(self, e, (v, out), (number, interaction, false))?;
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
fn paint_artwork(
    cmd: crate::display::Command,
    (v, out): (View, &mut [u32]),
    images: &BTreeMap<String, image::RgbaImage>,
    (selected, angle): (bool, i32),
) -> R<()> {
    use crate::display::{Command, screen_color};
    let ([x, y, w, h], asset, fit, ellipse, color) = match cmd {
        Command::Fill {
            rect,
            ellipse,
            color,
        } => (rect, None, false, ellipse, screen_color(&color)?),
        Command::Image { rect, asset, fit } => (rect, Some(asset), fit, false, 0),
        Command::Glyph { .. } => return Err("Invalid image command".into()),
    };
    let (l, t) = v.screen(x, y);
    let (r, b) = v.screen(x + w, y + h);
    let (pw, ph) = v.screen(640, 840);
    let pic = asset.as_ref().and_then(|k| images.get(k));
    let (dw, dh) = ((r - l).max(1) as f64, (b - t).max(1) as f64);
    let (sw, sh) = pic
        .map(|im| (im.width() as f64, im.height() as f64))
        .unwrap_or((1., 1.));
    let k = assets::scale((dw, dh), (sw, sh), fit);
    let (sin, cos) = (-f64::from(angle) / 10.).to_radians().sin_cos();
    let pad = if angle == 0 {
        0
    } else {
        ((dw + dh) / 2.) as i64 + 1
    };
    for yy in (t - pad).max(0).max(v.offset.1)..(b + pad).min(v.size.1 as i64).min(ph) {
        let dy = (yy - t) as f64 + 0.5 - dh / 2.;
        for xx in (l - pad).max(0).max(v.offset.0)..(r + pad).min(v.size.0 as i64).min(pw) {
            let dx = (xx - l) as f64 + 0.5 - dw / 2.;
            let dest = &mut out[yy as usize * v.size.0 as usize + xx as usize];
            sample(
                dest,
                (dx * cos - dy * sin, dx * sin + dy * cos),
                (dw, dh),
                (pic, k, ellipse, color),
            );
        }
    }
    if selected && angle != 0 {
        transform::outline((v, out), [x, y, w, h], angle, 0x007df2);
        return Ok(());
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
    Ok(())
}
fn dialog(mode: &str) -> R<String> {
    use std::os::windows::process::CommandExt;
    let script = match mode {
        "export" => {
            "$d=[Windows.Forms.FolderBrowserDialog]::new();$d.Description='Select a folder for page proofs'"
        }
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
        "image" => include_str!("book/assets/read.ps1"),
        "export" => "if($d.ShowDialog($owner) -eq 'OK'){$d.SelectedPath}",
        "remove" => {
            r#"[Windows.Forms.MessageBox]::Show($owner,'Remove this frame? Text frame removal cannot be undone.','Verity','YesNo','Question','Button2').ToString()"#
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
            "{name}   |   {} / {}   {} ",
            self.number(self.visible_page()),
            self.total(),
            self.page_name(self.visible_page())
        )
    }
    fn claim_writer(&mut self, path: &Path) -> R<()> {
        if self.writer.is_none() {
            self.writer = Some(ok(RecordSession::open_magazine(path, self.disk_hash))?);
        }
        Ok(())
    }
    fn check_legacy(&self, path: &Path) -> R<()> {
        let disk = ok(fs::read(path))?;
        if disk
            .strip_prefix(MAGIC)
            .or_else(|| disk.strip_prefix(OLD_MAGIC))
            .and_then(|d| d.split_at_checked(32))
            .is_none_or(|(seal, body)| {
                seal != self.disk_hash || fingerprint(body) != self.disk_hash
            })
        {
            return Err("File changed on disk. Use Save as.".into());
        }
        Ok(())
    }
    fn save(&mut self, e: &Editor, choose: bool) -> R<bool> {
        let existing = self
            .file
            .clone()
            .filter(|p| !choose && !p.to_string_lossy().ends_with(".bak"));
        let file = match existing {
            Some(path) => path,
            None => PathBuf::from(dialog("save")?),
        };
        if file.as_os_str().is_empty() {
            return Ok(false);
        }
        self.write(e, &file)?;
        Ok(true)
    }
    pub fn close(&mut self, e: &Editor) -> R<bool> {
        self.publish(e)?;
        if !self.dirty {
            return Ok(true);
        }
        match dialog("close")?.as_str() {
            "Yes" => self.save(e, false),
            "No" => Ok(true),
            _ => Ok(false),
        }
    }
    pub fn on_page(
        &mut self,
        e: &mut Editor<'a>,
        v: View,
        (pos, p): ((i64, i64), (u32, u32)),
    ) -> R<bool> {
        let point = (i64::from(p.0), i64::from(p.1));
        let flat = self.doc.pages[self.page].angles.is_empty();
        if flat && self.flat_hit(e, v, pos)? {
            return Ok(false);
        }
        if !flat && let Some(i) = self.text_hit(point) {
            self.focus(e, self.page, i)?;
            return Ok(false);
        }
        let page = &self.doc.pages[self.page];
        let objects = &page.objects;
        self.selected = objects.iter().rposition(|o| {
            transform::contains(o.rect, transform::angle(page, &o.id, false), point)
        });
        let (x, y) = point;
        if let Some(i) = self.selected {
            let rect = objects[i].rect;
            let [l, t, w, h] = rect;
            self.gesture = Some((
                pos,
                rect,
                transform::angle(page, &objects[i].id, false) == 0
                    && x >= l + w - 16
                    && y >= t + h - 16,
            ));
            return Ok(true);
        }
        Ok(false)
    }
    fn flat_hit(&mut self, e: &mut Editor<'a>, v: View, pos: (i64, i64)) -> R<bool> {
        if self.selected.is_none()
            && (e.hover_frame(v, pos, true).is_some() || e.edge_at(v, pos).is_some())
        {
            return Ok(true);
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
            return Ok(true);
        }
        if e.frame_at(v, pos, false).is_some() {
            self.selected = None;
            return Ok(true);
        }
        Ok(false)
    }
    pub fn object_input(&mut self, e: &mut Editor, v: View, event: &Event) -> R<bool> {
        let (Some(i), Some((start, orig, resize))) = (self.selected, self.gesture) else {
            return Ok(false);
        };
        let page = &self.doc.pages[self.page];
        let angle = transform::angle(page, &page.objects[i].id, false);
        let object = &mut self.doc.pages[self.page].objects[i];
        match event {
            Event::CursorMoved { position, .. } => {
                let dx = (position.x as i64 - start.0) * 100 / v.scale as i64;
                let dy = (position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT) - start.1) * 100
                    / v.scale as i64;
                object.rect = artwork_drag(orig, resize, (dx, dy), angle);
            }
            Event::MouseInput { state, .. } if !state.is_pressed() => {
                self.gesture = None;
                let (dx, dy, id) = (
                    object.rect[0] - orig[0],
                    object.rect[1] - orig[1],
                    object.id.clone(),
                );
                self.anchor(e, &id, (dx, dy))?;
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
    pub fn follow(&mut self, e: &mut Editor<'a>) -> R<()> {
        let target = self.doc.stories[self.active].frames[e.slot_index()].page;
        if !self.order.contains(&target) {
            let t = &self.doc.stories[self.active];
            let slot = t
                .frames
                .iter()
                .position(|f| f.page == self.page)
                .ok_or("Missing visible frame")?;
            e.clamp_slot(slot)?;
            return Err(
                "This thread reaches a removed page. Undo page deletion to restore that frame."
                    .into(),
            );
        }
        if target != self.page {
            self.focus(e, target, self.active)?
        }
        Ok(())
    }
}
impl<'a> App<'a> {
    pub fn command(&mut self, n: usize) -> R<()> {
        if matches!(n, 3..=5) {
            self.activate_center()?;
        }
        if matches!(n, 6 | 7 | 16 | 17) {
            self.reveal_editor();
        }
        let Some(b) = &mut self.book else {
            return Ok(());
        };
        let e = &mut self.editor;
        if matches!(n, 3..=7 | 16 | 17) {
            b.leave_select();
        }
        match n {
            0 => open_dialog(b, e, &mut self.view)?,
            1 | 2 => save_dialog(b, e, n == 2, &mut self.bar)?,
            18 => export_dialog(b, e, &mut self.bar)?,
            3 => b.add_text(e)?,
            4 => import_dialog(b)?,
            5 => color_dialog(b)?,
            6 => fit_selection(b, &mut self.view),
            7 => remove_dialog(b, e)?,
            8..=15 => {
                b.go(e, n - 8)?;
                b.center(&mut self.view);
            }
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
        if let Some(b) = &mut self.book {
            b.publish(&self.editor)?;
        }
        self.feedback.click = None;
        self.drag = false;
        self.refresh("Ctrl+S saves   |   Page Up / Down");
        Ok(())
    }
    pub fn history(&mut self, redo: bool) -> R<()> {
        if self.transforming() {
            let b = self.book.as_mut().unwrap();
            b.object_history(&mut self.editor, redo)?;
            b.selected = None;
            return Ok(());
        }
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
        for (_, other) in self
            .doc
            .stories
            .iter()
            .zip(&self.editors)
            .filter_map(|(t, o)| o.as_ref().map(|editor| (t, editor)))
            .filter(|(t, _)| t.frames.iter().any(|f| f.page == self.page))
        {
            peers.extend(other.rectangles());
        }
        for obj in &self.doc.pages[self.page].objects {
            let [x, y, w, h] = obj.rect;
            peers.push([x, y, x + w, y + h]);
        }
        e.tools.peers = peers;
    }
    fn anchor(&mut self, e: &mut Editor, id: &str, (dx, dy): (i64, i64)) -> R<()> {
        if dx == 0 && dy == 0 {
            return Ok(());
        }
        for (i, _) in self
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(_, t)| t.frames[0].anchor.as_deref() == Some(id))
        {
            match &mut self.editors[i] {
                Some(ed) => ed.translate(dx, dy)?,
                None => e.translate(dx, dy)?,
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
fn file_body(bytes: &[u8]) -> R<&[u8]> {
    if bytes.starts_with(magazine::MAGIC) {
        return Ok(bytes);
    }
    let (seal, data) = bytes
        .strip_prefix(MAGIC)
        .or_else(|| bytes.strip_prefix(OLD_MAGIC))
        .and_then(|v| v.split_at_checked(32))
        .ok_or("Choose a C11 magazine file")?;
    if fingerprint(data) != seal {
        return Err("Damaged publication. Try the backup.".into());
    }
    if bytes.starts_with(MAGIC) != data.starts_with(b"VPUB") {
        return Err("Mismatched file version".into());
    }
    Ok(data)
}
fn load_editors<'a>(
    cap: &'a Capture,
    doc: &mut Issue,
    history: &[native::History],
) -> R<Vec<Option<Editor<'a>>>> {
    let mut editors = Vec::new();
    for (i, t) in doc.stories.iter().enumerate() {
        if t.frames.is_empty()
            || t.frames.iter().any(|f| f.page >= doc.pages.len())
            || t.paragraphs.is_empty()
        {
            return Err("Invalid story".into());
        }
        let mut e = Editor::restore(cap, t).map_err(|err| {
            format!(
                "Story {i} on {} {:?}: {err}",
                doc.pages[t.frames[0].page].name,
                t.paragraphs[0].text.chars().take(30).collect::<String>()
            )
        })?;
        if let Some(saved) = history.get(i) {
            saved.restore(cap, t, &mut e)?;
        }
        editors.push(Some(e));
    }
    for (i, t) in doc.stories.iter_mut().enumerate() {
        let editor = editors[i].as_ref().ok_or("Missing editor")?;
        editor.snapshot(t)?;
        if let Some(saved) = history.get(i) {
            saved.mark_cached(editor);
        }
    }
    Ok(editors)
}
fn validate_pages(doc: &Issue, images: &BTreeMap<String, image::RgbaImage>) -> R<()> {
    for (i, p) in doc.pages.iter().enumerate() {
        if !doc
            .stories
            .iter()
            .any(|s| s.frames.iter().any(|r| r.page == i))
        {
            return Err("Missing page content".into());
        }
        fields::validate(doc, p)?;
        validate_objects(p, images)?;
        transform::check_angles(p)?;
    }
    Ok(())
}
fn validate_objects(p: &Page, images: &BTreeMap<String, image::RgbaImage>) -> R<()> {
    for o in &p.objects {
        transform::valid_item(o.rect, false, transform::angle(p, &o.id, false))?;
        if o.asset.as_ref().is_some_and(|k| !images.contains_key(k)) {
            return Err("Invalid object".into());
        }
    }
    Ok(())
}
fn paint_page(
    book: &Book,
    e: &Editor,
    (v, out): (View, &mut [u32]),
    (number, interaction, published): (usize, Option<(bool, bool)>, bool),
) -> R<()> {
    v.paper(out)?;
    let page = &book.doc.pages[number];
    use crate::display::{Command, DisplayList, screen_color, srgb};
    let mut list = DisplayList(Vec::new());
    list.fill([0, 0, 640, 840], page.paper);
    for o in &page.objects {
        list.0.push(if let Some(asset) = &o.asset {
            Command::Image {
                asset: asset.clone(),
                rect: o.rect,
                fit: o.fit,
            }
        } else {
            Command::Fill {
                rect: o.rect,
                color: srgb(o.color),
                ellipse: o.kind == "Circle",
            }
        });
    }
    for (index, command) in list.0.into_iter().enumerate() {
        if index == 0
            && let Command::Fill {
                rect: [x, y, w, h],
                color,
                ..
            } = &command
        {
            let (l, t) = v.screen(*x, *y);
            let (r, b) = v.screen(x + w, y + h);
            v.rect(out, [l, t, r, b], screen_color(color)?);
        } else if page.objects[index - 1].insert.is_none() {
            paint_artwork(
                command,
                (v, out),
                &book.images,
                (
                    interaction.is_some() && book.selected == index.checked_sub(1),
                    transform::angle(page, &page.objects[index - 1].id, false),
                ),
            )?;
            book.caption(e, (v, out), (page, &page.objects[index - 1]));
        }
    }
    for (i, slot) in book.doc.stories.iter().enumerate().filter_map(|(i, t)| {
        t.frames
            .iter()
            .position(|r| r.page == number)
            .map(|slot| (i, slot))
    }) {
        let f = &book.doc.stories[i].frames[slot];
        let a = transform::angle(page, &f.id, true);
        let live = !published
            && i == book.active
            && interaction.is_some()
            && !book.transform.enabled
            && (book.has_inline(i) || book.styled_instance(i))
            && matches!(
                book.role(&book.doc.stories[i]),
                None | Some(fields::Role::Plain | fields::Role::Heading(_))
            );
        let generated = if live && book.styled_instance(i) {
            book.styled_live(i, e)?
        } else if live {
            book.live_inline(i, e).unwrap_or_default()
        } else if published {
            book.field(i)?
        } else if (book.shared_link(i).is_some()
            || book.role(&book.doc.stories[i]).is_some()
            || book.has_inline(i)
            || book.value(&book.doc.stories[i]).is_some())
            && (book.transform.enabled
                || i != book.active
                || interaction.is_none()
                || book.content_copy())
        {
            book.field(i)
                .unwrap_or_else(|_| book.editing_link(&book.doc.stories[i]))
        } else {
            None
        };
        let draw = |v: View, out: &mut [u32]| match (
            generated.as_ref().or(book.editors[i].as_ref()),
            interaction,
        ) {
            (Some(item), Some((active, caret))) if live => {
                item.paint((v, out), active && book.selected.is_none(), caret)
            }
            (None, Some((active, caret))) => {
                e.paint((v, out), active && book.selected.is_none(), caret)
            }
            (Some(item), _) => item.paint_slot(v, out, slot),
            (None, None) => e.paint_slot(v, out, slot),
        };
        if a == 0 {
            draw(v, out)?;
        } else {
            transform::rotate_text((v, out), (f.rect, a), draw)?;
        }
    }
    insert::foreground(book, (v, out), number, interaction.is_some())
}
fn sample(
    dest: &mut u32,
    (dx, dy): (f64, f64),
    (dw, dh): (f64, f64),
    (pic, k, ellipse, color): (Option<&image::RgbaImage>, f64, bool, u32),
) {
    if dx < -dw / 2. || dx >= dw / 2. || dy < -dh / 2. || dy >= dh / 2. {
        return;
    }
    if let Some(im) = pic {
        let (sw, sh) = (f64::from(im.width()), f64::from(im.height()));
        let u = dx / k + sw / 2.;
        let z = dy / k + sh / 2.;
        if !(u >= 0. && u < sw && z >= 0. && z < sh) {
            return;
        }
        let [red, g, blue, a] = im.get_pixel(u as u32, z as u32).0;
        let alpha = u32::from(a);
        let mix = |c: u8, n: u32| {
            ((u32::from(c) * alpha + ((*dest >> n) & 255) * (255 - alpha)) / 255) << n
        };
        *dest = mix(red, 16) | mix(g, 8) | mix(blue, 0)
    } else if !ellipse || (dx / dw).powi(2) + (dy / dh).powi(2) <= 0.25 {
        *dest = color
    }
}
fn drag_rect(orig: [i64; 4], resize: bool, (dx, dy): (i64, i64)) -> [i64; 4] {
    let [x, y, w, h] = orig;
    if resize {
        [x, y, (w + dx).clamp(1, 640 - x), (h + dy).clamp(1, 840 - y)]
    } else {
        [(x + dx).clamp(0, 640 - w), (y + dy).clamp(0, 840 - h), w, h]
    }
}
fn open_dialog<'a>(b: &mut Book<'a>, e: &mut Editor<'a>, view: &mut View) -> R<()> {
    if b.close(e)? {
        let path = dialog("open")?;
        if !path.is_empty() {
            let (new, ed) = Book::load(b.cap, Some(path.into()))?;
            let mut new = new;
            new.docks = std::mem::take(&mut b.docks);
            new.panels_hidden = b.panels_hidden;
            new.facing = b.facing;
            *b = new;
            *e = ed;
            *view = b.fitted(view.size);
        }
    }
    Ok(())
}
fn save_dialog(b: &mut Book, e: &Editor, choose: bool, bar: &mut Bar) -> R<()> {
    if b.save(e, choose)? {
        bar.report = if b.last_bytes == 0 {
            "Already saved".into()
        } else {
            format!("Saved · {} bytes written", b.last_bytes)
        };
    }
    Ok(())
}
fn export_dialog(b: &Book, e: &Editor, bar: &mut Bar) -> R<()> {
    let path = dialog("export")?;
    if !path.is_empty() {
        let target = b.export_pages(e, Path::new(&path))?;
        bar.report = format!(
            "{} PNGs in {}",
            b.total(),
            target.file_name().unwrap_or_default().to_string_lossy()
        );
    }
    Ok(())
}
fn import_dialog(b: &mut Book) -> R<()> {
    let reply = dialog("image")?;
    if !reply.is_empty() {
        b.import_reply(&reply)?;
    }
    Ok(())
}
fn color_dialog(b: &mut Book) -> R<()> {
    let s = dialog("color")?;
    if s.is_empty() {
        return Ok(());
    }
    let color = ok(s.parse())?;
    let page = &mut b.doc.pages[b.page];
    if let Some(i) = b.selected {
        let obj = &mut page.objects[i];
        if obj.asset.is_some() {
            return Err("Use Replace for pictures".into());
        }
        obj.color = color
    } else {
        page.paper = color
    }
    Ok(())
}
fn fit_selection(b: &mut Book, view: &mut View) {
    if let Some(i) = b.selected {
        let obj = &mut b.doc.pages[b.page].objects[i];
        obj.fit = !obj.fit;
    } else {
        *view = b.fitted(view.size)
    }
}
fn remove_dialog<'a>(b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
    let key = b
        .selected
        .map(|i| &b.doc.pages[b.page].objects[i].id)
        .unwrap_or(&b.doc.stories[b.active].id);
    if b.doc.pages[b.page].shared.contains_key(key) {
        return Err("Detach in Assets / Library first".into());
    }
    if dialog("remove")? != "Yes" {
        return Ok(());
    }
    if let Some(i) = b.selected.take() {
        let id = b.doc.pages[b.page].objects.remove(i).id;
        b.doc.pages[b.page]
            .angles
            .remove(&transform::key(&id, false));
        b.live.invalidate();
        detach(b, &id);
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
    Ok(())
}
fn detach(b: &mut Book, id: &String) {
    for room in b.doc.stories.iter_mut().flat_map(|s| &mut s.frames) {
        if room.anchor.as_ref() == Some(id) {
            b.art.detach(room, id);
            room.anchor = None
        }
    }
}
fn store_stack<T: Serialize>(parts: &mut magazine::Parts, key: &str, list: &[T]) -> R<()> {
    for (i, item) in list.iter().enumerate() {
        parts.insert(format!("{key}/{i}"), ok(serde_json::to_vec(item))?);
    }
    Ok(())
}
fn read_stack<T: serde::de::DeserializeOwned>(parts: &mut magazine::Parts, key: &str) -> R<Vec<T>> {
    let mut list = Vec::new();
    while let Some(bytes) = parts.remove(&format!("{key}/{}", list.len())) {
        list.push(ok(serde_json::from_slice(&bytes))?);
    }
    Ok(list)
}

fn artwork_drag(orig: [i64; 4], resize: bool, (dx, dy): (i64, i64), angle: i32) -> [i64; 4] {
    if angle == 0 {
        return drag_rect(orig, resize, (dx, dy));
    }
    let [x, y, w, h] = orig;
    let moved = [x + dx, y + dy, w, h];
    if transform::valid_item(moved, false, angle).is_ok() {
        moved
    } else {
        orig
    }
}
