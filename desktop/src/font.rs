//! Isolated Latin composition trial, installed Windows faces.
use crate::view::View;
use ab_glyph::{Font, FontRef, GlyphId, point};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc, sync::OnceLock};
use verity_door::story::Composition;
use verity_door::story::measure::{Direction, End, Engine, Failure, Length, Question, Run, Stop};
use verity_numbers::{
    ratio::Ratio,
    rounding::{Cause, Direction as Round, Rounding},
};
struct Glyph {
    id: u16,
    byte: usize,
    x: i64,
    y: i32,
    after: i64,
}
pub struct Face {
    face: rustybuzz::Face<'static>,
    outline: FontRef<'static>,
    cache: RefCell<BTreeMap<String, Rc<Vec<Glyph>>>>,
}
impl Face {
    fn load(index: usize) -> Result<Self, String> {
        static DATA: [OnceLock<Result<Vec<u8>, String>>; 64] = [const { OnceLock::new() }; 64];
        let name = FAMILIES[index / 4].1[index % 4];
        let bytes = DATA[index]
            .get_or_init(|| {
                let path = std::path::PathBuf::from(
                    std::env::var_os("WINDIR").ok_or("missing Windows directory")?,
                )
                .join("Fonts")
                .join(format!("{name}.ttf"));
                std::fs::read(path).map_err(|e| format!("{name} unavailable: {e}"))
            })
            .as_ref()
            .map_err(Clone::clone)?;
        Ok(Self {
            face: rustybuzz::Face::from_slice(bytes, 0).ok_or("Face face")?,
            outline: FontRef::try_from_slice(bytes).map_err(|e| e.to_string())?,
            cache: RefCell::default(),
        })
    }
    fn shape(&self, text: &str) -> Result<Rc<Vec<Glyph>>, Failure> {
        if let Some(run) = self.cache.borrow().get(text) {
            return Ok(run.clone());
        }
        let mut input = rustybuzz::UnicodeBuffer::new();
        input.push_str(text);
        input.guess_segment_properties();
        let run = rustybuzz::shape(&self.face, &[], input);
        let result = collect_glyphs(run)?;
        let glyphs = Rc::new(result);
        let mut cache = self.cache.borrow_mut();
        if cache.len() >= 128 {
            cache.clear()
        }
        cache.insert(text.to_owned(), glyphs.clone());
        Ok(glyphs)
    }
    fn paint(
        &self,
        (v, out): (View, &mut [u32]),
        (id, size, vertical): (u16, f32, u8),
        (pos, color): (ab_glyph::Point, u32),
    ) {
        let (w, h) = v.size;
        let height = self.outline.height_unscaled() * size / self.face.units_per_em() as f32;
        let Some(ink) = self
            .outline
            .outline_glyph(GlyphId(id).with_scale_and_position(
                ab_glyph::PxScale {
                    x: height,
                    y: height * (f32::from(vertical) / 100.),
                },
                pos,
            ))
        else {
            return;
        };
        let bounds = ink.px_bounds();
        if bounds.max.x <= 0.
            || bounds.max.y <= 0.
            || bounds.min.x >= w as f32
            || bounds.min.y >= h as f32
        {
            return;
        }
        raster((w, h), out, ink, color);
    }
}
use verity_door::story::{Alignment, Ink, Paragraph, placement::LineView};
pub const FAMILIES: &[(&str, [&str; 4])] = &[
    ("Georgia", ["georgia", "georgiab", "georgiai", "georgiaz"]),
    ("Segoe UI", ["segoeui", "segoeuib", "segoeuii", "segoeuiz"]),
    ("Arial", ["arial", "arialbd", "ariali", "arialbi"]),
    ("Bookman", ["BOOKOS", "BOOKOSB", "BOOKOSI", "BOOKOSBI"]),
    ("Calibri", ["calibri", "calibrib", "calibrii", "calibriz"]),
    ("Candara", ["candara", "candarab", "candarai", "candaraz"]),
    ("Consolas", ["consola", "consolab", "consolai", "consolaz"]),
    (
        "Constantia",
        ["constan", "constanb", "constani", "constanz"],
    ),
    ("Corbel", ["corbel", "corbelb", "corbeli", "corbelz"]),
    ("Courier New", ["cour", "courbd", "couri", "courbi"]),
    ("Times New Roman", ["times", "timesbd", "timesi", "timesbi"]),
    (
        "Trebuchet MS",
        ["trebuc", "trebucbd", "trebucit", "trebucbi"],
    ),
    ("Verdana", ["verdana", "verdanab", "verdanai", "verdanaz"]),
];
pub const COLORS: [u32; 16] = [
    0x20242b, 0x495564, 0x144f9c, 0x00786d, 0x397a30, 0x94402c, 0xc82244, 0x7639a0, 0xbb7110,
    0x000000, 0x123b40, 0xfff8e9, 0xffb07b, 0xd54f32, 0x257f7d, 0xffba90,
];
pub struct Fonts {
    token: std::sync::Arc<()>,
    #[cfg(test)]
    pub cold: bool,
    #[cfg(test)]
    pub calls: std::cell::Cell<usize>,
    faces: Vec<std::cell::OnceCell<Result<Face, String>>>,
}
struct Unit {
    end: usize,
    style: Ink,
    size: i64,
    advance: i64,
    id: u16,
    dx: i64,
    dy: i64,
    tab: bool,
    space: bool,
}
const Q: i64 = crate::display::SUBUNITS;
impl Fonts {
    pub fn load() -> Result<Self, String> {
        let f = Self {
            token: Default::default(),
            #[cfg(test)]
            cold: false,
            #[cfg(test)]
            calls: Default::default(),
            faces: (0..FAMILIES.len() * 4)
                .map(|_| std::cell::OnceCell::new())
                .collect(),
        };
        f.get(Ink::default()).map_err(|e| format!("{e:?}"))?;
        Ok(f)
    }
    fn get(&self, s: Ink) -> Result<&Face, Failure> {
        let i = usize::from(s.family) * 4 + usize::from(s.flags & 3);
        self.faces
            .get(i)
            .ok_or(Failure::Unsupported("family"))?
            .get_or_init(|| Face::load(i))
            .as_ref()
            .map_err(|_| Failure::Unsupported("face unavailable"))
    }
    pub fn width(&self, text: &str, size: i64, style: Ink) -> i64 {
        let Ok(f) = self.get(style) else { return 0 };
        let Ok(run) = f.shape(text) else { return 0 };
        run.last().map_or(0, |g| g.after) * size / i64::from(f.face.units_per_em())
    }
    pub fn label(
        &self,
        (v, out): (View, &mut [u32]),
        (text, at): (&str, (i64, i64)),
        (size, style): (i64, Ink),
    ) -> i64 {
        let Ok(f) = self.get(style) else { return 0 };
        let Ok(run) = f.shape(text) else { return 0 };
        let factor = size as f32 / f.face.units_per_em() as f32;
        for g in run.iter() {
            f.paint(
                (v, out),
                (g.id, size as f32, 100),
                (
                    point(
                        at.0 as f32 + g.x as f32 * factor,
                        at.1 as f32 - g.y as f32 * factor,
                    ),
                    COLORS[style.color as usize],
                ),
            );
        }
        (run.last().map_or(0, |g| g.after) as f32 * factor).ceil() as i64
    }
    fn units(
        &self,
        p: &Paragraph,
        (start, end): (usize, usize),
        base: i64,
    ) -> Result<Vec<Unit>, Failure> {
        self.units_at(p, (start, end), (base, false))
    }
    fn units_at(
        &self,
        p: &Paragraph,
        (start, end): (usize, usize),
        (base, uniform): (i64, bool),
    ) -> Result<Vec<Unit>, Failure> {
        let mut units = vec![];
        let mut a = start;
        while a < end {
            a = shape_piece(self, p, (a, end, base, uniform), &mut units)?;
        }
        Ok(units)
    }
    pub fn draw(
        &self,
        (v, out): (View, &mut [u32]),
        (l, p): (&LineView<'_>, &Paragraph),
        (base, selected, vertical): (i64, Option<(usize, usize)>, u8),
    ) -> Result<(), String> {
        let units = self
            .units(p, (l.first.source.1, l.last.source.1), base)
            .map_err(|e| format!("{e:?}"))?;
        let list = line_commands(l, &units, selected, vertical);
        for cmd in list.0 {
            paint_command(self, (v, out), cmd)?;
        }
        Ok(())
    }
}
mod composition;
#[cfg(test)]
use composition::{choose, paragraph_breaks};
impl Fonts {
    pub fn title_metrics(&self, p: &Paragraph, size: i64) -> Result<(i64, i64, i64), String> {
        measure_title(self, p, size)
    }
}
fn measure_title(fonts: &Fonts, p: &Paragraph, size: i64) -> Result<(i64, i64, i64), String> {
    let mut advance = 0;
    let mut top = 0;
    let mut bottom = 0;
    for unit in fonts
        .units_at(p, (0, p.text().len()), (size, true))
        .map_err(|e| format!("{e:?}"))?
    {
        let face = fonts.get(unit.style).map_err(|e| format!("{e:?}"))?;
        let scale = face.outline.height_unscaled() * size as f32 / face.face.units_per_em() as f32;
        let at = point(0., -unit.dy as f32 / Q as f32);
        let Some(outline) = face
            .outline
            .outline_glyph(GlyphId(unit.id).with_scale_and_position(scale, at))
        else {
            advance += unit.advance;
            continue;
        };
        let rect = outline.px_bounds();
        top = top.min(rect.min.y as i64);
        bottom = bottom.max(rect.max.y as i64);

        advance += unit.advance;
    }
    Ok(((advance + Q - 1) / Q, top, bottom))
}
fn collect_glyphs(run: rustybuzz::GlyphBuffer) -> Result<Vec<Glyph>, Failure> {
    let mut x = 0i64;
    let mut result = Vec::new();
    for (info, pos) in run.glyph_infos().iter().zip(run.glyph_positions()) {
        if info.glyph_id == 0 || pos.x_advance < 0 {
            return Err(Failure::Unsupported("glyph"));
        }
        result.push(Glyph {
            id: info.glyph_id as u16,
            byte: info.cluster as usize,
            x: x + i64::from(pos.x_offset),
            y: pos.y_offset,
            after: x + i64::from(pos.x_advance),
        });
        x += i64::from(pos.x_advance);
    }
    Ok(result)
}
fn raster((w, h): (u32, u32), out: &mut [u32], ink: ab_glyph::OutlinedGlyph, color: u32) {
    let bounds = ink.px_bounds();
    ink.draw(|dx, dy, alpha| {
        let x = bounds.min.x as i64 + i64::from(dx);
        let y = bounds.min.y as i64 + i64::from(dy);
        if x < 0 || y < 0 || x >= i64::from(w) || y >= i64::from(h) {
            return;
        }
        let dst = &mut out[y as usize * w as usize + x as usize];
        let a = (alpha.clamp(0., 1.) * 255.).round() as u32;
        let blend = |b: u8, c: u32| ((u32::from(b) * (255 - a) + c * a + 127) / 255) as u8;
        let [_, r, g, b] = dst.to_be_bytes();
        *dst = u32::from_be_bytes([
            0,
            blend(r, color >> 16),
            blend(g, (color >> 8) & 255),
            blend(b, color & 255),
        ]);
    });
}
fn shape_piece(
    fonts: &Fonts,
    p: &Paragraph,
    (mut a, end, base, uniform): (usize, usize, i64, bool),
    units: &mut Vec<Unit>,
) -> Result<usize, Failure> {
    let text = p.text();
    let style = p.ink()[a];
    let size = if uniform || style.size == 0 {
        base
    } else {
        i64::from(style.size)
    };
    if text.as_bytes()[a] == b'\t' {
        a += 1;
        units.push(Unit {
            end: a,
            style,
            size,
            advance: 0,
            id: 0,
            dx: 0,
            dy: 0,
            space: false,
            tab: true,
        });
        return Ok(a);
    }
    let mut b = a + 1;
    while b < end
        && p.ink()[b] == style
        && text.as_bytes()[b - 1] != b' '
        && text.as_bytes()[b] != b'\t'
    {
        b += 1
    }
    let face = fonts.get(style)?;
    let shape = face.shape(&text[a..b])?;
    let em = i64::from(face.face.units_per_em());
    let mut pen = 0;
    for (i, g) in shape.iter().enumerate() {
        let byte = a + g.byte;
        let next = shape.get(i + 1).map_or(b, |h| a + h.byte);
        if next <= byte {
            return Err(Failure::Unsupported("complex cluster"));
        }
        let advance = ((g.after - pen) * size * Q / em + i64::from(style.tracking) * Q / 10).max(Q);
        units.push(Unit {
            end: next,
            style,
            size,
            advance,
            id: g.id,
            dx: (g.x - pen) * size * Q / em,
            dy: i64::from(g.y) * size * Q / em,
            tab: false,
            space: &text[byte..next] == " ",
        });
        pen = g.after;
    }
    Ok(b)
}
fn line_commands(
    l: &LineView<'_>,
    units: &[Unit],
    selected: Option<(usize, usize)>,
    vertical: u8,
) -> crate::display::DisplayList {
    use crate::display::DisplayList;
    let mut list = DisplayList(Vec::with_capacity(units.len()));
    let y = l.first.point.y.count();
    let x = l.first.point.x.count();
    for (g, pair) in units.iter().zip(l.row.run.stops.windows(2)) {
        let a = x + pair[0].advance.result().count();
        let b = x + pair[1].advance.result().count();
        let color = COLORS[g.style.color as usize];
        let h = (g.size * i64::from(vertical) + 50) / 100;
        let mut band = |t, d, c| list.fill([a, t, b - a, d - t], c);
        if g.style.flags & 16 != 0
            && !selected.is_some_and(|(a, b)| pair[0].byte >= a && pair[0].byte < b)
        {
            band(y - h * 4 / 5, y + h / 5, 0xffed99)
        }
        if g.style.flags & 4 != 0 {
            band(y + 2, y + 3, color)
        }
        if g.style.flags & 8 != 0 {
            band(y - h / 3, y - h / 3 + 1, color)
        }
        if !g.tab {
            list.glyph(g.style, (g.id, g.size, vertical), ([a, y], [g.dx, g.dy]));
        }
    }
    list
}
fn paint_command(
    fonts: &Fonts,
    (v, out): (View, &mut [u32]),
    cmd: crate::display::Command,
) -> Result<(), String> {
    use crate::display::{Command, screen_color};
    let k = v.scale as f32 / 100.;
    match cmd {
        Command::Fill {
            rect: [a, t, w, h],
            color,
            ellipse: false,
        } => {
            let (l, top) = v.screen(a, t);
            let (r, b) = v.screen(a + w, t + h);
            v.rect(out, [l, top, r, b], screen_color(&color)?);
        }
        Command::Glyph {
            face: [family, flags],
            id,
            size,
            vertical,
            baseline: [a, y],
            offset: [dx, dy],
            color,
        } => {
            let baseline = v.offset.1 as f32 + y as f32 * k;
            let pos = point(
                v.offset.0 as f32 + (a as f32 + dx as f32 / Q as f32) * k,
                baseline - dy as f32 / Q as f32 * k * (f32::from(vertical) / 100.),
            );
            fonts
                .get(Ink {
                    family,
                    flags,
                    ..Ink::default()
                })
                .map_err(|e| format!("{e:?}"))?
                .paint(
                    (v, out),
                    (id, size as f32 * k, vertical),
                    (pos, screen_color(&color)?),
                );
        }
        _ => return Err("Invalid line command".into()),
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proportional_and_multibyte() -> Result<(), String> {
        let fonts = Fonts::load()?;
        let style = Ink::default();
        assert!(fonts.width("WWW", 21, style) > fonts.width("iii", 21, style));
        let f = fonts.get(style).unwrap();
        let t = "caf\u{e9} and tea";
        let glyphs = f.shape(t).unwrap();
        assert!(glyphs.iter().all(|g| t.is_char_boundary(g.byte)));
        Ok(())
    }
    #[test]
    fn single_word_and_emergency_wrap() {
        let unit = |i| Unit {
            end: i,
            style: Ink::default(),
            size: 16,
            advance: 10 * Q,
            id: 1,
            dx: 0,
            dy: 0,
            tab: false,
            space: false,
        };
        let units: Vec<_> = (1..=6).map(unit).collect();
        for mode in [false, true] {
            assert_eq!(choose(&units, 20 * Q, 20 * Q, mode), 2);
            assert_eq!(choose(&units, 5 * Q, 5 * Q, mode), 1);
            assert_eq!(choose(&units, 60 * Q, 60 * Q, mode), 6);
        }
    }
    #[test]
    fn only_justified_composition_may_shrink_glue() {
        let units = [40, 12, 40, 12, 40, 12, 40]
            .into_iter()
            .enumerate()
            .map(|(i, w)| Unit {
                end: i + 1,
                style: Ink::default(),
                size: 16,
                advance: w * Q,
                id: 1,
                dx: 0,
                dy: 0,
                tab: false,
                space: w == 12,
            })
            .collect::<Vec<_>>();
        // 93 units into 89 requires the full one-third shrink of the 12-unit internal space.
        assert_eq!(
            paragraph_breaks(&units, 89 * Q, 100 * Q, true),
            Some(vec![4, 7])
        );
        assert_ne!(
            paragraph_breaks(&units, 88 * Q, 100 * Q, true).unwrap()[0],
            4
        );
        assert_ne!(
            paragraph_breaks(&units, 89 * Q, 100 * Q, false).unwrap()[0],
            4
        );
        assert_eq!(paragraph_breaks(&units, 1, 100 * Q, true), None);
    }
}
