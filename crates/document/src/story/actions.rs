//! Headless changes in authored order within a particular draft.
//! Used by: grouped reviews and composition.

use super::{
    Arc, Draft, Edit, Error, Length, NonZeroU8, Overrides, Paragraph, Role, attachment_cut,
    check_local, plain,
};
use crate::{BaseStyle, Identity, Own, Refusal};

/// Zero-based paragraph index and UTF-8 byte boundary in the current step.
/// Used by: forward and reverse selections.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position(pub usize, pub usize);

/// Positions in each action refer to the result of the preceding action.
/// Used by: a session planning one reviewed change.
#[derive(Clone, Copy, Debug)]
pub enum Action<'a> {
    /// Set a paragraph's explicit start and soft line constraints.
    Rules(usize, super::ParagraphRules),
    /// Restore the paragraph and source coordinates of a checked publication row.
    Origins(usize, u64, &'a [crate::publication::ProvenanceSpan]),
    /// Set a baseline advance at a source boundary. Zero restores inheritance.
    LineAdvance(Position, u8),
    /// Vertical glyph scale at a source boundary. 100 restores normal height.
    LineHeight(Position, u8),
    /// Set character formatting at scalar boundaries.
    Ink(usize, usize, usize, super::Ink),
    /// Replace a half-open selection in either direction. Equal endpoints insert.
    Replace(Position, Position, &'a str),
    /// Split at a scalar boundary.
    Split(Position),
    /// Add a note before any images at the same boundary.
    Note(Position, &'a str),
    /// Place a reference to an existing asset without copying its bytes.
    Image(Position, Identity),
    /// Apply a role to a paragraph.
    Role(usize, Role),
    /// Set or clear the paragraph exceptions.
    Format(usize, Overrides),
    /// Move a paragraph to a final index.
    Move(usize, usize),
    /// Copy one paragraph, inserting before the specified slot, including the end.
    Copy(usize, usize),
    /// Change or clear the inherited size for a heading level.
    HeadingSize(NonZeroU8, Option<Length>),
}

impl Draft<'_> {
    /// Headings in reading order, including repeated titles.
    /// Used by: the contents view.
    pub fn headings(&self) -> impl Iterator<Item = (NonZeroU8, &Paragraph)> {
        self.paragraphs.iter().filter_map(|p| match p.role {
            Role::Body => None,
            Role::Heading(level) => Some((level, p.as_ref())),
        })
    }

    /// Apply local size before the level's default, then inherit the base.
    /// # Errors
    /// Rejects missing paragraphs or invalid formatting.
    pub fn resolved(&self, index: usize) -> Result<BaseStyle, Error> {
        let p = self.get(index)?;
        let mut local = p.local;
        if let Role::Heading(level) = p.role {
            local.size = local.size.or_else(|| self.sizes.get(&level).copied());
        }
        let Some(Own::Style(base)) = self.base.row(Identity::BASE_STYLE).map(|row| &row.own) else {
            return Err(Error::Document(Refusal::WrongKind(Identity::BASE_STYLE)));
        };
        local.resolve(base).map_err(Error::Document)
    }

    fn get(&self, index: usize) -> Result<&Paragraph, Error> {
        self.paragraphs
            .get(index)
            .map(Arc::as_ref)
            .ok_or(Error::MissingParagraph)
    }

    fn origins(
        &mut self,
        i: usize,
        serial: u64,
        spans: &[crate::publication::ProvenanceSpan],
    ) -> Result<(), Error> {
        if serial == 0 {
            return Err(Error::Boundary);
        }
        let p = Arc::make_mut(self.paragraphs.get_mut(i).ok_or(Error::MissingParagraph)?);
        let highest = restore_origins(p, serial, spans)?;
        self.next_fragment = self
            .next_fragment
            .max(highest.checked_add(1).ok_or(Error::Boundary)?);
        Ok(())
    }
    fn line_height(&mut self, i: usize, byte: usize, n: u8) -> Result<(), Error> {
        let p = Arc::make_mut(self.paragraphs.get_mut(i).ok_or(Error::MissingParagraph)?);
        if !crate::publication::valid_height(&p.text, byte, n) {
            return Err(Error::Boundary);
        }
        *p.heights.get_mut(byte).ok_or(Error::Boundary)? = n;
        Ok(())
    }
    fn line_advance(&mut self, i: usize, byte: usize, n: u8) -> Result<(), Error> {
        let p = Arc::make_mut(self.paragraphs.get_mut(i).ok_or(Error::MissingParagraph)?);
        if !crate::publication::valid_advance(&p.text, byte, n) {
            return Err(Error::Boundary);
        }
        *p.advances.get_mut(byte).ok_or(Error::Boundary)? = n;
        Ok(())
    }
    pub(super) fn step(&mut self, action: Action<'_>) -> Result<(), Error> {
        match action {
            Action::Rules(i, rules) => {
                let p = self.paragraphs.get_mut(i).ok_or(Error::MissingParagraph)?;
                Arc::make_mut(p).rules = rules;
            }
            Action::Origins(i, serial, spans) => {
                self.origins(i, serial, spans)?;
            }
            Action::LineHeight(Position(i, byte), n) => self.line_height(i, byte, n)?,
            Action::LineAdvance(Position(i, byte), n) => self.line_advance(i, byte, n)?,
            Action::Ink(i, a, b, ink) => {
                let p = Arc::make_mut(self.paragraphs.get_mut(i).ok_or(Error::MissingParagraph)?);
                p.text.get(a..b).ok_or(Error::Boundary)?;
                p.ink.get_mut(a..b).ok_or(Error::Boundary)?.fill(ink);
            }
            Action::Replace(a, b, text) => self.replace(a.min(b), a.max(b), text)?,
            Action::Split(Position(i, at)) => self.edit_at(i, Edit::Split(at))?,
            Action::Note(Position(i, at), text) => {
                self.edit_at(i, Edit::Attach(at, super::Attachment::Note(text.into())))?;
            }
            Action::Image(Position(i, at), asset) => {
                self.edit_at(i, Edit::Attach(at, super::Attachment::Image(asset)))?;
            }
            Action::Role(i, role) => self.edit_at(i, Edit::Role(role))?,
            Action::Format(i, local) => self.edit_at(i, Edit::Format(local))?,
            Action::Move(from, to) => {
                self.get(from)?;
                self.get(to)?;
                let held = self.paragraphs.remove(from);
                self.paragraphs.insert(to, held);
            }
            Action::Copy(from, to) => self.copy_at(from, to)?,
            Action::HeadingSize(level, size) => {
                self.set_size(level, size)?;
            }
        }
        Ok(())
    }

    fn copy_at(&mut self, from: usize, to: usize) -> Result<(), Error> {
        let mut p = self.get(from)?.clone();
        if to > self.paragraphs.len() {
            return Err(Error::MissingParagraph);
        }
        p.key = Arc::new(());
        p.serial = self.next_fragment;
        self.next_fragment = self.next_fragment.checked_add(1).ok_or(Error::Boundary)?;
        p.origins = (0..p.text.len()).map(|n| (p.serial, n)).collect();
        self.paragraphs.insert(to, Arc::new(p));
        Ok(())
    }

    fn set_size(&mut self, level: NonZeroU8, size: Option<Length>) -> Result<(), Error> {
        if let Some(value) = size {
            check_local(
                &self.base,
                Overrides {
                    size,
                    ..Overrides::default()
                },
            )?;
            self.sizes.insert(level, value);
        } else {
            self.sizes.remove(&level);
        }
        Ok(())
    }

    // Split on each outer boundary using the same affinity as the ordinary split operation.
    // Never discard a selected attachment or guess how to restyle a surviving suffix.
    fn replace(
        &mut self,
        Position(i, start): Position,
        Position(j, end): Position,
        text: &str,
    ) -> Result<(), Error> {
        plain(text)?;
        let left = self.get(i)?;
        let right = self.get(j)?;
        let prefix = left.text.get(..start).ok_or(Error::Boundary)?;
        let suffix = right.text.get(end..).ok_or(Error::Boundary)?;
        if i == j && left.text.get(start..end) == Some(text) {
            return Ok(());
        }
        let before = attachment_cut(left, start);
        let after = attachment_cut(right, end);
        let selected = self.paragraphs.get(i..=j).ok_or(Error::MissingParagraph)?;
        check_selection(selected, left, before, after)?;
        let mut result = left.clone();
        result.attachments.truncate(before);
        let origin = start.checked_add(text.len()).ok_or(Error::Boundary)?;
        for (at, item) in right.attachments.iter().skip(after) {
            let shift = at.checked_sub(end).ok_or(Error::Boundary)?;
            result.attachments.push((
                origin.checked_add(shift).ok_or(Error::Boundary)?,
                item.clone(),
            ));
        }
        let style = left
            .ink
            .get(start.saturating_sub(1))
            .copied()
            .unwrap_or_default();
        result.heights.truncate(start);
        result.heights.resize(origin, 100);
        result
            .heights
            .extend_from_slice(right.heights.get(end..).ok_or(Error::Boundary)?);
        result.advances.truncate(start);
        result.advances.resize(origin, 0);
        result
            .advances
            .extend_from_slice(right.advances.get(end..).ok_or(Error::Boundary)?);
        result.origins.truncate(start);
        result
            .origins
            .extend((0..text.len()).map(|n| (self.next_fragment, n)));
        result
            .origins
            .extend_from_slice(right.origins.get(end..).ok_or(Error::Boundary)?);
        result.ink.truncate(start);
        result.ink.resize(origin, style);
        result
            .ink
            .extend_from_slice(right.ink.get(end..).ok_or(Error::Boundary)?);
        result.text = format!("{prefix}{text}{suffix}").into();
        if !text.is_empty() {
            self.next_fragment = self.next_fragment.checked_add(1).ok_or(Error::Boundary)?;
        }
        self.paragraphs.splice(i..=j, [Arc::new(result)]);
        Ok(())
    }
}

fn check_selection(
    selected: &[Arc<Paragraph>],
    left: &Paragraph,
    before: usize,
    after: usize,
) -> Result<(), Error> {
    for p in selected {
        if p.role != left.role {
            return Err(Error::DifferentRoles);
        }
        if p.local != left.local {
            return Err(Error::DifferentFormats);
        }
    }
    let lost = match selected {
        [_] => before != after,
        [_, middle @ .., _] => {
            before != left.attachments.len()
                || after != 0
                || middle.iter().any(|p| !p.attachments.is_empty())
        }
        [] => return Err(Error::MissingParagraph),
    };
    if lost {
        return Err(Error::AttachedContent);
    }
    Ok(())
}

fn restore_origins(
    p: &mut Paragraph,
    serial: u64,
    spans: &[crate::publication::ProvenanceSpan],
) -> Result<u64, Error> {
    let mut start = 0;
    let mut highest = serial;
    for span in spans {
        if span.end <= start || span.origin == 0 || !p.text.is_char_boundary(span.end) {
            return Err(Error::Boundary);
        }
        highest = highest.max(span.origin);
        for (n, byte) in p
            .origins
            .get_mut(start..span.end)
            .ok_or(Error::Boundary)?
            .iter_mut()
            .enumerate()
        {
            *byte = (
                span.origin,
                span.offset.checked_add(n).ok_or(Error::Boundary)?,
            );
        }
        start = span.end;
    }
    if start != p.text.len() {
        return Err(Error::Boundary);
    }
    p.serial = serial;
    Ok(highest)
}
