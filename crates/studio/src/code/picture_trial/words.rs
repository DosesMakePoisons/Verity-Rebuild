//! The inspector and the trial reader share canonical names. Search words are hints only.
//! Used by: picture edits, diagnostics and author comparisons.
use verity_document::Identity;
use verity_numbers::length::Length;

/// Properties available on a selected picture in this trial. Used by: field locks and hints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    /// Horizontal position or gap.
    Left,
    /// Vertical position.
    Top,
    /// Inset from the right trim.
    Right,
    /// Inset from the bottom trim.
    Bottom,
    /// A column on the page.
    Horizontal,
    /// A row on the page.
    Vertical,
    /// Visible width.
    Width,
    /// Visible height.
    Height,
    /// Authored picture color.
    Color,
    /// Interior of the picture frame.
    Fill,
    /// Shape outline.
    Type,
    /// Distance from the center to a circle's edge.
    Radius,
    /// Rounded corners on a rectangle or square.
    Corner,
    /// Outline color.
    Stroke,
    /// Outline thickness.
    StrokeWidth,
    /// Authored picture rotation.
    Rotate,
    /// How a size change affects the picture.
    Resize,
}

/// A picture field in the trial vocabulary. Used by: completion, errors and the reader.
#[derive(Debug)]
pub struct Term {
    /// The field a control edits.
    pub field: Field,
    /// Only this spelling enters the Docket.
    pub name: &'static str,
    /// Accessible control name.
    pub label: &'static str,
    /// Extra words for finding the control.
    pub search: &'static [&'static str],
    /// Accepted values and their effects.
    pub help: &'static str,
    /// A complete property to try.
    pub example: &'static str,
}

/// Picture properties only. Offsets start at zero and sizes start at the supplied picture size.
/// Used by: the reader and inspector comparisons.
pub const FIELDS: &[Term] = &[
    Term {
        field: Field::Left,
        name: "x",
        label: "X Placement",
        search: &["keep gap", "follow", "across"],
        help: "Enter a left position, a gap or a page column. Add & width to fill that column.",
        example: "x: 5mm right of @a locked",
    },
    Term {
        field: Field::Top,
        name: "y",
        label: "Y Placement",
        search: &["top edge", "down"],
        help: "Enter a top position or a page row. Add & height to fill that row.",
        example: "y: 20mm",
    },
    Term {
        field: Field::Right,
        name: "right",
        label: "Right inset",
        search: &["right edge"],
        help: "Keep this distance between the picture and the right page edge.",
        example: "right: 10mm",
    },
    Term {
        field: Field::Bottom,
        name: "bottom",
        label: "Bottom inset",
        search: &["bottom edge"],
        help: "Keep this distance between the picture and the bottom page edge.",
        example: "bottom: 15mm",
    },
    Term {
        field: Field::Horizontal,
        name: "horizontal",
        label: "Page column",
        search: &["column", "across", "third"],
        help: "Choose the left, middle or right third of the page trim. Center by default.",
        example: "horizontal: right third of page",
    },
    Term {
        field: Field::Vertical,
        name: "vertical",
        label: "Page row",
        search: &["row", "down", "third"],
        help: "Choose the top, middle or bottom third of the page trim. Center by default.",
        example: "vertical: bottom third of page",
    },
    Term {
        field: Field::Width,
        name: "width",
        label: "Picture width",
        search: &["wide"],
        help: "Enter a positive length in mm, cm, in or pt. Height normally follows.",
        example: "width: 60mm",
    },
    Term {
        field: Field::Height,
        name: "height",
        label: "Picture height",
        search: &["tall"],
        help: "Enter a positive length in mm, cm, in or pt. Width normally follows.",
        example: "height: 40mm",
    },
    Term {
        field: Field::Color,
        name: "color",
        label: "Picture color",
        search: &["colour"],
        help: "Choose a standard color, enter #RRGGBB or type @ for saved colors.",
        example: "color: #ADD8E6",
    },
    Term {
        field: Field::Fill,
        name: "fill",
        label: "Frame fill",
        search: &["interior"],
        help: "Choose blue, @blue for your swatch or none for no fill.",
        example: "fill: blue",
    },
    Term {
        field: Field::Stroke,
        name: "stroke",
        label: "Stroke",
        search: &["outline", "border"],
        help: "Choose a color, use @ for a swatch or enter none to hide the outline.",
        example: "stroke: black",
    },
    Term {
        field: Field::StrokeWidth,
        name: "stroke-width",
        label: "Stroke width",
        search: &["thickness", "weight"],
        help: "Enter a positive thickness. The width stays set when the stroke is off.",
        example: "stroke-width: 1pt",
    },
    Term {
        field: Field::Rotate,
        name: "rotate",
        label: "Rotation",
        search: &["rotation", "turn"],
        help: "Turn about the center in degrees. Positive angles turn clockwise. A live cut follows its shape.",
        example: "rotate: 15deg",
    },
    Term {
        field: Field::Resize,
        name: "resize",
        label: "Resize picture",
        search: &["keep proportions", "compress", "trim"],
        help: "Keep proportions by default, stretch, or crop the width from one or both sides.",
        example: "resize: crop both sides",
    },
];

/// What a size edit keeps fixed. Used by: resize controls and the trial reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resize {
    /// Keep the current visible proportions.
    Proportional,
    /// Change only the requested dimensions.
    Stretch,
    /// Keep the right edge.
    CropLeft,
    /// Keep the left edge.
    CropRight,
    /// Keep the center to the nearest grid step.
    CropBoth,
}

