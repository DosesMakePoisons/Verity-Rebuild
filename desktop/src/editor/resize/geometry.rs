//! Drag geometry: turn one pointer position into the trial frames of a gesture.
use super::{Frame, Gesture, Identity, Point, Size, Tools, View, bounds, len, ok};

pub(super) fn drag(
    g: &Gesture<'_>,
    tools: &mut Tools,
    v: View,
    p: (i64, i64),
) -> Result<(Vec<Frame<'static>>, bool), String> {
    let mut frames = g.original.frames().to_vec();
    let before = bounds(&frames[g.index]);
    let [mut l, mut t, mut r, mut b] = before;
    let delta = |n: i64| (n as f64 * 100. / f64::from(v.scale)).round() as i64;
    let mut movement = [delta(p.0 - g.start.0), delta(p.1 - g.start.1)];
    tools.snap(v, (&frames, g.index), (g.axis, &mut movement));
    let [dx, dy] = movement;
    let (pw, ph) = v.paper_size;
    if r > pw || b > ph || r < 48 || b < 28 {
        return Err("This frame does not fit on the current paper.".into());
    }
    if g.axis == (0, 0) {
        let dx = dx.clamp(-l, pw - r);
        let dy = dy.clamp(-t, ph - b);
        l += dx;
        r += dx;
        t += dy;
        b += dy;
    }
    match g.axis.0 {
        -1 => l = (l + dx).clamp(0, r - 48),
        1 => r = (r + dx).clamp(l + 48, pw),
        _ => {}
    }
    match g.axis.1 {
        -1 => t = (t + dy).clamp(0, b - 28),
        1 => b = (b + dy).clamp(t + 28, ph),
        _ => {}
    }
    check_overlap(&frames, g.index, frames[g.index].page, [l, t, r, b])?;
    let f = &mut frames[g.index];
    f.origin = Point::new(len(l)?, len(t)?);
    f.size = ok(Size::new(len(r - l)?, len(b - t)?))?;
    Ok((frames, before != [l, t, r, b]))
}
fn check_overlap(
    frames: &[Frame<'_>],
    index: usize,
    page: Identity,
    [l, t, r, b]: [i64; 4],
) -> Result<(), String> {
    for (i, other) in frames.iter().enumerate() {
        if i == index || other.page != page {
            continue;
        }
        let [x, y, w, h] = bounds(other);
        if l < w && r > x && t < h && b > y {
            return Err("Frames cannot overlap. Move back to continue resizing.".into());
        }
    }
    Ok(())
}
