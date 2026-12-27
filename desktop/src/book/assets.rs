//! Embedded originals are authoritative. Only decoded display pixels are reduced.
use super::*;

pub(super) mod exchange;
mod import;
mod panel;
pub(super) mod preview;
pub(super) use panel::{height, hit, paint};
/// Allocation limit requested for each image reader.
/// Shared by the display preview and full Duotone rendering.
pub(super) const MAX_DECODE_BYTES: u64 = 192 * 1024 * 1024;
#[derive(Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Photo {
    name: String,
    title: String,
    credit: String,
    pub(super) caption: Caption,
}
#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Caption {
    #[default]
    Off,
    Title,
    File,
    Details,
}
impl Photo {
    pub(super) fn empty(&self) -> bool {
        self == &Self::default()
    }
    pub(super) fn new(name: String) -> Self {
        Self {
            name,
            ..Self::default()
        }
    }
    pub(super) fn replacing(mut self, old: &Self) -> Self {
        self.caption = old.caption;
        self
    }
}
/// The decoded pictures an issue uses, by asset name. Used by Book for drawing and import.
pub(super) struct Pictures {
    pub(super) metadata: BTreeMap<String, Info>,
    pub(super) images: BTreeMap<String, image::RgbaImage>,
    /// Technical inserts already scaled for the screen.
    pub(super) prints: insert::Preview,
}
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Info {
    pub(super) size: (u32, u32),
    format: String,
    bytes: usize,
}
impl Info {
    pub(super) fn new(img: &image::DynamicImage, format: image::ImageFormat, bytes: usize) -> Self {
        Self {
            size: (img.width(), img.height()),
            format: format!("{format:?}   {:?}", img.color()).to_uppercase(),
            bytes,
        }
    }
    pub(super) fn ppi(&self, o: &Object) -> f64 {
        let [_, _, w, h] = o.rect;
        72. / scale(
            (w as f64, h as f64),
            (self.size.0 as f64, self.size.1 as f64),
            o.fit,
        )
    }
}
pub(super) fn scale((w, h): (f64, f64), (x, y): (f64, f64), fit: bool) -> f64 {
    if fit {
        (w / x).min(h / y)
    } else {
        (w / x).max(h / y)
    }
}
impl Object {
    fn filename(&self) -> String {
        if !self.photo.name.is_empty() {
            return self.photo.name.clone();
        }
        match self.asset.as_deref() {
            Some("0") => "Lantern Point".into(),
            Some("1") => "Evening harbour".into(),
            Some("2") => "Coastal trail".into(),
            _ => "Embedded image".into(),
        }
    }
    // A rendition changes the pixels but still describes the same photograph.
    // Template filenames are implicit in their original asset keys.
    pub(super) fn set_rendition(&mut self, key: String) {
        let filename = self.filename();
        self.asset = Some(key);
        if self.filename() != filename {
            self.photo.name = filename;
        }
    }
    pub(super) fn title(&self) -> String {
        if !self.photo.title.is_empty() {
            return self.photo.title.clone();
        }
        let name = self.filename();
        Path::new(&name)
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .replace(['_', '-'], " ")
    }
    pub(super) fn caption_text(&self, info: &Info) -> String {
        match self.photo.caption {
            Caption::Off => String::new(),
            Caption::File => self.filename(),
            Caption::Title if !self.photo.credit.is_empty() => {
                format!("{}   /   {}", self.title(), self.photo.credit)
            }
            Caption::Title => self.title(),
            Caption::Details => format!(
                "{}    ·    {} × {} px    ·    {:.0} ppi",
                self.title(),
                info.size.0,
                info.size.1,
                info.ppi(self)
            ),
        }
    }
}
impl Book<'_> {
    pub(super) fn import_reply(&mut self, reply: &str) -> R<()> {
        let [path, title, credit]: [String; 3] = ok(serde_json::from_str(reply))?;
        let file = Path::new(&path);
        let mut photo = Photo::new(
            file.file_name()
                .ok_or("Missing filename")?
                .to_string_lossy()
                .into_owned(),
        );
        photo.title = clean(&title);
        photo.credit = clean(&credit);
        self.import_photo(&ok(fs::read(file))?, photo)
    }
    pub(super) fn info(&self, o: &Object) -> Option<&Info> {
        self.pictures.metadata.get(o.asset.as_ref()?)
    }
    pub(super) fn caption(
        &self,
        e: &Editor,
        (v, out): (View, &mut [u32]),
        (page, o): (&Page, &Object),
    ) {
        if o.photo.caption == Caption::Off {
            return;
        }
        let Some(info) = self.info(o) else { return };
        let text = o.caption_text(info);
        let angle = transform::angle(page, &o.id, false);
        let draw = |v: View, out: &mut [u32]| {
            strip(e, (v, out), o.rect, &text);
            Ok(())
        };
        if angle == 0 {
            strip(e, (v, out), o.rect, &text)
        } else {
            let _ = transform::rotate_text((v, out), (o.rect, angle), draw);
        }
    }
}

