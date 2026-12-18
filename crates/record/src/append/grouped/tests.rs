//! Check grouping across allocation, removal and explicit and automatic sources.
//! Used by: grouped admission tests.
use super::super::collect_source_names;
use super::{InTheWay, RecordRefusal};
use crate::{SourceName, open_file};
use std::path::Path;
use verity_document::{Change, Direction, DocketFacts, Document, Facing, Identity, Refusal, Write};

fn plan(before: &Document, commands: Vec<Change>) -> Result<Option<super::Plan>, super::Issue> {
    super::plan(before, commands, |_, _| {})
}

fn opening() -> Result<Document, String> {
    open_file(Path::new("tests/fixtures/atlas.bin"))
        .map(|s| s.document)
        .map_err(|e| e.refusal.name.into())
}

fn add() -> Change {
    Change::AddDocket(
        DocketFacts {
            name: "Drinks".into(),
            pagination: verity_document::DocketPagination::legacy(Facing::Single, 1),
        },
        1,
    )
}

fn ok<T, E: std::fmt::Debug>(result: Result<T, E>) -> Result<T, String> {
    result.map_err(|error| format!("{error:?}"))
}

#[test]
fn cancellation_spends_nothing_but_a_real_group_preserves_spent_numbers() -> Result<(), String> {
    let start = opening()?;
    let third = Identity::new(3).ok_or("id")?;
    let remove = Change::DeleteDocket(third);
    for changes in [
        vec![],
        vec![Change::SetTitle("Atlas".into())],
        vec![add(), remove.clone()],
        vec![
            add(),
            Change::SetTitle("Name".into()),
            remove.clone(),
            Change::SetTitle("Atlas".into()),
        ],
    ] {
        assert!(ok(plan(&start, changes))?.is_none());
        assert_eq!(start.snapshot().counter, 2);
    }
    let group = ok(plan(
        &start,
        vec![add(), remove, Change::SetTitle("Menu".into())],
    ))?
    .ok_or("real")?;
    let writes = group
        .writes
        .into_iter()
        .map(super::normal::Step::expand)
        .collect::<Vec<_>>();
    assert_eq!(group.next.snapshot().counter, 3);
    assert!(group.next.row(third).is_none());
    assert!(matches!(
        writes.as_slice(),
        [
            Write::List { .. },
            Write::Made(_),
            Write::List { .. },
            Write::Removed(_),
            Write::Own { .. }
        ]
    ));
    assert!(group.reads.is_empty());
    assert_eq!(ok(start.replay(&writes, Direction::Forward))?, group.next);
    let prior = ok(group.next.replay(&writes, Direction::Backward))?;
    assert_eq!(prior.snapshot().rows, start.snapshot().rows);
    assert_eq!(prior.snapshot().counter, 3);
    Ok(())
}

#[test]
fn first_failure_counts_no_ops_and_cannot_be_hidden_by_later_commands() -> Result<(), String> {
    let start = opening()?;
    let commands = vec![
        add(),
        Change::SetTitle("Atlas".into()),
        add(),
        Change::SetTitle("Later".into()),
    ];
    let third = Identity::new(3).ok_or("id")?;
    assert_eq!(
        plan(&start, commands).err(),
        Some((
            RecordRefusal::ChangeRefused,
            InTheWay::Change {
                command: 3,
                refusal: Refusal::NameTaken(third)
            }
        ))
    );
    assert!(start.row(third).is_none());
    Ok(())
}

#[test]
fn explicit_names_must_exist_at_a_boundary_even_with_a_wider_name() -> Result<(), String> {
    let start = opening()?;
    let group = ok(plan(
        &start,
        vec![add(), Change::DeleteDocket(Identity::STARTING_DOCKET)],
    ))?
    .ok_or("replace")?;
    let third = Identity::new(3).ok_or("id")?;
    let old = Identity::STARTING_DOCKET;
    let project = SourceName::Thing(Identity::PROJECT);
    let names = vec![
        SourceName::Thing(old),
        SourceName::Thing(third),
        project,
        project,
    ];
    assert_eq!(
        ok(collect_source_names(
            &start,
            &group.next,
            names,
            vec![old, third]
        ))?,
        vec![project]
    );
    let absent = SourceName::Thing(Identity::new(42).ok_or("missing")?);
    let sentinel = SourceName::WholeDocument;
    assert_eq!(
        collect_source_names(&start, &group.next, vec![sentinel, absent], vec![]),
        Err((RecordRefusal::NameNotFound, InTheWay::Source(absent)))
    );
    assert_eq!(
        ok(collect_source_names(
            &start,
            &group.next,
            vec![sentinel, project],
            vec![old]
        ))?,
        vec![sentinel]
    );
    Ok(())
}

