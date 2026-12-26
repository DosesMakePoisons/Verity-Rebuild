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
        if b.images.contains_key(&key)
            || b.metadata.contains_key(&key)
            || b.doc.assets.contains_key(&key)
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
        b.images.insert(key.clone(), image);
        #[cfg(test)]
        probe::stop(Stop::Image)?;
        b.metadata.insert(key.clone(), info);
        #[cfg(test)]
        probe::stop(Stop::Metadata)?;
        b.doc.assets.insert(key, bytes);
        #[cfg(test)]
        probe::stop(Stop::Asset)?;
        Ok(stored)
    }
    pub(super) fn matches(&self, b: &Book) -> bool {
        b.metadata.get(&self.key) == Some(&self.info)
            && b.images.get(&self.key).is_some_and(|i| {
                i.dimensions() == self.dimensions && fingerprint(i.as_raw()) == self.pixels
            })
            && b.doc
                .assets
                .get(&self.key)
                .is_some_and(|s| fingerprint(s.as_bytes()) == self.encoded)
    }
}
