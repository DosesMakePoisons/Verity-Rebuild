//! Certain findings across every order of conflicting stored rows, and shared ordered reads.
//!
//! Used by: the Document builder cases.

use super::finding;
use super::pages::{docket, done, fixture, id, length, page, start};
use verity_document::{
    Broken, Change, Direction, Document, Identity, Own, PageFacts, PageFormat, ReplayError, Row,
    Write,
};

#[test]
fn equal_names_compare_row_occurrences_within_their_kind() -> Result<(), String> {
    let mut input = fixture()?;
    input.docket.name.clone_from(&input.style.name);
    let document = Document::new(input).map_err(|error| format!("{error:?}"))?;
    let mut saved = document.snapshot();
    assert_eq!(Document::open(saved.clone()), Ok(document.clone()));
    let style = Row {
        id: id(3)?,
        ..document.row(id(2)?).ok_or("base style")?.to_row()
    };
    let docket = Row {
        id: id(4)?,
        ..document.row(id(1)?).ok_or("starting docket")?.to_row()
    };
    let writes = [
        Write::List {
            id: id(0)?,
            list: 1,
            place: 1,
            earlier: vec![],
            new: vec![docket.id],
        },
        Write::Made(style.clone()),
        Write::Made(docket.clone()),
    ];
    let expected = vec![
        finding(Broken::NameTwice, &[id(1)?, id(4)?]),
        finding(Broken::NameTwice, &[id(2)?, id(3)?]),
        finding(Broken::BasisNotAllowed, &[id(3)?]),
    ];
    assert_eq!(
        document.replay(&writes, Direction::Forward),
        Err(ReplayError::Broken(expected.clone()))
    );
    saved.counter = 4;
    saved
        .rows
        .first_mut()
        .ok_or("project")?
        .order
        .push(docket.id);
    saved.rows.extend([docket.clone(), style.clone()]);
    assert_eq!(Document::open(saved.clone()), Err(expected));
    saved.rows.extend([style.clone(), docket, style]);
    let repeated = vec![
        finding(Broken::IdentityTwice, &[id(3)?]),
        finding(Broken::IdentityTwice, &[id(4)?]),
        finding(Broken::NameTwice, &[id(1)?, id(4)?, id(4)?]),
        finding(Broken::NameTwice, &[id(2)?, id(3)?, id(3)?, id(3)?]),
        finding(Broken::BasisNotAllowed, &[id(3)?]),
    ];
    for _ in 0..saved.rows.len() {
        assert_eq!(Document::open(saved.clone()), Err(repeated.clone()));
        saved.rows.rotate_left(1);
    }
    Ok(())
}

fn unsupported_order_owners() -> Result<[(u64, Own); 5], String> {
    let mut style = fixture()?.style;
    style.name = "Second style".into();
    let mut size = page()?;
    size.height = length(0)?;
    Ok([
        (3, Own::Style(style)),
        (
            4,
            Own::Page(PageFacts {
                role: verity_document::PageRole::Authored,
                size,
                working: None,
            }),
        ),
        (
            5,
            Own::Asset {
                fingerprint: [5; 32],
                label: " starts with a space".into(),
            },
        ),
        (
            6,
            Own::Original {
                asset: id(0)?,
                hidden: false,
            },
        ),
        (
            7,
            Own::Format {
                original: Some(id(80)?),
                definition: PageFormat {
                    border_width: length(-1)?,
                },
            },
        ),
    ])
}

#[test]
fn unsupported_orders_supply_no_edges_and_leave_own_field_findings_visible() -> Result<(), String> {
    let document = start()?;
    let mut saved = document.snapshot();
    let mut writes = Vec::new();
    let mut expected = vec![
        finding(Broken::InNoList, &[id(4)?]),
        finding(Broken::PointsToNothing, &[id(7)?]),
        finding(Broken::PointsToWrongKind, &[id(0)?, id(6)?]),
        finding(Broken::NameNotAllowed, &[id(5)?]),
        finding(Broken::SizeNotPositive, &[id(4)?]),
        finding(Broken::BasisNotAllowed, &[id(3)?]),
        finding(Broken::OutOfRange, &[id(7)?]),
    ];
    for (number, own) in unsupported_order_owners()? {
        let row = Row {
            id: id(number)?,
            own,
            order: vec![id(1)?, id(4)?, id(99)?],
        };
        expected.push(finding(Broken::DataNotOfType, &[row.id]));
        writes.push(Write::Made(row.clone()));
        saved.rows.push(row);
    }
    saved.counter = 7;
    assert_eq!(Document::open(saved), Err(expected.clone()));
    assert_eq!(
        document.replay(&writes, Direction::Forward),
        Err(ReplayError::Broken(expected))
    );
    assert_eq!(document.snapshot(), start()?.snapshot());
    Ok(())
}

