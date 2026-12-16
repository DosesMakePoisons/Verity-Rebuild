//! Equal columns with an exact total and deterministic grid remainder.
//! Used by: frame previews.
use super::{Direction, Error, Frame, Length, NonZeroU64, Size};

impl<'a> Frame<'a> {
    /// Subdivide the original extent. Keys and extra grid units follow reading order.
    /// Always derive a new preview from the unchanged original.
    /// # Errors
    /// Requires unique keys, nonnegative gutter and at least one grid unit per column.
    pub fn columns(
        &self,
        keys: &[NonZeroU64],
        gutter: Length,
        direction: Direction,
    ) -> Result<Vec<Frame<'a>>, Error> {
        if !(1..=65_536).contains(&keys.len()) || gutter < Length::ZERO {
            return Err(Error::Columns);
        }
        let n = i64::try_from(keys.len()).map_err(|_| Error::Columns)?;
        let gaps = n
            .checked_sub(1)
            .and_then(|v| v.checked_mul(gutter.count()))
            .ok_or(Error::Columns)?;
        let free = self
            .size
            .width()
            .count()
            .checked_sub(gaps)
            .ok_or(Error::Columns)?;
        if free < n {
            return Err(Error::Columns);
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut offset = Length::ZERO;
        let mut result = Vec::with_capacity(keys.len());
        for (&key, i) in keys.iter().zip(0_i64..) {
            let width = share(free, n, i)?;
            let x = offset_from_left(self.size.width(), offset, width, direction)?;
            let origin = self
                .origin
                .shifted(x, Length::ZERO)
                .map_err(|_| Error::Range)?;
            let size = Size::new(width, self.size.height()).map_err(|_| Error::Columns)?;
            let frame = Frame {
                key,
                origin,
                size,
                ..*self
            };
            super::checked(&frame, &mut seen)?;
            result.push(frame);
            offset = advance(offset, width, gutter, result.len() != keys.len())?;
        }
        Ok(result)
    }
}

fn advance(x: Length, w: Length, gutter: Length, more: bool) -> Result<Length, Error> {
    let end = x.plus(w).map_err(|_| Error::Range)?;
    if more {
        end.plus(gutter).map_err(|_| Error::Range)
    } else {
        Ok(end)
    }
}

fn offset_from_left(
    total: Length,
    offset: Length,
    width: Length,
    direction: Direction,
) -> Result<Length, Error> {
    match direction {
        Direction::LeftToRight => Ok(offset),
        Direction::RightToLeft => total
            .minus(offset)
            .and_then(|v| v.minus(width))
            .map_err(|_| Error::Range),
    }
}

fn share(free: i64, n: i64, i: i64) -> Result<Length, Error> {
    let base = free.checked_div(n).ok_or(Error::Columns)?;
    let extra = i < free.checked_rem(n).ok_or(Error::Columns)?;
    let units = base.checked_add(i64::from(extra)).ok_or(Error::Columns)?;
    Length::new(units).map_err(|_| Error::Range)
}
