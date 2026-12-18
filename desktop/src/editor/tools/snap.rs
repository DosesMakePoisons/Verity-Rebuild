//! Find movement and resize targets.
use super::*;

impl Snap {
    fn anchors(&self, k: usize) -> Vec<i64> {
        let axis = self.axis;
        let rect = self.rect;
        let far = usize::from([axis.0, axis.1][k] > 0) * 2;
        if axis == (0, 0) {
            vec![rect[k], rect[k + 2]]
        } else {
            vec![rect[k + far]]
        }
    }
    pub(super) fn corner(&self, d: [i64; 2]) -> Option<[i64; 2]> {
        let mut best = self.radius * self.radius + 1;
        let mut found = None;
        let origins = self
            .anchors(0)
            .into_iter()
            .flat_map(|x| self.anchors(1).into_iter().map(move |y| [x, y]));
        for [x, y] in origins {
            let (score, point) = self.closest([x + d[0], y + d[1]])?;
            (best, found) = std::cmp::min_by_key((best, found), (score, Some(point)), |p| p.0);
        }
        found
    }
    pub(super) fn closest(&self, [x, y]: [i64; 2]) -> Option<(i64, [i64; 2])> {
        self.targets
            .iter()
            .flat_map(|&[l, t, r, b]| [[l, t], [l, b], [r, t], [r, b]])
            .map(|[a, c]| ((a - x).pow(2) + (c - y).pow(2), [a, c]))
            .min_by_key(|p| p.0)
    }
    pub(super) fn align(&self, point: [i64; 2], d: &mut [i64; 2]) {
        for (k, delta) in d.iter_mut().enumerate() {
            let target = point[k];
            let src = self
                .anchors(k)
                .into_iter()
                .min_by_key(|a| (target - a - *delta).abs())
                .unwrap();
            *delta = target - src;
        }
    }
    pub(super) fn axis_delta(&self, tools: &Tools, k: usize, delta: i64) -> (Option<i64>, i64) {
        if delta == 0 {
            return (None, 0);
        }
        let mut guide = None;
        let rect = self.rect;
        let moving = self.axis == (0, 0);
        let mut best = self.radius + 1;
        let mut correction = 0;
        let mut sources = self.anchors(k);
        if moving && tools.enabled(8) {
            sources.push((rect[k] + rect[k + 2]) / 2);
        }

        let (edge, center, grid) = (tools.enabled(2), tools.enabled(8), tools.enabled(16));
        for a in sources {
            let pos = a + delta;
            let candidates = self
                .targets
                .iter()
                .flat_map(|t| axis_points(t, k, edge, center))
                .chain(grid.then_some((pos + 6).div_euclid(12) * 12));
            let nearest = candidates
                .map(|t| ((t - pos).abs(), t - pos, Some(t)))
                .min_by_key(|p| p.0);
            (best, correction, guide) = std::iter::once((best, correction, guide))
                .chain(nearest)
                .min_by_key(|p| p.0)
                .unwrap();
        }
        (guide, delta + correction)
    }
}
fn axis_points(t: &[i64; 4], k: usize, edge: bool, center: bool) -> impl Iterator<Item = i64> {
    [
        edge.then_some(t[k]),
        edge.then_some(t[k + 2]),
        center.then_some((t[k] + t[k + 2]) / 2),
    ]
    .into_iter()
    .flatten()
}
pub(super) fn edge_hit(i: usize, [l, t, r, b]: [i64; 4], (x, y): Axis) -> Option<Hit> {
    if x < l - 4 || x > r + 4 || y < t - 4 || y > b + 4 {
        return None;
    }
    [
        (x.abs_diff(l), (-1, 0)),
        (x.abs_diff(r), (1, 0)),
        (y.abs_diff(t), (0, -1)),
        (y.abs_diff(b), (0, 1)),
    ]
    .into_iter()
    .min_by_key(|p| p.0)
    .filter(|p| p.0 <= 4)
    .map(|(_, axis)| (i, axis))
}
pub(super) fn corner_axis([l, t, r, b]: [i64; 4], p: Axis) -> Axis {
    let side = |a, b, x| {
        if x < a + (b - a) / 3 {
            -1
        } else if x > b - (b - a) / 3 {
            1
        } else {
            0
        }
    };
    let a = (side(l, r, p.0), side(t, b, p.1));
    if a == (0, 0) { (1, 1) } else { a }
}
