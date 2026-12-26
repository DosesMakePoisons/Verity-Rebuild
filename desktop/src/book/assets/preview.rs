//! Decodes image bytes into display pixels and a description of the original.
//! The reader requests an allocation limit of
//! `MAX_DECODE_BYTES`, and reduces images larger than 2400 pixels on either side for display.
//! The metadata always describes the full original.
use crate::book::assets::{self, MAX_DECODE_BYTES};
use crate::book::{R, ok};

pub(in crate::book) fn decode(bytes: &[u8]) -> R<(image::RgbaImage, assets::Info)> {
    let mut reader =
        ok(image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(MAX_DECODE_BYTES);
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