impl Publication {
    pub(super) fn placements(&self) -> Vec<(usize, usize)> {
        self.paging
            .order
            .iter()
            .flat_map(|&n| {
                self.doc.pages[n]
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| o.picture())
                    .map(move |(i, _)| (n, i))
            })
            .collect()
    }
}
fn strip(e: &Editor, (v, out): (View, &mut [u32]), [x, y, w, h]: [i64; 4], text: &str) {
    let (l, t) = v.screen(x, y);
    let (r, b) = v.screen(x + w, y + h);
    let size = (12 * i64::from(v.scale) / 100).max(1).min((b - t) / 2);
    if size < 1 || r - l < 3 * size {
        return;
    }
    let ink = Ink {
        family: 1,
        color: 11,
        ..Default::default()
    };
    let width = r - l - 2 * size;
    let text = short(e, (size, ink), text, width);
    v.rect(out, [l, b - 2 * size, r, b], 0x123b40);
    e.font
        .label((v, out), (&text, (l + size, b - size * 2 / 3)), (size, ink));
}
pub(super) fn short(e: &Editor, (size, ink): (i64, Ink), text: &str, width: i64) -> String {
    if e.font.width(text, size, ink) <= width {
        return text.into();
    }
    let mut result = String::new();
    for c in text.chars() {
        let candidate = format!("{result}{c}…");
        if e.font.width(&candidate, size, ink) > width {
            break;
        }
        result.push(c)
    }
    result.push('…');
    result
}
#[derive(Clone, Copy)]
pub(super) enum Action {
    Jump(usize, usize),
    Reuse(usize, usize),
    Replace,
    Fit(bool),
    Caption(Caption),
    Metadata,
    Duotone,
    Place,
}
impl App<'_> {
    pub(super) fn asset_action(&mut self, cmd: Action) -> R<()> {
        if let Action::Jump(n, i) = cmd {
            self.visit_asset(n, i)?;
            let b = self.book.as_mut().unwrap();
            b.select_art(Some(i));
            self.docks.top_assets();
            return Ok(());
        }
        if matches!(cmd, Action::Reuse(..) | Action::Place) {
            self.activate_center()?;
        } else {
            self.reveal_editor();
        }
        let b = self.book.as_mut().ok_or("Open a publication")?;
        if let Action::Reuse(n, i) = cmd {
            let copy = b.reused_picture(n, i);
            b.leave_select();
            let objects = &mut b.work.doc.pages[b.page].objects;
            let i = objects.len();
            objects.push(copy);
            b.select_art(Some(i));
            self.docks.top_assets();
            return b.publish(&self.editor);
        }
        if matches!(cmd, Action::Place) {
            import_dialog(b, None)?;
            return b.publish(&self.editor);
        }
        let i = b.selected_picture().ok_or("Select one image in Assets")?;
        if matches!(cmd, Action::Replace) {
            return self.object_action(ObjectAction::Replace);
        }
        if matches!(cmd, Action::Duotone) {
            return b.edit_duotone(&self.editor);
        }
        let obj = &mut b.work.doc.pages[b.page].objects[i];
        match cmd {
            Action::Fit(fit) => obj.fit = fit,
            Action::Caption(c) => obj.photo.caption = c,
            Action::Metadata if !edit_metadata(&mut obj.photo)? => return Ok(()),
            Action::Metadata => {}
            _ => return Ok(()),
        }
        b.leave_select();
        b.select_art(Some(i));
        b.publish(&self.editor)?;
        self.bar.report = "Image updated   /   Ctrl+Z to undo".into();
        Ok(())
    }
}

fn edit_metadata(photo: &mut Photo) -> R<bool> {
    let Some([title, credit]) = form::edit(
        "Image metadata",
        [
            ("Title (blank uses filename)", photo.title.as_str()),
            ("Credit", photo.credit.as_str()),
        ],
        180,
    )?
    else {
        return Ok(false);
    };
    (photo.title, photo.credit) = (title, credit);
    Ok(true)
}

fn clean(s: &str) -> String {
    verity_studio::field_text(s, 180)
}

impl Book<'_> {
    fn reused_picture(&mut self, n: usize, i: usize) -> Object {
        let mut copy = self.work.doc.pages[n].objects[i].clone();
        let angle = transform::angle(&self.work.doc.pages[n], &copy.id, false);
        copy.id = uid();
        if !copy.has_docket() {
            copy.rect = self.work.format.picture;
        } else if angle != 0 {
            self.work.doc.pages[self.page]
                .angles
                .insert(transform::key(&copy.id, false), angle);
        }
        copy
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assets_caption_sources() {
        let mut o = Object {
            extensions: BTreeMap::new(),
            insert: None,
            id: uid(),
            kind: "Image".into(),
            rect: [10, 10, 144, 72],
            fit: true,
            color: 0,
            asset: Some("test".into()),
            photo: Photo::new("Harbour_at_sunrise.png".into()),
        };
        let info = Info {
            size: (600, 300),
            format: "PNG".into(),
            bytes: 100,
        };
        o.photo.caption = Caption::Title;
        assert_eq!(o.caption_text(&info), "Harbour at sunrise");
        o.photo.title = clean("  Côte   d’Azur ");
        o.photo.credit = clean("Mary  Jones");
        assert_eq!(o.caption_text(&info), "Côte d’Azur   /   Mary Jones");
        o.photo.caption = Caption::File;
        assert_eq!(o.caption_text(&info), "Harbour_at_sunrise.png");
        o.photo.caption = Caption::Details;
        assert!(o.caption_text(&info).ends_with("300 ppi"));
        o.rect[2] = 288;
        o.fit = false;
        assert!(o.caption_text(&info).ends_with("150 ppi"));
        o.photo = Photo::new("Another.jpg".into()).replacing(&o.photo);
        assert!(o.caption_text(&info).starts_with("Another "));
        assert!(o.photo.credit.is_empty());
    }
}
