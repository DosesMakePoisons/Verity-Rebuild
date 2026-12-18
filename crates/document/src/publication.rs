//! Authored publication rows. All span boundaries are half-open UTF-8 byte offsets.
use crate::{Identity, LiveRow, Own};
use std::collections::{BTreeMap, BTreeSet};

/// The interpretation of the three channels, independent of the display device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RgbSpace {
    /// IEC sRGB.
    Srgb,
    /// Display P3.
    DisplayP3,
}

/// Process and tint channels use the entire unsigned 16-bit interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColorSpec {
    /// Device ink amounts in CMYK order.
    DeviceCmyk([u16; 4]),
    /// Tagged additive light values.
    Rgb(RgbSpace, [u16; 3]),
    /// CIELAB coordinates in hundredths.
    Lab(u16, i16, i16),
    /// A named spot ink.
    Spot {
        /// Ink identifier.
        swatch: String,
        /// Ink coverage.
        tint: u16,
        /// Retain underlying ink.
        overprint: bool,
    },
}
impl ColorSpec {
    /// Check colour-specific bounds before accepting a row.
    pub fn valid(&self) -> bool {
        match self {
            Self::Lab(l, a, b) => {
                *l <= 10000 && (-12800..=12700).contains(a) && (-12800..=12700).contains(b)
            }
            Self::Spot { swatch, .. } => {
                !swatch.trim().is_empty() && !swatch.chars().any(char::is_control)
            }
            Self::DeviceCmyk(_) | Self::Rgb(..) => true,
        }
    }
}
/// A contiguous character run, beginning at the previous end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatSpan {
    /// Exclusive end.
    pub end: usize,
    /// Family, size override and face flags.
    pub face: [u8; 3],
    /// Tracking in the editor's integer units.
    pub tracking: i8,
    /// Exact colour.
    pub color: ColorSpec,
}
/// The identity and source byte of an occurrence are independent of its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvenanceSpan {
    /// Exclusive current end.
    pub end: usize,
    /// Original source fragment.
    pub origin: u64,
    /// First byte in that fragment, stored as a nonnegative signed 64-bit count.
    pub offset: usize,
}
/// An ordered story. Paragraphs and frame occurrences each have one owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Story {
    /// Author-facing story key.
    pub key: String,
    /// Reading order.
    pub paragraphs: Vec<Identity>,
    /// Flow order.
    pub frames: Vec<Identity>,
}
/// A single styled paragraph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paragraph {
    /// Paragraph breaks and keep preferences.
    pub rules: crate::story::ParagraphRules,
    /// Authored characters.
    pub text: String,
    /// Composition, alignment, size, leading, three indents and two spaces.
    pub style: [i64; 9],
    /// Sparse vertical glyph scales at UTF-8 boundaries.
    pub heights: Vec<(usize, u8)>,
    /// Exact manual advances.
    pub advances: Vec<(usize, u8)>,
    /// Ordered character coverage.
    pub formats: Vec<FormatSpan>,
    /// Ordered fragment coverage.
    pub provenance: Vec<ProvenanceSpan>,
}
/// A text frame in page coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Authored occurrence key.
    pub key: String,
    /// Owner page.
    pub page: Identity,
    /// Left, top, width and height.
    pub rect: [i64; 4],
    /// Optional image key.
    pub anchor: Option<String>,
}
impl Frame {
    pub(crate) fn valid(&self) -> bool {
        let [x, y, w, h] = self.rect;
        !self.key.is_empty()
            && w > 0
            && h > 0
            && x.checked_add(w).is_some()
            && y.checked_add(h).is_some()
    }
}
impl Paragraph {
    /// Validate byte coverage, tracking positions and colour bounds.
    pub fn valid(&self) -> bool {
        valid_paragraph(self)
    }
}
// Sparse records omit inherited advances and normal glyph heights.
// Editing also accepts 0 and 100 respectively to clear an override.
pub(crate) fn valid_advance(text: &str, at: usize, n: u8) -> bool {
    at < text.len() && text.is_char_boundary(at) && (n == 0 || (8..=96).contains(&n))
}
pub(crate) fn valid_height(text: &str, at: usize, n: u8) -> bool {
    at < text.len() && text.is_char_boundary(at) && (25..=250).contains(&n)
}

