//! Allocated in-memory Document field forms used by the writer and the checked projection.
//! Used by: `document_fields`, `open_document` and `wire::encode`.
use verity_document::Finding;

/// Field tree with the spent ceiling kept independently of the rows.
/// Used by: `document_fields`, `open_document`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentFields {
    /// Greatest spent identity, including any deleted things.
    /// Used by: `FirstRecords::file`, `open_document`.
    pub counter: u64,
    /// Raw occurrences in input order, or identity order on export.
    /// Used by: `FirstRecords::file`, `open_document`.
    pub rows: Vec<FieldValue>,
}
/// Tagged values with the exact types used by saved Document fields.
/// Used by: `wire::encode`, `wire::item`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldValue {
    /// Explicitly absent optional value.
    /// Used by: `wire::encode`, `wire::item`.
    Nothing,
    /// Signed whole number.
    /// Used by: `wire::encode`, `wire::item`.
    Whole(i64),
    /// Exact Unicode scalar sequence.
    /// Used by: `wire::encode`, `wire::item`.
    Text(String),
    /// Original uninterpreted bytes.
    /// Used by: `wire::encode`, `wire::item`.
    Bytes(Vec<u8>),
    /// Counted items in author order.
    /// Used by: `wire::encode`, `wire::item`.
    List(Vec<Self>),
    /// Counted fields in schema order.
    /// Used by: `wire::encode`, `wire::item`.
    Group(Vec<Self>),
}
/// Area of the row containing an unsupported populated slot.
/// Used by: `InputRow::fixed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldGroup {
    /// Own fields of the thing.
    /// Used by: `InputRow::fixed`.
    Own,
    /// Ordered list slots of the thing.
    /// Used by: `InputRow::fixed`.
    Lists,
}
/// Refusal to project raw fields into a checked Document.
/// Used by: `open_document`, `snapshot::issue`.
#[derive(Debug)]
pub enum RecordError {
    /// The row cannot be represented by its typed transport shape.
    /// Used by: `InputRow::malformed`, `snapshot::issue`.
    MalformedField {
        /// Zero-based occurrence in the raw input.
        /// Used by: `foundation::expect_malformed`.
        row: usize,
    },
    /// A well-typed slot belongs to a later foundation feature.
    /// Used by: `InputRow::fixed`, `snapshot::issue`.
    FieldNotSupported {
        /// Zero-based occurrence in the raw input.
        /// Used by: `InputRow::fixed`, `snapshot::issue`.
        row: usize,
        /// Allocated kind of thing.
        /// Used by: `InputRow::fixed`, `snapshot::issue`.
        kind: u8,
        /// Area containing the slot.
        /// Used by: `InputRow::fixed`, `snapshot::issue`.
        group: FieldGroup,
        /// One-based field number within that area.
        /// Used by: `InputRow::fixed`, `snapshot::issue`.
        slot: usize,
    },
    /// Ordered findings returned by Document's whole-state check.
    /// Used by: `open_document`, `snapshot::issue`.
    BrokenDocument(Vec<Finding>),
    /// Record reached an inconsistent internal state.
    /// Used by: `snapshot::issue`.
    WorkingFault,
}
impl FieldValue {
    pub(crate) fn whole(&self) -> Option<i64> {
        if let Self::Whole(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub(crate) fn text(&self) -> Option<&str> {
        if let Self::Text(v) = self {
            Some(v)
        } else {
            None
        }
    }
    pub(crate) fn bytes(&self) -> Option<&[u8]> {
        if let Self::Bytes(v) = self {
            Some(v)
        } else {
            None
        }
    }
    pub(crate) fn list(&self) -> Option<&[Self]> {
        if let Self::List(v) = self {
            Some(v)
        } else {
            None
        }
    }
    pub(crate) fn group(&self) -> Option<&[Self]> {
        if let Self::Group(v) = self {
            Some(v)
        } else {
            None
        }
    }
    #[allow(
        clippy::option_option,
        reason = "A checked optional field distinguishes Nothing from a malformed item."
    )]
    pub(crate) fn optional_whole(&self) -> Option<Option<i64>> {
        if *self == Self::Nothing {
            Some(None)
        } else {
            self.whole().map(Some)
        }
    }
}
