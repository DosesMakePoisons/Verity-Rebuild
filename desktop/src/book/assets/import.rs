//! Places or replaces one picture from the bytes of an image file.
//! Updates the placement, selection and artwork history. Keeps the
//! decoded preview and its metadata, and one new stored asset holding the exact bytes given.
//! Nothing is changed until the bytes decode. No file or dialog access.
use super::preview::decode;
use crate::book::{Book, Object, R, assets, uid};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::collections::BTreeMap;
use verity_studio::ObjectAction;

impl Book<'_> {
    pub(in crate::book) fn import(&mut self, data: &[u8]) -> R<()> {
        self.import_named(data, "Embedded image".into())
    }
    pub(in crate::book) fn import_named(&mut self, data: &[u8], name: String) -> R<()> {
        self.import_photo(data, assets::Photo::new(name))
    }
    pub(in crate::book) fn import_photo(&mut self, data: &[u8], photo: assets::Photo) -> R<()> {
        let target = self.selected();
        if let Some(i) = target {
            self.check_object(i, ObjectAction::Replace)?;
        }
        let (image, info) = decode(data)?;
        let key = uid();
        let objects = &mut self.work.doc.pages[self.page].objects;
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
                rect: self.work.format.picture,
                fit: true,
                color: 0,
            });
            self.select_art(Some(i));
        }
        self.changes.history_dirty |= self.work.art.capture(&mut self.work.doc.pages, self.page);
        self.pictures.metadata.insert(key.clone(), info);
        self.pictures.images.insert(key.clone(), image);
        self.work.doc.assets.insert(key, STANDARD.encode(data));
        Ok(())
    }
}
