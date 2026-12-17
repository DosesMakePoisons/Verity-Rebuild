//! Ordered in-memory paragraphs for a single docket. No draft is a saved Document.
//! Used by: text consumers and the public editing cases.

use crate::{BaseStyle, Document, Identity, Own, Refusal};
use std::collections::BTreeMap;
use std::num::NonZeroU8;
use std::sync::Arc;

mod actions;
mod session;
pub use actions::{Action, Position};
pub use session::{Review, Session};

/// Semantic purpose independent of type size and visual wrapping.
/// Used by: story editing and contents generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Ordinary body text.
    Body,
    /// A heading at the given nonzero outline level.
    Heading(NonZeroU8),
}

use verity_numbers::length::Length;

/// Line-breaking choice retained with the paragraph in this isolated trial.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Composition {
    /// Longest fitting prefix.
    #[default]
    Greedy,
    /// Minimize uneven line lengths.
    Balanced,
    /// Minimize adjustment demerits across successive lines.
    KnuthPlass,
}
/// Local exceptions. An absent value continues to inherit even after a style change.
/// Used by: paragraph editing and composition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Overrides {
    /// Paragraph-wide optimized break selection.
    pub composition: Composition,
    /// Local paragraph alignment. None inherits the base style.
    pub alignment: Option<crate::Alignment>,
    /// Local type size.
    pub size: Option<Length>,
    /// Local baseline advance.
    pub leading: Option<Length>,
    /// Logical start inset.
    pub start: Option<Length>,
    /// Logical end inset.
    pub end: Option<Length>,
    /// Signed additional inset of the first line.
    pub first: Option<Length>,
    /// Space contributed above the paragraph.
    pub before: Option<Length>,
    /// Space contributed below the paragraph.
    pub after: Option<Length>,
}

impl Overrides {
    /// Resolve only explicit exceptions and check the result with the ordinary style rules.
    /// Used by: shared style previews and composition.
    /// # Errors
    /// Returns the Document style refusal for invalid effective values.
    pub fn resolve(self, base: &BaseStyle) -> Result<BaseStyle, Refusal> {
        let mut result = base.clone();
        let f = &mut result.formats;
        f.alignment = self.alignment.unwrap_or(f.alignment);
        f.size = self.size.unwrap_or(f.size);
        f.leading = self.leading.unwrap_or(f.leading);
        f.start_indent = self.start.unwrap_or(f.start_indent);
        f.end_indent = self.end.unwrap_or(f.end_indent);
        f.first_indent = self.first.unwrap_or(f.first_indent);
        f.space_before = self.before.unwrap_or(f.space_before);
        f.space_after = self.after.unwrap_or(f.space_after);
        crate::values::check_style(&result)?;
        Ok(result)
    }
}

/// Reference at a Unicode scalar boundary in the paragraph.
/// Used by: split and join trials without copying image payloads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attachment {
    /// Text of a note tied to the preceding passage.
    Note(String),
    /// One placement of a registered asset tied to the following passage.
    Image(Identity),
}

/// Local character attributes for the volatile formatting trial.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ink {
    /// Typeface index.
    pub family: u8,
    /// Local size, with zero inheriting the paragraph.
    pub size: u8,
    /// Bold, italic, underline, strike and highlight.
    pub flags: u8,
    /// Palette index.
    pub color: u8,
    /// Additional advance in tenths.
    pub tracking: i8,
}
/// Immutable paragraph version. Each edit returns a fresh version for changed paragraphs.
/// Used by: callers retaining reviewed targets.
#[derive(Clone, Debug)]
pub struct Paragraph {
    key: Arc<()>,
    role: Role,
    text: Arc<str>,
    serial: u64,
    origins: Vec<(u64, usize)>,
    ink: Vec<Ink>,
    heights: Vec<u8>,
    advances: Vec<u8>,
    local: Overrides,
    attachments: Vec<(usize, Attachment)>,
}

impl Paragraph {
    /// Local paragraph key carried across edits and a serialized story.
    pub fn serial(&self) -> u64 {
        self.serial
    }
    /// Compact original byte locations into ordered spans.
    pub fn provenance(&self) -> Vec<crate::publication::ProvenanceSpan> {
        compact_origins(&self.origins)
    }
}
fn compact_origins(origins: &[(u64, usize)]) -> Vec<crate::publication::ProvenanceSpan> {
    let mut spans = Vec::new();
    let mut start = 0;
    while let Some(&(origin, offset)) = origins.get(start) {
        let mut end = start.strict_add(1);
        while origins.get(end).is_some_and(|&(id, at)| {
            id == origin && at.checked_sub(offset) == Some(end.strict_sub(start))
        }) {
            end = end.strict_add(1);
        }
        spans.push(crate::publication::ProvenanceSpan {
            end,
            origin,
            offset,
        });
        start = end;
    }
    spans
}
impl Paragraph {
    /// Vertical glyph scale in percent at a line start, independent of width.
    pub fn height_at(&self, byte: usize) -> u8 {
        self.heights.get(byte).copied().unwrap_or(100)
    }
    /// Distance from the top guide to the baseline in page units.
    pub fn guide_height(size: i64, percent: u8) -> i64 {
        size.saturating_mul(i64::from(percent).saturating_mul(4))
            .saturating_add(250)
            / 500
    }
    /// Optional line advance anchored at the first source byte of a line.
    pub fn advance_at(&self, byte: usize) -> Option<u8> {
        self.advances.get(byte).copied().filter(|n| *n != 0)
    }
    /// One entry per UTF-8 byte, constant within each scalar.
    pub fn ink(&self) -> &[Ink] {
        &self.ink
    }
    /// Authored role, unaffected by restyling.
    pub fn role(&self) -> Role {
        self.role
    }

