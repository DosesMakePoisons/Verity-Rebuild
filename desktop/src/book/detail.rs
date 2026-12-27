//! Restricted DXF profile. Preserve the source and validate the placed rendition before reuse.
use super::*;
use crate::paper::{DETAIL_ORIGIN, DETAIL_SIZE};
use std::io::{Cursor, Read};

const ID: &str = "verity.detail.horizontal-mm-1";
const BAD: &str = "Expected one horizontal LINE from the origin in whole mm (2 to 3175)";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    dxf: String,
    png: [u8; 32],
    original: [u8; 32],
}

fn length(dxf: &str) -> R<u32> {
    if dxf.len() > 2048 {
        return Err(BAD.into());
    }
    let fields: Vec<_> = dxf.lines().map(str::trim).collect();
    let [
        "0",
        "SECTION",
        "2",
        "HEADER",
        "9",
        "$INSUNITS",
        "70",
        "4",
        "0",
        "ENDSEC",
        "0",
        "SECTION",
        "2",
        "ENTITIES",
        "0",
        "LINE",
        "8",
        "0",
        "10",
        "0",
        "20",
        "0",
        "30",
        "0",
        "11",
        value,
        "21",
        "0",
        "31",
        "0",
        "0",
        "ENDSEC",
        "0",
        "EOF",
    ] = fields.as_slice()
    else {
        return Err(BAD.into());
    };
    value
        .parse::<u32>()
        .ok()
        .filter(|v| (2..=3175).contains(v))
        .ok_or_else(|| BAD.into())
}

// The picture spans 180 points, or 63.5 mm. 1270 samples give 20 per mm on paper.
fn drawing(mm: u32) -> image::RgbaImage {
    let mut pixels = image::RgbaImage::new(1270, 254);
    let width = (mm * 2 + 2) / 5;
    for y in 75..175 {
        for x in 0..width {
            pixels.put_pixel(x, y, image::Rgba([16, 112, 103, 255]));
        }
    }
    pixels
}
fn rendition(mm: u32) -> R<Vec<u8>> {
    let pixels = drawing(mm);
    let mut bytes = Cursor::new(Vec::new());
    ok(pixels.write_to(&mut bytes, image::ImageFormat::Png))?;
    Ok(bytes.into_inner())
}

pub(super) enum Placement {
    Place(usize),
    Revise(usize),
}

impl Book<'_> {
    pub(super) fn detail_length(&self, o: &Object) -> R<Option<u32>> {
        let Some(data) = o.extensions.get(ID) else {
            return Ok(None);
        };
        let saved: Source = ok(serde_json::from_str(data))?;
        let png = o
            .asset
            .as_ref()
            .and_then(|k| self.work.doc.assets.get(k))
            .ok_or("Missing detail")?;
        let mm = length(&saved.dxf)?;
        // A valid source and a valid PNG can still come from different revisions.
        // This profile always fits inside the full-resolution display cache.
        let pixels = o
            .asset
            .as_ref()
            .and_then(|key| self.pictures.images.get(key))
            .ok_or("Missing detail pixels")?;
        if fingerprint(saved.dxf.as_bytes()) != saved.original
            || o.rect[2..] != DETAIL_SIZE
            || fingerprint(png.as_bytes()) != saved.png
            || *pixels != drawing(mm)
        {
            return Err(
                "Detail size or rendition has changed. Check scale before publishing.".into(),
            );
        }
        Ok(Some(mm))
    }

    fn revised_detail(&self, sheet: &Page, o: &Object) -> R<Object> {
        if sheet.shared.contains_key(&o.id) || o.extensions.len() != 1 {
            return Err("Detach other effects or shared components before revising".into());
        }
        self.detail_length(o)?;
        Ok(o.clone())
    }

    pub(super) fn detail(&mut self, e: &Editor, placement: Placement, dxf: String) -> R<()> {
        let (page, replace) = match placement {
            Placement::Place(page) => (page, false),
            Placement::Revise(page) => (page, true),
        };
        let mm = length(&dxf)?;
        self.publish(e)?;
        let sheet = self.work.doc.pages.get(page).ok_or("Missing sheet")?;
        let mut slots = sheet
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.extensions.contains_key(ID));
        let prior = slots.next();
        if slots.next().is_some() || prior.is_some() != replace {
            return Err(
                "Place on a sheet without a detail or revise exactly one existing detail".into(),
            );
        }
        let mut object = if let Some((_, o)) = prior {
            self.revised_detail(sheet, o)?
        } else {
            let mut photo = assets::Photo::new("Deck section.dxf".into());
            photo.caption = assets::Caption::Title;
            Object {
                id: uid(),
                rect: [
                    DETAIL_ORIGIN.0,
                    DETAIL_ORIGIN.1,
                    DETAIL_SIZE[0],
                    DETAIL_SIZE[1],
                ],
                fit: true,
                color: 0,
                kind: "Image".into(),
                insert: None,
                asset: None,
                photo,
                extensions: BTreeMap::new(),
            }
        };
        let bytes = rendition(mm)?;
        let (pixels, info) = decode(&bytes)?;
        let encoded = STANDARD.encode(bytes);
        let key = uid();
        if self.work.doc.assets.contains_key(&key) {
            return Err("Existing asset key".into());
        }
        let state = Source {
            original: fingerprint(dxf.as_bytes()),
            dxf,
            png: fingerprint(encoded.as_bytes()),
        };
        object
            .extensions
            .insert(ID.into(), ok(serde_json::to_string(&state))?);
        object.asset = Some(key.clone());
        if let Some((i, _)) = prior {
            self.work.doc.pages[page].objects[i] = object;
        } else {
            self.work.doc.pages[page].objects.push(object);
        }
        self.work.extension_required = true;
        self.pictures.images.insert(key.clone(), pixels);
        self.pictures.metadata.insert(key.clone(), info);
        self.work.doc.assets.insert(key, encoded);
        self.publish(e)
    }
}

pub(crate) fn command() -> Option<R<()>> {
    let mut args = std::env::args_os().skip(1);
    let revise = match args.next()?.to_str()? {
        "--place-detail" => false,
        "--revise-detail" => true,
        _ => return None,
    };
    Some((|| {
        let args: Vec<_> = args.collect();
        let [file, n, source, dest] = args.as_slice() else {
            return Err("Expected FILE PAGE DETAIL.dxf NEW_FILE".into());
        };
        let mut dxf = String::new();
        ok(ok(fs::File::open(source))?
            .take(2049)
            .read_to_string(&mut dxf))?;
        let cap = capture()?;
        let (mut book, editor) = Book::open_file(&cap, file.into())?;
        let idx = n
            .to_str()
            .and_then(|s| s.parse::<usize>().ok())
            .and_then(|n| n.checked_sub(1))
            .ok_or("Expected page number")?;
        let page = *book.work.paging.order.get(idx).ok_or("Missing sheet")?;
        let placement = if revise {
            Placement::Revise(page)
        } else {
            Placement::Place(page)
        };
        book.detail(&editor, placement, dxf)?;
        book.write_mode(&editor, Path::new(dest), true)
    })())
}

#[test]
fn restricted_units_and_size() {
    let sample = include_str!("../../samples/detail.dxf");
    assert_eq!(length(sample), Ok(2000));
    for bad in [
        sample.replace("$INSUNITS", "$X"),
        sample.replace("2000", "3176"),
        sample.replace("2000", "-5"),
        sample.replace("LINE", "ARC"),
        sample.repeat(2),
    ] {
        assert!(length(&bad).is_err());
    }
}
