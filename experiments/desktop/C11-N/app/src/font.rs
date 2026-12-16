//! Isolated Latin composition trial, installed Windows faces.
use crate::view::View;
use ab_glyph::{Font, FontRef, GlyphId, point};
use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::OnceLock};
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
    cache: RefCell<HashMap<String, Rc<Vec<Glyph>>>>,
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
        v: View,
        out: &mut [u32],
        id: u16,
        size: f32,
        pos: ab_glyph::Point,
        color: u32,
    ) {
        let (w, h) = v.size;
        let height = self.outline.height_unscaled() * size / self.face.units_per_em() as f32;
        let Some(ink) = self
            .outline
            .outline_glyph(GlyphId(id).with_scale_and_position(height, pos))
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
pub const COLORS: [u32; 10] = [
    0x20242b, 0x495564, 0x144f9c, 0x00786d, 0x397a30, 0x94402c, 0xc82244, 0x7639a0, 0xbb7110,
    0x000000,
];
pub struct Fonts {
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
const Q: i64 = 10240;
impl Fonts {
    pub fn load() -> Result<Self, String> {
        let f = Self {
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
        v: View,
        out: &mut [u32],
        text: &str,
        at: (i64, i64),
        size: i64,
        style: Ink,
    ) -> i64 {
        let Ok(f) = self.get(style) else { return 0 };
        let Ok(run) = f.shape(text) else { return 0 };
        let factor = size as f32 / f.face.units_per_em() as f32;
        for g in run.iter() {
            f.paint(
                v,
                out,
                g.id,
                size as f32,
                point(
                    at.0 as f32 + g.x as f32 * factor,
                    at.1 as f32 - g.y as f32 * factor,
                ),
                COLORS[style.color as usize],
            );
        }
        (run.last().map_or(0, |g| g.after) as f32 * factor).ceil() as i64
    }
    fn units(
        &self,
        p: &Paragraph,
        start: usize,
        end: usize,
        base: i64,
    ) -> Result<Vec<Unit>, Failure> {
        let text = p.text();
        let mut units = vec![];
        let mut a = start;
        while a < end {
            let style = p.ink()[a];
            let size = if style.size == 0 {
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
                continue;
            }
            let mut b = a + 1;
            while b < end
                && p.ink()[b] == style
                && text.as_bytes()[b - 1] != b' '
                && text.as_bytes()[b] != b'\t'
            {
                b += 1
            }
            let face = self.get(style)?;
            let shape = face.shape(&text[a..b])?;
            let em = i64::from(face.face.units_per_em());
            let mut pen = 0;
            for (i, g) in shape.iter().enumerate() {
                let byte = a + g.byte;
                let next = shape.get(i + 1).map_or(b, |h| a + h.byte);
                if next <= byte {
                    return Err(Failure::Unsupported("complex cluster"));
                }
                let advance =
                    ((g.after - pen) * size * Q / em + i64::from(style.tracking) * Q / 10).max(Q);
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
            a = b;
        }
        Ok(units)
    }
    pub fn draw(
        &self,
        v: View,
        out: &mut [u32],
        l: &LineView<'_>,
        p: &Paragraph,
        base: i64,
        selected: Option<(usize, usize)>,
    ) -> Result<(), String> {
        let units = self
            .units(p, l.first.source.1, l.last.source.1, base)
            .map_err(|e| format!("{e:?}"))?;
        let k = v.scale as f32 / 100.;
        let y = l.first.point.y.count();
        let x = l.first.point.x.count();
        let baseline = v.offset.1 as f32 + y as f32 * k;
        for (g, pair) in units.iter().zip(l.row.run.stops.windows(2)) {
            let a = x + pair[0].advance.result().count();
            let b = x + pair[1].advance.result().count();
            let color = COLORS[g.style.color as usize];
            let left = v.screen(a, 0).0;
            let right = v.screen(b, 0).0;
            let mut band =
                |t, d, c| v.rect(out, [left, v.screen(0, t).1, right, v.screen(0, d).1], c);
            if g.style.flags & 16 != 0
                && !selected.is_some_and(|(a, b)| pair[0].byte >= a && pair[0].byte < b)
            {
                band(y - g.size * 4 / 5, y + g.size / 5, 0xffed99)
            }
            if g.style.flags & 4 != 0 {
                band(y + 2, y + 3, color)
            }
            if g.style.flags & 8 != 0 {
                band(y - g.size / 3, y - g.size / 3 + 1, color)
            }
            if g.tab {
                continue;
            }
            let pos = point(
                v.offset.0 as f32 + (a as f32 + g.dx as f32 / Q as f32) * k,
                baseline - g.dy as f32 / Q as f32 * k,
            );
            self.get(g.style).map_err(|e| format!("{e:?}"))?.paint(
                v,
                out,
                g.id,
                g.size as f32 * k,
                pos,
                color,
            );
        }
        Ok(())
    }
}
// At a soft wrap only reserve one document unit for the distinct caret
// after the separator. Measure, score and draw using the same advance.
fn wrap_discount(g: &Unit, wraps: bool) -> i64 {
    if wraps && g.space {
        (g.advance - Q).max(0)
    } else {
        0
    }
}
// Tab stops repeat every 48 page units, relative to the line origin.
// Only spaces after the final tab may stretch, keeping all stops fixed.
#[derive(Default)]
struct Measure {
    x: i64,
    glue: i64,
}
impl Measure {
    fn add(&mut self, g: &Unit) {
        if g.tab {
            const STEP: i64 = 48 * Q;
            self.x = ((self.x + Q / 2) / STEP + 1) * STEP;
            self.glue = 0;
        } else {
            self.x += g.advance;
            if g.space {
                self.glue += g.advance;
            }
        }
    }
}
fn cut(u: &[Unit], i: usize) -> bool {
    i + 1 == u.len() || u[i].space || u[i + 1].tab
}
// A bounded word-glue paragraph solver for the sample's equal-width columns.
fn choose(u: &[Unit], width: i64, next_width: i64, optimize: bool) -> usize {
    let mut sum = Measure::default();
    let mut cuts = vec![0];
    let mut last = 0;
    for (i, g) in u.iter().enumerate() {
        sum.add(g);
        if sum.x - wrap_discount(g, i + 1 < u.len()) > width && last == 0 {
            last = if cuts.len() > 1 {
                *cuts.last().unwrap()
            } else {
                i.max(1)
            };
            if !optimize {
                return last;
            }
        }
        if cut(u, i) {
            cuts.push(i + 1)
        }
    }
    if last == 0 {
        return u.len();
    }
    if cuts.len() > 300 {
        return last;
    }
    let n = cuts.len();
    let mut cost = vec![f64::INFINITY; n];
    cost[n - 1] = 0.;
    let mut best = last;
    for i in (0..n - 1).rev() {
        let limit = if i == 0 { width } else { next_width };
        let mut line = Measure::default();
        for j in i + 1..n {
            for g in &u[cuts[j - 1]..cuts[j]] {
                line.add(g);
            }
            let slack = limit - line.x + wrap_discount(&u[cuts[j] - 1], j + 1 < n);
            if slack < 0 {
                break;
            }
            let ratio = slack as f64 / limit as f64;
            let bad = if j == n - 1 {
                // A shortened final line is natural. Penalize an isolated last word and very short tails.
                let short = (ratio - 0.25).max(0.);
                100. * short.powi(3) + if j == i + 1 && i != 0 { 25. } else { 0. }
            } else {
                100. * ratio.powi(3)
            };
            let score = (1. + bad).powi(2) + cost[j];
            if score < cost[i] {
                cost[i] = score;
                if i == 0 {
                    best = cuts[j]
                }
            }
        }
    }
    best
}

// Word boxes, adjustable interword glue and four line fitness classes.
// Use the full paragraph on each query so the fitness of the previous line
// still influences the continuation. This trial has equal-width columns.
#[derive(Clone, Copy)]
struct Path {
    demerits: f64,
    from: usize,
    class: usize,
}
fn paragraph_breaks(u: &[Unit], first: i64, body: i64, justify: bool) -> Option<Vec<usize>> {
    let mut cuts = vec![0];
    cuts.extend((0..u.len()).filter(|&i| cut(u, i)).map(|i| i + 1));
    if cuts.len() > 300 || first <= 0 || body <= 0 {
        return None;
    }
    let mut paths = vec![[None; 4]; cuts.len()];
    paths[0][1] = Some(Path {
        demerits: 0.,
        from: 0,
        class: 1,
    });
    for i in 0..cuts.len() - 1 {
        let width = if i == 0 { first } else { body };
        if paths[i].iter().all(Option::is_none) {
            continue;
        }
        let mut line = Measure::default();
        for j in i + 1..cuts.len() {
            for g in &u[cuts[j - 1]..cuts[j]] {
                line.add(g);
            }
            let tail = j + 1 == cuts.len();
            let end = cuts[j];
            let delta = width - line.x + wrap_discount(&u[end - 1], !tail);
            let available = line.glue
                - if u[end - 1].space {
                    u[end - 1].advance
                } else {
                    0
                };
            // Only justified, non-final lines may compress spaces.
            if delta < 0 && (!justify || tail || -delta > available / 3) {
                continue;
            }
            let ratio = if tail {
                0.
            } else if !justify {
                delta as f64 / (width as f64 * 0.30)
            } else if delta < 0 {
                delta as f64 / (available as f64 / 3.)
            } else {
                delta as f64 / (available as f64 / 2.).max(1.)
            };
            let class: usize = if ratio < -0.5 {
                0
            } else if ratio <= 0.5 {
                1
            } else if ratio <= 1. {
                2
            } else {
                3
            };
            let bad = (100. * ratio.abs().powi(3)).min(10000.);
            let penalty = if tail && j == i + 1 && i > 0 {
                2500.
            } else {
                0.
            };
            for previous in 0..4 {
                let Some(prev) = paths[i][previous] else {
                    continue;
                };
                let jump = if class.abs_diff(previous) > 1 {
                    3000.
                } else {
                    0.
                };
                let score = prev.demerits + (10. + bad).powi(2) + jump + penalty;
                if paths[j][class].is_none_or(|old| score < old.demerits) {
                    paths[j][class] = Some(Path {
                        demerits: score,
                        from: i,
                        class: previous,
                    });
                }
            }
        }
    }
    let mut j = cuts.len() - 1;
    let mut path = paths[j]
        .iter()
        .flatten()
        .min_by(|a, b| a.demerits.total_cmp(&b.demerits))
        .copied()?;
    let mut breaks = vec![];
    while j > 0 {
        breaks.push(cuts[j]);
        j = path.from;
        path = paths[j][path.class]?;
    }
    breaks.reverse();
    Some(breaks)
}
impl Engine for Fonts {
    fn identity(&self) -> (&'static str, u32) {
        ("latin_toolbar", 2)
    }
    fn supports(&self, q: &Question<'_>, dir: Direction) -> Result<(), Failure> {
        let p = q.paragraph();
        if dir != Direction::LeftToRight
            || !p.attachments().is_empty()
            || p.text().len() > 4096
            || !p.text().chars().all(|c| {
                c == ' '
                    || c == '\t'
                    || c.is_ascii_graphic()
                    || matches!(c,'\u{00c0}'..='\u{00ff}'|'\u{2010}'..='\u{201d}'|'\u{2026}')
            })
        {
            return Err(Failure::Unsupported("Latin trial only"));
        }
        self.units(p, 0, p.text().len(), q.formats().size.count())?;
        Ok(())
    }
    fn line(&self, q: &Question<'_>, start: usize, width: Length) -> Result<Run, Failure> {
        let p = q.paragraph();
        let f = q.formats();
        let cap = width.count() * Q;
        let indent = f.first_indent.count() * Q;
        let body = cap + if start == 0 { indent } else { 0 };
        let mode = p.local().composition;
        let kp = mode == Composition::KnuthPlass;
        let full = self.units(
            p,
            if kp { 0 } else { start },
            p.text().len(),
            f.size.count(),
        )?;
        let offset = full.partition_point(|g| g.end <= start);
        let units = &full[offset..];
        let planned = if kp {
            paragraph_breaks(
                &full,
                body - indent,
                body,
                f.alignment == Alignment::Justified,
            )
            .and_then(|ends| {
                // A new column may have a different width. Replan the suffix
                // if the previous column ended off this width's break path.
                if offset != 0 && !ends.contains(&offset) {
                    return paragraph_breaks(units, cap, body, f.alignment == Alignment::Justified)
                        .and_then(|tail| tail.first().copied());
                }
                ends.into_iter().find(|&i| i > offset).map(|i| i - offset)
            })
        } else {
            None
        };
        let n = planned.unwrap_or_else(|| choose(units, cap, body, mode == Composition::Balanced));
        let chosen = &units[..n];
        let end = if n == units.len() {
            End::Paragraph
        } else if chosen[n - 1].space {
            End::Space
        } else {
            End::Cut
        };
        let mut natural = Measure::default();
        let mut stretch_from = 0;
        for (i, g) in chosen.iter().enumerate() {
            natural.add(g);
            if g.tab {
                stretch_from = i + 1;
            }
        }
        let glue = natural.glue - chosen.last().filter(|g| g.space).map_or(0, |g| g.advance);
        let discount = chosen
            .last()
            .map_or(0, |g| wrap_discount(g, end == End::Space));
        let adjustment = if f.alignment == Alignment::Justified && end == End::Space && glue > 0 {
            cap + discount - natural.x
        } else {
            0
        };
        let mut consumed = 0;
        let advance = |x| {
            Length::new(x)?.scale(
                Ratio::new(1, Q)?,
                Rounding {
                    direction: Round::Nearest,
                    cause: Cause::LinePlace,
                },
            )
        };
        let mut stops = vec![Stop {
            byte: start,
            advance: advance(0)?,
        }];
        let mut pen = Measure::default();
        for (i, g) in chosen.iter().enumerate() {
            pen.add(g);
            if i + 1 == n {
                pen.x -= discount;
            }
            if i >= stretch_from && g.space && i + 1 < n && adjustment != 0 {
                let share = |amount: i64| {
                    (i128::from(amount) * i128::from(adjustment) / i128::from(glue)) as i64
                };
                pen.x += share(consumed + g.advance) - share(consumed);
                consumed += g.advance;
            }
            stops.push(Stop {
                byte: g.end,
                advance: advance(pen.x)?,
            });
        }
        let excess = stops.last().unwrap().advance.result().minus(width)?;
        Ok(Run {
            stops,
            end,
            overrun: (excess > Length::ZERO).then_some(excess),
        })
    }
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
