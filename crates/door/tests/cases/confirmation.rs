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
    let other = fixture("missing");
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

pub(super) struct CopyOfAtlas(pub(super) std::path::PathBuf);

impl CopyOfAtlas {
    pub(super) fn new(label: &str) -> Result<Self, String> {
        use std::io::Write;
        let path =
            std::env::temp_dir().join(format!("verity-door-{}-{label}.bin", std::process::id()));
        let bytes = ok(std::fs::read(files("atlas")))?;
        let mut file = ok(std::fs::File::create_new(&path))?;
        let copy = Self(path);
        ok(file.write_all(&bytes))?;
        Ok(copy)
    }
}

impl Drop for CopyOfAtlas {
    fn drop(&mut self) {
        drop(std::fs::remove_file(&self.0));
    }
}

#[test]
fn confirmation_matches_direct_record_bytes_and_refuses_a_second_review() -> Check {
    use verity_document::{Change, Identity};
    use verity_record::{AppendOutcome, EditBasis, GroupEdit, SourceName, open_file};
    let copy = CopyOfAtlas::new("saved")?;
    let direct = CopyOfAtlas::new("direct")?;
    let group = ok(title_group(1)?.apply(Edit::SetTitle("One".into())))?;
    let group = ok(group.apply(Edit::SetTitle("Menu".into())))?;
    let preview = ok(group.apply(Edit::SetAuthor("Grace".into())))?.finish();
    let review = || match ok(preview.review_group(&copy.0, 1, Some(712)))? {
        GroupReview::Ready(edit) => Ok(edit),
        GroupReview::NothingToAdd | GroupReview::InspectionOnly(_) => {
            Err(String::from("expected ready"))
        }
    };
    let first = review()?;
    let second = review()?;
    let expected = first.writes().to_vec();
    let AppendOutcome::Accepted {
        writes,
        change,
        byte_len,
        ..
    } = ok(first.confirm())?
    else {
        return Err("expected save".into());
    };
    assert_eq!(writes, expected);
    assert_eq!(change.number, 3);
    let saved = ok(std::fs::read(&copy.0))?;
    assert_eq!(byte_len, ok(u64::try_from(saved.len()))?);
    assert_eq!(ok(open_file(&copy.0))?.report.state_at, Some(change));
    let before = ok(open_file(&direct.0))?;
    let basis = EditBasis {
        project: before.project,
        report: &before.report,
    };
    let edit = GroupEdit {
        expected: before.report.state_at.ok_or("base")?,
        actor: 1,
        time: Some(712),
        worked_from: vec![SourceName::Thing(Identity::PROJECT)],
        commands: vec![
            Change::SetTitle("One".into()),
            Change::SetTitle("Menu".into()),
            Change::SetAuthor("Grace".into()),
        ],
    };
    assert!(matches!(
        ok(basis.append_group(&direct.0, edit))?,
        AppendOutcome::Accepted { .. }
    ));
    assert_eq!(saved, ok(std::fs::read(&direct.0))?);
    let Err(GroupTrialError::Record(error)) = second.confirm() else {
        return Err("stale review".into());
    };
    assert_eq!(error.refusal.name, "changed_elsewhere");
    assert!(error.attempted.is_none());
    assert_eq!(saved, ok(std::fs::read(&copy.0))?);
    Ok(())
}

#[test]
fn confirmation_rechecks_the_report_even_when_the_seal_is_unchanged() -> Check {
    let copy = CopyOfAtlas::new("warning")?;
    let preview = ok(title_group(1)?.apply(Edit::SetTitle("Menu".into())))?.finish();
    let GroupReview::Ready(review) = ok(preview.review_group(&copy.0, 1, None))? else {
        return Err("expected ready".into());
    };
    let mut bytes = ok(std::fs::read(&copy.0))?;
    *bytes.first_mut().ok_or("header")? = 0;
    ok(std::fs::write(&copy.0, &bytes))?;
    let Err(GroupTrialError::Record(error)) = review.confirm() else {
        return Err("expected refusal".into());
    };
    assert_eq!(error.refusal.name, "changed_elsewhere");
    let report = error.report.as_deref().ok_or("missing report")?;
    assert_eq!(report.state_at, preview.report().ok_or("base")?.state_at);
    assert_ne!(Some(report), preview.report());
    assert!(error.attempted.is_none());
    assert_eq!(ok(std::fs::read(&copy.0))?, bytes);
    Ok(())
}

#[test]
fn repeated_reviews_bind_each_reopened_revision() -> Check {
    use verity_record::{AppendOutcome, open_file};
    let copy = CopyOfAtlas::new("repeat")?;
    for (number, title) in [(3, "Lunch"), (4, "Dinner"), (5, "Dessert")] {
        let (book, base) = open(&copy.0)?;
        let group = ok(book.group(ok(book.decision(base))?))?;
        let preview = ok(group.apply(Edit::SetTitle(title.into())))?.finish();
        let review = || preview.review_group(&copy.0, 1, Some(712));
        let GroupReview::Ready(first) = ok(review())? else {
            return Err("first review".into());
        };
        let GroupReview::Ready(stale) = ok(review())? else {
            return Err("second review".into());
        };
        let AppendOutcome::Accepted {
            change, byte_len, ..
        } = ok(first.confirm())?
        else {
            return Err("save".into());
        };
        assert_eq!(change.number, number);
        let saved = ok(std::fs::read(&copy.0))?;
        let view = ok(open_file(&copy.0))?;
        assert_eq!(view.report.state_at, Some(change));
        assert_eq!(view.report.verified_end, byte_len);
        let last = view.last_change.ok_or("title")?;
        assert_eq!((last.head, last.actor, last.time), (change, 1, Some(712)));
        let Err(GroupTrialError::Record(error)) = stale.confirm() else {
            return Err("accepted stale review".into());
        };
        assert_eq!(error.refusal.name, "changed_elsewhere");
        assert!(error.attempted.is_none());
        assert_eq!(ok(std::fs::read(&copy.0))?, saved);
    }
    Ok(())
}
