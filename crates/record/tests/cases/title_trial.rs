//! Compare a read-only judgment with the real writer on a disposable copy.
//! Used by: Record's title append tests.
use super::{ATLAS, Folder, PRESENT, edit};
use crate::{AppendOutcome, NotYetBuilt, TitleBasis, TrialOutcome, append_title, open_file};
use std::fs;

#[test]
fn admission_preserves_the_opening_and_matches_the_frozen_append() -> Result<(), String> {
    let folder = Folder::new("trial");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let source = open_file(&path).expect("open");
    let basis = TitleBasis {
        project: source.project,
        report: &source.report,
    };
    let command = edit(PRESENT.0, PRESENT.1);
    let first = basis.trial(&path, command.clone()).expect("trial");
    assert_eq!(first.state.document, source.document);
    assert_eq!(first.state.report, source.report);
    assert_eq!(first.state.project, source.project);
    assert_eq!(
        first.outcome,
        basis.trial(&path, command.clone()).expect("repeat").outcome
    );
    assert_eq!(fs::read(&path).expect("after trial"), ATLAS);
    drop(source);
    let AppendOutcome::Accepted { writes, .. } = append_title(&path, command).expect("append")
    else {
        return Err("expected append".into());
    };
    assert_eq!(first.outcome, TrialOutcome::Ready(writes));
    assert_eq!(fs::read(&path).expect("after append"), PRESENT.2);
    Ok(())
}

#[test]
fn check_seal_project_and_opening_before_actor_or_no_op() {
    let folder = Folder::new("trial-evidence");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let source = open_file(&path).expect("open");
    let basis = TitleBasis {
        project: source.project,
        report: &source.report,
    };
    let mut report = source.report.clone();
    report.captured_len = 0;
    let wrong_report = TitleBasis {
        report: &report,
        ..basis
    };
    let wrong_project = TitleBasis {
        project: [9; 32],
        ..basis
    };
    let mut stale = edit("Atlas", None);
    stale.expected.seal = [0; 32];
    for (base, mut command) in [
        (wrong_report, edit("Atlas", None)),
        (wrong_project, edit("Changed", None)),
        (basis, stale),
    ] {
        command.actor = 0;
        let error = base
            .trial(&path, command)
            .expect_err("stale before judgment");
        assert_eq!(error.refusal.name, "changed_elsewhere");
        assert_eq!(error.report.as_deref(), Some(&source.report));
        assert_eq!(error.state.expect("checked").document, source.document);
        assert!(error.attempted.is_none());
    }
    assert_eq!(fs::read(&path).expect("unchanged"), ATLAS);
}

#[test]
fn unchanged_and_unrepresentable_requests_do_not_predict_a_save() {
    let folder = Folder::new("trial-inspect");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let source = open_file(&path).expect("open");
    let basis = TitleBasis {
        project: source.project,
        report: &source.report,
    };
    let mut command = edit("Atlas", None);
    command.actor = 0;
    assert_eq!(
        basis.trial(&path, command).expect("unchanged").outcome,
        TrialOutcome::NothingToAdd
    );
    let mut command = edit("Revised", None);
    command.worked_from.clear();
    assert_eq!(
        basis.trial(&path, command).expect("metadata").outcome,
        TrialOutcome::InspectionOnly(NotYetBuilt::MetadataOutsideReader)
    );
    assert_eq!(fs::read(&path).expect("unchanged"), ATLAS);
}

