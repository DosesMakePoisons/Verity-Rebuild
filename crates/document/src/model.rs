//! Saved facts and ordered membership of the foundation kinds.
//!
//! Used by: Document commands, snapshots and replay.

use crate::Identity;
use verity_numbers::length::Length;

/// How the first page sits in its docket.
/// Used by: `DocketPagination::facing`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    /// Pages appear singly.
    /// Used by: `DocketPagination::facing`.
    Single,
    /// Facing pages begin on the right.
    /// Used by: `DocketPagination::facing`.
    FirstRight,
    /// Facing pages begin on the left.
    /// Used by: `DocketPagination::facing`.
    FirstLeft,
}

/// The base style's slant.
/// Used by: `Formats::slant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slant {
    /// Upright letters.
    /// Used by: `Formats::slant`.
    Upright,
    /// Slanted letters.
    /// Used by: `Formats::slant`.
    Slanted,
}

/// The base style's paragraph alignment.
/// Used by: `Formats::alignment`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
    /// Align the start edge.
    /// Used by: `Formats::alignment`.
    Start,
    /// Align the end edge.
    /// Used by: `Formats::alignment`.
    End,
    /// Centre each line.
    /// Used by: `Formats::alignment`.
    Centre,
    /// Justify the line.
    /// Used by: `Formats::alignment`.
    Justified,
}

/// All thirteen Fmt 1 values supplied at project creation.
/// Used by: `BaseStyle::formats`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formats {
    /// Font family name.
    /// Used by: base style creation and the Record snapshot interface.
    pub family: String,
    /// Positive type size.
    /// Used by: base style creation and the Record snapshot interface.
    pub size: Length,
    /// Weight from 1 to 1000.
    /// Used by: base style creation and the Record snapshot interface.
    pub weight: u16,
    /// Letter slant.
    /// Used by: base style creation and the Record snapshot interface.
    pub slant: Slant,
    /// Language tag.
    /// Used by: base style creation and the Record snapshot interface.
    pub language: String,
    /// Paragraph alignment.
    /// Used by: base style creation and the Record snapshot interface.
    pub alignment: Alignment,
    /// Positive distance between lines.
    /// Used by: base style creation and the Record snapshot interface.
    pub leading: Length,
    /// Nonnegative start indent.
    /// Used by: base style creation and the Record snapshot interface.
    pub start_indent: Length,
    /// Nonnegative end indent.
    /// Used by: base style creation and the Record snapshot interface.
    pub end_indent: Length,
    /// Signed first-line indent.
    /// Used by: base style creation and the Record snapshot interface.
    pub first_indent: Length,
    /// Nonnegative space before.
    /// Used by: base style creation and the Record snapshot interface.
    pub space_before: Length,
    /// Nonnegative space after.
    /// Used by: base style creation and the Record snapshot interface.
    pub space_after: Length,
    /// Whether words can be hyphenated.
    /// Used by: base style creation and the Record snapshot interface.
    pub hyphenation: bool,
}

/// The project's own facts.
/// Used by: `ProjectStart::project`, `Own::Project`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectFacts {
    /// The project's title.
    /// Used by: project creation, project fact changes and Record.
    pub title: String,
    /// Author's name as given.
    /// Used by: project creation, project fact changes and Record.
    pub author: String,
    /// Project language tag.
    /// Used by: project creation, project fact changes and Record.
    pub language: String,
}

/// Docket facts independent of its ordered page run.
/// Used by: `ProjectStart::docket`, `Change::AddDocket`, `Own::Docket`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocketFacts {
    /// Unique name in this project.
    /// Used by: docket creation and the Record snapshot interface.
    pub name: String,
    /// Author's numbering, placement and continuation policy.
    /// Used by: Studio controls, Docket Code and Record.
    pub pagination: crate::DocketPagination,
}

/// The base style supplied by the caller.
/// Used by: `ProjectStart::style`, `Own::Style`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaseStyle {
    /// Style name.
    /// Used by: `Document::new` and base-style validation.
    pub name: String,
    /// All thirteen initial formats.
    /// Used by: `Document::new` and base-style validation.
    pub formats: Formats,
}

/// Inputs for creation of the project and its two reserved things.
/// Used by: `Document::new`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectStart {
    /// Project facts.
    /// Used by: `Document::new`.
    pub project: ProjectFacts,
    /// First peer docket.
    /// Used by: `Document::new`.
    pub docket: DocketFacts,
    /// Base style.
    /// Used by: `Document::new`.
    pub style: BaseStyle,
}

/// The two exact lengths of an empty page.
/// Used by: `Change::AddPage`, `PageFacts::size`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize {
    /// Positive width.
    /// Used by: page creation and dimension validation.
    pub width: Length,
    /// Positive height.
    /// Used by: page creation and dimension validation.
    pub height: Length,
}

