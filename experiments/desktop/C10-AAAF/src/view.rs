use verity_window::Image;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub size: (u32, u32),
    pub scale: u32,
    pub offset: (i64, i64),
}

impl View {
    pub fn fit((w, h): (u32, u32)) -> Self {
        let scale = (w / 816).min(h / 432).clamp(1, 6);
        Self {
            size: (w, h),
            scale: scale * 100,
            offset: (
                (i64::from(w) - 816 * i64::from(scale)) / 2,
                (i64::from(h) - 432 * i64::from(scale)) / 2,
            ),
        }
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
        (x < 816 && y < 432).then_some((x, y))
    }
    pub fn zoom(&mut self, at: (i64, i64), up: bool) {
        let old = i64::from(self.scale);
        self.scale = if up {
            (self.scale + 10).min(600)
        } else {
            (self.scale - 10).max(100)
        };
        let pin = |p: i64, o: i64| {
            let source = (p - o) * 100 / old;
            let next = i64::from(self.scale);
            let left = (source * next + 99) / 100;
            let right = ((source + 1) * next + 99) / 100;
            p - ((p - o) * next / old).clamp(left, right - 1)
        };
        self.offset = (pin(at.0, self.offset.0), pin(at.1, self.offset.1));
        self.limit();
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
        let bound = |v: i64, n: u32, page: i64| {
            let extent = (page * i64::from(self.scale) + 99) / 100;
            let room = i64::from(n) - extent;
            if room >= 0 {
                return room / 2;
            }
            // Ease in the working margin so a single extra pixel never unlocks a full gutter.
            let margin = (-room).min(i64::from(n) / 5);
            v.clamp(room - margin, margin)
        };
        self.offset = (
            bound(self.offset.0, self.size.0, 816),
            bound(self.offset.1, self.size.1, 432),
        );
    }
    pub fn paint(self, image: &Image, out: &mut [u32], active: bool) -> Result<(), String> {
        let (w, h) = self.size;
        if w == 0 || h == 0 || u64::from(w) * u64::from(h) != out.len() as u64 {
            return Err("Surface size mismatch".into());
        }
        out.fill(0x22272e);
        // Only the C9 diagnostic renderer uses these exact mark colors.
        let color = |[r, g, b]: [u8; 3]| match [r, g, b] {
            [194, 62, 35] => 0x0039b8,
            [186, 224, 244] if active => 0x88baff,
            [186, 224, 244] => 0xcdd3dc,
            _ => u32::from_be_bytes([0, r, g, b]),
        };
        if self.scale == 100 {
            let start = self.offset.0.clamp(0, i64::from(w)) as usize;
            let end = (self.offset.0 + 816).clamp(0, i64::from(w)) as usize;
            let skip = (-self.offset.0).max(0) as usize;
            for (y, row) in image.rows().enumerate() {
                let line = self.offset.1 + y as i64;
                if !(0..i64::from(h)).contains(&line) {
                    continue;
                }
                let base = line as usize * w as usize;
                let dest = &mut out[base + start..base + end];
                for (to, &pixel) in dest.iter_mut().zip(row.iter().skip(skip)) {
                    *to = color(pixel);
                }
                if let Some(x) = dest.iter().position(|&c| c == 0x0039b8)
                    && x > 0
                {
                    dest[x - 1] = 0x0039b8;
                }
            }
            return Ok(());
        }
        let edge = |n: usize| (n as i64 * i64::from(self.scale) + 99) / 100;
        for (y, row) in image.rows().enumerate() {
            let top = self.offset.1 + edge(y);
            for line in top.max(0)..(self.offset.1 + edge(y + 1)).min(i64::from(h)) {
                let base = line as usize * w as usize;
                for (x, &[r, g, b]) in row.iter().enumerate() {
                    let left = self.offset.0 + edge(x);

                    let a = left.max(0);
                    let bnd = (self.offset.0 + edge(x + 1)).min(i64::from(w));
                    if a < bnd {
                        out[base + a as usize..base + bnd as usize].fill(color([r, g, b]));
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_axes() {
        let mut v = View::fit((1024, 600));
        v.pan(i64::MAX, i64::MIN);
        assert_eq!(v.offset, (104, 84));
        v.scale = 130;
        v.pan(i64::MAX, i64::MAX);
        assert_eq!(v.offset, (37, 19));
        v.pan(i64::MIN, i64::MIN);
        assert_eq!(v.offset, (-74, 19));
        v.scale = 200;
        v.pan(i64::MIN, i64::MIN);
        assert_eq!(v.offset, (-812, -384));
        v.pan(i64::MAX, i64::MAX);
        assert_eq!(v.offset, (204, 120));
        v.resize((2000, 1000));
        assert_eq!(v.offset, (184, 68));
        assert_eq!(v.scale, 200);
    }
    #[test]
    fn extreme_pan_never_loses_paper() {
        for size in [
            (816, 432),
            (817, 433),
            (1024, 600),
            (1901, 997),
            (3840, 2160),
        ] {
            let mut v = View::fit(size);
            for scale in (100..=600).step_by(10) {
                v.scale = scale;
                for d in [i64::MIN, i64::MAX] {
                    v.pan(d, d);
                    for (n, page, o) in [(size.0, 816, v.offset.0), (size.1, 432, v.offset.1)] {
                        let n = i64::from(n);
                        let w = (page * i64::from(scale) + 99) / 100;
                        if n >= w {
                            assert_eq!(o, (n - w) / 2)
                        } else {
                            assert!((o + w).min(n) - o.max(0) >= n - n / 5)
                        }
                    }
                }
            }
        }
    }
}
