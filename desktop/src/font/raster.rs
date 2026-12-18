//! Prepare positioned glyphs and paint the line commands.
use super::*;

pub(super) fn collect_glyphs(run: rustybuzz::GlyphBuffer) -> Result<Vec<Glyph>, Failure> {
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
pub(super) fn raster(
    (w, h): (u32, u32),
    out: &mut [u32],
    ink: ab_glyph::OutlinedGlyph,
    color: u32,
) {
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
pub(super) fn shape_piece(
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
pub(super) fn line_commands(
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
pub(super) fn paint_command(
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
