//! The nine numbers a saved paragraph states its local exceptions with, and what each means.
//! `publication` checks the first two numbers of a saved row by its own ranges.
//! Used by: the desktop editor, which saves and restores them.
use super::{Composition, Overrides};
use crate::Alignment;
use verity_numbers::{length::Length, refusal::Refusal};

/// Stored in place of a length the paragraph leaves to its style.
const INHERITED_LENGTH: i64 = i64::MIN;

/// Why nine stored numbers state no local exceptions.
/// Used by: `Overrides::read` and the desktop editor's restore.
#[derive(Debug, PartialEq, Eq)]
pub enum StoredError {
    /// The first number names no line-breaking choice.
    Composition,
    /// The second number names no alignment and is not the inherited mark.
    Alignment,
    /// One of the seven lengths is outside a length's limits.
    Length(Refusal),
}

impl Overrides {
    /// Place of the first-line indent among the stored numbers.
    /// Used by: the desktop editor, when it copies part of a paragraph.
    pub const STORED_FIRST: usize = 6;
    /// Place of the space above the paragraph among the stored numbers.
    /// Used by: the desktop editor, when it copies part of a paragraph.
    pub const STORED_BEFORE: usize = 7;

    /// The nine numbers saved for these exceptions. An absent value keeps its inherited mark.
    /// Used by: the desktop editor's snapshot.
    pub fn stored(self) -> [i64; 9] {
        let length = |value: Option<Length>| value.map_or(INHERITED_LENGTH, Length::count);
        [
            match self.composition {
                Composition::Greedy => 0,
                Composition::Balanced => 1,
                Composition::KnuthPlass => 2,
            },
            match self.alignment {
                None => -1,
                Some(Alignment::Start) => 0,
                Some(Alignment::Centre) => 1,
                Some(Alignment::End) => 2,
                Some(Alignment::Justified) => 3,
            },
            length(self.size),
            length(self.leading),
            length(self.start),
            length(self.end),
            length(self.first),
            length(self.before),
            length(self.after),
        ]
    }

    /// Read the exceptions back from their nine stored numbers.
    /// Used by: the desktop editor's restore.
    ///
    /// # Errors
    /// Reports the first number, in stored order, that has no meaning. A length error does not
    /// say which length it was.
    pub fn read(stored: [i64; 9]) -> Result<Self, StoredError> {
        let [
            composition,
            alignment,
            size,
            leading,
            start,
            end,
            first,
            before,
            after,
        ] = stored;
        Ok(Self {
            composition: read_composition(composition)?,
            alignment: read_alignment(alignment)?,
            size: read_length(size)?,
            leading: read_length(leading)?,
            start: read_length(start)?,
            end: read_length(end)?,
            first: read_length(first)?,
            before: read_length(before)?,
            after: read_length(after)?,
        })
    }
}

fn read_composition(stored: i64) -> Result<Composition, StoredError> {
    match stored {
        0 => Ok(Composition::Greedy),
        1 => Ok(Composition::Balanced),
        2 => Ok(Composition::KnuthPlass),
        _ => Err(StoredError::Composition),
    }
}

fn read_alignment(stored: i64) -> Result<Option<Alignment>, StoredError> {
    match stored {
        -1 => Ok(None),
        0 => Ok(Some(Alignment::Start)),
        1 => Ok(Some(Alignment::Centre)),
        2 => Ok(Some(Alignment::End)),
        3 => Ok(Some(Alignment::Justified)),
        _ => Err(StoredError::Alignment),
    }
}

fn read_length(stored: i64) -> Result<Option<Length>, StoredError> {
    if stored == INHERITED_LENGTH {
        return Ok(None);
    }
    Length::new(stored).map(Some).map_err(StoredError::Length)
}