#[test]
fn saved_forms_round_trip_all_four_shapes_and_reject_an_inconsistent_plan() -> Result<(), String> {
    let view = ok(open_file(Path::new("tests/fixtures/atlas.bin")))?;
    let (_, state) = super::super::split(view);
    let third = Identity::new(3).ok_or("id")?;
    let group = ok(plan(
        &state.document,
        vec![
            add(),
            Change::RenameDocket(third, "Tea".into()),
            Change::DeleteDocket(Identity::STARTING_DOCKET),
        ],
    ))?
    .ok_or("plan")?;
    let names = vec![SourceName::Thing(Identity::PROJECT)];
    let (body, writes) = ok(super::encoding::prepare(
        (&state, 65_536),
        (1, Some(123)),
        names,
        group.writes,
    ))?
    .ok_or("checkpoint")?;
    ok(super::encoding::verify(
        &state.document,
        &group.next,
        &writes,
        &body,
    ))?;
    assert!(super::encoding::verify(&state.document, &group.next, &[], &body).is_err());
    assert!(super::encoding::verify(&state.document, &state.document, &writes, &body).is_err());
    Ok(())
}

#[test]
fn a_single_title_has_exactly_the_existing_wire_form() -> Result<(), String> {
    let view = ok(open_file(Path::new("tests/fixtures/atlas.bin")))?;
    let (_, state) = super::super::split(view);
    let group = ok(plan(
        &state.document,
        vec![Change::SetTitle("Atlas revised".into())],
    ))?
    .ok_or("title")?;
    let names = vec![SourceName::Thing(Identity::PROJECT)];
    let (body, writes) = ok(super::encoding::prepare(
        (&state, 65_536),
        (1, None),
        names.clone(),
        group.writes,
    ))?
    .ok_or("checkpoint")?;
    let title =
        crate::append_wire::change(&state, 1, None, &writes, vec![], names).ok_or("encode")?;
    assert_eq!(body, title);
    Ok(())
}

struct Cut(usize);

impl crate::disk::Disk for Cut {
    fn write(&mut self, file: &mut std::fs::File, bytes: &[u8]) -> std::io::Result<usize> {
        use std::io::Write as _;
        if self.0 == 0 {
            return Err(std::io::Error::other("forced short write"));
        }
        let count = file.write(bytes.get(..self.0).unwrap_or(bytes))?;
        self.0 = self.0.saturating_sub(count);
        Ok(count)
    }
}

#[test]
fn interrupted_group_preserves_the_entire_original_before_retry() -> Result<(), String> {
    let folder = crate::cases::Folder::new("grouped-cut");
    let path = folder.path();
    let original = include_bytes!("../../../tests/fixtures/atlas.bin");
    ok(std::fs::write(&path, original))?;
    check_cuts(&path, vec![add(), Change::SetTitle("Menu".into())])?;
    check_cuts(
        &path,
        vec![
            Change::SetTitle("Tea".into()),
            Change::SetAuthor("Ada Lovelace".into()),
        ],
    )
}

fn check_cuts(path: &Path, commands: Vec<Change>) -> Result<(), String> {
    use super::super::{Request, append_checked, split};
    use crate::{AppendOutcome, EditBasis, GroupEdit};
    let original = ok(std::fs::read(path))?;
    let (_, state) = split(ok(open_file(path))?);
    let basis = EditBasis {
        project: state.project,
        report: &state.report,
    };
    let edit = GroupEdit {
        expected: state.report.state_at.ok_or("base")?,
        actor: 1,
        time: None,
        commands,
        worked_from: vec![],
    };
    let AppendOutcome::Accepted { byte_len, .. } = ok(basis.append_group(path, edit.clone()))?
    else {
        return Err("append".into());
    };
    let saved = ok(std::fs::read(path))?;
    let added = ok(usize::try_from(byte_len))?
        .checked_sub(original.len())
        .ok_or("length")?;
    ok(std::fs::write(path, &original))?;
    for limit in [0, 1, 8, 21, added / 2, added.saturating_sub(1)] {
        let failure = append_checked(
            &mut Cut(limit),
            path,
            Request::Group(edit.clone()),
            Some(basis),
        )
        .err()
        .ok_or("expected failure")?;
        assert_eq!(failure.refusal.name, "disk_refused");
        assert!(failure.attempted.is_none());
        assert_eq!(ok(std::fs::read(path))?, original);
        assert_eq!(ok(open_file(path))?.report, state.report);
    }
    assert!(matches!(
        basis.append_group(path, edit),
        Ok(AppendOutcome::Accepted { .. })
    ));
    assert_eq!(ok(std::fs::read(path))?, saved);
    Ok(())
}

