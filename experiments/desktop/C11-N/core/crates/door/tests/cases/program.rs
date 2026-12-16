//! One local program can choose a second question without a second opening.
//! Used by: the Door 2C comparison.

#[path = "../../examples/most_used/choose.rs"]
mod choose;
use super::{Check, fixture, id, open};
use choose::{Failure, choose};
use verity_door::ReadError;

#[test]
fn the_winner_depends_on_the_counts_and_pages_stay_in_author_order() -> Check {
    let (book, base) = open(&fixture("shared"))?;
    let candidates = [id(23)?, id(8)?, id(23)?, id(24)?];
    assert_eq!(
        choose(&book, base, &candidates),
        Ok(Some((id(8)?, 3, id(18)?)))
    );
    let linked = book.with_page_links();
    assert_eq!(
        choose(&linked, base, &candidates),
        Ok(Some((id(8)?, 3, id(18)?)))
    );
    assert_eq!(
        choose(&linked, base, &[id(23)?]),
        Ok(Some((id(23)?, 2, id(19)?)))
    );
    assert_eq!(choose(&linked, base, &[id(24)?]), Ok(None));
    assert_eq!(choose(&linked, base, &[]), Ok(None));
    let (moved, later) = open(&fixture("reordered"))?;
    assert_eq!(
        choose(&moved, later, &[id(8)?]),
        Ok(Some((id(8)?, 2, id(12)?)))
    );
    Ok(())
}

#[test]
fn an_invalid_last_subject_or_a_wrong_base_cannot_publish_a_partial_winner() -> Check {
    let (book, base) = open(&fixture("shared"))?;
    assert_eq!(
        choose(&book, base, &[id(8)?, id(99)?]),
        Err(Failure::Refused(ReadError::Document(
            verity_document::Refusal::NoSuchThing(id(99)?)
        )))
    );
    let (other, _) = open(&fixture("reordered"))?;
    let (prefix, applied) = open(&fixture("after-edit"))?;
    for candidates in [vec![], vec![id(8)?]] {
        assert_eq!(
            choose(&other, base, &candidates),
            Err(Failure::Refused(ReadError::DifferentRevision))
        );
        assert_eq!(
            choose(&prefix, applied, &candidates),
            Err(Failure::Refused(ReadError::IncompleteReplay))
        );
    }
    Ok(())
}
