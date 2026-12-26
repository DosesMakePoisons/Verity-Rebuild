//! Paragraph conventions: how one formatting change alters a paragraph's overrides.
//!
//! Pure rules over plain values. The caller supplies the paragraph's current
//! overrides, the requested change and whether the publication is a magazine.
//! Controls, selection, history and the magazine choice stay with the callers
//! in `formatting`. `IndentStep` and the typed `First` and `Left` fields are two
//! separate indent paths with different limits. Keep them separate.
use super::super::{Format, Length, Overrides, len};
pub(super) fn paragraph_style(
    mut f: Overrides,
    change: Format,
    magazine: bool,
) -> Result<Option<Overrides>, String> {
    use Format::*;
    match change {
        Align(v) => f.alignment = Some(v),
        Leading(v) => {
            f.leading = Some(len(v.clamp(8, 96))?);
        }
        IndentStep(reverse) => {
            let old = f.first.unwrap_or(Length::ZERO).count();
            let step = if magazine { 48 } else { 18 };
            let next = if magazine && reverse && old == 120 {
                96
            } else if reverse {
                (old - step).max(0).min(old)
            } else {
                (old + step).min(120)
            };
            if next == old {
                return Ok(None);
            }
            f.first = Some(len(next)?);
        }
        First(v) => {
            let floor = -f.start.unwrap_or(Length::ZERO).count();
            f.first = Some(indent(
                v,
                floor,
                "Choose a left indent of 0 or more before changing the first indent",
            )?);
        }
        Left(v) => {
            let floor = (-f.first.unwrap_or(Length::ZERO).count()).max(0);
            f.start = Some(indent(
                v,
                floor,
                "Choose a first indent of -120 or more before changing the left indent",
            )?);
        }
        Right(v) => f.end = Some(len(v.clamp(0, 120))?),
        Before(v) => f.before = Some(len(v.clamp(0, 96))?),
        After(v) => f.after = Some(len(v.clamp(0, 96))?),
        Compose(mode) => f.composition = mode,
        ResetIndents => {
            f.first = Some(Length::ZERO);
            f.start = Some(Length::ZERO);
            f.end = Some(Length::ZERO);
        }
        _ => {}
    }
    Ok(Some(f))
}
/// Clamp an indent to `floor..=120`, or refuse with `refusal` when a stored
/// value puts the floor above 120, where `clamp` would panic.
fn indent(v: i64, floor: i64, refusal: &str) -> Result<Length, String> {
    if floor > 120 {
        return Err(refusal.into());
    }
    len(v.clamp(floor, 120))
}
