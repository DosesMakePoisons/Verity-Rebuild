//! Clipped fills on a bounded, tightly packed RGB buffer.
//! Used by: the diagnostic page path.
use super::{Error, letters};

/// Top-down sRGB pixels in row order.
/// Used by: hosts and exact processor proofs.
#[derive(Debug, PartialEq, Eq)]
pub struct Image {
    width: usize,
    height: usize,
    data: Vec<[u8; 3]>,
}

#[derive(Clone, Copy)]
pub(super) struct Box2 {
    pub left: i64,
    pub right: i64,
    pub top: i64,
    pub bottom: i64,
}

impl Image {
    pub(super) fn new((w, h): (u32, u32)) -> Result<Self, Error> {
        let n = w
            .checked_mul(h)
            .filter(|v| (1..=16_000_000).contains(v))
            .ok_or(Error::Size)?;
        let count = usize::try_from(n).map_err(|_| Error::Size)?;
        let mut data = Vec::new();
        data.try_reserve_exact(count).map_err(|_| Error::Size)?;
        data.resize(count, [255, 255, 255]);
        Ok(Self {
            width: usize::try_from(w).map_err(|_| Error::Size)?,
            height: usize::try_from(h).map_err(|_| Error::Size)?,
            data,
        })
    }
    /// Borrow the completed scanlines in order.
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[[u8; 3]]> {
        self.data.chunks_exact(self.width)
    }

    pub(super) fn fill(&mut self, b: Box2, color: [u8; 3]) -> Result<(), Error> {
        let left = clip(b.left, self.width);
        let right = clip(b.right, self.width);
        if left == right {
            return Ok(());
        }
        let top = clip(b.top, self.height);
        let bottom = clip(b.bottom, self.height);
        let start = top.checked_mul(self.width).ok_or(Error::Range)?;
        let end = bottom.checked_mul(self.width).ok_or(Error::Range)?;
        for row in self
            .data
            .get_mut(start..end)
            .ok_or(Error::Range)?
            .chunks_exact_mut(self.width)
        {
            row.get_mut(left..right).ok_or(Error::Range)?.fill(color);
        }
        Ok(())
    }

    pub(super) fn group(&mut self, area: Box2, group: &str, dash: bool) -> Result<(), Error> {
        let letters = match group {
            s if s.is_ascii() => s,
            _ => "~",
        };
        let mut bytes = letters.bytes().chain(dash.then_some(b'-'));
        let count = i64::try_from(bytes.clone().count()).map_err(|_| Error::Range)?;
        for (i, ch) in (0_i64..).zip(&mut bytes) {
            let left = split(area.left, area.right, i, count)?;
            let right = split(
                area.left,
                area.right,
                i.checked_add(1).ok_or(Error::Range)?,
                count,
            )?;
            self.letter(
                Box2 {
                    left,
                    right,
                    ..area
                },
                ch,
            )?;
        }
        Ok(())
    }

    fn letter(&mut self, area: Box2, ch: u8) -> Result<(), Error> {
        let mut top = split(area.top, area.bottom, 1, 9)?;
        for (y, bits) in (2_i64..).zip(letters::mask(ch)) {
            let bottom = split(area.top, area.bottom, y, 9)?;
            self.stripe(
                Box2 {
                    top,
                    bottom,
                    ..area
                },
                bits,
            )?;
            top = bottom;
        }
        Ok(())
    }

    fn dot(&mut self, area: Box2, bit: u8) -> Result<(), Error> {
        if bit != 0 {
            self.fill(area, [25, 43, 62])?;
        }
        Ok(())
    }
    fn stripe(&mut self, area: Box2, bits: u8) -> Result<(), Error> {
        let mut left = area.left;
        for (x, bit) in (1_i64..).zip([16, 8, 4, 2, 1]) {
            let right = split(area.left, area.right, x, 6)?;
            self.dot(
                Box2 {
                    left,
                    right,
                    ..area
                },
                bits & bit,
            )?;
            left = right;
        }
        Ok(())
    }
}

fn clip(edge: i64, limit: usize) -> usize {
    usize::try_from(edge.max(0)).unwrap_or(limit).min(limit)
}

fn split(a: i64, b: i64, i: i64, n: i64) -> Result<i64, Error> {
    let span = i128::from(b)
        .checked_sub(i128::from(a))
        .ok_or(Error::Range)?;
    let offset = span
        .checked_mul(i128::from(i))
        .and_then(|x| x.checked_div(i128::from(n)))
        .ok_or(Error::Range)?;
    a.checked_add(i64::try_from(offset).map_err(|_| Error::Range)?)
        .ok_or(Error::Range)
}