fn valid_paragraph(p: &Paragraph) -> bool {
    let [composer, alignment, ..] = p.style;
    if !(0..=2).contains(&composer) || !(-1..=3).contains(&alignment) {
        return false;
    }
    let mut start = 0;
    for run in &p.formats {
        if run.end <= start || !p.text.is_char_boundary(run.end) || !run.color.valid() {
            return false;
        }
        start = run.end;
    }
    if start != p.text.len() {
        return false;
    }
    start = 0;
    for part in &p.provenance {
        if part.origin == 0
            || i64::try_from(part.offset).is_err()
            || part.end <= start
            || !p.text.is_char_boundary(part.end)
            || part
                .offset
                .checked_add(part.end.saturating_sub(start))
                .is_none()
        {
            return false;
        }
        start = part.end;
    }
    start == p.text.len()
        && p.advances
            .iter()
            .all(|&(at, n)| valid_advance(&p.text, at, n) && n != 0)
        && p.heights
            .iter()
            .all(|&(at, n)| valid_height(&p.text, at, n) && n != 100)
        && p.heights.is_sorted_by(|a, b| a.0 < b.0)
        && p.advances.is_sorted_by(|a, b| a.0 < b.0)
        && !p.text.chars().any(|c| c.is_control() && c != '\t')
}
pub(crate) fn invalid(rows: &[&LiveRow]) -> Vec<Identity> {
    let mut children = BTreeSet::new();
    let by_id = rows
        .iter()
        .map(|r| (r.id, &r.own))
        .collect::<BTreeMap<_, _>>();
    let mut invalid = Vec::new();
    for r in rows {
        let Own::Story(story) = &r.own else { continue };
        if story.key.is_empty()
            || story.paragraphs.is_empty()
            || story.frames.is_empty()
            || !story
                .paragraphs
                .iter()
                .all(|id| matches!(by_id.get(id), Some(Own::Paragraph(_))) && children.insert(*id))
            || !story
                .frames
                .iter()
                .all(|id| matches!(by_id.get(id), Some(Own::Frame(_))) && children.insert(*id))
        {
            invalid.push(r.id);
        }
    }
    for r in rows {
        let valid = match &r.own {
            Own::Paragraph(p) => children.contains(&r.id) && p.valid(),
            Own::Frame(f) => {
                children.contains(&r.id)
                    && f.valid()
                    && matches!(by_id.get(&f.page), Some(Own::Page(_)))
            }
            Own::Story(_)
            | Own::Project(_)
            | Own::Docket(_)
            | Own::Style(_)
            | Own::Page(_)
            | Own::Asset { .. }
            | Own::Original { .. }
            | Own::Format { .. } => true,
        };
        if !valid {
            invalid.push(r.id);
        }
    }
    invalid
}

impl crate::Document {
    /// Frame occurrences and their page IDs in story order within one docket.
    /// Consecutive frames on the same page retain their separate identities.
    ///
    /// # Errors
    /// Rejects invalid owners, reversed hosts and pages assigned to another story.
    pub fn story_hosts(
        &self,
        owner: Identity,
        docket: Identity,
    ) -> Result<Vec<(Identity, Identity)>, crate::Refusal> {
        use crate::Refusal;
        let frames = self.generator_frames(owner)?;
        let row = self.row(docket).ok_or(Refusal::NoSuchThing(docket))?;
        if !matches!(row.own, Own::Docket(_)) {
            return Err(Refusal::WrongKind(docket));
        }
        let order: BTreeMap<_, _> = row.order().enumerate().map(|(i, p)| (p, i)).collect();
        ordered_hosts(self, owner, frames, &order)
    }
}
fn ordered_hosts(
    doc: &crate::Document,
    owner: Identity,
    frames: &[Identity],
    order: &BTreeMap<Identity, usize>,
) -> Result<Vec<(Identity, Identity)>, crate::Refusal> {
    use crate::{PageRole, Refusal};
    let mut previous = None;
    let mut hosts = Vec::new();
    for &id in frames {
        let Some(Own::Frame(frame)) = doc.row(id).map(|r| &r.own) else {
            return Err(Refusal::WrongKind(id));
        };
        let page = frame.page;
        let Some(&position) = order.get(&page) else {
            continue;
        };
        if previous.is_some_and(|last| position < last) {
            return Err(Refusal::PlaceOutOfRange(page));
        }
        let role = &doc.page_facts(page)?.role;
        if *role != PageRole::Authored && role.generator() != Some(owner) {
            return Err(Refusal::PageProtected(page));
        }
        previous = Some(position);
        hosts.push((id, page));
    }
    Ok(hosts)
}
