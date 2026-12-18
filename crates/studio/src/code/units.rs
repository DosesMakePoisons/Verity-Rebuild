//! One grid step is about 0.000019685 pt. Six places suffice even at the grid limit.
use verity_numbers::{
    decimal::Decimal,
    length::Length,
    measure::{UNITS_PER_INCH, UNITS_PER_MILLIMETRE, UNITS_PER_POINT},
    rounding::{Cause, Direction, Rounding},
};

const NEAREST: Rounding = Rounding {
    direction: Direction::Nearest,
    cause: Cause::Typed,
};

pub(super) fn points(length: Length) -> Result<String, &'static str> {
    let decimal = |n| Decimal::new(n, 0).map_err(|_| "Invalid grid count");
    let scaled = decimal(length.count())?
        .divide(
            decimal(UNITS_PER_POINT.top())?,
            6,
            Rounding {
                cause: Cause::Scale,
                ..NEAREST
            },
        )
        .map_err(|_| "Cannot express length in points")?
        .result();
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
    let split = text
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let measure = match unit {
        "pt" => UNITS_PER_POINT,
        "mm" => UNITS_PER_MILLIMETRE,
        "in" => UNITS_PER_INCH,
        _ => return Err("Expected a length ending in pt, mm or in"),
    };
    let length = decimal(number, true)
        .and_then(|value| {
            value
                .to_length(measure, NEAREST)
                .map_err(|_| "Length exceeds decimal precision or grid range")
        })?
        .result();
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
