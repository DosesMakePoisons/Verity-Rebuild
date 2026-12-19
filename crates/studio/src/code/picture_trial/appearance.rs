//! Picture color and rotation are trial values. Drawing stays with the host.
//! Used by: the property reader and link comparisons.
use super::{Check, Diagnostic, Property};
use crate::code::{tokens::Reader, units};
use verity_document::publication::{ColorSpec, RgbSpace};
use verity_numbers::{ratio::Ratio, rounding::Loss};

pub(super) fn srgb(bytes: [u8; 3]) -> ColorSpec {
    ColorSpec::Rgb(
        RgbSpace::Srgb,
        bytes.map(|byte| u16::from_be_bytes([byte, byte])),
    )
}

pub(super) fn hex(input: &mut Reader<'_>) -> Check<[u8; 3]> {
    input.need("#")?;
    let start = input.end;
    while input.next.span.start == input.end
        && !input.next.text.is_empty()
        && input.next.text.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        input.take();
    }
    let hex = input.source.get(start..input.end).unwrap_or_default();
    let invalid = || {
        Diagnostic::at(
            input.source,
            start..input.end,
            "Use six color digits, such as #ADD8E6.",
        )
    };
    if hex.len() != 6 {
        return Err(invalid());
    }
    let [_, red, green, blue] = u32::from_str_radix(hex, 16)
        .map_err(|_| invalid())?
        .to_be_bytes();
    Ok([red, green, blue])
}

pub(super) fn rotation(input: &mut Reader<'_>) -> Check<Property> {
    let start = input.next.span.start;
    let negative = input.eat("-");
    if !input.next.text.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(input.error("Enter an angle such as 15deg."));
    }
    let token = input.take();
    let value = units::decimal(token.text, true)
        .map_err(|reason| Diagnostic::at(input.source, token.span, reason))?;
    if !input.eat("°") {
        input.need("deg")?;
    }
    let signed = if negative { value.negate() } else { value };
    let answer = Ratio::new(1_000_000_000, 1)
        .and_then(|scale| signed.to_angle(scale, units::NEAREST))
        .map_err(|_| Diagnostic::at(input.source, start..input.end, "Choose a smaller angle."))?;
    if !matches!(answer.lost(), Loss::Exact(loss) if loss.top() == 0) {
        return Err(Diagnostic::at(
            input.source,
            start..input.end,
            "Use up to nine decimal places for an angle.",
        ));
    }
    Ok(Property::Rotate(answer.result()))
}