    /// Test continuity across versions of this draft without allocating a project identity.
    /// Used by: selection and undo trials.
    pub fn same_paragraph(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.key, &other.key)
    }
    /// Authored text, excluding computed breaks.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Authored exceptions before inheritance.
    pub fn local(&self) -> Overrides {
        self.local
    }
    /// UTF-8 offsets and references in reading order.
    pub fn attachments(&self) -> &[(usize, Attachment)] {
        &self.attachments
    }
}

/// A checked change on one paragraph version.
/// Used by: draft editors.
#[derive(Debug)]
pub enum Edit<'a> {
    /// Set a semantic role without extracting text.
    Role(Role),
    /// Split before a byte boundary. The left paragraph retains its identity.
    Split(usize),
    /// Join the immediate successor only if both local styles agree.
    Join(&'a Paragraph),
    /// Replace the set of local exceptions.
    Format(Overrides),
    /// Attach at a UTF-8 boundary without changing text.
    Attach(usize, Attachment),
}

/// Reasons a trial cannot produce a replacement revision.
/// Used by: editing callers.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// A positional edit names no paragraph in this version.
    MissingParagraph,
    /// Replacement would silently drop an attached note or image.
    AttachedContent,
    /// The operation would merge distinct semantic roles.
    DifferentRoles,
    /// Refused by Document.
    Document(Refusal),
    /// The given paragraph version is absent or has changed.
    Stale,
    /// Byte position outside the text or inside a scalar.
    Boundary,
    /// The supplied pair is out of reading order or separated.
    NotAdjacent,
    /// A join would discard an authored formatting choice.
    DifferentFormats,
    /// Two boundary attachments would reverse reading order after a split.
    ConflictingAttachments,
}

fn plain(text: &str) -> Result<(), Error> {
    if text
        .chars()
        .any(|c| matches!(c, '\u{fffc}' | '\u{2028}' | '\u{2029}') || (c.is_control() && c != '\t'))
    {
        return Err(Error::Document(Refusal::CharacterNotAllowed(None)));
    }
    Ok(())
}

/// Revision-bound trial. Retain the original to cancel or reverse an edit.
/// Used by: composition and preview. No Record encoding is defined.
#[derive(Clone, Debug)]
pub struct Draft<'a> {
    base: &'a Document,
    owner: Identity,
    next_fragment: u64,
    paragraphs: Vec<Arc<Paragraph>>,
    sizes: BTreeMap<NonZeroU8, Length>,
}

impl<'a> Draft<'a> {
    /// Check the docket and initial text. Empty paragraphs are significant.
    /// # Errors
    /// Refuses missing or non-docket owners and non-paragraph characters.
    pub fn new(base: &'a Document, owner: Identity, text: &str) -> Result<Self, Error> {
        match base.row(owner) {
            None => return Err(Error::Document(Refusal::NoSuchThing(owner))),
            Some(row) if !matches!(row.own, Own::Docket(_)) => {
                return Err(Error::Document(Refusal::WrongKind(owner)));
            }
            Some(_) => {}
        }
        plain(text)?;
        Ok(Self {
            base,
            owner,
            next_fragment: 2,
            sizes: BTreeMap::new(),
            paragraphs: vec![Arc::new(Paragraph {
                key: Arc::new(()),
                serial: 1,
                origins: (0..text.len()).map(|i| (1, i)).collect(),
                role: Role::Body,
                text: text.into(),
                ink: vec![Ink::default(); text.len()],
                heights: vec![100; text.len()],
                advances: vec![0; text.len()],
                local: Overrides::default(),
                attachments: vec![],
            })],
        })
    }
    /// Docket in the borrowed document.
    pub fn owner(&self) -> Identity {
        self.owner
    }
    /// Same source, story and style definitions for incremental composition.
    pub fn same_styles(&self, other: &Self) -> bool {
        std::ptr::eq(self.base, other.base)
            && self.owner == other.owner
            && self.sizes == other.sizes
    }
    /// Paragraphs in authored order, independent of allocation order.
    pub fn paragraphs(&self) -> &[Arc<Paragraph>] {
        &self.paragraphs
    }

    /// Apply to the exact selected version. Unchanged paragraphs remain shared.
    /// # Errors
    /// Rejects stale targets, invalid boundaries, missing assets and lossy joins.
    pub fn edit(&self, target: &Paragraph, edit: Edit<'_>) -> Result<Self, Error> {
        let i = self.position(target)?;
        let mut next = self.clone();
        next.edit_at(i, edit)?;
        Ok(next)
    }

