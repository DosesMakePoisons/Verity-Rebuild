//! Wri 6. Reconcile an uncertain second change before deciding whether to retry.
//! Used by: grouped append tests.
use super::super::{Request, append_checked};
use crate::{AppendOutcome, EditBasis, GroupEdit, Recovery, cases::Folder, disk::Disk, open_file};
use std::{fs, io, io::Write as _, path::Path};
use verity_document::Change;

#[derive(Clone, Copy)]
enum Survives {
    Prior,
    Partial,
    Complete,
}

impl Disk for Survives {
    fn write(&mut self, file: &mut fs::File, bytes: &[u8]) -> io::Result<usize> {
        if matches!(self, Self::Complete) {
            return file.write(bytes);
        }
        if bytes.len() < 20 {
            return Err(io::Error::other("short write"));
        }
        let count = bytes.len().saturating_sub(19);
        file.write(
            bytes
                .get(..count)
                .ok_or_else(|| io::Error::other("prefix"))?,
        )
    }
    fn finish(&mut self, _: &fs::File) -> io::Result<()> {
        Err(io::Error::other("sync interrupted"))
    }
    fn truncate(&mut self, file: &fs::File, start: u64) -> io::Result<()> {
        if matches!(self, Self::Prior) {
            file.set_len(start)
        } else {
            Err(io::Error::other("truncate interrupted"))
        }
    }
}

fn ok<T, E: std::fmt::Debug>(value: Result<T, E>) -> Result<T, String> {
    value.map_err(|error| format!("{error:?}"))
}

fn review(path: &Path, title: &str) -> Result<(crate::Report, GroupEdit), String> {
    let view = ok(open_file(path))?;
    let edit = GroupEdit {
        expected: view.report.state_at.ok_or("missing prior")?,
        actor: 1,
        time: Some(711),
        commands: vec![Change::SetTitle(title.into())],
        worked_from: vec![],
    };
    Ok((view.report, edit))
}

fn first_save(path: &Path) -> Result<crate::SealedRecord, String> {
    ok(fs::write(
        path,
        include_bytes!("../../../tests/fixtures/atlas.bin"),
    ))?;
    let project = ok(open_file(path))?.project;
    let (report, first) = review(path, "Menu")?;
    let basis = EditBasis {
        project,
        report: &report,
    };
    let AppendOutcome::Accepted { change, .. } = ok(basis.append_group(path, first))? else {
        return Err("first".into());
    };
    Ok(change)
}

#[test]
fn second_change_reconciles_before_an_explicit_retry() -> Result<(), String> {
    let folder = Folder::new("reconcile-second");
    let path = folder.path();
    let prior = first_save(&path)?;
    let project = ok(open_file(&path))?.project;
    let original = ok(fs::read(&path))?;
    let (report, second) = review(&path, "Tea")?;
    assert_eq!(second.expected, prior);
    let basis = EditBasis {
        project,
        report: &report,
    };
    let AppendOutcome::Accepted {
        change, byte_len, ..
    } = ok(basis.append_group(&path, second.clone()))?
    else {
        return Err("second".into());
    };
    let saved = ok(fs::read(&path))?;
    for mut disk in [Survives::Partial, Survives::Complete, Survives::Prior] {
        ok(fs::write(&path, &original))?;
        let failure = append_checked(
            &mut disk,
            &path,
            Request::Group(second.clone()),
            Some(basis),
        )
        .err()
        .ok_or("expected uncertainty")?;
        assert_eq!(failure.refusal.name, "write_outcome_unknown");
        let attempted = failure.attempted.ok_or("attempt")?;
        assert_eq!(attempted.head, change);
        assert_eq!(attempted.start, report.captured_len);
        assert_eq!(attempted.end, byte_len);
        assert_eq!(failure.errors.len(), 2);
        let (fresh, edit) = review(&path, "Tea")?;
        let observed = failure.state.ok_or("observation")?;
        assert_eq!(fresh.state_at, observed.report.state_at);
        assert_eq!(fresh.captured_len, observed.report.captured_len);
        reconcile(
            &path,
            (disk, failure.recovery.as_deref()),
            (basis, &second),
            (&fresh, edit),
        )?;
        let actual = ok(fs::read(&path))?;
        if matches!(disk, Survives::Partial) {
            assert_eq!(
                actual,
                saved
                    .get(..saved.len().saturating_sub(19))
                    .ok_or("prefix")?
            );
        } else {
            assert_eq!(actual, saved);
            assert_eq!(ok(open_file(&path))?.report.state_at, Some(change));
        }
    }
    Ok(())
}

