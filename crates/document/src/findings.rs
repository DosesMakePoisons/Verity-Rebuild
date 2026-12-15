//! Published names and sentences for violations in stored rows.
//!
//! Used by: whole-state validation, Record recovery and diagnostic displays.

use crate::Identity;

/// A broken state, ordered by the Document brief's diagnostic order.
/// Used by: `Finding::kind`, whole-state validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Broken {
    /// Two things have one identity.
    /// Used by: stored-state validation and Record recovery reporting.
    IdentityTwice,
    /// An identity or ceiling is invalid.
    /// Used by: stored-state validation and Record recovery reporting.
    IdentityOutOfRange,
    /// A thing is outside its owner's list.
    /// Used by: stored-state validation and Record recovery reporting.
    InNoList,
    /// A reference has no target.
    /// Used by: stored-state validation and Record recovery reporting.
    PointsToNothing,
    /// A reference has the wrong target kind.
    /// Used by: stored-state validation and Record recovery reporting.
    PointsToWrongKind,
    /// An identity occurs more than once in an ownership role.
    /// Used by: stored-state validation and Record recovery reporting.
    InTwoLists,
    /// Docket rows or style rows share one name within their kind, even at the same identity.
    /// Used by: stored-state validation and Record recovery reporting.
    NameTwice,
    /// A name or label has a forbidden character or end character.
    /// Used by: stored-state validation and Record recovery reporting.
    NameNotAllowed,
    /// Distinct assets share one fingerprint.
    /// Used by: stored-state validation and Record recovery reporting.
    BytesAlreadyHeld,
    /// Plain text contains a forbidden character.
    /// Used by: stored-state validation and Record recovery reporting.
    CharacterNotAllowed,
    /// A page size is not positive.
    /// Used by: stored-state validation and Record recovery reporting.
    SizeNotPositive,
    /// No living docket is in the project order.
    /// Used by: stored-state validation and Record recovery reporting.
    NoDocket,
    /// The project lacks its base style.
    /// Used by: stored-state validation and Record recovery reporting.
    NoBaseStyle,
    /// A non-base style has no basis.
    /// Used by: stored-state validation and Record recovery reporting.
    BasisNotAllowed,
    /// A value falls outside its range.
    /// Used by: stored-state validation and Record recovery reporting.
    OutOfRange,
    /// A row contains unsupported fields for its kind.
    /// Used by: stored-state validation and Record recovery reporting.
    DataNotOfType,
}

/// A broken relationship or stored fact, with the identities it concerns.
/// Separate repeated values can give equal findings when their holders coincide.
/// Used by: `Document::open`, `ReplayError::Broken`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// Part that checked the stored facts.
    /// Used by: Record recovery reporting and the Document cases.
    pub part: &'static str,
    /// Stable kind of finding.
    /// Used by: Record recovery reporting and the Document cases.
    pub kind: Broken,
    /// Things in the order named by the rule. Each repeated name lists all row occurrences
    /// within its kind. Each repeated fingerprint lists distinct asset identities. Both sort low first.
    /// Used by: Record recovery reporting and the Document cases.
    pub things: Vec<Identity>,
}

impl Broken {
    /// Fixed name of this broken state.
    /// Used by: diagnostic callers and the Document cases.
    pub const fn name(self) -> &'static str {
        match self {
            Self::IdentityTwice => "identity_twice",
            Self::IdentityOutOfRange => "identity_out_of_range",
            Self::InNoList => "in_no_list",
            Self::PointsToNothing => "points_to_nothing",
            Self::PointsToWrongKind => "points_to_wrong_kind",
            Self::InTwoLists => "in_two_lists",
            Self::NameTwice => "name_twice",
            Self::NameNotAllowed => "name_not_allowed",
            Self::BytesAlreadyHeld => "bytes_already_held",
            Self::CharacterNotAllowed => "character_not_allowed",
            Self::SizeNotPositive => "size_not_positive",
            Self::NoDocket => "no_docket",
            Self::NoBaseStyle => "no_base_style",
            Self::BasisNotAllowed => "basis_not_allowed",
            Self::OutOfRange => "out_of_range",
            Self::DataNotOfType => "data_not_of_type",
        }
    }

    /// The explanation accompanying this finding.
    /// Used by: diagnostic callers and the Document cases.
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::IdentityTwice => "Two things have one identity.",
            Self::IdentityOutOfRange => {
                "The project entry, an identity or the identity counter is outside its allowed form."
            }
            Self::InNoList => "A thing is missing from the list it belongs in.",
            Self::PointsToNothing => "Something names a thing that is not there.",
            Self::PointsToWrongKind => "Something names a thing of the wrong kind.",
            Self::InTwoLists => {
                "A thing has more than one holder, or belongs to the same exclusive list role twice."
            }
            Self::NameTwice => "More than one entry has this name.",
            Self::NameNotAllowed => {
                "A name cannot begin or end with a space, or hold a control character."
            }
            Self::BytesAlreadyHeld => "The project already holds that file.",
            Self::CharacterNotAllowed => "The text holds a character that is not allowed there.",
            Self::SizeNotPositive => {
                "A size must be above zero, and a corner radius cannot be below it."
            }
            Self::NoDocket => "The project has no docket.",
            Self::NoBaseStyle => "The project has no base style.",
            Self::BasisNotAllowed => {
                "A style is based on nothing, or the base style is based on something."
            }
            Self::OutOfRange => "A number is outside the limits for its place.",
            Self::DataNotOfType => "What a value holds is not of its type.",
        }
    }
}
