//! Document 1, 2, 8, 38 and 39 through the public foundation interface.

use super::finding;
use verity_document::{
    Alignment, BaseStyle, Broken, Change, Direction, DocketFacts, Document, Facing, Finding,
    Formats, Identity, Outcome, Own, PageSize, ProjectFacts, ProjectStart, Refusal, ReplayError,
    Row, Slant, Snapshot, Write,
};
use verity_numbers::length::Length;

pub(super) fn id(value: u64) -> Result<Identity, String> {
    Identity::new(value).ok_or_else(|| format!("invalid fixture identity {value}"))
}

pub(super) fn length(value: i64) -> Result<Length, String> {
    Length::new(value).map_err(|error| format!("{error:?}"))
}

pub(super) fn docket(name: &str) -> DocketFacts {
    DocketFacts {
        name: name.into(),
        facing: Facing::FirstLeft,
        first_number: 17,
    }
}

pub(super) fn fixture() -> Result<ProjectStart, String> {
    Ok(ProjectStart {
        project: ProjectFacts {
            title: "Rig notes".into(),
            author: "Ada".into(),
            language: "en".into(),
        },
        docket: DocketFacts {
            name: "Main".into(),
            facing: Facing::Single,
            first_number: 1,
        },
        style: BaseStyle {
            name: "Base".into(),
            formats: Formats {
                family: "Text Serif".into(),
                size: length(508_000)?,
                weight: 400,
                slant: Slant::Upright,
                language: "en".into(),
                alignment: Alignment::Start,
                leading: length(609_600)?,
                start_indent: length(0)?,
                end_indent: length(0)?,
                first_indent: length(-7)?,
                space_before: length(3)?,
                space_after: length(4)?,
                hyphenation: true,
            },
        },
    })
}

pub(super) fn done(document: &Document, change: Change) -> Result<(Document, Vec<Write>), String> {
    match document
        .apply(change)
        .map_err(|error| format!("{error:?}"))?
    {
        Outcome::Done(next, writes, reads) if reads.is_empty() => Ok((next, writes)),
        outcome @ (Outcome::NothingToDo | Outcome::Done(..)) => Err(format!(
            "expected successful edit with no dependencies: {outcome:?}"
        )),
    }
}

pub(super) fn start() -> Result<Document, String> {
    Document::new(fixture()?).map_err(|error| format!("{error:?}"))
}

pub(super) fn page() -> Result<PageSize, String> {
    Ok(PageSize {
        width: length(30_240_000)?,
        height: length(42_768_000)?,
    })
}

#[test]
fn delete_starting_docket_and_reopen_in_author_order() -> Result<(), String> {
    let first = start()?;
    let (first_docket, _) = done(&first, Change::AddDocket(docket("Parts"), 1))?;
    let (mut document, _) = done(&first_docket, Change::AddDocket(docket("Assembly"), 2))?;
    for (owner, place) in [(3, 0), (4, 0), (3, 1), (4, 1), (4, 2)] {
        document = done(&document, Change::AddPage(id(owner)?, place, page()?))?.0;
    }
    document = done(&document, Change::MoveDocket(id(4)?, 0))?.0;
    document = done(&document, Change::MovePage(id(7)?, 0))?.0;
    document = done(&document, Change::DeletePage(id(9)?))?.0;
    let (deleted, writes) = done(&document, Change::DeleteDocket(Identity::STARTING_DOCKET))?;
    let saved = deleted.snapshot();
    assert_eq!(saved.counter, 9);
    assert_eq!(
        saved
            .rows
            .iter()
            .map(|row| row.id.value())
            .collect::<Vec<_>>(),
        [0, 2, 3, 4, 5, 6, 7, 8]
    );
    drop(deleted);
    let opened = Document::open(saved.clone()).map_err(|finding| format!("{finding:?}"))?;
    assert_eq!(opened.snapshot(), saved);
    assert_eq!(
        opened.dockets().map(Identity::value).collect::<Vec<_>>(),
        [4, 3]
    );
    assert_eq!(
        opened.pages().map(Identity::value).collect::<Vec<_>>(),
        [6, 8, 7, 5]
    );
    assert!(opened.row(Identity::STARTING_DOCKET).is_none());
    let (next, _) = done(&opened, Change::AddPage(id(3)?, 2, page()?))?;
    assert_eq!(
        next.pages().map(Identity::value).collect::<Vec<_>>(),
        [6, 8, 7, 5, 10]
    );
    assert!(
        !next
            .dockets()
            .any(|member| member == Identity::STARTING_DOCKET)
    );
    let undone = opened
        .replay(&writes, Direction::Backward)
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(undone.snapshot(), document.snapshot());
    assert_eq!(undone.replay(&writes, Direction::Forward), Ok(opened));
    assert_eq!(first.snapshot().counter, 2);
    Ok(())
}

