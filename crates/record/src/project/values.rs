//! Typed scalar and style values shared by snapshot and Change projection.
//! Used by: the row projector and its saved-write decoder.
use crate::FieldValue;
use verity_document::{Alignment, Formats, Identity, Slant};
use verity_numbers::length::Length;

/// Require a nonnegative whole within Document's identity range. Zero names the project.
/// Used by: `project::row`, `project::members`.
pub(crate) fn id(value: &FieldValue) -> Option<Identity> {
    Identity::new(u64::try_from(value.whole()?).ok()?)
}
/// Distinguish an intentionally absent link from an invalid identity, which fails the
/// surrounding row.
/// Used by: `InputRow::own`, `project::is_reading_item`.
#[allow(
    clippy::option_option,
    reason = "Distinguish an absent optional link from an unrepresentable identity."
)]
pub(super) fn optional_id(value: &FieldValue) -> Option<Option<Identity>> {
    if *value == FieldValue::Nothing {
        Some(None)
    } else {
        id(value).map(Some)
    }
}
/// Keep the saved count exact. Reject a value outside Numbers' length range.
/// Used by: `InputRow::own`, `formats`.
pub(super) fn length(value: &FieldValue) -> Option<Length> {
    Length::new(value.whole()?).ok()
}
/// Only the saved wholes zero and one represent a flag.
/// Used by: `InputRow::own`, `formats`.
pub(super) fn flag(value: &FieldValue) -> Option<bool> {
    match value.whole()? {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}
/// Require all thirteen numbered style values in order with no extras. Reject an unknown
/// choice, a malformed pair or an out-of-range value.
/// Used by: `InputRow::own`.
pub(super) fn formats(value: &FieldValue) -> Option<Formats> {
    let mut values = value.list()?.iter().zip(1..);
    let mut next = || {
        let (item, number) = values.next()?;
        let [key, value] = item.group()? else {
            return None;
        };
        (key.whole()? == number).then_some(value)
    };
    let result = Formats {
        family: next()?.text()?.to_owned(),
        size: length(next()?)?,
        weight: u16::try_from(next()?.whole()?).ok()?,
        slant: match next()?.whole()? {
            1 => Slant::Upright,
            2 => Slant::Slanted,
            _ => return None,
        },
        language: next()?.text()?.to_owned(),
        alignment: match next()?.whole()? {
            1 => Alignment::Start,
            2 => Alignment::End,
            3 => Alignment::Centre,
            4 => Alignment::Justified,
            _ => return None,
        },
        leading: length(next()?)?,
        start_indent: length(next()?)?,
        end_indent: length(next()?)?,
        first_indent: length(next()?)?,
        space_before: length(next()?)?,
        space_after: length(next()?)?,
        hyphenation: flag(next()?)?,
    };
    (values.next().is_none()).then_some(result)
}
