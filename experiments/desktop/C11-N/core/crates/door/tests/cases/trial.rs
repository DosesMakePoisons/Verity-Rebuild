//! Check the public boundary from an explicit decision through a real Record inspection.
//! Used by: Door's saved title tests.
use super::{Check, Question, Replay, files, fixture, open};
use verity_door::{Choice, DraftChange as Edit, Group, TitleTrialError as Error};
use verity_record::{NotYetBuilt, TrialOutcome};

fn ok<T, E: std::fmt::Debug>(value: Result<T, E>) -> Result<T, String> {
    value.map_err(|e| format!("{e:?}"))
}

pub(super) fn title_group(used: usize) -> Result<Group, String> {
    let (book, base) = open(&files("atlas"))?;
    let title = ok(book.ask(base, Replay::Complete, Question::Title))?;
    let mut decision = ok(book.decision(base))?;
    for _ in 0..used {
        ok(decision.use_answer(&title))?;
    }
    ok(book.group(decision))
}

#[test]
fn review_one_selected_title_from_a_larger_proposal() -> Check {
    let path = files("atlas");
    let bytes = ok(std::fs::read(&path))?;
    let group = ok(title_group(2)?.apply(Edit::SetAuthor("Anne".into())))?;
    let group = ok(group.apply(Edit::SetTitle("New".into())))?;
    let choices = ["Byline", "Heading"]
        .into_iter()
        .zip(1..=2)
        .map(|(value, through)| Choice {
            label: value.into(),
            through,
            requires: vec![],
        })
        .collect();
    let proposal = ok(group.finish().propose(choices))?;
    assert!(matches!(
        proposal.preview().trial_title(&path, 1, None),
        Err(Error::NotOneTitle)
    ));
    let (fresh, base) = open(&path)?;
    let preview = ok(proposal.select(Some(&fresh), &[], &[false, true]))?.finish();
    let trial = ok(preview.trial_title(&path, 1, Some(123)))?;
    assert_eq!(trial.state.project, base.project);
    assert_eq!(trial.state.report, *fresh.report());
    assert_eq!(
        trial.outcome,
        TrialOutcome::Ready(preview.writes().cloned().collect())
    );
    assert_eq!(ok(std::fs::read(&path))?, bytes);
    Ok(())
}

#[test]
fn a_browsed_title_is_not_a_source_and_no_dependency_is_silently_discarded() -> Check {
    let path = files("atlas");
    let changed = || Edit::SetTitle("Rename".into());
    let preview = ok(title_group(0)?.apply(changed()))?.finish();
    assert_eq!(
        ok(preview.trial_title(&path, 1, None))?.outcome,
        TrialOutcome::InspectionOnly(NotYetBuilt::MetadataOutsideReader)
    );
    let same = ok(title_group(0)?.apply(Edit::SetTitle("Atlas".into())))?.finish();
    assert_eq!(
        ok(same.trial_title(&path, 0, Some(-1)))?.outcome,
        TrialOutcome::NothingToAdd
    );
    let mut group = title_group(1)?;
    group.use_outside(b"menu");
    let outside = ok(group.apply(changed()))?.finish();
    assert!(matches!(
        outside.trial_title(&path, 1, None),
        Err(Error::UnsupportedInput(2))
    ));
    let (book, base) = open(&path)?;
    let mut decision = ok(book.decision(base))?;
    let answer = ok(book.ask(base, Replay::Complete, Question::CountFormatUsers(&[])))?;
    ok(decision.use_answer(&answer))?;
    let counts = ok(ok(book.group(decision))?.apply(changed()))?.finish();
    assert!(matches!(
        counts.trial_title(&path, 1, None),
        Err(Error::UnsupportedInput(1))
    ));
    Ok(())
}

#[test]
fn pass_through_record_refusals_without_losing_the_current_report() -> Check {
    let path = files("atlas");
    let preview = ok(title_group(1)?.apply(Edit::SetTitle("New".into())))?.finish();
    for (file, actor, time, cause) in [
        (path.clone(), 0, None, "unknown_actor"),
        (path, 1, Some(-1), "time_not_allowed"),
        (fixture("applied"), 1, None, "changed_elsewhere"),
        (fixture("damaged"), 1, None, "changed_elsewhere"),
    ] {
        let Err(Error::Record(error)) = preview.trial_title(&file, actor, time) else {
            return Err(cause.into());
        };
        let (fresh, _) = open(&file)?;
        assert_eq!(error.refusal.name, cause);
        assert_eq!(error.report.as_deref(), Some(fresh.report()));
        assert!(error.attempted.is_none());
    }
    Ok(())
}

#[test]
fn unsupported_shapes_and_repeat_title_appends_remain_preview_only() -> Check {
    let path = fixture("applied");
    let empty = title_group(1)?.finish();
    assert!(matches!(
        empty.trial_title(&path, 1, None),
        Err(Error::NotOneTitle)
    ));
    let byline = ok(title_group(1)?.apply(Edit::SetAuthor("Anne".into())))?.finish();
    assert!(matches!(
        byline.trial_title(&path, 1, None),
        Err(Error::NotOneTitle)
    ));
    let (book, base) = open(&path)?;
    let group = ok(book.group(ok(book.decision(base))?))?;
    let preview = ok(group.apply(Edit::SetTitle("Third".into())))?.finish();
    assert_eq!(
        ok(preview.trial_title(&path, 1, None))?.outcome,
        TrialOutcome::InspectionOnly(NotYetBuilt::StartingFileRequired)
    );
    Ok(())
}