    // Only the private draft changes. An error discards the entire preview.
    fn edit_at(&mut self, i: usize, edit: Edit<'_>) -> Result<(), Error> {
        let target = self
            .paragraphs
            .get(i)
            .ok_or(Error::MissingParagraph)?
            .as_ref();
        if matches!(edit, Edit::Format(local) if local == target.local)
            || matches!(edit,Edit::Role(role) if role == target.role)
        {
            return Ok(());
        }
        let mut left = target.clone();
        match edit {
            Edit::Role(role) => left.role = role,
            Edit::Split(at) => {
                let mut right = split(&mut left, at)?;
                right.serial = self.next_fragment;
                self.next_fragment = self.next_fragment.checked_add(1).ok_or(Error::Boundary)?;
                self.paragraphs
                    .insert(i.checked_add(1).ok_or(Error::Boundary)?, Arc::new(right));
            }
            Edit::Join(right) => {
                let j = self.position(right)?;
                adjacent(i, j)?;
                join(&mut left, right)?;
                self.paragraphs.remove(j);
            }
            Edit::Format(local) => {
                check_local(self.base, local)?;
                left.local = local;
            }
            Edit::Attach(at, item) => attach(self.base, &mut left, at, item)?,
        }
        *self.paragraphs.get_mut(i).ok_or(Error::Stale)? = Arc::new(left);
        Ok(())
    }

    fn position(&self, target: &Paragraph) -> Result<usize, Error> {
        self.paragraphs
            .iter()
            .position(|p| std::ptr::eq(p.as_ref(), target))
            .ok_or(Error::Stale)
    }
}

fn check_local(base: &Document, local: Overrides) -> Result<(), Error> {
    let Some(Own::Style(style)) = base.row(Identity::BASE_STYLE).map(|row| &row.own) else {
        return Err(Error::Document(Refusal::WrongKind(Identity::BASE_STYLE)));
    };
    local.resolve(style).map_err(Error::Document)?;
    Ok(())
}

fn attachment_cut(p: &Paragraph, at: usize) -> usize {
    p.attachments.partition_point(|(offset, item)| {
        *offset < at || (*offset == at && matches!(item, Attachment::Note(_)))
    })
}

fn split(left: &mut Paragraph, at: usize) -> Result<Paragraph, Error> {
    let (a, b) = left.text.split_at_checked(at).ok_or(Error::Boundary)?;
    let cut = attachment_cut(left, at);
    let mut attachments = left.attachments.split_off(cut);
    for (offset, _) in &mut attachments {
        *offset = offset.checked_sub(at).ok_or(Error::Boundary)?;
    }
    let right = Paragraph {
        key: Arc::new(()),
        role: left.role,
        text: b.into(),
        serial: 0,
        origins: left.origins.split_off(at),
        ink: left.ink.split_off(at),
        heights: left.heights.split_off(at),
        advances: left.advances.split_off(at),
        local: left.local,
        attachments,
    };
    left.text = a.into();
    Ok(right)
}

fn adjacent(i: usize, j: usize) -> Result<(), Error> {
    if i.checked_add(1) != Some(j) {
        return Err(Error::NotAdjacent);
    }
    Ok(())
}

fn join(left: &mut Paragraph, right: &Paragraph) -> Result<(), Error> {
    if left.role != right.role {
        return Err(Error::DifferentRoles);
    }
    if left.local != right.local {
        return Err(Error::DifferentFormats);
    }
    if matches!(left.attachments.last(), Some((at, Attachment::Image(_))) if *at == left.text.len())
        && matches!(right.attachments.first(), Some((0, Attachment::Note(_))))
    {
        return Err(Error::ConflictingAttachments);
    }
    for (offset, item) in &right.attachments {
        left.attachments.push((
            left.text
                .len()
                .checked_add(*offset)
                .ok_or(Error::Boundary)?,
            item.clone(),
        ));
    }
    left.heights.extend_from_slice(&right.heights);
    left.advances.extend_from_slice(&right.advances);
    left.origins.extend_from_slice(&right.origins);
    left.ink.extend_from_slice(&right.ink);
    left.text = format!("{}{}", left.text, right.text).into();

    Ok(())
}

fn attach(base: &Document, left: &mut Paragraph, at: usize, item: Attachment) -> Result<(), Error> {
    if !left.text.is_char_boundary(at) {
        return Err(Error::Boundary);
    }
    match &item {
        Attachment::Note(text) => plain(text)?,
        Attachment::Image(id) => match base.row(*id) {
            None => return Err(Error::Document(Refusal::NoSuchThing(*id))),
            Some(row) if !matches!(row.own, Own::Asset { .. }) => {
                return Err(Error::Document(Refusal::WrongKind(*id)));
            }
            Some(_) => {}
        },
    }
    let place = left.attachments.partition_point(|(offset, existing)| {
        *offset < at
            || (*offset == at
                && (matches!(existing, Attachment::Note(_))
                    || matches!(item, Attachment::Image(_))))
    });

    left.attachments.insert(place, (at, item));
    Ok(())
}