fn reconcile(
    path: &Path,
    (disk, recovery): (Survives, Option<&Recovery>),
    (old, second): (EditBasis<'_>, &GroupEdit),
    (report, edit): (&crate::Report, GroupEdit),
) -> Result<(), String> {
    let fresh = EditBasis {
        project: old.project,
        report,
    };
    match (disk, recovery) {
        (Survives::Prior, Some(Recovery::PriorVisible)) => {
            assert_eq!(report, old.report);
            assert!(matches!(
                ok(fresh.append_group(path, edit))?,
                AppendOutcome::Accepted { .. }
            ));
        }
        (Survives::Partial, Some(Recovery::UnverifiedTail)) => {
            assert_eq!(report.state_at, Some(second.expected));
            assert!(report.word_needed());
            let error = fresh.append_group(path, edit).err().ok_or("torn tail")?;
            assert_eq!(error.refusal.name, "word_needed");
        }
        (Survives::Complete, Some(Recovery::AttemptVisible)) => {
            let error = old
                .append_group(path, second.clone())
                .err()
                .ok_or("duplicate")?;
            assert_eq!(error.refusal.name, "changed_elsewhere");
        }
        _ => return Err(format!("unexpected recovery {recovery:?}")),
    }
    Ok(())
}

#[test]
fn a_verified_unrelated_part_does_not_extend_the_writable_chain() -> Result<(), String> {
    use crate::wire;
    let folder = Folder::new("group-extra-part");
    let path = folder.path();
    first_save(&path)?;
    let mut bytes = ok(fs::read(&path))?;
    let start = bytes.len();
    let project = ok(open_file(&path))?.project;
    let (report, edit) = review(&path, "Tea")?;
    let basis = EditBasis {
        project,
        report: &report,
    };
    let AppendOutcome::Accepted { change, .. } = ok(basis.append_group(&path, edit))? else {
        return Err("second".into());
    };
    let saved = ok(fs::read(&path))?;
    let mut asset = Vec::new();
    wire::append_part(
        &mut asset,
        wire::PartKind::Asset,
        &crate::FieldValue::Nothing,
    );
    // The asset breaks physical adjacency. Replay can still apply record 4, but a new
    // append requires a contiguous chain.
    bytes.extend_from_slice(&asset);
    bytes.extend_from_slice(saved.get(start..).ok_or("second part")?);
    check_extra_part(&path, &bytes, change)?;
    // After record 4, replay is contiguous but the applied chain ends
    // before the verified file does. Both save routes must still refuse.
    let mut trailing = saved;
    trailing.extend_from_slice(&asset);
    check_extra_part(&path, &trailing, change)
}

fn check_extra_part(path: &Path, bytes: &[u8], change: crate::SealedRecord) -> Result<(), String> {
    use crate::{Coverage, NotYetBuilt, TrialOutcome};
    ok(fs::write(path, bytes))?;
    let view = ok(open_file(path))?;
    let project = view.project;
    assert_eq!(view.coverage, Coverage::Current);
    assert_eq!(view.report.state_at, Some(change));
    assert_eq!(view.report.verified_end, view.report.captured_len);
    assert!(view.report.findings.is_empty());
    let (report, third) = review(path, "Coffee")?;
    let fresh = EditBasis {
        project,
        report: &report,
    };
    assert_eq!(
        ok(fresh.trial_group(path, third.clone()))?.outcome,
        TrialOutcome::InspectionOnly(NotYetBuilt::StartingFileRequired)
    );
    assert!(matches!(
        ok(fresh.append_group(path, third))?,
        AppendOutcome::InspectionOnly {
            reason: NotYetBuilt::StartingFileRequired,
            ..
        }
    ));
    assert_eq!(ok(fs::read(path))?, bytes);
    Ok(())
}

pub(super) fn check_no_room(path: &Path) -> Result<(), String> {
    use crate::{NotYetBuilt, TrialOutcome};
    let bytes = ok(fs::read(path))?;
    let project = ok(open_file(path))?.project;
    let (report, mut edit) = review(path, "Tea")?;
    edit.commands = vec![Change::RenameDocket(
        verity_document::Identity::STARTING_DOCKET,
        "Water".into(),
    )];
    let basis = EditBasis {
        project,
        report: &report,
    };
    assert_eq!(
        ok(basis.trial_group(path, edit.clone()))?.outcome,
        TrialOutcome::InspectionOnly(NotYetBuilt::CheckpointOutsidePilot)
    );
    assert!(matches!(
        ok(basis.append_group(path, edit))?,
        AppendOutcome::InspectionOnly {
            reason: NotYetBuilt::CheckpointOutsidePilot,
            ..
        }
    ));
    assert_eq!(ok(fs::read(path))?, bytes);
    Ok(())
}

/// A failed rollback can leave the prior length with different opening evidence.
struct ChangedHeader;

impl Disk for ChangedHeader {
    fn finish(&mut self, _: &fs::File) -> io::Result<()> {
        Err(io::Error::other("interrupted sync"))
    }

    fn truncate(&mut self, mut file: &fs::File, start: u64) -> io::Result<()> {
        use io::Seek as _;
        file.set_len(start)?;
        file.rewind()?;
        file.write_all(&[0])
    }
}

#[test]
fn same_length_and_prior_seal_do_not_hide_a_changed_report() -> Result<(), String> {
    let folder = Folder::new("recovery-warning");
    let path = folder.path();
    let prior = first_save(&path)?;
    let project = ok(open_file(&path))?.project;
    let (report, edit) = review(&path, "Tea")?;
    let basis = EditBasis {
        project,
        report: &report,
    };
    let failure = append_checked(&mut ChangedHeader, &path, Request::Group(edit), Some(basis))
        .err()
        .ok_or("expected uncertainty")?;
    assert_eq!(failure.refusal.name, "write_outcome_unknown");
    assert!(matches!(
        failure.recovery.as_deref(),
        Some(Recovery::UnverifiedTail)
    ));
    let fresh = ok(open_file(&path))?;
    assert_eq!(fresh.report.captured_len, report.captured_len);
    assert_eq!(fresh.report.state_at, Some(prior));
    assert!(fresh.report.word_needed());
    Ok(())
}
