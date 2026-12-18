//! One data-only operator. Opening, copying and painting use only native image data.
use super::*;
use std::io::{Cursor, Read};

pub(super) use verity_door::extensions::FEATURE;
mod install;
pub(crate) use install::package_command;
const ID: &str = "org.verity.duotone";
const FILE: &str = "duotone.vpkg";
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Example {
    template_sha256: String,
    page: u16,
    object: u16,
    strength: u8,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    id: String,
    version: u32,
    requires: String,
    shadow: [u8; 3],
    highlight: [u8; 3],
    example: Example,
}

fn release_version(name: &std::ffi::OsStr) -> Option<&str> {
    name.to_str()?
        .strip_prefix("duotone-v")?
        .strip_suffix(".vpkg")
}

pub(super) fn discover(folder: &Path) -> R<Manifest> {
    let mut chosen = load(&folder.join(FILE))?.0;
    let initial = chosen.version;
    for entry in ok(fs::read_dir(folder))? {
        let entry = ok(entry)?;
        let name = entry.file_name();
        let Some(version) = release_version(&name) else {
            continue;
        };
        let v = ok(version.parse::<u32>())?;
        let next = load(&entry.path())?.0;
        if v != next.version || version != v.to_string() || v <= initial {
            return Err("Conflicting Duotone release".into());
        }
        if v > chosen.version {
            chosen = next;
        }
    }
    Ok(chosen)
}
fn load(path: &Path) -> R<(Manifest, Vec<u8>)> {
    let file = fs::File::open(path).map_err(|e| format!("{} - {e}", path.display()))?;
    let mut data = Vec::new();
    ok(file.take(8193).read_to_end(&mut data))?;
    if data.len() > 8192 {
        return Err("Duotone package exceeds 8 KiB".into());
    }
    let m: Manifest = ok(serde_json::from_slice(&data))?;
    if m.id != ID || m.requires != "rgba8-duotone-1" || m.version == 0 || m.example.strength > 100 {
        return Err("Unsupported Duotone package or example".into());
    }
    if !m.example.compatible() {
        return Err("Incompatible example document".into());
    }
    Ok((m, data))
}

impl Example {
    fn compatible(&self) -> bool {
        // Discovery checks every release against the same embedded template.
        static TEMPLATE: std::sync::LazyLock<(String, Vec<Vec<bool>>)> =
            std::sync::LazyLock::new(|| {
                let data = include_bytes!("../../tideline.json");
                let pages = serde_json::from_slice::<Issue>(data)
                    .map(|doc| {
                        doc.pages
                            .iter()
                            .map(|p| p.objects.iter().map(Object::picture).collect())
                            .collect()
                    })
                    .unwrap_or_default();
                (install::digest(data), pages)
            });
        self.template_sha256 == TEMPLATE.0
            && self.page > 0
            && self.object > 0
            && TEMPLATE
                .1
                .get(usize::from(self.page - 1))
                .and_then(|page| page.get(usize::from(self.object - 1)))
                == Some(&true)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    version: u32,
    strength: u8,
    shadow: [u8; 3],
    highlight: [u8; 3],
    source: String,
    original: [u8; 32],
    rendition: String,
    result: [u8; 32],
}

pub(super) fn attached(o: &Object) -> bool {
    o.extensions.contains_key(ID)
}

fn settings(o: &Object) -> R<Option<Settings>> {
    o.extensions
        .get(ID)
        .map(|s| ok(serde_json::from_str(s)))
        .transpose()
}

impl Book<'_> {
    pub(super) fn edit_duotone(&mut self, e: &Editor) -> R<()> {
        let folder = ok(std::env::current_exe())?.with_file_name("packages");
        let m = discover(&folder)?;
        let i = self.selected_picture().ok_or("Select one picture")?;
        let old = settings(&self.doc.pages[self.page].objects[i])?;
        let label = match old {
            Some(s) => format!(
                "Saved v{} at {}%. Apply v{} strength (0–100)",
                s.version, s.strength, m.version
            ),
            None => format!("Strength (0–100). Example {}%", m.example.strength),
        };
        let Some([value]) = form::edit(&format!("Duotone v{}", m.version), [(&label[..], "")], 3)?
        else {
            return Ok(());
        };
        self.apply_duotone(e, &m, value.parse().map_err(|_| "Enter 0–100")?)
    }

