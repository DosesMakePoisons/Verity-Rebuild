//! Document command refusals and their public names.
//!
//! Used by: Document, replay and callers.

use crate::Identity;

/// One refusal from the Document interface.
/// Used by: Document commands, identity reservation and `ReplayError::Refused`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// This project has too few identities left to make everything in this change.
    /// Used by: `IdentityCounter::reserve`.
    IdentitiesUsedUp,
    /// There is nothing with that identity in this document.
    /// Used by: author commands and page queries.
    NoSuchThing(Identity),
    /// That is not the kind of thing this change needs.
    /// Used by: author commands and page queries.
    WrongKind(Identity),
    /// That is outside a limit Verity sets.
    /// Used by: name, text, label and first-page-number validation.
    LimitPassed(&'static str),
    /// The text holds a character that is not allowed there.
    /// Used by: project plain-text validation.
    CharacterNotAllowed(Option<Identity>),
    /// A name starts or ends with whitespace, or contains a control character,
    /// a line separator (U+2028) or a paragraph separator (U+2029).
    /// Used by: docket, style, family and asset-label validation.
    NameNotAllowed(Option<Identity>),
    /// A size must be above zero, and a corner radius cannot be below it.
    /// Used by: page dimension validation.
    SizeNotPositive(Option<Identity>),
    /// That format cannot take that value.
    /// Used by: project language, base style and border-width validation.
    FormatOutOfRange(Option<Identity>),
    /// There is no such place in that order.
    /// Used by: docket and page insertion and movement.
    PlaceOutOfRange(Identity),
    /// Something else already has that name.
    /// Used by: docket insertion and renaming.
    NameTaken(Identity),
    /// An asset already holds these bytes.
    /// Used by: asset registration.
    BytesAlreadyHeld(Identity),
    /// The selected page does not use that format.
    /// Used by: `Change::VaryFormat`.
    FormatNotUsed(Identity),
    /// The project must keep at least one docket and its base style.
    /// Used by: `Change::DeleteDocket`.
    AlwaysKept(Identity),
    /// The docket still holds something, so it cannot be deleted.
    /// Used by: `Change::DeleteDocket`.
    DocketNotEmpty(Identity),
    /// A text frame still uses the page.
    PageOccupied(Identity),
    /// A reservation or active continuation must be released first.
    PageProtected(Identity),
    /// A write does not fit the working row or would rebind an imported reference.
    /// Used by: `Document::replay`.
    DoesNotFit(Identity),
    /// A fault in Document itself: a step that nothing can reach was reached.
    /// Used by: author commands detecting an internal inconsistency.
    WorkingFault,
}