/// Authority over automatic page removal, independent of docket membership.
/// Used by: page edits, structural validation and Record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageRole {
    /// Protected page with no live generator dependency.
    Authored,
    /// Generated space managed by a single story.
    Continuation {
        /// Story allowed to release the page.
        owner: Identity,
    },
    /// Protected space, optionally available to one generator.
    Reserved {
        /// Optional author description.
        purpose: Option<String>,
        /// No assignment means automatic placement is forbidden.
        allowed_owner: Option<Identity>,
    },
}

impl PageRole {
    /// Only generated pages acquire a new role on a direct author edit.
    pub(crate) fn promotion(&self) -> Option<Self> {
        matches!(self, Self::Continuation { .. }).then_some(Self::Authored)
    }

    /// The live story link, including any exclusive reservation assignment.
    /// Used by: role changes and structural validation.
    pub(crate) fn generator(&self) -> Option<Identity> {
        match self {
            Self::Authored => None,
            Self::Continuation { owner } => Some(*owner),
            Self::Reserved { allowed_owner, .. } => *allowed_owner,
        }
    }
}

/// Page geometry and the optional working definition used to publish the page.
/// Used by: `Own::Page`, `Document::page_format`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageFacts {
    /// Page protection and generator assignment.
    /// Used by: Document role changes and Record.
    pub role: PageRole,
    /// Physical size owned by the page.
    /// Used by: page creation and page-format queries.
    pub size: PageSize,
    /// Working format shared with any other linked pages.
    /// Used by: page creation and page-format queries.
    pub working: Option<Identity>,
}

/// Editable page design in this foundation slice.
/// Used by: format author changes, `Document::page_definition`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageFormat {
    /// Exact, nonnegative border width in grid units.
    /// Used by: format commands and border-width validation.
    pub border_width: Length,
}

/// Foundation own values. The Record adapter supplies the fixed empty slots for these forms.
/// Used by: `Row::own`, `LiveRow::own`, `Write::Own`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Own {
    /// An ordered text thread.
    Story(crate::publication::Story),
    /// Text and exact character coverage.
    Paragraph(crate::publication::Paragraph),
    /// A positioned text occurrence.
    Frame(crate::publication::Frame),
    /// Project facts, with the docket order in list 1.
    /// Used by: `Document::new`, project fact changes.
    Project(ProjectFacts),
    /// Docket facts, with its page run in list 1.
    /// Used by: `Document::new`, docket changes.
    Docket(DocketFacts),
    /// Complete base style, without a basis.
    /// Used by: `Document::new`, whole-state validation.
    Style(BaseStyle),
    /// Empty ordinary page with its exact dimensions.
    /// Used by: page changes, `Document::page_definition`.
    Page(PageFacts),
    /// Fingerprint of the original bytes and their label.
    /// Used by: asset registration, whole-state validation.
    Asset {
        /// SHA-256 verified by Record.
        /// Used by: asset registration and duplicate-fingerprint validation.
        fingerprint: [u8; 32],
        /// Optional display label (empty when absent).
        /// Used by: asset label validation and the Record snapshot interface.
        label: String,
    },
    /// An immutable source binding with independently editable visibility.
    /// Used by: format import, `HideOriginal`.
    Original {
        /// Asset retaining the exact import.
        /// Used by: format import and binding validation.
        asset: Identity,
        /// Hidden from the author's reference view.
        /// Used by: `Change::HideOriginal` and the Record snapshot interface.
        hidden: bool,
    },
    /// Authored definition applied to linked pages.
    /// Used by: format creation, page links and variation.
    Format {
        /// Optional imported reference. Record checks an imported association at the group boundary.
        /// Used by: format variation, link validation and Record recovery.
        original: Option<Identity>,
        /// Published properties.
        /// Used by: `Change::SetFormat`, `Document::page_definition`.
        definition: PageFormat,
    },
}

/// One typed snapshot row, before ownership and references are validated.
/// Used by: `Snapshot::rows`, `Write::Made`, `Write::Removed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Stable identity, independent of place.
    /// Used by: `Document::open` and whole-row replay.
    pub id: Identity,
    /// The row's kind and own fields.
    /// Used by: `Document::open` and whole-row replay.
    pub own: Own,
    /// Project docket order or docket page run. Every other kind requires an empty order.
    /// Used by: `Document::open` and whole-row replay.
    pub order: Vec<Identity>,
}

/// Document's part of a Record snapshot. Preserve duplicate rows until validation.
/// Used by: `Document::snapshot`, `Document::open`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    /// The greatest spent identity, including deleted things.
    /// Used by: `Document::open`, `Document::snapshot`.
    pub counter: u64,
    /// Rows in identity order on output.
    /// Used by: `Document::open`, `Document::snapshot`.
    pub rows: Vec<Row>,
}
