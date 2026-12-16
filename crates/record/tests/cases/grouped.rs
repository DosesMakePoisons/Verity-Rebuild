//! Real first grouped appends on disposable copies of Atlas.
//! Used by: Record integration tests.
use super::{ATLAS, Folder};
use crate::{
    AppendOutcome, Coverage, EditBasis, GroupEdit, InTheWay, NotYetBuilt, SourceName, TrialOutcome,
    open_file,
};
use std::fs;
use verity_document::{
    Change, Direction, DocketFacts, Facing, Identity, Outcome, PageFormat, PageSize, Refusal,
};
use verity_numbers::length::Length;

fn id(n: u64) -> Identity {
    Identity::new(n).expect("id")
}
fn add() -> Change {
    Change::AddDocket(
        DocketFacts {
            name: "Drinks".into(),
            facing: Facing::Single,
            first_number: 1,
        },
        1,
    )
}
fn page(docket: u64, place: usize) -> Change {
    let side = Length::new(30_240_000).expect("length");
    Change::AddPage(
        id(docket),
        place,
        PageSize {
            width: side,
            height: side,
        },
    )
}

fn request(commands: Vec<Change>) -> GroupEdit {
    GroupEdit {
        expected: crate::SealedRecord {
            number: 2,
            seal: ATLAS.last_chunk().copied().expect("seal"),
        },
        actor: 1,
        time: Some(123),
        commands,
        worked_from: vec![SourceName::Thing(Identity::PROJECT)],
    }
}

fn menu() -> Vec<Change> {
    let style = PageFormat {
        border_width: Length::new(7).expect("border"),
    };
    vec![
        add(),
        page(1, 0),
        page(1, 1),
        page(3, 0),
        page(3, 1),
        Change::MakeFormat(style),
        Change::LinkFormat(vec![id(4), id(5), id(7)], Some(id(8))),
        Change::MovePage(id(5), 0),
        Change::VaryFormat(id(8), vec![id(4)], style),
        Change::DeletePage(id(6)),
        Change::SetTitle("Menu".into()),
        Change::SetAuthor("Grace".into()),
    ]
}

#[test]
fn one_group_one_record_reopens_and_reverses_with_spent_numbers() -> Result<(), String> {
    let folder = Folder::new("grouped-menu");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let opening = open_file(&path).expect("open");
    let basis = EditBasis {
        project: opening.project,
        report: &opening.report,
    };
    let commands = menu();
    let mut expected = opening.document.clone();
    for command in commands.iter().cloned() {
        let Outcome::Done(next, _, _) = expected.apply(command).expect("document") else {
            return Err("expected change".into());
        };
        expected = next;
    }
    let edit = request(commands);
    let trial = basis.trial_group(&path, edit.clone()).expect("trial");
    assert_eq!(fs::read(&path).expect("still original"), ATLAS);
    let AppendOutcome::Accepted {
        writes,
        change,
        byte_len,
        ..
    } = basis.append_group(&path, edit.clone()).expect("save")
    else {
        return Err("expected append".into());
    };
    assert_eq!(change.number, 3);
    assert_eq!(trial.outcome, TrialOutcome::Ready(writes.clone()));
    let current = open_file(&path).expect("reopen");
    assert_eq!(current.coverage, Coverage::Current);
    assert_eq!(current.report.state_at, Some(change));
    assert_eq!(current.report.last_joined, Some(change));
    assert_eq!(current.report.verified_end, byte_len);
    assert_eq!(current.document, expected);
    assert_eq!(
        current.document.pages().collect::<Vec<_>>(),
        [id(5), id(4), id(7)]
    );
    let prior = current
        .document
        .replay(&writes, Direction::Backward)
        .expect("undo");
    assert_eq!(prior.snapshot().rows, opening.document.snapshot().rows);
    assert_eq!(prior.snapshot().counter, 9);
    assert_eq!(
        prior.replay(&writes, Direction::Forward).expect("redo"),
        expected
    );
    let rejected = basis.append_group(&path, edit).expect_err("changed");
    assert_eq!(rejected.refusal.name, "changed_elsewhere");
    assert_eq!(fs::metadata(&path).expect("size").len(), byte_len);
    Ok(())
}

#[test]
fn cancellation_is_not_an_append_and_a_late_refusal_is_atomic() {
    let folder = Folder::new("grouped-cancel");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let opening = open_file(&path).expect("open");
    let basis = EditBasis {
        project: opening.project,
        report: &opening.report,
    };
    let mut edit = request(vec![add(), Change::DeleteDocket(id(3))]);
    edit.actor = 0;
    assert_eq!(
        basis
            .trial_group(&path, edit.clone())
            .expect("cancel")
            .outcome,
        TrialOutcome::NothingToAdd
    );
    assert!(matches!(
        basis.append_group(&path, edit),
        Ok(AppendOutcome::NothingToAdd { .. })
    ));
    let bad = request(vec![add(), Change::SetTitle("Atlas".into()), page(3, 1)]);
    let a = basis.trial_group(&path, bad.clone()).expect_err("trial");
    let b = basis.append_group(&path, bad).expect_err("append");
    assert_eq!(a.refusal, b.refusal);
    assert_eq!(
        b.refusal.cause,
        InTheWay::Change {
            command: 3,
            refusal: Refusal::PlaceOutOfRange(id(3))
        }
    );
    assert_eq!(fs::read(&path).expect("intact"), ATLAS);
}

