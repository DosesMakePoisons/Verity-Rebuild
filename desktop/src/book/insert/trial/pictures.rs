//! Append-only image writes. Only keys reserved here can be rolled back.
use super::*;

pub(super) struct Stored {
    pub(super) key: String,
    pixels: [u8; 32],
    dimensions: (u32, u32),
    encoded: [u8; 32],
    info: assets::Info,
}

impl Stored {
    pub(super) fn append(
        b: &mut Book,
        keys: &mut Vec<String>,
        (image, info): (image::RgbaImage, assets::Info),
        png: Vec<u8>,
    ) -> R<Self> {
        #[cfg(test)]
        let key = probe::key();
        #[cfg(not(test))]
        let key = uid();
        if b.pictures.images.contains_key(&key)
            || b.pictures.metadata.contains_key(&key)
            || b.work.doc.assets.contains_key(&key)
        {
            return Err("This picture name is already in use. Apply again.".into());
        }
        keys.push(key.clone());
        let bytes = STANDARD.encode(png);
        let stored = Self {
            key: key.clone(),
            dimensions: image.dimensions(),
            pixels: fingerprint(image.as_raw()),
            encoded: fingerprint(bytes.as_bytes()),
            info: info.clone(),
        };
        b.pictures.images.insert(key.clone(), image);
        #[cfg(test)]
        probe::stop(Stop::Image)?;
        b.pictures.metadata.insert(key.clone(), info);
        #[cfg(test)]
        probe::stop(Stop::Metadata)?;
        b.work.doc.assets.insert(key, bytes);
        #[cfg(test)]
        probe::stop(Stop::Asset)?;
        Ok(stored)
    }
    pub(super) fn matches(&self, b: &Book) -> bool {
        b.pictures.metadata.get(&self.key) == Some(&self.info)
            && b.pictures.images.get(&self.key).is_some_and(|i| {
                i.dimensions() == self.dimensions && fingerprint(i.as_raw()) == self.pixels
            })
            && b.work
                .doc
                .assets
                .get(&self.key)
                .is_some_and(|s| fingerprint(s.as_bytes()) == self.encoded)
    }
}
