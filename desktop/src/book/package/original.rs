//! Decides which stored asset a Duotone render must start from, or that none is needed.
//! Reads the object's saved settings and the stored assets,
//! and refuses when the release, the artwork or the source no longer matches them.
use super::{Manifest, settings};
use crate::book::{Book, Object, R};
use verity_out_package::{Duotone, Refusal, Saved};
use verity_record::fingerprint;

impl Book<'_> {
    pub(super) fn original(
        &self,
        o: &Object,
        m: &Manifest,
        strength: u8,
    ) -> R<Option<(String, [u8; 32])>> {
        let key = o.asset.as_ref().ok_or("Missing picture")?;
        let Some(s) = settings(o)? else {
            return Ok(Some((key.clone(), self.asset_hash(key)?)));
        };
        let saved = Saved {
            version: s.version,
            effect: Duotone::new(s.shadow, s.highlight, s.strength)
                .ok_or("Invalid saved Duotone settings")?,
            rendition: &s.rendition,
            seals: [s.original, s.result],
        };
        let effect = Duotone::new(m.shadow, m.highlight, strength).ok_or("Invalid strength")?;
        let current = [self.asset_hash(&s.source)?, self.asset_hash(key)?];
        match saved.needs_render((m.version, effect), key, current) {
            Err(Refusal::Release) => {
                return Err("Install the saved Duotone version or a newer release".into());
            }
            Err(Refusal::Artwork) => {
                return Err(
                    "Picture changed by hand. Kept the editor's image and Duotone source.".into(),
                );
            }
            Err(Refusal::Original) => return Err("Duotone source changed".into()),
            Ok(false) => return Ok(None),
            Ok(true) => {}
        }
        Ok(Some((s.source, s.original)))
    }

    fn asset_hash(&self, key: &str) -> R<[u8; 32]> {
        let encoded = self
            .work
            .doc
            .assets
            .get(key)
            .ok_or("Missing Duotone asset")?;
        Ok(fingerprint(encoded.as_bytes()))
    }
}