#[test]
fn asset_registration_and_due_checkpoints_remain_inspection_only() {
    let folder = Folder::new("grouped-limits");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let opening = open_file(&path).expect("open");
    let basis = EditBasis {
        project: opening.project,
        report: &opening.report,
    };
    for (commands, expected) in [
        (
            vec![Change::AddAsset([4; 32], "Photo".into())],
            NotYetBuilt::AssetRegistration,
        ),
        (
            (0..400).map(|pos| page(1, pos)).collect(),
            NotYetBuilt::CheckpointOutsidePilot,
        ),
    ] {
        let edit = request(commands);
        let trial = basis.trial_group(&path, edit.clone()).expect("trial");
        assert_eq!(trial.outcome, TrialOutcome::InspectionOnly(expected));
        let saved = basis.append_group(&path, edit).expect("boundary");
        assert!(
            matches!((saved,trial.outcome),(AppendOutcome::InspectionOnly{reason,..},TrialOutcome::InspectionOnly(limit)) if reason==limit)
        );
        assert_eq!(fs::read(&path).expect("unchanged"), ATLAS);
    }
}

// Tri 4. A differing ordered effect list stops before the first byte.
#[test]
fn confirmation_requires_every_write_in_order_under_lock() -> Result<(), String> {
    let folder = Folder::new("confirmation-order");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let state = open_file(&path).expect("open");
    let basis = EditBasis {
        project: state.project,
        report: &state.report,
    };
    let edit = request(menu());
    let TrialOutcome::Ready(writes) = basis
        .trial_group(&path, edit.clone())
        .expect("trial")
        .outcome
    else {
        return Err("expected ready".into());
    };
    let mut wrong = writes.clone();
    wrong.reverse();
    for offered in [wrong, Vec::new()] {
        assert!(
            basis
                .append_matching_group(&path, edit.clone(), &offered)
                .expect("compare")
                .is_none()
        );
        assert_eq!(fs::read(&path).expect("read"), ATLAS);
    }
    for changes in [
        vec![],
        vec![Change::AddAsset([2; 32], "Photo".into())],
        vec![Change::SetTitle("Different".into())],
    ] {
        assert!(
            basis
                .append_matching_group(&path, request(changes), &writes)
                .expect("mismatch")
                .is_none()
        );
        assert_eq!(fs::read(&path).expect("read"), ATLAS);
    }
    let accepted = basis
        .append_matching_group(&path, edit.clone(), &writes)
        .expect("save");
    assert!(matches!(accepted,Some(AppendOutcome::Accepted{writes:actual,..}) if actual==writes));
    let saved = fs::read(&path).expect("saved");
    let error = basis
        .append_matching_group(&path, edit, &writes)
        .expect_err("stale");
    assert_eq!(error.refusal.name, "changed_elsewhere");
    assert_eq!(fs::read(&path).expect("read"), saved);
    Ok(())
}

/// S1. Open the real writer's output in a process with no retained preview or file.
#[test]
fn reopened_group_in_another_process() {
    let Some(path) = std::env::var_os("VERITY_GROUP_REOPEN") else {
        return;
    };
    let path = std::path::Path::new(&path);
    let view = open_file(path).expect("reopen");
    let head = view.report.state_at.expect("change");
    assert_eq!(head.number, 3);
    assert_eq!(view.coverage, Coverage::Current);
    assert_eq!(view.report.last_joined, Some(head));
    assert_eq!(view.report.verified_end, view.report.captured_len);
    assert!(view.report.findings.is_empty());
    assert_eq!(view.document.snapshot().counter, 9);
    let mut edit = request(vec![page(1, 0)]);
    edit.expected = head;
    let basis = EditBasis {
        project: view.project,
        report: &view.report,
    };
    let trial = basis.trial_group(path, edit).expect("trial");
    assert_eq!(
        trial.outcome,
        TrialOutcome::InspectionOnly(NotYetBuilt::StartingFileRequired)
    );
}

#[test]
fn menu_save_survives_process_boundary() {
    let folder = Folder::new("group-reopen");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("base");
    let view = open_file(&path).expect("open");
    let basis = EditBasis {
        project: view.project,
        report: &view.report,
    };
    assert!(matches!(
        basis.append_group(&path, request(menu())),
        Ok(AppendOutcome::Accepted { .. })
    ));
    drop(view);
    let before = fs::read(&path).expect("saved");
    let child = std::process::Command::new(std::env::current_exe().expect("binary"))
        .args([
            "--exact",
            "cases::grouped::reopened_group_in_another_process",
        ])
        .env("VERITY_GROUP_REOPEN", &path)
        .output()
        .expect("child");
    assert!(
        child.status.success() && String::from_utf8_lossy(&child.stdout).contains("1 passed"),
        "{child:?}"
    );
    assert_eq!(fs::read(path).expect("no writes"), before);
}
