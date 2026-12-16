//! Tri 3 and Tri 4. Read-only preparation and explicit confirmation.
//! Used by: Door's native host tests.
use super::{Check, files, fixture, open, trial::title_group};
use verity_door::{DraftChange as Edit, GroupReview, GroupTrialError};
use verity_record::NotYetBuilt;

fn ok<T, E: std::fmt::Debug>(result: Result<T, E>) -> Result<T, String> {
    result.map_err(|e| format!("{e:?}"))
}

#[test]
fn confirmation_binds_exact_destination_attribution_and_selection() -> Check {
    let path = files("atlas");
    let before = ok(std::fs::read(&path))?;
    let group = ok(title_group(1)?.apply(Edit::SetTitle("Soup".into())))?;
    let preview = ok(group.apply(Edit::SetAuthor("Grace".into())))?.finish();
    let GroupReview::Ready(review) = ok(preview.review_group(&path, 1, Some(712)))? else {
        return Err("ready".into());
    };
    assert_eq!(review.destination(), ok(std::path::absolute(&path))?);
    assert_eq!(review.attribution(), (1, Some(712)));
    assert!(std::ptr::eq(review.preview(), std::ptr::from_ref(&preview)));
    assert_eq!(review.preview().members().len(), 2);
    assert_eq!(review.preview().inputs().len(), 1);
    assert_eq!(review.writes().len(), 1);
    drop(review);
    assert_eq!(ok(std::fs::read(&path))?, before);
    Ok(())
}

#[test]
fn confirmation_only_offers_ready_edits() -> Check {
    let path = files("atlas");
    let same = title_group(0)?.finish();
    assert!(matches!(
        ok(same.review_group(&path, 0, None))?,
        GroupReview::NothingToAdd
    ));
    let other = fixture("applied");
    let (book, base) = open(&other)?;
    let group = ok(book.group(ok(book.decision(base))?))?;
    let preview = ok(group.apply(Edit::SetTitle("Next".into())))?.finish();
    assert!(matches!(
        ok(preview.review_group(&other, 1, None))?,
        GroupReview::InspectionOnly(NotYetBuilt::StartingFileRequired)
    ));
    let mut group = title_group(1)?;
    group.use_outside(b"menu");
    assert!(matches!(
        group.finish().review_group(&path, 1, None),
        Err(GroupTrialError::UnsupportedInput(2))
    ));
    Ok(())
}