#[test]
fn invalid_edits_leave_peer_order_and_counters_intact() -> Result<(), String> {
    let initial = start()?;
    let one = Identity::STARTING_DOCKET;
    assert_eq!(
        initial.apply(Change::DeleteDocket(one)),
        Err(Refusal::AlwaysKept(one))
    );
    let (document, _) = done(&initial, Change::AddDocket(docket("Second"), 0))?;
    let (document, _) = done(&document, Change::AddPage(one, 0, page()?))?;
    let before = document.snapshot();
    assert_eq!(
        document.apply(Change::DeleteDocket(one)),
        Err(Refusal::DocketNotEmpty(one))
    );
    assert_eq!(
        document.apply(Change::RenameDocket(one, "Second".into())),
        Err(Refusal::NameTaken(id(3)?))
    );
    assert_eq!(
        document.apply(Change::MovePage(id(4)?, 1)),
        Err(Refusal::PlaceOutOfRange(one))
    );
    assert_eq!(
        document.apply(Change::DeletePage(id(3)?)),
        Err(Refusal::WrongKind(id(3)?))
    );
    assert_eq!(
        document.apply(Change::MoveDocket(id(55)?, 0)),
        Err(Refusal::NoSuchThing(id(55)?))
    );
    assert_eq!(
        document.apply(Change::AddPage(
            one,
            0,
            PageSize {
                width: Length::ZERO,
                height: length(1)?
            }
        )),
        Err(Refusal::SizeNotPositive(None))
    );
    assert_eq!(
        document.apply(Change::MovePage(id(4)?, 0)),
        Ok(Outcome::NothingToDo)
    );
    assert_eq!(document.snapshot(), before);
    let (renamed, writes) = done(&document, Change::RenameDocket(one, "Notes".into()))?;
    assert_eq!(renamed.replay(&writes, Direction::Backward), Ok(document));
    Ok(())
}

#[test]
fn creation_checks_explicit_inputs_and_keeps_all_base_formats() -> Result<(), String> {
    let input = fixture()?;
    let document = Document::new(input.clone()).map_err(|error| format!("{error:?}"))?;
    assert_eq!(
        document.row(Identity::BASE_STYLE).map(|row| &row.own),
        Some(&Own::Style(input.style.clone()))
    );
    assert_eq!(
        document.row(Identity::PROJECT).map(|row| &row.own),
        Some(&Own::Project(input.project.clone()))
    );
    let mut invalid = input;
    invalid.style.formats.leading = Length::ZERO;
    assert_eq!(
        Document::new(invalid.clone()),
        Err(Refusal::FormatOutOfRange(None))
    );
    invalid.docket.first_number = 0;
    assert_eq!(
        Document::new(invalid),
        Err(Refusal::LimitPassed("first_page_number"))
    );
    Ok(())
}

