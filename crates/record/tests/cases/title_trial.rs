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
