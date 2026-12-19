#[derive(Clone, Copy, Debug)]
pub struct View {
    pub paper_size: (i64, i64),
    pub size: (u32, u32),
    pub scale: u32,
    pub offset: (i64, i64),
}
impl View {
    pub fn fit((w, h): (u32, u32)) -> Self {
        let scale = (w / 816).min(h / 560).clamp(1, 6);
        Self {
            paper_size: (816, 560),
            size: (w, h),
            scale: scale * 100,
            offset: (
                (i64::from(w) - 816 * i64::from(scale)) / 2,
                (i64::from(h) - 560 * i64::from(scale)) / 2,
            ),
        }
    }
    pub fn portrait(size: (u32, u32)) -> Self {
        let available = if size.0 >= 1090 {
            size.0 - 544
        } else {
            size.0.saturating_sub(36)
        };
        let (width, height) = crate::paper::SIZE;
        let scale = (size.1.saturating_sub(36) * 100 / height)
            .min(available * 100 / width)
            .clamp(35, 180);
        let mut v = Self {
            size,
            scale,
            offset: (0, 0),
            paper_size: crate::paper::counts(),
        };
        v.limit();
        v
    }
    pub fn pixel(self, (x, y): (i64, i64)) -> Option<(u32, u32)> {
        if x < 0 || y < 0 || x >= i64::from(self.size.0) || y >= i64::from(self.size.1) {
            return None;
        }
        let x = u32::try_from(x.checked_sub(self.offset.0)?)
            .ok()?
            .checked_mul(100)?
            / self.scale;
        let y = u32::try_from(y.checked_sub(self.offset.1)?)
            .ok()?
            .checked_mul(100)?
            / self.scale;
        (i64::from(x) < self.paper_size.0 && i64::from(y) < self.paper_size.1).then_some((x, y))
    }
    pub fn zoom(&mut self, at: (i64, i64), up: bool) {
        let old = i64::from(self.scale);
        let minimum = if self.paper_size.0 == crate::paper::counts().0 {
            35
        } else {
            100
        };
        self.scale = if up {
            (self.scale + 10).min(600)
        } else {
            self.scale.saturating_sub(10).max(minimum)
        };
        let pin = |p: i64, o: i64| {
            let source = (p - o) * 100 / old;
            let next = i64::from(self.scale);
            let left = (source * next + 99) / 100;
            let right = ((source + 1) * next + 99) / 100;
            p - ((p - o) * next / old).clamp(left, left.max(right - 1))
        };
        self.offset = (pin(at.0, self.offset.0), pin(at.1, self.offset.1));
        self.limit();
    }
    pub fn center_sheet(&mut self) {
        let room = i64::from(self.size.1) - self.sheet_height();
        self.offset.1 = if room >= 0 { room / 2 } else { 0 };
    }
    pub fn sheet_height(self) -> i64 {
        self.screen(0, self.paper_size.1).1 - self.offset.1
    }
    pub fn pan(&mut self, dx: i64, dy: i64) {
        self.offset.0 = self.offset.0.saturating_add(dx);
        self.offset.1 = self.offset.1.saturating_add(dy);
        self.limit();
    }
    pub fn resize(&mut self, size: (u32, u32)) {
        if size.0 == 0 || size.1 == 0 {
            return;
        }
        self.offset.0 += (i64::from(size.0) - i64::from(self.size.0)) / 2;
        self.offset.1 += (i64::from(size.1) - i64::from(self.size.1)) / 2;
        self.size = size;
        self.limit();
    }
    fn limit(&mut self) {
        let bound = |v, n, page| bound_offset(v, n, page, self.scale);
        self.offset = (
            bound(self.offset.0, self.size.0, self.paper_size.0),
            bound(self.offset.1, self.size.1, self.paper_size.1),
        );
    }
    pub fn paper(self, out: &mut [u32]) -> Result<(), String> {
        let (w, h) = self.size;
        if w == 0 || h == 0 || u64::from(w) * u64::from(h) != out.len() as u64 {
            return Err("Surface size mismatch".into());
        }
        out.fill(0xe0e3e7);
        let (x, y) = self.offset;
        let r = x + (self.paper_size.0 * i64::from(self.scale) + 99) / 100;
        let b = y + (self.paper_size.1 * i64::from(self.scale) + 99) / 100;
        for (inset, color) in [
            (11, 0xdde0e4),
            (8, 0xd9dce0),
            (5, 0xd3d6da),
            (3, 0xc9cdd2),
            (1, 0xbfc4ca),
        ] {
            self.rect(
                out,
                [x - inset, y - inset + 3, r + inset, b + inset + 3],
                color,
            );
        }
        self.rect(out, [x, y, r, b], 0xffffff);
        Ok(())
    }
    pub fn rect(self, out: &mut [u32], [l, t, r, b]: [i64; 4], color: u32) {
        let (w, h) = self.size;
        let left = l.clamp(0, i64::from(w)) as usize;
        let right = r.clamp(0, i64::from(w)) as usize;
        if left >= right {
            return;
        }
        for y in t.max(0)..b.min(i64::from(h)) {
            let base = y as usize * w as usize;
            out[base + left..base + right].fill(color);
        }
    }
    pub fn screen(self, x: i64, y: i64) -> (i64, i64) {
        let project = |n: i64| (n * i64::from(self.scale) + 99).div_euclid(100);
        (self.offset.0 + project(x), self.offset.1 + project(y))
    }
}
fn bound_offset(v: i64, n: u32, page: i64, scale: u32) -> i64 {
    let extent = (page * i64::from(scale) + 99) / 100;
    let room = i64::from(n) - extent;
    if room >= 0 {
        return room / 2;
    }
    // Ease in the working margin so a single extra pixel never unlocks a full gutter.
    let margin = (-room).min(i64::from(n) / 5);
    v.clamp(room - margin, margin)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_axes() {
        let mut v = View::fit((1024, 600));
        v.pan(i64::MAX, i64::MIN);
        assert_eq!(v.offset, (104, 20));
        v.scale = 130;
        v.pan(i64::MAX, i64::MAX);
        assert_eq!(v.offset, (37, 120));
        v.pan(i64::MIN, i64::MIN);
        assert_eq!(v.offset, (-74, -248));
        v.scale = 200;
        v.pan(i64::MIN, i64::MIN);
        assert_eq!(v.offset, (-812, -640));
        v.pan(i64::MAX, i64::MAX);
        assert_eq!(v.offset, (204, 120));
        v.resize((2000, 1256));
        assert_eq!(v.offset, (184, 68));
        assert_eq!(v.scale, 200);
    }
    fn check_offset(n: u32, page: i64, o: i64, scale: u32) {
        let n = i64::from(n);
        let w = (page * i64::from(scale) + 99) / 100;
        if n >= w {
            assert_eq!(o, (n - w) / 2)
        } else {
            assert!((o + w).min(n) - o.max(0) >= n - n / 5)
        }
    }
    fn check_extremes(v: &mut View, size: (u32, u32), scale: u32) {
        for d in [i64::MIN, i64::MAX] {
            v.pan(d, d);
            check_offset(size.0, 816, v.offset.0, scale);
            check_offset(size.1, 560, v.offset.1, scale);
        }
    }
    fn check_pan(size: (u32, u32)) {
        let mut v = View::fit(size);
        for scale in (100..=600).step_by(10) {
            v.scale = scale;
            check_extremes(&mut v, size, scale);
        }
    }
    #[test]
    fn extreme_pan_never_loses_paper() {
        for size in [
            (816, 560),
            (817, 433),
            (1024, 600),
            (1901, 997),
            (3840, 2160),
        ] {
            check_pan(size);
        }
    }
}