#[test]
fn reviewed_append_rejudges_after_an_intervening_save() -> Result<(), String> {
    let folder = Folder::new("trial-race");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let source = open_file(&path).expect("open");
    let project = source.project;
    let report = source.report.clone();
    drop(source);
    let basis = TitleBasis {
        project,
        report: &report,
    };
    let (title, time, bytes) = super::ABSENT;
    let command = edit(title, time);
    let tested = basis.trial(&path, command.clone()).expect("test");
    let AppendOutcome::Accepted { writes, change, .. } =
        basis.append(&path, command).expect("checked save")
    else {
        return Err("expected writer admission".into());
    };
    assert_eq!(tested.outcome, TrialOutcome::Ready(writes));
    assert_eq!(fs::read(&path).expect("saved"), bytes);
    let late = edit(PRESENT.0, PRESENT.1);
    let a = basis.trial(&path, late.clone()).expect_err("trial moved");
    let b = basis.append(&path, late).expect_err("writer moved");
    assert_eq!(a.refusal, b.refusal);
    assert_eq!(b.refusal.name, "changed_elsewhere");
    assert_eq!(b.report.expect("new report").state_at, Some(change));
    assert_eq!(fs::read(&path).expect("winner"), bytes);
    let saved = open_file(&path).expect("current");
    let next = TitleBasis {
        project,
        report: &saved.report,
    };
    let mut second = edit("Another", None);
    second.expected = change;
    assert_eq!(
        next.trial(&path, second.clone())
            .expect("repeat trial")
            .outcome,
        TrialOutcome::InspectionOnly(NotYetBuilt::StartingFileRequired)
    );
    assert!(matches!(
        next.append(&path, second),
        Ok(AppendOutcome::InspectionOnly {
            reason: NotYetBuilt::StartingFileRequired,
            ..
        })
    ));
    assert_eq!(fs::read(&path).expect("no second save"), bytes);
    Ok(())
}

#[test]
fn same_seal_with_new_warning_is_stale_even_for_a_no_op() {
    let folder = Folder::new("trial-header");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let source = open_file(&path).expect("open");
    let project = source.project;
    let report = source.report.clone();
    drop(source);
    let basis = TitleBasis {
        project,
        report: &report,
    };
    let mut damaged = ATLAS.to_vec();
    damaged[0] = 0;
    fs::write(&path, &damaged).expect("change header");
    let reopened = open_file(&path).expect("recover");
    assert_eq!(reopened.report.state_at, report.state_at);
    assert!(reopened.report.word_needed());
    let recovered = reopened.report.clone();
    drop(reopened);
    let now = TitleBasis {
        project,
        report: &recovered,
    };
    for title in ["Atlas", "New"] {
        let a = basis
            .trial(&path, edit(title, None))
            .expect_err("warning changed");
        let b = basis
            .append(&path, edit(title, None))
            .expect_err("locked recheck");
        assert_eq!(a.refusal, b.refusal);
        assert_eq!(b.refusal.name, "changed_elsewhere");
        assert_eq!(b.report.as_deref(), Some(&recovered));
    }
    let a = now.trial(&path, edit("New", None)).expect_err("word");
    let b = now.append(&path, edit("New", None)).expect_err("word");
    assert_eq!(a.refusal, b.refusal);
    assert_eq!(b.refusal.name, "word_needed");
    assert_eq!(
        now.trial(&path, edit("Atlas", None))
            .expect("trial")
            .outcome,
        TrialOutcome::NothingToAdd
    );
    assert!(matches!(
        now.append(&path, edit("Atlas", None)),
        Ok(AppendOutcome::NothingToAdd { .. })
    ));
    assert_eq!(fs::read(&path).expect("intact"), damaged);
}

#[test]
fn refusal_details_and_precedence_match_the_writer() {
    let folder = Folder::new("trial-causes");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let source = open_file(&path).expect("open");
    let report = source.report.clone();
    let project = source.project;
    drop(source);
    let basis = TitleBasis {
        project,
        report: &report,
    };
    let mut bad_source = edit("New", None);
    bad_source.worked_from = vec![crate::SourceName::Thing(
        verity_document::Identity::new(99).expect("id"),
    )];
    let mut bad_input = bad_source.clone();
    bad_input.given.push((String::new(), vec![]));
    let mut bad_time = bad_input.clone();
    bad_time.time = Some(-1);
    let mut bad_actor = bad_time.clone();
    bad_actor.actor = 0;
    let mut bad_title = bad_actor.clone();
    bad_title.title = "bad\0title".into();
    let mut stale = bad_title.clone();
    stale.expected.number = 1;
    for (command, expected) in [
        (bad_source, "name_not_found"),
        (bad_input, "given_not_allowed"),
        (bad_time, "time_not_allowed"),
        (bad_actor, "unknown_actor"),
        (bad_title, "change_refused"),
        (stale, "changed_elsewhere"),
    ] {
        let a = basis.trial(&path, command.clone()).expect_err("trial");
        let b = basis.append(&path, command).expect_err("real");
        assert_eq!(a.refusal, b.refusal);
        assert_eq!(a.refusal.name, expected);
        assert_eq!(a.report, b.report);
        assert_eq!(
            a.state.expect("trial state").document,
            b.state.expect("real state").document
        );
        assert!(a.attempted.is_none() && b.attempted.is_none());
        assert_eq!(fs::read(&path).expect("untouched"), ATLAS);
    }
    let wrong = TitleBasis {
        project: [42; 32],
        ..basis
    };
    let failure = wrong
        .append(&path, edit("New", None))
        .expect_err("wrong project");
    assert_eq!(failure.refusal.name, "changed_elsewhere");
    assert_eq!(fs::read(&path).expect("intact"), ATLAS);
}

