//! Replay of every short group against a flat copy of its writes, opened as a whole document.
//!
//! Used by: the Document builder cases.

use super::pages::{docket, fixture, id, length};
use std::collections::BTreeMap;
use std::mem::discriminant;
use std::slice;
use verity_document::{
    Direction, Document, Identity, Own, PageFacts, PageFormat, PageSize, Refusal, ReplayError, Row,
    Snapshot, Write,
};

fn row(number: u64, own: Own, order: &[u64]) -> Result<Row, String> {
    Ok(Row {
        id: id(number)?,
        own,
        order: order.iter().map(|&n| id(n)).collect::<Result<_, _>>()?,
    })
}

fn page(working: Option<u64>) -> Result<Own, String> {
    Ok(Own::Page(PageFacts {
        role: verity_document::PageRole::Authored,
        size: PageSize {
            width: length(1)?,
            height: length(1)?,
        },
        working: working.map(id).transpose()?,
    }))
}

fn format(original: Option<u64>, border_width: i64) -> Result<Own, String> {
    Ok(Own::Format {
        original: original.map(id).transpose()?,
        definition: PageFormat {
            border_width: length(border_width)?,
        },
    })
}

fn original(asset: u64, hidden: bool) -> Result<Own, String> {
    Ok(Own::Original {
        asset: id(asset)?,
        hidden,
    })
}

fn asset(byte: u8) -> Own {
    Own::Asset {
        fingerprint: [byte; 32],
        label: String::new(),
    }
}

/// Dockets 3 and 4, with identity 1 spent. Page 5 uses format 8, made from original 9 of asset 10.
fn start() -> Result<Snapshot, String> {
    let input = fixture()?;
    Ok(Snapshot {
        counter: 11,
        rows: vec![
            row(0, Own::Project(input.project), &[3, 4])?,
            row(2, Own::Style(input.style), &[])?,
            row(3, Own::Docket(docket("One")), &[5, 6])?,
            row(4, Own::Docket(docket("Two")), &[7])?,
            row(5, page(Some(8))?, &[])?,
            row(6, page(None)?, &[])?,
            row(7, page(None)?, &[])?,
            row(8, format(Some(9), 1)?, &[])?,
            row(9, original(10, false)?, &[])?,
            row(10, asset(10), &[])?,
            row(11, asset(11), &[])?,
        ],
    })
}

fn list(owner: u64, place: usize, earlier: &[u64], new: &[u64]) -> Result<Write, String> {
    let numbers = |items: &[u64]| items.iter().map(|&n| id(n)).collect::<Result<_, _>>();
    Ok(Write::List {
        id: id(owner)?,
        list: 1,
        place,
        earlier: numbers(earlier)?,
        new: numbers(new)?,
    })
}

fn own(number: u64, earlier: Own, new: Own) -> Result<Write, String> {
    Ok(Write::Own {
        id: id(number)?,
        earlier,
        new,
    })
}

fn list_writes() -> Result<Vec<Write>, String> {
    Ok(vec![
        list(3, 0, &[5], &[])?,
        list(3, 0, &[], &[5])?,
        list(4, 0, &[], &[5])?,
        list(3, 0, &[5], &[6])?,
        list(3, 0, &[5, 7], &[])?,
        list(3, 0, &[], &[1])?,
        list(3, 3, &[], &[6])?,
        list(0, 0, &[], &[12])?,
        list(5, 0, &[], &[])?,
        Write::List {
            id: id(3)?,
            list: 2,
            place: 0,
            earlier: vec![],
            new: vec![],
        },
    ])
}

fn row_writes() -> Result<Vec<Write>, String> {
    Ok(vec![
        Write::Made(row(1, page(None)?, &[])?),
        Write::Made(row(12, page(None)?, &[])?),
        Write::Made(row(12, format(Some(10), 1)?, &[])?),
        Write::Made(row(12, asset(11), &[])?),
        Write::Removed(row(5, page(Some(8))?, &[])?),
        Write::Removed(row(5, page(None)?, &[])?),
        Write::Made(row(5, page(None)?, &[])?),
        Write::Made(row(5, page(Some(99))?, &[])?),
        Write::Removed(row(4, Own::Docket(docket("Two")), &[])?),
        Write::Removed(row(8, format(Some(9), 1)?, &[])?),
        Write::Made(row(8, page(None)?, &[])?),
        Write::Removed(row(9, original(10, false)?, &[])?),
        Write::Made(row(9, original(11, false)?, &[])?),
        Write::Removed(row(10, asset(10), &[])?),
        own(5, page(Some(8))?, page(Some(99))?)?,
        own(5, page(Some(8))?, page(Some(10))?)?,
        own(5, page(Some(8))?, asset(1))?,
        own(5, page(None)?, page(Some(8))?)?,
        own(8, format(Some(9), 1)?, format(Some(9), -1)?)?,
        own(8, format(Some(9), 1)?, format(Some(10), 1)?)?,
        own(9, original(10, false)?, original(10, true)?)?,
        own(9, original(10, false)?, original(11, false)?)?,
        own(4, Own::Docket(docket("Two")), Own::Docket(docket("One")))?,
        own(11, asset(11), asset(10))?,
    ])
}

