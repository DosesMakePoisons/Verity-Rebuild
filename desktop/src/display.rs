//! Ordered, device-independent publication drawing commands.
//! Coordinates stay in page units until a presenter consumes each batch.
use verity_document::publication::{ColorSpec, RgbSpace};
use verity_door::story::Ink;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayList(pub Vec<Command>);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Fill {
        rect: [i64; 4],
        color: ColorSpec,
        ellipse: bool,
    },
    Image {
        rect: [i64; 4],
        asset: String,
        fit: bool,
    },
    Glyph {
        face: [u8; 2],
        id: u16,
        size: i64,
        vertical: u8,
        baseline: [i64; 2],
        offset: [i64; 2],
        color: ColorSpec,
    },
}
pub const SUBUNITS: i64 = 10240;
pub fn srgb(color: u32) -> ColorSpec {
    let [_, r, g, b] = color.to_be_bytes();
    ColorSpec::Rgb(RgbSpace::Srgb, [r, g, b].map(|v| u16::from(v) * 257))
}
pub fn screen_color(spec: &ColorSpec) -> Result<u32, String> {
    let ColorSpec::Rgb(RgbSpace::Srgb, components) = spec else {
        return Err("No display transform for this colour space".into());
    };
    let [r, g, b] = components.map(|v| ((u32::from(v) + 128) / 257) as u8);
    Ok(u32::from_be_bytes([0, r, g, b]))
}
impl DisplayList {
    pub fn fill(&mut self, rect: [i64; 4], color: u32) {
        self.0.push(Command::Fill {
            rect,
            color: srgb(color),
            ellipse: false,
        });
    }
    pub fn glyph(
        &mut self,
        ink: Ink,
        (id, size, vertical): (u16, i64, u8),
        (baseline, offset): ([i64; 2], [i64; 2]),
    ) {
        self.0.push(Command::Glyph {
            face: [ink.family, ink.flags],
            id,
            size,
            vertical,
            baseline,
            offset,
            color: srgb(crate::font::COLORS[ink.color as usize]),
        });
    }
}
/// Accept the original magazine's integer sRGB swatches on input only.
pub mod swatch {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Tagged { srgb: [u16; 3] },
        Legacy(u32),
    }
    pub fn serialize<S: Serializer>(v: &u32, s: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Tagged {
            srgb: [u16; 3],
        }
        let [_, r, g, b] = v.to_be_bytes();
        Tagged {
            srgb: [r, g, b].map(|c| u16::from(c) * 257),
        }
        .serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
        match Saved::deserialize(d)? {
            Saved::Legacy(v) if v <= 0xffffff => Ok(v),
            Saved::Tagged { srgb } if srgb.iter().all(|v| v % 257 == 0) => {
                let [r, g, b] = srgb.map(|v| (v / 257) as u8);
                Ok(u32::from_be_bytes([0, r, g, b]))
            }
            _ => Err(serde::de::Error::custom("Unsupported sRGB value")),
        }
    }
}