fn mixed_targets() -> Result<verity_document::Snapshot, String> {
    let document = start()?;
    let mut snapshot = document.snapshot();
    snapshot.counter = 7;
    let project = snapshot.rows.first_mut().ok_or("project")?;
    project.order.push(id(1)?);
    let docket = document.row(id(1)?).ok_or("docket")?.to_row();
    let style = document.row(id(2)?).ok_or("style")?.to_row();
    snapshot.rows.extend([
        docket.clone(),
        Row {
            id: docket.id,
            own: Own::Asset {
                fingerprint: [1; 32],
                label: String::new(),
            },
            order: vec![],
        },
        Row {
            id: style.id,
            own: Own::Format {
                original: Some(id(1)?),
                definition: PageFormat {
                    border_width: page()?.width,
                },
            },
            order: vec![],
        },
        Row {
            id: id(4)?,
            ..style
        },
        Row {
            id: id(5)?,
            own: Own::Page(PageFacts {
                role: verity_document::PageRole::Authored,
                size: page()?,
                working: Some(id(2)?),
            }),
            order: vec![],
        },
        Row {
            id: id(6)?,
            own: Own::Page(PageFacts {
                role: verity_document::PageRole::Authored,
                size: page()?,
                working: Some(id(99)?),
            }),
            order: vec![],
        },
    ]);
    Ok(snapshot)
}

#[test]
fn mixed_targets_keep_possible_memberships_and_independent_findings() -> Result<(), String> {
    let mut snapshot = mixed_targets()?;
    let expected = vec![
        finding(Broken::IdentityTwice, &[id(1)?]),
        finding(Broken::IdentityTwice, &[id(2)?]),
        finding(Broken::IdentityOutOfRange, &[id(1)?]),
        finding(Broken::InNoList, &[id(5)?]),
        finding(Broken::InNoList, &[id(6)?]),
        finding(Broken::PointsToNothing, &[id(6)?]),
        finding(Broken::PointsToWrongKind, &[id(1)?, id(2)?]),
        finding(Broken::NameTwice, &[id(1)?, id(1)?]),
        finding(Broken::NameTwice, &[id(2)?, id(4)?]),
        finding(Broken::BasisNotAllowed, &[id(4)?]),
    ];
    for _ in 0..snapshot.rows.len() {
        assert_eq!(Document::open(snapshot.clone()), Err(expected.clone()));
        snapshot.rows.reverse();
        assert_eq!(Document::open(snapshot.clone()), Err(expected.clone()));
        snapshot.rows.reverse();
        snapshot.rows.rotate_left(1);
    }
    Ok(())
}

#[test]
fn repeated_certain_memberships_and_uniformly_wrong_links_are_reported() -> Result<(), String> {
    let document = start()?;
    let mut snapshot = document.snapshot();
    let docket = document.row(id(1)?).ok_or("docket")?.to_row();
    snapshot.rows.push(docket);
    let project = snapshot.rows.first_mut().ok_or("project")?;
    project.order.extend([id(1)?, id(3)?]);
    let wrong = Row {
        id: id(3)?,
        own: Own::Asset {
            fingerprint: [1; 32],
            label: String::new(),
        },
        order: vec![],
    };
    snapshot.rows.push(wrong.clone());
    snapshot.rows.push(wrong);
    snapshot.counter = 3;
    let expected = vec![
        finding(Broken::IdentityTwice, &[id(1)?]),
        finding(Broken::IdentityTwice, &[id(3)?]),
        finding(Broken::PointsToWrongKind, &[id(0)?, id(3)?]),
        finding(Broken::InTwoLists, &[id(1)?]),
        finding(Broken::NameTwice, &[id(1)?, id(1)?]),
    ];
    assert_eq!(Document::open(snapshot.clone()), Err(expected.clone()));
    snapshot.rows.reverse();
    assert_eq!(Document::open(snapshot), Err(expected));
    Ok(())
}

