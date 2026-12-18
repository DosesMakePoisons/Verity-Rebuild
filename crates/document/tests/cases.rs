//! Builder checks for Document Idn 1–3 and Gen 11, through the public interface.
//!
//! Used by: cargo test.

#[path = "../src/fixtures.rs"]
pub mod fixtures;
use verity_document::{
    Alignment, BaseStyle, Change, DocketFacts, DocketPagination, Document, Facing, Formats,
    Outcome, PageSize, ProjectFacts, ProjectStart, Slant, Write,
};
use verity_document::{Broken, Finding, Identity, IdentityCounter, Refusal};
use verity_document::{Direction, Own, Row};

const LAST: u64 = 9_007_199_254_740_991;

fn finding(kind: Broken, things: &[Identity]) -> Finding {
    Finding {
        part: "document",
        kind,
        things: things.to_vec(),
    }
}

#[test]
fn initial_entries_have_their_reserved_identities() {
    assert_eq!(Identity::PROJECT.value(), 0);
    assert_eq!(Identity::STARTING_DOCKET.value(), 1);
    assert_eq!(Identity::BASE_STYLE.value(), 2);
    assert_eq!(IdentityCounter::START.value(), 2);
    assert_eq!(
        IdentityCounter::START
            .reserve(1)
            .map(IdentityCounter::value),
        Ok(3)
    );
}

#[test]
fn a_reader_distinguishes_an_identity_from_a_valid_ceiling() {
    for value in [0, 1] {
        assert_eq!(Identity::new(value).map(Identity::value), Some(value));
        assert_eq!(IdentityCounter::from_saved(value), None);
    }
    for value in [2, 3, LAST] {
        assert_eq!(Identity::new(value).map(Identity::value), Some(value));
        assert_eq!(
            IdentityCounter::from_saved(value).map(IdentityCounter::value),
            Some(value)
        );
    }
    for value in [9_007_199_254_740_992, u64::MAX] {
        assert_eq!(Identity::new(value), None);
        assert_eq!(IdentityCounter::from_saved(value), None);
    }
}

#[test]
fn reserve_the_whole_request_before_spending_anything() -> Result<(), &'static str> {
    let previous = IdentityCounter::from_saved(9_007_199_254_740_990).ok_or("legal ceiling")?;
    assert_eq!(previous.reserve(2), Err(Refusal::IdentitiesUsedUp));
    assert_eq!(previous.reserve(u64::MAX), Err(Refusal::IdentitiesUsedUp));
    let last = previous.reserve(1).map_err(|_| "one identity remains")?;
    assert_eq!(last.value(), LAST);
    assert_eq!(last.reserve(0), Ok(last));
    assert_eq!(last.reserve(1), Err(Refusal::IdentitiesUsedUp));
    assert_eq!(previous.value(), 9_007_199_254_740_990);
    Ok(())
}

#[test]
fn replay_raises_the_ceiling_without_reusing_restored_numbers() -> Result<(), &'static str> {
    let before = IdentityCounter::from_saved(8).ok_or("legal ceiling")?;
    let higher = Identity::new(20).ok_or("legal identity")?;
    let ceiling = before.including(higher);
    assert_eq!(ceiling.value(), 20);
    assert_eq!(ceiling.including(Identity::STARTING_DOCKET), ceiling);
    assert_eq!(ceiling.including(higher), ceiling);
    let reopened = IdentityCounter::from_saved(ceiling.value()).ok_or("legal saved ceiling")?;
    assert_eq!(reopened.reserve(1).map(IdentityCounter::value), Ok(21));
    Ok(())
}

#[test]
fn exhaustion_names_the_part_and_carries_no_thing() {
    let error = Refusal::IdentitiesUsedUp;
    assert_eq!(error.part(), "document");
    assert_eq!(error.name(), "identities_used_up");
    assert_eq!(error.thing(), None);
    assert!(!error.sentence().is_empty());
}

#[path = "cases/pages.rs"]
mod pages;

#[path = "cases/formats.rs"]
mod formats;

#[path = "cases/input_limits.rs"]
mod input_limits;

#[path = "cases/recovery.rs"]
mod recovery;

#[path = "cases/edits.rs"]
mod edits;

#[path = "cases/stored.rs"]
mod stored;

#[path = "cases/order.rs"]
mod order;

#[path = "cases/local_check.rs"]
mod local_check;

#[path = "cases/groups.rs"]
mod groups;

#[path = "cases/replay_cost.rs"]
mod replay_cost;

#[path = "cases/duplicates.rs"]
mod duplicates;

#[path = "cases/links.rs"]
mod links;

#[path = "cases/story.rs"]
mod story;

#[path = "cases/publication.rs"]
mod publication;

#[path = "cases/spreads.rs"]
mod spreads;

#[path = "cases/calculation.rs"]
mod calculation;
