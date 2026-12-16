//! Pixel edges for pointer input. Camera movement never rewrites page geometry.
//! Used by: interactive page hosts.
use super::{Camera, Error, Length, NonZeroU32, Page, Point};

impl Camera {
    /// Page coordinate at the top left of a visible pixel.
    /// # Errors
    /// Refuses pixels outside the crop and coordinates outside the grid.
    pub fn locate(&self, (x, y): (u32, u32)) -> Result<Point<Page>, Error> {
        if x >= self.size.0 || y >= self.size.1 {
            return Err(Error::Size);
        }
        self.pan((i64::from(x), i64::from(y))).map(|v| v.origin)
    }

    /// Translate the crop by signed pixel counts in the current scale.
    /// # Errors
    /// Leaves the original camera unchanged on overflow.
    pub fn pan(&self, (dx, dy): (i64, i64)) -> Result<Self, Error> {
        Ok(Self {
            origin: Point::new(
                shift(self.origin.x, dx, self.step)?,
                shift(self.origin.y, dy, self.step)?,
            ),
            ..*self
        })
    }

    /// Change scale about a pixel edge, retaining the page point under it.
    /// # Errors
    /// Refuses an invalid anchor or unrepresentable new origin.
    pub fn zoom(&self, at: (u32, u32), step: NonZeroU32) -> Result<Self, Error> {
        let origin = self.locate(at)?;
        let pin = Self {
            origin,
            step,
            ..*self
        };
        pin.pan((
            i64::from(at.0).checked_neg().ok_or(Error::Range)?,
            i64::from(at.1).checked_neg().ok_or(Error::Range)?,
        ))
    }
}

fn shift(value: Length, pixels: i64, step: NonZeroU32) -> Result<Length, Error> {
    let distance = i128::from(pixels)
        .checked_mul(i128::from(step.get()))
        .ok_or(Error::Range)?;
    let result = i128::from(value.count())
        .checked_add(distance)
        .ok_or(Error::Range)?;
    Length::new(i64::try_from(result).map_err(|_| Error::Range)?).map_err(|_| Error::Range)
}
