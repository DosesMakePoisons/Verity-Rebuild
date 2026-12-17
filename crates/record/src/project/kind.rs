//! The saved kind and field counts of each Document thing (Sea 3).
//! Used by: row projection, export and replay.
use super::Fixed;
use verity_document::Own;

/// Sea 3 separates Document's member order from list slots reserved for later use.
#[derive(Clone, Copy)]
pub(super) enum ListSlot {
    Order,
    Reserved(Fixed),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThingKind {
    Project,
    Docket,
    Style,
    Page,
    Asset,
    Original,
    Format,
    Story,
    Paragraph,
    Frame,
}

impl ThingKind {
    pub(super) const ALL: [Self; 10] = [
        Self::Project,
        Self::Docket,
        Self::Style,
        Self::Page,
        Self::Asset,
        Self::Original,
        Self::Format,
        Self::Story,
        Self::Paragraph,
        Self::Frame,
    ];

    /// Export, replay and projection use the same saved kind number (Sea 3).
    /// Used by: `export::row_fields`, `ThingKind::parse`.
    pub(crate) fn saved_number(self) -> u8 {
        match self {
            Self::Project => 1,
            Self::Docket => 2,
            Self::Style => 3,
            Self::Page => 4,
            Self::Asset => 5,
            Self::Original => 6,
            Self::Format => 7,
            Self::Story => 32,
            Self::Paragraph => 33,
            Self::Frame => 34,
        }
    }

    /// Projection checks the full group of own values, including unused fields.
    /// Used by: `InputRow::check_own`.
    pub(super) fn own_count(self) -> usize {
        match self {
            Self::Project | Self::Story | Self::Paragraph | Self::Frame => 4,
            Self::Docket | Self::Style => 6,
            Self::Page => 8,
            Self::Asset | Self::Original | Self::Format => 5,
        }
    }

    /// Sea 3 gives both the order and the shape of each saved list.
    /// Used by: `InputRow::order`, `ThingKind::list`.
    pub(super) fn lists(self) -> &'static [ListSlot] {
        use ListSlot::{Order, Reserved};
        match self {
            Self::Project => &[Order],
            Self::Docket => &[Order, Reserved(Fixed::Reading)],
            Self::Page => &[Reserved(Fixed::Identities)],
            Self::Story
            | Self::Paragraph
            | Self::Frame
            | Self::Style
            | Self::Asset
            | Self::Original
            | Self::Format => &[],
        }
    }

    /// Saved list numbers start at one. Reject out-of-range numbers before indexing.
    /// Used by: `ThingKind::has_list`, `saved_run`.
    pub(super) fn list(self, number: i64) -> Option<ListSlot> {
        let index = usize::try_from(number).ok()?.checked_sub(1)?;
        self.lists().get(index).copied()
    }

    /// Append and replay accept the same list names, including reserved slots.
    /// Used by: `append::is_valid_source`, `journal::is_known_source`.
    pub(crate) fn has_list(self, number: i64) -> bool {
        self.list(number).is_some()
    }

    /// Row projection and replay reject numbers outside the saved table.
    /// Used by: `project::row`.
    pub(crate) fn parse(number: i64) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|kind| i64::from(kind.saved_number()) == number)
    }

    /// Export and replay take the kind from the Document's own values.
    /// Used by: `export::row_fields`, `History::remember`.
    pub(crate) fn of(own: &Own) -> Self {
        match own {
            Own::Story(_) => Self::Story,
            Own::Paragraph(_) => Self::Paragraph,
            Own::Frame(_) => Self::Frame,
            Own::Project(_) => Self::Project,
            Own::Docket(_) => Self::Docket,
            Own::Style(_) => Self::Style,
            Own::Page(_) => Self::Page,
            Own::Asset { .. } => Self::Asset,
            Own::Original { .. } => Self::Original,
            Own::Format { .. } => Self::Format,
        }
    }
}