/// One horizontal instruction on the follower. Used by: Keep gap and Set gap once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap {
    /// Follow this placement's visible right edge.
    pub after: Identity,
    /// Clear space between the two pictures.
    pub distance: Length,
}

/// Which page dimension controls a position. Used by: row and column pickers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Axis {
    /// From left to right.
    Horizontal,
    /// From top to bottom.
    Vertical,
}

impl Field {
    pub(super) fn axis(self) -> Option<Axis> {
        match self {
            Self::Left | Self::Right | Self::Horizontal => Some(Axis::Horizontal),
            Self::Top | Self::Bottom | Self::Vertical => Some(Axis::Vertical),
            Self::Width
            | Self::Height
            | Self::Resize
            | Self::Color
            | Self::Fill
            | Self::Stroke
            | Self::StrokeWidth
            | Self::Type
            | Self::Radius
            | Self::Corner
            | Self::Rotate => None,
        }
    }
}

/// One of three equal areas of the page trim. Used by: placement and inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Third {
    /// Column or row 1 of 3.
    First,
    /// Column or row 2 of 3.
    Middle,
    /// Column or row 3 of 3.
    Last,
}

/// Which point on the visible box to align. Used by: the Docket reader and visual picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Left or top.
    Start,
    /// Midpoint to the nearest grid step.
    Center,
    /// Right or bottom.
    End,
}

/// Page trim endpoint on the selected axis. Used by: edge and corner alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// Left or top trim.
    Start,
    /// Right or bottom trim.
    End,
}

/// A position that follows the page trim. Used by: picture controls and previews.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageAnchor {
    /// Distance inward from the right or bottom edge.
    Inset(Length),
    /// Put a point on the picture at a page edge, even if it crosses the trim.
    Edge(Edge, Align),
    /// A persistent share of the page and alignment within it.
    Third(Third, Align),
}

impl PageAnchor {
    pub(super) fn field(self, axis: Axis) -> Field {
        match (axis, self) {
            (Axis::Horizontal, Self::Inset(_)) => Field::Right,
            (Axis::Vertical, Self::Inset(_)) => Field::Bottom,
            (Axis::Horizontal, Self::Third(..) | Self::Edge(..)) => Field::Horizontal,
            (Axis::Vertical, Self::Third(..) | Self::Edge(..)) => Field::Vertical,
        }
    }
}

/// One authored value. Used by: buttons, gestures and Docket fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Property {
    /// Distance from the page's left edge.
    Left(Length),
    /// Follow another picture at the chosen gap.
    RightOf(Gap),
    /// Distance from the top of the page.
    Top(Length),
    /// Follow a page edge or a particular row or column.
    Anchor(Axis, PageAnchor),
    /// Visible width.
    Width(Length),
    /// Visible height.
    Height(Length),
    /// Tagged sRGB input as red, green and blue bytes.
    Color([u8; 3]),
    /// A fixed sRGB frame fill.
    Fill([u8; 3]),
    /// Leave the interior unpainted.
    NoFill,
    /// Change a shape in place.
    Type(super::ShapeKind),
    /// Size a circle from its center to the edge.
    Radius(Length),
    /// Round the corners of a rectangular shape.
    Corner(Length),
    /// A fixed sRGB outline.
    Stroke([u8; 3]),
    /// Hide the outline.
    NoStroke,
    /// Set outline thickness.
    StrokeWidth(Length),
    /// A live reference to a palette entry.
    Swatch(super::Paint, Identity),
    /// A checked angle in nanodegrees.
    Rotate(verity_numbers::angle::Angle),
    /// The rule to use for this and subsequent size changes.
    Resize(Resize),
}

impl Property {
    pub(super) fn field(self) -> Field {
        match self {
            Self::Left(_) | Self::RightOf(_) => Field::Left,
            Self::Top(_) => Field::Top,
            Self::Anchor(axis, anchor) => anchor.field(axis),
            Self::Width(_) => Field::Width,
            Self::Height(_) => Field::Height,
            Self::Color(_) => Field::Color,
            Self::Fill(_) | Self::NoFill => Field::Fill,
            Self::Type(_) => Field::Type,
            Self::Radius(_) => Field::Radius,
            Self::Corner(_) => Field::Corner,
            Self::Stroke(_) | Self::NoStroke => Field::Stroke,
            Self::StrokeWidth(_) => Field::StrokeWidth,
            Self::Swatch(paint, _) => paint.field(),
            Self::Rotate(_) => Field::Rotate,
            Self::Resize(_) => Field::Resize,
        }
    }
}

/// How to handle the other dimension during a single size edit. Used by: Fill third.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sizing {
    /// Respect the current resize choice.
    FollowResize,
    /// Keep the other visible dimension at its opening size for this edit alone.
    KeepOther,
}

/// One request. Used by: the visual controls and the reader's shared preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    /// Copy the current appearance once from another picture.
    Match(super::Paint, Identity),
    /// Leave any existing lock in place.
    Set(Property),
    /// Protect the instruction after setting it.
    SetLocked(Property),
    /// Set width or height once, leaving the other dimension alone.
    SizeOnly(Axis, Length),
    /// Anchor in a third and set the corresponding size to its current span.
    FillThird(Axis, Third, Align, Sizing),
}

/// An explicit one-time action. Used by: selection commands, never read as properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Protect the current instruction.
    Lock(Field),
    /// Allow the instruction to change again.
    Unlock(Field),
    /// Replace an unlocked link with the current position.
    FreezeHere,
    /// Keep the current coordinate and release an unlocked page anchor on this axis.
    FreezePage(Axis),
    /// Measure once and keep only the resulting position.
    SetGapOnce(Gap),
}