impl Refusal {
    pub(crate) const fn priority(self) -> u8 {
        match self {
            Self::NoSuchThing(_) => 0,
            Self::WrongKind(_) => 1,
            Self::IdentitiesUsedUp => 2,
            Self::LimitPassed(_) => 3,
            Self::CharacterNotAllowed(_) => 4,
            Self::NameNotAllowed(_) => 5,
            Self::SizeNotPositive(_) => 6,
            Self::FormatOutOfRange(_) => 7,
            Self::PlaceOutOfRange(_) => 8,
            Self::NameTaken(_) => 9,
            Self::BytesAlreadyHeld(_) => 10,
            Self::FormatNotUsed(_) => 11,
            Self::AlwaysKept(_) => 12,
            Self::DocketNotEmpty(_) => 13,
            Self::PageOccupied(_) => 14,
            Self::PageProtected(_) => 15,
            Self::DoesNotFit(_) | Self::WorkingFault => 16,
        }
    }
    /// Part reporting this refusal.
    /// Used by: diagnostic callers and the Document cases.
    pub const fn part(self) -> &'static str {
        "document"
    }
    /// Fixed name used by scripts.
    /// Used by: diagnostic callers and the Document cases.
    pub const fn name(self) -> &'static str {
        match self {
            Self::IdentitiesUsedUp => "identities_used_up",
            Self::NoSuchThing(_) => "no_such_thing",
            Self::WrongKind(_) => "wrong_kind",
            Self::LimitPassed(_) => "limit_passed",
            Self::CharacterNotAllowed(_) => "character_not_allowed",
            Self::NameNotAllowed(_) => "name_not_allowed",
            Self::SizeNotPositive(_) => "size_not_positive",
            Self::FormatOutOfRange(_) => "format_out_of_range",
            Self::PlaceOutOfRange(_) => "place_out_of_range",
            Self::BytesAlreadyHeld(_) => "bytes_already_held",
            Self::NameTaken(_) => "name_taken",
            Self::FormatNotUsed(_) => "format_not_used",
            Self::AlwaysKept(_) => "always_kept",
            Self::DocketNotEmpty(_) => "docket_not_empty",
            Self::PageOccupied(_) => "page_occupied",
            Self::PageProtected(_) => "page_protected",
            Self::DoesNotFit(_) => "does_not_fit",
            Self::WorkingFault => "working_fault",
        }
    }
    /// Returns the identity named by this refusal, or `None` if it names no thing.
    /// For a duplicate name or fingerprint, it identifies the existing holder.
    /// Used by: selection refusal ordering and diagnostic callers.
    pub const fn thing(self) -> Option<Identity> {
        match self {
            Self::NoSuchThing(id)
            | Self::WrongKind(id)
            | Self::PlaceOutOfRange(id)
            | Self::BytesAlreadyHeld(id)
            | Self::NameTaken(id)
            | Self::AlwaysKept(id)
            | Self::DoesNotFit(id)
            | Self::FormatNotUsed(id)
            | Self::PageOccupied(id)
            | Self::PageProtected(id)
            | Self::DocketNotEmpty(id) => Some(id),
            Self::CharacterNotAllowed(id)
            | Self::NameNotAllowed(id)
            | Self::SizeNotPositive(id)
            | Self::FormatOutOfRange(id) => id,
            Self::IdentitiesUsedUp | Self::LimitPassed(_) | Self::WorkingFault => None,
        }
    }
    /// The named limit, for a limit refusal.
    /// Used by: diagnostic callers and the Document cases.
    pub const fn limit(self) -> Option<&'static str> {
        if let Self::LimitPassed(limit) = self {
            Some(limit)
        } else {
            None
        }
    }
    /// Human-readable sentence.
    /// Used by: diagnostic callers and the Document cases.
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::IdentitiesUsedUp => {
                "This project has too few identities left to make everything in this change."
            }
            Self::NoSuchThing(_) => "There is nothing with that identity in this document.",
            Self::WrongKind(_) => "That is not the kind of thing this change needs.",
            Self::LimitPassed(_) => "That is outside a limit Verity sets.",
            Self::CharacterNotAllowed(_) => "The text holds a character that is not allowed there.",
            Self::NameNotAllowed(_) => {
                "A name cannot begin or end with a space, or hold a control character."
            }
            Self::SizeNotPositive(_) => {
                "A size must be above zero, and a corner radius cannot be below it."
            }
            Self::FormatOutOfRange(_) => "That format cannot take that value.",
            Self::PlaceOutOfRange(_) => "There is no such place in that order.",
            Self::BytesAlreadyHeld(_) => "The project already holds that file.",
            Self::NameTaken(_) => "Something else already has that name.",
            Self::FormatNotUsed(_) => "The selected page does not use that format.",
            Self::AlwaysKept(_) => "The project must keep at least one docket and its base style.",
            Self::PageOccupied(_) => "The page contains a text frame.",
            Self::PageProtected(_) => {
                "Release the reservation or continuation before deleting the page."
            }
            Self::DocketNotEmpty(_) => "The docket still holds something, so it cannot be deleted.",
            Self::DoesNotFit(_) => "The document is not as this change says it was.",
            Self::WorkingFault => {
                "A fault in Document itself: a step that nothing can reach was reached."
            }
        }
    }
}
