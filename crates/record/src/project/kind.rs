//! The saved kind and field counts of each Document thing (Sea 3).
//! Used by row projection, export and replay.
use verity_document::Own;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThingKind {
    Project,
    Docket,
    Style,
    Page,
    Asset,
    Original,
    Format,
}

impl ThingKind {
    pub(super) const ALL: [Self; 7] = [
        Self::Project,
        Self::Docket,
        Self::Style,
        Self::Page,
        Self::Asset,
        Self::Original,
        Self::Format,
    ];

    /// Export, replay and projection use the same saved kind number (Sea 3).
    pub(crate) fn saved_number(self) -> u8 {
        match self {
            Self::Project => 1,
            Self::Docket => 2,
            Self::Style => 3,
            Self::Page => 4,
            Self::Asset => 5,
            Self::Original => 6,
            Self::Format => 7,
        }
    }

    /// Projection checks the full group of own values, including unused fields.
    pub(super) fn own_count(self) -> usize {
        match self {
            Self::Project => 4,
            Self::Docket | Self::Style => 6,
            Self::Page => 8,
            Self::Asset | Self::Original | Self::Format => 5,
        }
    }

    /// Projection requires every list of this kind, even an empty one (Sea 3).
    pub(super) fn list_count(self) -> usize {
        match self {
            Self::Project | Self::Page => 1,
            Self::Docket => 2,
            Self::Style | Self::Asset | Self::Original | Self::Format => 0,
        }
    }

    /// Row projection and replay reject numbers outside the saved table.
    pub(crate) fn parse(number: i64) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|kind| i64::from(kind.saved_number()) == number)
    }

    /// Export and replay take the kind from the Document's own values.
    pub(crate) fn of(own: &Own) -> Self {
        match own {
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