    fn original(&self, o: &Object, m: &Manifest, strength: u8) -> R<Option<(String, [u8; 32])>> {
        let key = o.asset.as_ref().ok_or("Missing picture")?;
        let Some(s) = settings(o)? else {
            return Ok(Some((key.clone(), self.asset_hash(key)?)));
        };
        if s.version == 0 || s.strength > 100 {
            return Err("Invalid saved Duotone settings".into());
        }
        if s.version > m.version
            || (s.version == m.version && (s.shadow, s.highlight) != (m.shadow, m.highlight))
        {
            return Err("Install the saved Duotone version or a newer release".into());
        }
        if key != &s.rendition || self.asset_hash(key)? != s.result {
            return Err(
                "Picture changed by hand. Kept the editor's image and Duotone source.".into(),
            );
        }
        if self.asset_hash(&s.source)? != s.original {
            return Err("Duotone source changed".into());
        }
        if s.version == m.version && s.strength == strength {
            return Ok(None);
        }
        Ok(Some((s.source, s.original)))
    }

    fn asset_hash(&self, key: &str) -> R<[u8; 32]> {
        let encoded = self.doc.assets.get(key).ok_or("Missing Duotone asset")?;
        Ok(fingerprint(encoded.as_bytes()))
    }

    pub(super) fn apply_duotone(&mut self, e: &Editor, m: &Manifest, strength: u8) -> R<()> {
        if strength > 100 || self.gesture.is_some() || self.transform.drag.is_some() {
            return Err("Finish any drag and enter a strength from 0 to 100".into());
        }
        self.publish(e)?;
        let i = self.selected_picture().ok_or("Select one picture")?;
        let page = &self.doc.pages[self.page];
        let o = &page.objects[i];
        if page.shared.contains_key(&o.id) {
            return Err("Detach the library picture before applying Duotone".into());
        }
        let Some((source, original)) = self.original(o, m, strength)? else {
            return Ok(());
        };
        let png = render(
            &ok(STANDARD.decode(&self.doc.assets[&source]))?,
            m,
            strength,
        )?;
        let (pixels, info) = decode(&png)?;
        let key = uid();
        if self.doc.assets.contains_key(&key) {
            return Err("Asset identity already in use".into());
        }
        let data = STANDARD.encode(png);
        let state = Settings {
            version: m.version,
            strength,
            source,
            original,
            shadow: m.shadow,
            highlight: m.highlight,
            rendition: key.clone(),
            result: fingerprint(data.as_bytes()),
        };
        let encoded = ok(serde_json::to_string(&state))?;
        let o = &mut self.doc.pages[self.page].objects[i];
        o.extensions.insert(ID.into(), encoded);
        self.extension_required = true;
        o.set_rendition(key.clone());
        self.images.insert(key.clone(), pixels);
        self.metadata.insert(key.clone(), info);
        self.doc.assets.insert(key, data);
        self.publish(e)
    }
}

// Use the full embedded original even when the display cache contains a thumbnail.
fn render(bytes: &[u8], m: &Manifest, strength: u8) -> R<Vec<u8>> {
    let mut reader = ok(image::ImageReader::new(Cursor::new(bytes)).with_guessed_format())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(192 * 1024 * 1024);
    reader.limits(limits);
    let mut image = ok(reader.decode())?.into_rgba8();
    let amount = u32::from(strength);
    for pixel in image.pixels_mut() {
        let [r, g, b, _] = pixel.0.map(u32::from);
        let luma = (54 * r + 183 * g + 19 * b + 128) / 256;
        for (i, channel) in pixel.0[..3].iter_mut().enumerate() {
            let tone =
                (u32::from(m.shadow[i]) * (255 - luma) + u32::from(m.highlight[i]) * luma + 127)
                    / 255;
            *channel = ((u32::from(*channel) * (100 - amount) + tone * amount + 50) / 100) as u8;
        }
    }
    let mut out = Cursor::new(Vec::new());
    ok(image.write_to(&mut out, image::ImageFormat::Png))?;
    Ok(out.into_inner())
}

#[cfg(test)]
mod tests;
