//! Paragraph conventions: how one formatting change alters a paragraph's overrides.
//!
//! Pure rules over plain values. The caller supplies the paragraph's current
//! overrides, the requested change and the indent steps to use.
//! Controls, selection and history stay with the callers in `formatting`. The
//! steps come from the editor, which is given them when built. `IndentStep` and the typed `First` and `Left` fields are two
//! separate indent paths, each with its own limits. Keep them separate.
use super::super::{Format, Length, Overrides, len};
use crate::publication_format::IndentSteps;
pub(super) fn paragraph_style(
    mut f: Overrides,
    change: Format,
    steps: &IndentSteps,
) -> Result<Option<Overrides>, String> {
    use Format::*;
    match change {
        Align(v) => f.alignment = Some(v),
        Leading(v) => {
            f.leading = Some(len(v.clamp(8, 96))?);
        }
        IndentStep(reverse) => {
            let old = f.first.unwrap_or(Length::ZERO).count();
            let next = if reverse && old == steps.limit {
                steps.back_from_limit
            } else if reverse {
                (old - steps.step).max(0).min(old)
            } else {
                (old + steps.step).min(steps.limit)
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