#[test]
fn grouped_trial_compares_each_command_before_record_joins_its_writes() -> Check {
    let path = files("atlas");
    let original = ok(std::fs::read(&path))?;
    for used in [0, 1, 2] {
        let group = ok(title_group(used)?.apply(Edit::SetTitle("Atlas".into())))?;
        let group = ok(group.apply(Edit::SetTitle("First".into())))?;
        let preview = ok(group.apply(Edit::SetAuthor("Grace".into())))?.finish();
        assert_eq!(preview.members().len(), 3);
        assert_eq!(preview.writes().count(), 2);
        let trial = ok(preview.trial_group(&path, 1, None))?;
        let TrialOutcome::Ready(writes) = trial.outcome else {
            return Err("joined group".into());
        };
        assert_eq!(writes.len(), 1);
        let before = trial.state.document;
        let apply = |items: &[_]| ok(before.replay(items, verity_document::Direction::Forward));
        assert_eq!(
            apply(&writes)?,
            apply(&preview.writes().cloned().collect::<Vec<_>>())?
        );
    }
    assert_eq!(ok(std::fs::read(&path))?, original);
    Ok(())
}

#[test]
fn grouped_cancellation_and_unsupported_openings_do_not_publish() -> Check {
    let path = files("atlas");
    let bytes = ok(std::fs::read(&path))?;
    let group = ok(title_group(1)?.apply(Edit::SetTitle("New".into())))?;
    let preview = ok(group.apply(Edit::SetTitle("Atlas".into())))?.finish();
    assert_eq!(preview.writes().count(), 2);
    assert_eq!(
        ok(preview.trial_group(&path, 0, Some(-1)))?.outcome,
        TrialOutcome::NothingToAdd
    );
    let changed = ok(title_group(1)?.apply(Edit::SetTitle("New".into())))?.finish();
    for (actor, time, reason) in [
        (0, None, "unknown_actor"),
        (1, Some(-1), "time_not_allowed"),
    ] {
        let Err(verity_door::GroupTrialError::Record(error)) =
            changed.trial_group(&path, actor, time)
        else {
            return Err(reason.into());
        };
        assert_eq!(error.refusal.name, reason);
        assert!(error.attempted.is_none());
    }
    assert_eq!(ok(std::fs::read(&path))?, bytes);
    let next = fixture("shared");
    let (book, base) = open(&next)?;
    let group = ok(book.group(ok(book.decision(base))?))?;
    let preview = ok(group.apply(Edit::SetTitle("Third".into())))?.finish();
    assert_eq!(
        ok(preview.trial_group(&next, 1, None))?.outcome,
        TrialOutcome::InspectionOnly(NotYetBuilt::StartingFileRequired)
    );
    Ok(())
}

#[test]
fn grouped_trial_rechecks_the_report_even_when_the_seal_and_title_stay_the_same() -> Check {
    let group = ok(title_group(0)?.apply(Edit::SetTitle("Atlas".into())))?;
    let preview = group.finish();
    let mut bytes = ok(std::fs::read(files("atlas")))?;
    *bytes.first_mut().ok_or("header")? = 0;
    let tmp = std::env::temp_dir().join(format!("door-group-trial-{}.bin", std::process::id()));
    let mut file = ok(std::fs::File::create_new(&tmp))?;
    ok(std::io::Write::write_all(&mut file, &bytes))?;
    drop(file);
    let result = preview.trial_group(&tmp, 0, Some(-1));
    let saved = std::fs::read(&tmp);
    ok(std::fs::remove_file(&tmp))?;
    let Err(verity_door::GroupTrialError::Record(error)) = result else {
        return Err("stale".into());
    };
    let report = error.report.as_deref().ok_or("no report")?;
    assert_eq!(error.refusal.name, "changed_elsewhere");
    assert_eq!(report.state_at, preview.report().ok_or("base")?.state_at);
    assert_ne!(Some(report), preview.report());
    assert_eq!(ok(saved)?, bytes);
    Ok(())
}

// Rec 8 and Add 5. At thirteen bytes the one consumed source tips the
// complete part over the checkpoint threshold. A second use names it once.
#[test]
fn grouped_trial_passes_consumed_sources_to_record_at_the_checkpoint_boundary() -> Check {
    let path = files("atlas");
    let before = ok(std::fs::read(&path))?;
    for (used, length, due) in [
        (0, 12, false),
        (1, 12, false),
        (2, 12, false),
        (0, 13, false),
        (1, 13, true),
        (2, 13, true),
    ] {
        let group = title_group(used)?;
        let docket = ok(group
            .draft()
            .original(verity_document::Identity::STARTING_DOCKET))?;
        let group = ok(group.apply(Edit::SetTitle("\u{1f35c}".repeat(4000))))?;
        let group = ok(group.apply(Edit::SetAuthor("\u{1f35c}".repeat(1408))))?;
        let group = ok(group.apply(Edit::RenameDocket(&docket, "X".repeat(length))))?;
        let preview = ok(group.apply(Edit::SetLanguage("de".into())))?.finish();
        let trial = ok(preview.trial_group(&path, 1, None))?;
        let checkpoint = match trial.outcome {
            TrialOutcome::Ready(_) => false,
            TrialOutcome::InspectionOnly(NotYetBuilt::CheckpointOutsidePilot) => true,
            other @ (TrialOutcome::NothingToAdd | TrialOutcome::InspectionOnly(_)) => {
                return Err(format!("uses {used}, bytes {length}, unexpected {other:?}"));
            }
        };
        assert_eq!(checkpoint, due, "uses {used}, bytes {length}");
    }
    assert_eq!(ok(std::fs::read(&path))?, before);
    Ok(())
}
