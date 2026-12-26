use super::*;
pub(in crate::book) fn outline((v, out): (View, &mut [u32]), r: Rect, a: i32, c: u32) {
    let [x, y, w, h] = r;
    let (cx, cy) = center(r);
    let point = |x: i64, y: i64| {
        let (u, t) = turn((x as f64 - cx, y as f64 - cy), a);
        v.screen((cx + u).round() as i64, (cy + t).round() as i64)
    };
    let corners = [
        point(x, y),
        point(x + w, y),
        point(x + w, y + h),
        point(x, y + h),
    ];
    for i in 0..4 {
        let (l, t) = corners[i];
        let (r, b) = corners[(i + 1) % 4];
        let n = (r - l).abs().max((b - t).abs()).max(1);
        for j in 0..=n {
            let xx = l + (r - l) * j / n;
            let yy = t + (b - t) * j / n;
            v.rect(out, [xx, yy, xx + 1, yy + 1], c);
        }
        v.rect(out, [l - 3, t - 3, l + 4, t + 4], c);
    }
}
pub(in crate::book) fn rotate_text(
    (v, out): (View, &mut [u32]),
    (rect, a): (Rect, i32),
    draw: impl Fn(View, &mut [u32]) -> R<()>,
) -> R<()> {
    let [x, y, w, h] = rect;
    let (l, t) = v.screen(x, y);
    let (r, b) = v.screen(x + w, y + h);
    let (sw, sh) = (r - l + 32, b - t + 32);
    let source = View {
        size: (sw as u32, sh as u32),
        offset: (v.offset.0 - l + 16, v.offset.1 - t + 16),
        ..v
    };
    let mut black = vec![0; (sw * sh) as usize];
    let mut white = vec![0xffffff; black.len()];
    draw(source, &mut black)?;
    draw(source, &mut white)?;
    let (cx, cy) = ((l + r) as f64 / 2., (t + b) as f64 / 2.);
    let radius = (sw + sh) / 2 + 2;
    let (width, height) = crate::paper::counts();
    let (pw, ph) = v.screen(width, height);
    let (sin, cos) = (-f64::from(a) / 10.).to_radians().sin_cos();
    for yy in (cy as i64 - radius).max(0).max(v.offset.1)
        ..(cy as i64 + radius).min(v.size.1 as i64).min(ph)
    {
        let dy = yy as f64 + 0.5 - cy;
        for xx in (cx as i64 - radius).max(0).max(v.offset.0)
            ..(cx as i64 + radius).min(v.size.0 as i64).min(pw)
        {
            let dx = xx as f64 + 0.5 - cx;
            let u = (dx * cos - dy * sin + sw as f64 / 2.).floor() as i64;
            let z = (dx * sin + dy * cos + sh as f64 / 2.).floor() as i64;
            let dst = &mut out[(yy * v.size.0 as i64 + xx) as usize];
            composite(dst, (u, z, sw, sh), &black, &white);
        }
    }
    Ok(())
}
// Two mattes recover the glyph coverage even for black or white type.
fn composite(dst: &mut u32, (u, z, w, h): (i64, i64, i64, i64), black: &[u32], white: &[u32]) {
    if u < 0 || z < 0 || u >= w || z >= h {
        return;
    }
    let i = (z * w + u) as usize;
    let channel = |s: u32| {
        let base = (black[i] >> s) & 255;
        let through = ((white[i] >> s) & 255).saturating_sub(base);
        base + (((*dst >> s) & 255) * through + 127) / 255
    };
    *dst = (channel(16) << 16) | (channel(8) << 8) | channel(0);
}
