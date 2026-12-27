//! What a publication's format supplies when the program makes something new: the frames
//! of a new page, the paper of a new publication, where pictures land and how far Tab
//! indents. An added page takes its paper from the pages already there. The Publication
//! carries one, and code working on it asks that one. A new or opened publication, and an
//! editor built only to measure or replay, start from `BUILT_IN`. Nothing here is saved, and
//! changing it leaves finished pages alone. The sizes and limits every saved file must pass
//! are in `paper`.
use verity_door::story::Composition;

/// A text frame that a page starts with: its place, first text and type size.
#[derive(Debug)]
pub(crate) struct StartingFrame {
    pub(crate) rect: [i64; 4],
    pub(crate) text: &'static str,
    pub(crate) size: i64,
}

/// The page added when contents run past their frames.
#[derive(Debug)]
pub(crate) struct ContentsPage {
    pub(crate) name: &'static str,
    pub(crate) paper: u32,
    pub(crate) heading: StartingFrame,
    pub(crate) body: StartingFrame,
}

/// How the indent step command moves a paragraph's first line.
#[derive(Clone, Copy, Debug)]
pub(crate) struct IndentSteps {
    pub(crate) step: i64,
    /// The furthest a forward step may reach. Typed indents have a separate limit.
    pub(crate) limit: i64,
    /// Where a reverse step from the limit lands.
    pub(crate) back_from_limit: i64,
}

/// One format's choices. Used by Publication.
#[derive(Debug)]
pub(crate) struct PublicationFormat {
    /// Paper colour of every page in a new publication, and of an added page when there is no
    /// page to take it from.
    pub(crate) fresh_paper: u32,
    /// The body frame of an empty page.
    pub(crate) body: StartingFrame,
    /// How the lines are broken in the body frame of an empty page.
    pub(crate) composition: Composition,
    /// The page number frame of an added blank page that shows one, and of a contents
    /// continuation page.
    pub(crate) folio: StartingFrame,
    pub(crate) contents: ContentsPage,
    /// Where a picture lands when it is imported without replacing a selected object, or
    /// reused from the Assets panel without a Docket.
    pub(crate) picture: [i64; 4],
    /// Where a CAD detail lands, as (left, top).
    pub(crate) detail_origin: (i64, i64),
    /// What Tab and Shift+Tab do to a paragraph. Each text editor is given a copy.
    pub(crate) indent: IndentSteps,
}

impl PublicationFormat {
    /// The only format so far. Every publication uses it.
    pub(crate) const BUILT_IN: Self = Self {
        fresh_paper: 0xffffff,
        body: StartingFrame {
            rect: [44, 52, 552, 700],
            text: "",
            size: 18,
        },
        composition: Composition::KnuthPlass,
        folio: StartingFrame {
            rect: [515, 784, 80, 40],
            text: "00",
            size: 14,
        },
        contents: ContentsPage {
            name: "Contents continued",
            paper: 0xfff8e9,
            heading: StartingFrame {
                rect: [44, 28, 552, 58],
                text: "Contents   /   continued",
                size: 24,
            },
            body: StartingFrame {
                rect: [44, 100, 552, 676],
                text: " ",
                size: 16,
            },
        },
        picture: [110, 260, 420, 320],
        detail_origin: (80, 240),
        indent: IndentSteps {
            step: 48,
            limit: 120,
            back_from_limit: 96,
        },
    };
}