#[test]
fn live_order_and_transport_agree_across_insert_remove_move_and_replay() -> Result<(), String> {
    let mut document = start()?;
    let mut expected = Vec::new();
    let owner = id(1)?;
    for (step, number) in (3..35).enumerate() {
        let place = match step % 3 {
            0 => 0,
            1 => expected.len(),
            _ => expected.len() / 2,
        };
        let (changed, _) = done(&document, Change::AddPage(owner, place, page()?))?;
        expected.insert(place, id(number)?);
        document = changed;
    }
    let old = document.clone();
    let old_members = expected.clone();
    let untouched = *expected.first().ok_or("page")?;
    for step in 0usize..24 {
        let from = step.saturating_mul(5) % expected.len();
        let moved = expected.remove(from);
        let to = step.saturating_mul(7) % expected.len().saturating_add(1);
        expected.insert(to, moved);
        if from != to {
            document = done(&document, Change::MovePage(moved, to))?.0;
        }
    }
    let list = document.row(owner).ok_or("docket")?;
    assert_eq!(list.order().collect::<Vec<_>>(), expected);
    assert_eq!(list.to_row().order, expected);
    let old_list = old.row(owner).ok_or("old docket")?;
    assert_eq!(old_list.order().collect::<Vec<_>>(), old_members);
    assert!(std::ptr::eq(
        old.row(untouched).ok_or("old page")?,
        document.row(untouched).ok_or("page")?
    ));
    let place = 3;
    let earlier = expected.get(place..9).ok_or("run")?.to_vec();
    let new: Vec<_> = earlier.iter().copied().rev().collect();
    let writes = [Write::List {
        id: owner,
        list: 1,
        place,
        earlier,
        new: new.clone(),
    }];
    expected.splice(place..9, new);
    let changed = document
        .replay(&writes, Direction::Forward)
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(changed.pages().collect::<Vec<_>>(), expected);
    assert_eq!(changed.replay(&writes, Direction::Backward), Ok(document));
    let reopened = Document::open(changed.snapshot()).map_err(|error| format!("{error:?}"))?;
    assert_eq!(reopened, changed);
    Ok(())
}

fn owner_alternatives(
    first: usize,
    second: Option<usize>,
    other: usize,
) -> Result<verity_document::Snapshot, String> {
    let main = Identity::STARTING_DOCKET;
    let (doc, _) = done(&start()?, Change::AddPage(main, 0, page()?))?;
    let (doc, _) = done(&doc, Change::AddDocket(docket("Second"), 1))?;
    let page = id(3)?;
    let competing = id(4)?;
    let mut snapshot = doc.snapshot();
    for row in &mut snapshot.rows {
        if row.id == main {
            row.order = vec![page; other];
        }
        if row.id == competing {
            row.order = vec![page; first];
        }
    }
    let alternative = match second {
        Some(count) => Row {
            id: competing,
            own: Own::Docket(docket("Alternative")),
            order: vec![page; count],
        },
        None => Row {
            id: competing,
            own: Own::Asset {
                fingerprint: [2; 32],
                label: String::new(),
            },
            order: vec![],
        },
    };
    snapshot.rows.push(alternative);
    Ok(snapshot)
}

#[test]
fn duplicate_owner_candidates_contribute_their_minimum_number_of_memberships() -> Result<(), String>
{
    for (first, second, other, extra) in [
        (1, Some(0), 1, None),
        (1, Some(1), 0, None),
        (1, Some(1), 1, Some(Broken::InTwoLists)),
        (3, Some(1), 0, None),
        (3, Some(2), 0, Some(Broken::InTwoLists)),
        (0, Some(0), 0, Some(Broken::InNoList)),
        (0, Some(0), 2, Some(Broken::InTwoLists)),
        (2, None, 1, None),
        (2, None, 0, None),
        (0, None, 0, Some(Broken::InNoList)),
    ] {
        let mut snapshot = owner_alternatives(first, second, other)?;
        let mut expected = vec![finding(Broken::IdentityTwice, &[id(4)?])];
        if let Some(kind) = extra {
            expected.push(finding(kind, &[id(3)?]));
        }
        assert_eq!(Document::open(snapshot.clone()), Err(expected.clone()));
        snapshot.rows.reverse();
        assert_eq!(Document::open(snapshot), Err(expected));
    }
    Ok(())
}
