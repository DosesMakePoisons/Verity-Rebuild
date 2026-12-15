//! Check grouping across allocation, removal and explicit and automatic sources.
//! Used by: grouped admission tests.
use super::super::collect_source_names;
use super::{InTheWay, RecordRefusal, plan};
use crate::{SourceName, open_file};
use std::path::Path;
use verity_document::{Change, Direction, DocketFacts, Document, Facing, Identity, Refusal, Write};

fn opening() -> Result<Document, String> {
    open_file(Path::new("tests/fixtures/atlas.bin"))
        .map(|s| s.document)
        .map_err(|e| e.refusal.name.into())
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
    assert_eq!(group.next.snapshot().counter, 3);
    assert!(group.next.row(third).is_none());
    assert!(matches!(
        group.writes.as_slice(),
        [
            Write::List { .. },
            Write::Made(_),
            Write::List { .. },
            Write::Removed(_),
            Write::Own { .. }
        ]
    ));
    assert!(group.reads.is_empty());
    assert_eq!(
        ok(start.replay(&group.writes, Direction::Forward))?,
        group.next
    );
    let prior = ok(group.next.replay(&group.writes, Direction::Backward))?;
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
    let body = ok(super::encoding::body(
        &state,
        (1, Some(123)),
        names,
        &group.writes,
    ))?;
    ok(super::encoding::verify(
        &state.document,
        &group.next,
        &group.writes,
        &body,
    ))?;
    assert!(super::encoding::verify(&state.document, &group.next, &[], &body).is_err());
    assert!(
        super::encoding::verify(&state.document, &state.document, &group.writes, &body).is_err()
    );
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
    let title = crate::append_wire::change(&state, 1, None, &group.writes, vec![], names.clone())
        .ok_or("encode")?;
    let body = ok(super::encoding::body(
        &state,
        (1, None),
        names,
        &group.writes,
    ))?;
    assert_eq!(body, title);
    Ok(())
}
