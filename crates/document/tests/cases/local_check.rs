//! Groups whose writes look harmless one by one, for decision 39(d): replay refuses exactly
//! what opening the whole state refuses.
//!
//! Used by: the Document builder cases.

use super::finding;
use super::pages::{docket, done, id, length, page, start};
use verity_document::{
    Broken, Change, Direction, Document, Finding, Own, PageFacts, PageFormat, ReplayError, Row,
    Write,
};

type Case = (&'static str, Vec<Write>, Vec<Finding>);

/// Docket 1 lists page 3, which uses format 5. Docket 4 is empty.
fn linked_page() -> Result<Document, String> {
    let (first, _) = done(&start()?, Change::AddPage(id(1)?, 0, page()?))?;
    let (second, _) = done(&first, Change::AddDocket(docket("Other"), 1))?;
    let border_width = length(1)?;
    let (third, _) = done(&second, Change::MakeFormat(PageFormat { border_width }))?;
    Ok(done(&third, Change::LinkFormat(vec![id(3)?], Some(id(5)?)))?.0)
}

fn page_using(format: Option<u64>) -> Result<Own, String> {
    Ok(Own::Page(PageFacts {
        role: verity_document::PageRole::Authored,
        size: page()?,
        working: format.map(id).transpose()?,
    }))
}

fn made(number: u64, own: Own) -> Result<Write, String> {
    Ok(Write::Made(Row {
        id: id(number)?,
        own,
        order: vec![],
    }))
}

fn listed(owner: u64, place: usize, item: u64) -> Result<Write, String> {
    Ok(Write::List {
        id: id(owner)?,
        list: 1,
        place,
        earlier: vec![],
        new: vec![id(item)?],
    })
}

fn all_refused(document: &Document, cases: Vec<Case>) {
    for (name, writes, expected) in cases {
        assert_eq!(
            document.replay(&writes, Direction::Forward),
            Err(ReplayError::Broken(expected)),
            "{name}"
        );
    }
}

#[test]
fn one_own_write_meets_every_rule_about_other_rows() -> Result<(), String> {
    let document = linked_page()?;
    let own = |number, new| -> Result<Write, String> {
        let id = id(number)?;
        let earlier = document.row(id).ok_or("row")?.own.clone();
        Ok(Write::Own { id, earlier, new })
    };
    let cases = vec![
        (
            "a page linked to a docket",
            vec![own(3, page_using(Some(1))?)?],
            vec![finding(Broken::PointsToWrongKind, &[id(1)?, id(3)?])],
        ),
        (
            "a format made from a docket",
            vec![own(
                5,
                Own::Format {
                    original: Some(id(1)?),
                    definition: PageFormat {
                        border_width: length(1)?,
                    },
                },
            )?],
            vec![finding(Broken::PointsToWrongKind, &[id(1)?, id(5)?])],
        ),
        (
            "a docket renamed to a name in use",
            vec![own(4, Own::Docket(docket("Main")))?],
            vec![finding(Broken::NameTwice, &[id(1)?, id(4)?])],
        ),
    ];
    all_refused(&document, cases);
    Ok(())
}

#[test]
fn balanced_writes_meet_every_rule_about_kinds() -> Result<(), String> {
    let document = linked_page()?;
    let format = document.row(id(5)?).ok_or("format")?.to_row();
    let removed = Write::Removed(format.clone());
    let asset = Own::Asset {
        fingerprint: [1; 32],
        label: String::new(),
    };
    let cases = vec![
        (
            "a page made in the project's list",
            vec![listed(0, 2, 6)?, made(6, page_using(None)?)?],
            vec![
                finding(Broken::InNoList, &[id(6)?]),
                finding(Broken::PointsToWrongKind, &[id(0)?, id(6)?]),
            ],
        ),
        (
            "a format made in a docket's list",
            vec![listed(1, 0, 6)?, made(6, format.own)?],
            vec![finding(Broken::PointsToWrongKind, &[id(1)?, id(6)?])],
        ),
        (
            "a linked format replaced by an asset",
            vec![removed.clone(), made(5, asset)?],
            vec![finding(Broken::PointsToWrongKind, &[id(3)?, id(5)?])],
        ),
        (
            "a linked format replaced by a page in no list",
            vec![removed, made(5, page_using(None)?)?],
            vec![
                finding(Broken::InNoList, &[id(5)?]),
                finding(Broken::PointsToWrongKind, &[id(3)?, id(5)?]),
            ],
        ),
    ];
    all_refused(&document, cases);
    Ok(())
}

#[test]
fn equal_list_lengths_do_not_prove_ownership() -> Result<(), String> {
    let (a, _) = done(&start()?, Change::AddPage(id(1)?, 0, page()?))?;
    let (b, _) = done(&a, Change::AddPage(id(1)?, 1, page()?))?;
    let swap = Write::List {
        id: id(1)?,
        list: 1,
        place: 0,
        earlier: vec![id(3)?],
        new: vec![id(4)?],
    };
    let mut invalid = b.snapshot();
    *invalid
        .rows
        .get_mut(1)
        .and_then(|r| r.order.first_mut())
        .ok_or("missing member")? = id(4)?;
    let expected = Document::open(invalid)
        .err()
        .ok_or("accepted duplicate membership")?;
    assert!(expected.contains(&finding(Broken::InNoList, &[id(3)?])));
    assert!(expected.contains(&finding(Broken::InTwoLists, &[id(4)?])));
    assert_eq!(
        b.replay(&[swap], Direction::Forward),
        Err(ReplayError::Broken(expected))
    );
    Ok(())
}

#[test]
fn transfer_across_dockets_checks_the_complete_group_in_both_directions() -> Result<(), String> {
    let (a, _) = done(&start()?, Change::AddDocket(docket("Other"), 1))?;
    let (b, _) = done(&a, Change::AddPage(id(1)?, 0, page()?))?;
    let writes = [
        Write::List {
            id: id(1)?,
            list: 1,
            place: 0,
            earlier: vec![id(4)?],
            new: vec![],
        },
        Write::List {
            id: id(3)?,
            list: 1,
            place: 0,
            earlier: vec![],
            new: vec![id(4)?],
        },
    ];
    let moved = b
        .replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(moved.replay(&writes, Direction::Backward), Ok(b.clone()));
    let missing = Err(ReplayError::Broken(vec![finding(
        Broken::InNoList,
        &[id(4)?],
    )]));
    assert_eq!(b.replay(&writes[..1], Direction::Forward), missing);
    assert_eq!(moved.replay(&writes[1..], Direction::Backward), missing);
    Ok(())
}

#[test]
fn a_recreated_page_requires_a_live_format_even_when_ownership_is_unchanged() -> Result<(), String>
{
    let (d, _) = done(&start()?, Change::AddPage(id(1)?, 0, page()?))?;
    let old = d.row(id(3)?).ok_or("page")?.to_row();
    let new = Row {
        own: Own::Page(PageFacts {
            role: verity_document::PageRole::Authored,
            size: page()?,
            working: Some(id(99)?),
        }),
        ..old.clone()
    };
    let writes = [Write::Removed(old), Write::Made(new)];
    assert_eq!(
        d.replay(&writes, Direction::Forward),
        Err(ReplayError::Broken(vec![finding(
            Broken::PointsToNothing,
            &[id(3)?]
        )]))
    );
    Ok(())
}

#[test]
fn page_changes_keep_every_count_and_reserved_number() -> Result<(), String> {
    let document = linked_page()?;
    let page_row = document.row(id(3)?).ok_or("page")?.to_row();
    let removed = Write::Removed(page_row);
    let twice = Write::List {
        id: id(1)?,
        list: 1,
        place: 0,
        earlier: vec![id(3)?],
        new: vec![id(3)?, id(3)?],
    };
    let cases = vec![
        (
            "a page removed but still listed",
            vec![removed],
            vec![finding(Broken::PointsToNothing, &[id(1)?])],
        ),
        (
            "one listing replaced by two",
            vec![twice],
            vec![finding(Broken::InTwoLists, &[id(3)?])],
        ),
    ];
    all_refused(&document, cases);
    let (vacant, _) = done(&document, Change::DeletePage(id(3)?))?;
    let (vacant, _) = done(&vacant, Change::DeleteDocket(id(1)?))?;
    let remade = vec![listed(4, 0, 1)?, made(1, page_using(None)?)?];
    let reserved = vec![finding(Broken::IdentityOutOfRange, &[id(1)?])];
    all_refused(
        &vacant,
        vec![("the starting docket remade as a page", remade, reserved)],
    );
    Ok(())
}

/// Fig 1. Files are the same only when all 32 bytes agree.
#[test]
fn fingerprints_that_differ_in_any_one_byte_are_two_files() -> Result<(), String> {
    let first = [0; 32];
    let (document, _) = done(&start()?, Change::AddAsset(first, String::new()))?;
    for place in 0..first.len() {
        let mut second = first;
        *second.get_mut(place).ok_or("place")? = 1;
        let asset = Own::Asset {
            fingerprint: second,
            label: String::new(),
        };
        let both = document
            .replay(&[made(4, asset)?], Direction::Forward)
            .map_err(|error| format!("byte {place}: {error:?}"))?;
        assert_eq!(Document::open(both.snapshot()), Ok(both), "byte {place}");
    }
    Ok(())
}