#[test]
fn a_successful_trial_does_not_reserve_the_writer_lock() {
    let folder = Folder::new("trial-lock");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let source = open_file(&path).expect("open");
    let report = source.report.clone();
    let project = source.project;
    drop(source);
    let basis = TitleBasis {
        project,
        report: &report,
    };
    let request = edit(PRESENT.0, PRESENT.1);
    let trial = basis.trial(&path, request.clone()).expect("trial");
    assert!(matches!(trial.outcome, TrialOutcome::Ready(_)));
    let holder = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .expect("contender");
    holder.try_lock().expect("obtain competing lock");
    let error = basis.append(&path, request.clone()).expect_err("busy");
    assert_eq!(error.refusal.name, "open_elsewhere");
    assert!(error.attempted.is_none());
    drop(holder);
    assert_eq!(fs::read(&path).expect("unchanged"), ATLAS);
    assert!(matches!(
        basis.append(&path, request),
        Ok(AppendOutcome::Accepted { .. })
    ));
    assert_eq!(fs::read(&path).expect("saved"), PRESENT.2);
}

#[test]
fn trial_and_ordinary_writer_agree_on_combined_admission_cases() -> Result<(), String> {
    let folder = Folder::new("trial-matrix");
    let path = folder.path();
    let mut totals = [0_usize; 4];
    for mask in 0_u8..64 {
        fs::write(&path, ATLAS).expect("fresh start");
        let source = open_file(&path).expect("open");
        let report = source.report.clone();
        let project = source.project;
        drop(source);
        let basis = TitleBasis {
            project,
            report: &report,
        };
        let mut command = edit(if mask & 1 == 0 { "Atlas" } else { PRESENT.0 }, PRESENT.1);
        if mask & 2 != 0 {
            command.actor = 9;
        }
        if mask & 4 != 0 {
            command.time = Some(-1);
        }
        if mask & 8 != 0 {
            command.worked_from.clear();
        }
        if mask & 16 != 0 {
            command.given.push(("photo".into(), vec![4, 7]));
        }
        if mask & 32 != 0 {
            command.expected.seal = [3; 32];
        }
        let trial = basis.trial(&path, command.clone());
        assert_eq!(fs::read(&path).expect("trial left no writes"), ATLAS);
        let actual = append_title(&path, command);
        let kind = compare(trial, actual)?;
        totals[kind] = totals[kind].saturating_add(1);
        let expected = if kind == 0 { PRESENT.2 } else { ATLAS };
        assert_eq!(fs::read(&path).expect("after request"), expected);
    }
    assert_eq!(totals, [1, 16, 3, 44]);
    Ok(())
}

fn compare(
    trial: Result<crate::TitleTrial, crate::RecordError>,
    actual: Result<AppendOutcome, crate::RecordError>,
) -> Result<usize, String> {
    match (trial.map(|t| t.outcome), actual) {
        (Ok(TrialOutcome::Ready(expected)), Ok(AppendOutcome::Accepted { writes, .. })) => {
            assert_eq!(expected, writes);
            Ok(0)
        }
        (Ok(TrialOutcome::NothingToAdd), Ok(AppendOutcome::NothingToAdd { .. })) => Ok(1),
        (
            Ok(TrialOutcome::InspectionOnly(limit)),
            Ok(AppendOutcome::InspectionOnly { reason, .. }),
        ) => {
            assert_eq!(limit, reason);
            Ok(2)
        }
        (Err(a), Err(b)) => {
            assert_eq!(a.refusal, b.refusal);
            assert_eq!(a.report, b.report);
            Ok(3)
        }
        _ => Err("trial and real writer disagreed".into()),
    }
}
