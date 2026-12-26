//! Renders Duotone over the full embedded original and returns the result as PNG bytes.
//! The reader requests an allocation limit of
//! `MAX_DECODE_BYTES`. Nothing is stored, displayed or reduced here.
use super::Manifest;
use crate::book::assets::MAX_DECODE_BYTES;
use crate::book::{R, ok};
use std::io::Cursor;
use verity_out_package::Duotone;

// Use the full embedded original even when the display cache contains a thumbnail.
pub(super) fn render(bytes: &[u8], m: &Manifest, strength: u8) -> R<Vec<u8>> {
    let mut reader = ok(image::ImageReader::new(Cursor::new(bytes)).with_guessed_format())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    let mut image = ok(reader.decode())?.into_rgba8();
    let effect = Duotone::new(m.shadow, m.highlight, strength).ok_or("Invalid strength")?;
    for pixel in image.pixels_mut() {
        pixel.0 = effect.pixel(pixel.0);
    }
    let mut out = Cursor::new(Vec::new());
    ok(image.write_to(&mut out, image::ImageFormat::Png))?;
    Ok(out.into_inner())
}
