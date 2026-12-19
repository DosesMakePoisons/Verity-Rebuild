//! One physical grid conversion per input. Six decimal places in points
//! suffice for a round trip even at the grid limit. Display hints stay separate.
use verity_numbers::{
    decimal::Decimal,
    length::Length,
    measure::{UNITS_PER_INCH, UNITS_PER_MILLIMETRE, UNITS_PER_POINT},
    ratio::Ratio,
    rounding::{Cause, Direction, Rounded, Rounding},
};

pub(super) const NEAREST: Rounding = Rounding {
    direction: Direction::Nearest,
    cause: Cause::Typed,
};

pub(super) fn points(length: Length) -> Result<String, &'static str> {
    let scaled = PhysicalUnit::Point.display(length, 6)?.result();
    let digits = format!("{:07}", scaled.digits());
    let (whole, fraction) = digits.split_at(digits.len().saturating_sub(6));
    let fraction = fraction.trim_end_matches('0');
    Ok(if fraction.is_empty() {
        format!("{whole}pt")
    } else {
        format!("{whole}.{fraction}pt")
    })
}

pub(super) fn length(text: &str) -> Result<Length, &'static str> {
    let length = measure(text)?.placement.result();
    if length <= Length::ZERO {
        return Err("Page dimensions must be positive");
    }
    Ok(length)
}

// The original length reader discards redundant places before grid conversion.
// Authored values retain them, even when different spellings have equal amounts.
pub(super) fn decimal(number: &str, length: bool) -> Result<Decimal, &'static str> {
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    if whole.is_empty() || number.ends_with('.') || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Expected a decimal length");
    }
    let fraction = if length {
        fraction.trim_end_matches('0')
    } else {
        fraction
    };
    let digits = format!("{whole}{fraction}")
        .parse()
        .map_err(|_| "Length exceeds decimal precision")?;
    let places = u8::try_from(fraction.len()).map_err(|_| "Too many decimal places")?;
    Decimal::new(digits, places).map_err(|_| "Length exceeds decimal precision or grid range")
}

/// Physical lengths supported by the Docket reader and conversion hints.
/// Used by: the Docket dimension reader and point formatter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalUnit {
    /// One millimetre.
    Millimetre,
    /// Ten millimetres.
    Centimetre,
    /// One inch.
    Inch,
    /// One seventy-second of an inch.
    Point,
}

impl PhysicalUnit {
    pub(super) fn parse(unit: &str) -> Option<Self> {
        match unit {
            "mm" => Some(Self::Millimetre),
            "cm" => Some(Self::Centimetre),
            "in" | "inch" | "inches" => Some(Self::Inch),
            "pt" => Some(Self::Point),
            _ => None,
        }
    }

    fn steps(self) -> Result<Ratio, &'static str> {
        match self {
            Self::Millimetre => Ok(UNITS_PER_MILLIMETRE),
            Self::Centimetre => Ratio::new(10, 1)
                .and_then(|ten| UNITS_PER_MILLIMETRE.multiply(ten))
                .map_err(|_| "Cannot express a centimetre on this grid"),
            Self::Inch => Ok(UNITS_PER_INCH),
            Self::Point => Ok(UNITS_PER_POINT),
        }
    }

    /// Display a grid length without replacing its exact count or typed spelling.
    /// Used by: Docket point output and conversion tests.
    /// # Errors
    /// Refuses fractional grid scales or a precision or result outside the decimal limits.
    pub fn display(self, length: Length, places: u8) -> Result<Rounded<Decimal>, &'static str> {
        let decimal = |n| Decimal::new(n, 0).map_err(|_| "Invalid grid count");
        let steps = self.steps()?;
        if steps.bottom() != 1 {
            return Err("Display requires whole grid steps per unit");
        }
        decimal(length.count())?
            .divide(
                decimal(steps.top())?,
                places,
                Rounding {
                    direction: Direction::Nearest,
                    cause: Cause::Scale,
                },
            )
            .map_err(|_| "Cannot display this length at the requested precision")
    }
}

/// The original field and its one conversion to the physical grid.
/// Used by: the Docket dimension reader and `Paper::recognize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measurement<'a> {
    /// Exact source, including spaces, unit alias and authored trailing zeros.
    pub source: &'a str,
    /// Number of decimal places as written before stripping redundant zeroes.
    pub places: usize,
    /// Rounding direction selected for placement.
    pub direction: Direction,
    /// Unit used to interpret the original field.
    pub unit: PhysicalUnit,
    /// Length with signed loss in grid steps, independent of display rounding.
    pub placement: Rounded<Length>,
}

/// Read a signed physical offset. The field owner checks its own size limits.
/// Used by: the page reader and physical measurement tests.
/// # Errors
/// Refuses unknown units, malformed decimals and out-of-range measurements.
pub fn measure(source: &str) -> Result<Measurement<'_>, &'static str> {
    let raw = source.trim();
    let unsigned = raw.strip_prefix('-').unwrap_or(raw);
    let split = unsigned
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(unsigned.len());
    let (number, suffix) = unsigned.split_at(split);
    let unit =
        PhysicalUnit::parse(suffix.trim_start()).ok_or("Expected a length in pt, mm, cm or in")?;
    let value = decimal(number, true)?;
    let signed = if raw.starts_with('-') {
        value.negate()
    } else {
        value
    };
    let placement = signed
        .to_length(unit.steps()?, NEAREST)
        .map_err(|_| "Length exceeds decimal precision or grid range")?;
    Ok(Measurement {
        source,
        places: number
            .split_once('.')
            .map_or(0, |(_, fraction)| fraction.len()),
        direction: NEAREST.direction,
        unit,
        placement,
    })
}