/// The state after one write, or `None` where Gen 5 says the write does not fit.
fn put(
    state: &Snapshot,
    bound: &mut BTreeMap<Identity, Identity>,
    write: &Write,
) -> Option<Snapshot> {
    let mut after = state.clone();
    match write {
        Write::Made(row) => {
            let is_held = after.rows.iter().any(|held| held.id == row.id);
            let is_rebound = matches!(&row.own, Own::Original { asset, .. }
                if bound.get(&row.id).is_some_and(|old| old != asset));
            (!is_held && !is_rebound).then_some(())?;
            after.counter = after.counter.max(row.id.value());
            after.rows.push(row.clone());
        }
        Write::Removed(row) => {
            let place = after.rows.iter().position(|held| held == row)?;
            after.rows.remove(place);
            if let Own::Original { asset, .. } = &row.own {
                bound.insert(row.id, *asset);
            }
        }
        Write::Own { id, earlier, new } => {
            let row = after.rows.iter_mut().find(|row| row.id == *id)?;
            let is_allowed = match (earlier, new) {
                (Own::Original { asset: old, .. }, Own::Original { asset, .. }) => old == asset,
                _ => discriminant(earlier) == discriminant(new),
            };
            (row.own == *earlier && is_allowed).then_some(())?;
            row.own.clone_from(new);
        }
        Write::List {
            id,
            list,
            place,
            earlier,
            new,
        } => {
            let row = after.rows.iter_mut().find(|row| row.id == *id)?;
            (*list == 1 && matches!(row.own, Own::Project(_) | Own::Docket(_))).then_some(())?;
            let run = *place..place.checked_add(earlier.len())?;
            (row.order.get(run.clone())? == earlier).then_some(())?;
            row.order.splice(run, new.iter().copied());
        }
    }
    Some(after)
}

fn inverse(write: &Write) -> Write {
    match write.clone() {
        Write::Made(row) => Write::Removed(row),
        Write::Removed(row) => Write::Made(row),
        Write::Own { id, earlier, new } => Write::Own {
            id,
            earlier: new,
            new: earlier,
        },
        Write::List {
            id,
            list,
            place,
            earlier,
            new,
        } => Write::List {
            id,
            list,
            place,
            earlier: new,
            new: earlier,
        },
    }
}

const fn target(write: &Write) -> Identity {
    match write {
        Write::Made(row) | Write::Removed(row) => row.id,
        Write::Own { id, .. } | Write::List { id, .. } => *id,
    }
}

/// Writes that fit in this order, the flat state they leave and the assets of removed originals.
struct Group {
    writes: Vec<Write>,
    state: Snapshot,
    bound: BTreeMap<Identity, Identity>,
}

/// Replays `group` with one more write in both directions. Returns the longer group if it fits.
fn extended(document: &Document, group: &Group, write: &Write) -> Option<Group> {
    let mut bound = group.bound.clone();
    let after = put(&group.state, &mut bound, write);
    let writes = [&group.writes, slice::from_ref(write)].concat();
    let expected = match &after {
        Some(after) => Document::open(after.clone()).map_err(ReplayError::Broken),
        None => Err(ReplayError::Refused(Refusal::DoesNotFit(target(write)))),
    };
    let forward = document.replay(&writes, Direction::Forward);
    assert_eq!(forward, expected, "{writes:?}");
    let undo: Vec<_> = writes.iter().rev().map(inverse).collect();
    let backward = document.replay(&undo, Direction::Backward);
    assert_eq!(backward, expected, "backward {undo:?}");
    after.map(|state| Group {
        writes,
        state,
        bound,
    })
}

#[test]
fn every_short_group_agrees_with_opening_its_final_state() -> Result<(), String> {
    let state = start()?;
    let document = Document::open(state.clone()).map_err(|found| format!("{found:?}"))?;
    let writes = [list_writes()?, row_writes()?].concat();
    let mut groups = vec![Group {
        writes: vec![],
        state,
        bound: BTreeMap::new(),
    }];
    for _ in 0..3 {
        groups = groups
            .iter()
            .flat_map(|group| writes.iter().map(move |write| (group, write)))
            .filter_map(|(group, write)| extended(&document, group, write))
            .collect();
    }
    let is_sound = |group: &&Group| Document::open(group.state.clone()).is_ok();
    let sound = groups.iter().filter(is_sound).count();
    assert!(sound >= 20, "{sound} of {} groups are sound", groups.len());
    Ok(())
}
