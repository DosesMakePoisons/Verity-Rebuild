//! Document 4.13, Brk 7. Group repeated values independently of input order.
//! Used by the Document cases.

use super::finding;
use super::pages::{id, start};
use verity_document::{Broken, Direction, Document, Own, ReplayError, Row, Write};

fn asset(number: u64, byte: u8) -> Result<Row, String> {
    Ok(Row {
        id: id(number)?,
        own: Own::Asset {
            fingerprint: [byte; 32],
            label: String::new(),
        },
        order: Vec::new(),
    })
}

#[test]
fn a_name_group_keeps_each_occurrence_and_uses_the_published_sentence() -> Result<(), String> {
    let mut saved = start()?.snapshot();
    let row = saved.rows.get(1).ok_or("starting docket")?.clone();
    saved.rows.extend([row.clone(), row]);
    let expected = vec![
        finding(Broken::IdentityTwice, &[id(1)?]),
        finding(Broken::NameTwice, &[id(1)?, id(1)?, id(1)?]),
    ];
    assert_eq!(Document::open(saved), Err(expected));
    assert_eq!(Broken::NameTwice.name(), "name_twice");
    assert_eq!(
        Broken::NameTwice.sentence(),
        "More than one entry has this name."
    );
    Ok(())
}

#[test]
fn one_group_per_fingerprint_even_when_holder_lists_coincide() -> Result<(), String> {
    let mut saved = start()?.snapshot();
    saved.counter = 10;
    // The lowest fingerprint has the highest holders. The last group repeats one row.
    for (number, byte) in [(10, 1), (7, 2), (3, 3), (9, 1), (7, 3), (3, 2), (3, 3)] {
        saved.rows.push(asset(number, byte)?);
    }
    let expected = vec![
        finding(Broken::IdentityTwice, &[id(3)?]),
        finding(Broken::IdentityTwice, &[id(7)?]),
        finding(Broken::BytesAlreadyHeld, &[id(3)?, id(7)?]),
        finding(Broken::BytesAlreadyHeld, &[id(3)?, id(7)?]),
        finding(Broken::BytesAlreadyHeld, &[id(9)?, id(10)?]),
    ];
    for _ in 0..saved.rows.len() {
        assert_eq!(Document::open(saved.clone()), Err(expected.clone()));
        saved.rows.rotate_left(1);
    }
    Ok(())
}

#[test]
fn replay_groups_all_holders_in_both_directions_and_keeps_the_input() -> Result<(), String> {
    let document = start()?;
    let before = document.snapshot();
    let rows = [asset(5, 1)?, asset(3, 1)?, asset(4, 1)?];
    let expected = vec![finding(Broken::BytesAlreadyHeld, &[id(3)?, id(4)?, id(5)?])];
    let forward = rows.clone().map(Write::Made);
    let backward = rows.map(Write::Removed);
    for (writes, direction) in [
        (forward, Direction::Forward),
        (backward, Direction::Backward),
    ] {
        assert_eq!(
            document.replay(&writes, direction),
            Err(ReplayError::Broken(expected.clone()))
        );
        assert_eq!(document.snapshot(), before);
    }
    Ok(())
}

#[test]
fn four_thousand_assets_share_one_finding() -> Result<(), String> {
    // Catch a return to pair reporting before building the large fixture.
    for last in [5, 4_002] {
        let mut saved = start()?.snapshot();
        saved.counter = last;
        let holders = (3..=last).map(id).collect::<Result<Vec<_>, _>>()?;
        for number in (3..=last).rev() {
            saved.rows.push(asset(number, 7)?);
        }
        let expected = finding(Broken::BytesAlreadyHeld, &holders);
        assert_eq!(Document::open(saved), Err(vec![expected]));
    }
    Ok(())
}