#[test]
fn reopening_returns_multiple_broken_relationships() -> Result<(), String> {
    let initial = start()?;
    let (document, _) = done(
        &initial,
        Change::AddPage(Identity::STARTING_DOCKET, 0, page()?),
    )?;
    let mut snapshot = document.snapshot();
    let project = snapshot.rows.first_mut().ok_or("project row")?;
    project.order = vec![id(55)?, Identity::BASE_STYLE];
    let found = Document::open(snapshot).err().ok_or("accepted bad state")?;
    let actual: Vec<_> = found
        .iter()
        .map(|finding| (finding.kind, finding.things.clone()))
        .collect();
    assert_eq!(
        actual,
        vec![
            (Broken::InNoList, vec![id(1)?]),
            (Broken::PointsToNothing, vec![id(0)?]),
            (Broken::PointsToWrongKind, vec![id(0)?, id(2)?]),
            (Broken::NoDocket, vec![id(0)?])
        ]
    );
    let bad = Write::List {
        id: Identity::PROJECT,
        list: 1,
        place: 0,
        earlier: vec![id(55)?],
        new: vec![],
    };
    let first = Write::List {
        id: Identity::PROJECT,
        list: 1,
        place: 0,
        earlier: vec![id(1)?],
        new: vec![],
    };
    assert_eq!(
        document.replay(&[first, bad], Direction::Forward),
        Err(ReplayError::Refused(Refusal::DoesNotFit(Identity::PROJECT)))
    );
    assert_eq!(
        document.pages().map(Identity::value).collect::<Vec<_>>(),
        [3]
    );
    Ok(())
}

#[test]
fn only_project_entry_zero_holds_dockets_but_every_project_link_is_checked() -> Result<(), String> {
    let (document, _) = done(&start()?, Change::AddDocket(docket("Second"), 1))?;
    let before = document.snapshot();
    let root = Identity::PROJECT;
    let main = Identity::STARTING_DOCKET;
    let second = id(3)?;
    let extra = Row {
        id: id(4)?,
        own: Own::Project(fixture()?.project),
        order: vec![main, second, second, Identity::BASE_STYLE, id(50)?],
    };
    for (order, missing, repeated) in [
        (vec![main], vec![second], false),
        (vec![], vec![main, second], false),
        (vec![main, main], vec![second], true),
    ] {
        let mut expected = vec![finding(Broken::IdentityOutOfRange, &[extra.id])];
        for orphan in missing {
            expected.push(finding(Broken::InNoList, &[orphan]));
        }
        expected.push(finding(Broken::PointsToNothing, &[extra.id]));
        expected.push(finding(
            Broken::PointsToWrongKind,
            &[Identity::BASE_STYLE, extra.id],
        ));
        if repeated {
            expected.push(finding(Broken::InTwoLists, &[main]));
        }
        if order.is_empty() {
            expected.push(finding(Broken::NoDocket, &[root]));
        }
        let mut saved = before.clone();
        saved
            .rows
            .first_mut()
            .ok_or("project")?
            .order
            .clone_from(&order);
        saved.counter = extra.id.value();
        saved.rows.push(extra.clone());
        check_row_orders(saved, &expected);
        let writes = [
            Write::Made(extra.clone()),
            Write::List {
                id: root,
                list: 1,
                place: 0,
                earlier: vec![main, second],
                new: order,
            },
        ];
        assert_eq!(
            document.replay(&writes, Direction::Forward),
            Err(ReplayError::Broken(expected))
        );
        assert_eq!(document.snapshot(), before);
    }
    Ok(())
}

#[test]
fn competing_project_rows_at_zero_supply_only_certain_repetitions() -> Result<(), String> {
    let mut saved = start()?.snapshot();
    let root = Identity::PROJECT;
    let main = Identity::STARTING_DOCKET;
    let original = saved.rows.first_mut().ok_or("project")?;
    original.order = vec![main, main];
    let mut other = original.clone();
    for (order, repeated) in [
        (vec![], false),
        (vec![main], false),
        (vec![main, main], true),
    ] {
        other.order = order;
        let mut trial = saved.clone();
        trial.rows.push(other.clone());
        let mut expected = vec![finding(Broken::IdentityTwice, &[root])];
        if repeated {
            expected.push(finding(Broken::InTwoLists, &[main]));
        }
        check_row_orders(trial, &expected);
    }
    Ok(())
}

fn check_row_orders(mut saved: Snapshot, expected: &[Finding]) {
    for _ in 0..saved.rows.len() {
        assert_eq!(Document::open(saved.clone()), Err(expected.to_vec()));
        saved.rows.reverse();
        assert_eq!(Document::open(saved.clone()), Err(expected.to_vec()));
        saved.rows.reverse();
        saved.rows.rotate_left(1);
    }
}