#[test]
fn grouped_checkpoint_counts_each_text_byte_and_the_complete_envelope() -> Result<(), String> {
    let folder = crate::cases::Folder::new("grouped-limit");
    let path = folder.path();
    let original = include_bytes!("../../../tests/fixtures/atlas.bin");
    ok(std::fs::write(&path, original))?;
    check_boundary(&path, 1408, "XXXX")?;
    ok(std::fs::write(&path, original))?;
    let view = ok(open_file(&path))?;
    let basis = crate::EditBasis {
        project: view.project,
        report: &view.report,
    };
    let first = crate::GroupEdit {
        expected: view.report.state_at.ok_or("base")?,
        actor: 1,
        time: None,
        worked_from: vec![SourceName::Thing(Identity::PROJECT)],
        commands: vec![Change::SetTitle("Lunch".into())],
    };
    let crate::AppendOutcome::Accepted { byte_len, .. } = ok(basis.append_group(&path, first))?
    else {
        return Err("first".into());
    };
    // The first change adds 373 bytes. Remove 32 four-byte characters
    // from three saved author values and add 11 bytes to the docket.
    assert_eq!(byte_len, 1337 + 373);
    check_boundary(&path, 1376, "XXXXXXXXXXXXXXX")
}

fn check_boundary(path: &Path, count: usize, name: &str) -> Result<(), String> {
    use crate::{AppendOutcome, EditBasis, GroupEdit, NotYetBuilt, TrialOutcome};
    let original = ok(std::fs::read(path))?;
    let state = ok(open_file(path))?;
    let basis = EditBasis {
        project: state.project,
        report: &state.report,
    };
    let expected = state.report.state_at.ok_or("missing seal")?;
    let edit = |suffix: &str| GroupEdit {
        expected,
        actor: 1,
        time: None,
        worked_from: vec![SourceName::WholeDocument],
        commands: vec![
            Change::SetTitle("\u{1f35c}".repeat(4000)),
            Change::SetAuthor("\u{1f35c}".repeat(count)),
            Change::RenameDocket(Identity::STARTING_DOCKET, format!("{name}{suffix}")),
            Change::SetLanguage("de".into()),
        ],
    };
    for suffix in ["x", "xx"] {
        assert_eq!(
            ok(basis.trial_group(path, edit(suffix)))?.outcome,
            TrialOutcome::InspectionOnly(NotYetBuilt::CheckpointOutsidePilot)
        );
        assert!(matches!(
            ok(basis.append_group(path, edit(suffix)))?,
            AppendOutcome::InspectionOnly {
                reason: NotYetBuilt::CheckpointOutsidePilot,
                ..
            }
        ));
        assert_eq!(ok(std::fs::read(path))?, original);
    }
    let AppendOutcome::Accepted { byte_len, .. } = ok(basis.append_group(path, edit("")))? else {
        return Err("save".into());
    };
    assert_eq!(byte_len, 1337 + 65_535);
    super::recovery::check_no_room(path)?;
    assert_eq!(ok(open_file(path))?.report.verified_end, byte_len);
    Ok(())
}

#[test]
fn oversize_intermediate_edits_can_cancel_or_refuse_late() -> Result<(), String> {
    use verity_document::Own;
    let first = opening()?;
    let docket = Identity::STARTING_DOCKET;
    let Own::Docket(info) = &first.row(docket).ok_or("docket")?.own else {
        return Err("kind".into());
    };
    let Own::Project(old) = &first.row(Identity::PROJECT).ok_or("project")?.own else {
        return Err("kind".into());
    };
    let mut commands = vec![Change::SetTitle("\u{1f35c}".repeat(4000))];
    for i in 0..32 {
        commands.push(Change::RenameDocket(docket, format!("D{i}")));
        commands.push(Change::SetLanguage(
            if i % 2 == 0 { "de" } else { "en" }.into(),
        ));
    }
    commands.extend([
        Change::SetLanguage(old.language.clone()),
        Change::RenameDocket(docket, info.name.clone()),
        Change::SetTitle(old.title.clone()),
    ]);
    assert!(ok(plan(&first, commands.clone()))?.is_none());
    commands.push(Change::DeleteDocket(docket));
    assert!(matches!(
        plan(&first, commands),
        Err((
            RecordRefusal::ChangeRefused,
            InTheWay::Change { command: 69, .. }
        ))
    ));
    Ok(())
}
