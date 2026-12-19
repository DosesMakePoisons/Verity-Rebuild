use super::*;
mod art;
mod assets;
pub(crate) use assets::exchange::caption_command;
pub(crate) mod detail;
mod docks;
mod fields;
mod form;
mod insert;
mod library;
mod native;
pub(crate) use native::{FlowHost, generated_key};
mod object;
mod package;
pub(crate) mod publication;
pub(crate) use package::package_command;
use verity_studio::{ObjectAction, ObjectKind};
mod navigation;
mod overflow;
mod pages;
mod recovery;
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<[u8; 5]>,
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
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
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
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    extensions: BTreeMap<String, String>,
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
    destinations: std::cell::OnceCell<R<verity_studio::pagination::Destinations>>,
    inline: Vec<threads::Inline>,
    live: native::Live,
    writer: Option<RecordSession<magazine::Tip>>,
    journal: bool,
    recovering: bool,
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
    optional: magazine::Parts,
    extension_required: bool,
    disk_hash: [u8; 32],
    file: Option<PathBuf>,
    gesture: Option<((i64, i64), [i64; 4], bool)>,
    art: art::History,
    transform: transform::Session,
    docket: transform::docket::Pane,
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
    fn import(&mut self, data: &[u8]) -> R<()> {
        self.import_named(data, "Embedded image".into())
    }
    fn import_named(&mut self, data: &[u8], name: String) -> R<()> {
        self.import_photo(data, assets::Photo::new(name))
    }
    fn import_photo(&mut self, data: &[u8], photo: assets::Photo) -> R<()> {
        let target = self.selected();
        if let Some(i) = target {
            self.check_object(i, ObjectAction::Replace)?;
        }
        let (image, info) = decode(data)?;
        let key = uid();
        let objects = &mut self.doc.pages[self.page].objects;
        if let Some(i) = target {
            objects[i].photo = photo.replacing(&objects[i].photo);
            objects[i].kind = "Image".into();
            objects[i].asset = Some(key.clone());
        } else {
            let i = objects.len();
            objects.push(Object {
                extensions: BTreeMap::new(),
                insert: None,
                photo,
                id: uid(),
                kind: "Image".into(),
                asset: Some(key.clone()),
                rect: [110, 260, 420, 320],
                fit: true,
                color: 0,
            });
            self.select_art(Some(i));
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
        self.live.editor(self.cap, &t)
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
mod reading;
#[cfg(test)]
mod regression;
#[cfg(test)]
mod tests;
mod verification;

mod opening;
mod saving;
use saving::{read_stack, store_stack};
mod interaction;
use interaction::{cancel_drag, detach};
mod painting;
use painting::{paint_artwork, paint_page};
mod dialogs;
use dialogs::{choose_color, dialog, export_dialog, import_dialog, open_dialog, save_dialog};
