//! Facing restarts within each docket, independently of the printed folio.
use verity_document::Facing::{FirstLeft, FirstRight, Single};

#[test]
fn covers_pairs_and_trailing_singletons() {
    assert_eq!(FirstRight.spread_pages(0, 4), Some((0, 0)));
    assert_eq!(FirstRight.spread_pages(1, 4), Some((1, 2)));
    assert_eq!(FirstRight.spread_pages(2, 4), Some((3, 3)));
    assert_eq!(FirstLeft.spread_pages(0, 3), Some((0, 1)));
    assert_eq!(FirstLeft.spread_pages(1, 3), Some((2, 2)));
    assert_eq!(Single.spread_pages(2, 4), Some((2, 2)));
}

#[test]
fn each_docket_covers_every_page_once_in_reading_order() {
    for mode in [Single, FirstRight, FirstLeft] {
        for count in [0, 1, 2, 3, 4, 5, 6, 8, 9, 30, 129] {
            check_spreads(mode, count);
        }
    }
}

fn check_spreads(mode: verity_document::Facing, count: usize) {
    let spreads = mode.spread_count(count);
    let positions: Vec<_> = (0..spreads)
        .filter_map(|row| mode.spread_pages(row, count))
        .flat_map(|(a, b)| a..=b)
        .collect();
    assert_eq!(positions, (0..count).collect::<Vec<_>>());
    assert!((0..count).all(|i| {
        mode.spread_pages(mode.spread_index(i), count)
            .is_some_and(|(a, b)| (a..=b).contains(&i))
    }));
    assert_eq!(mode.spread_pages(spreads, count), None);
    assert_eq!(mode.spread_pages(usize::MAX, count), None);
}

#[test]
fn six_docket_book_reopens_with_independent_spreads() -> Result<(), String> {
    use super::pages::{done, page, start};
    use verity_document::{Change, DocketFacts, Document, Identity, Own};

    let mut book = done(
        &start()?,
        Change::RenameDocket(Identity::STARTING_DOCKET, "Front matter".into()),
    )?
    .0;
    let sections = [
        ("Front matter", 2, 1),
        ("Normal Math", 3, 1),
        ("Intended Math", 6, 4),
        ("Failure Math", 8, 10),
        ("Fix Math", 6, 18),
        ("Back matter", 5, 24),
    ];
    for (index, (name, count, first_number)) in sections.into_iter().enumerate() {
        if index != 0 {
            let facts = DocketFacts {
                name: name.into(),
                facing: FirstRight,
                first_number,
            };
            book = done(&book, Change::AddDocket(facts, index))?.0;
        }
        let owner = book.dockets().nth(index).ok_or("missing docket")?;
        for at in 0..count {
            book = done(&book, Change::AddPage(owner, at, page()?))?.0;
        }
    }
    let reopened = Document::open(book.snapshot()).map_err(|e| format!("{e:?}"))?;
    assert_eq!(reopened.pages().count(), 30);
    assert_eq!(reopened.dockets().count(), 6);
    assert!(book.pages().eq(reopened.pages()));
    let mut rows = Vec::new();
    for (id, (name, count, number)) in reopened.dockets().zip(sections) {
        let docket = reopened.row(id).ok_or("missing docket after reopen")?;
        let Own::Docket(facts) = &docket.own else {
            return Err("wrong row kind".into());
        };
        assert_eq!(facts.name, name);
        assert_eq!(facts.first_number, number);
        assert_eq!(docket.order().count(), count);
        assert_eq!(facts.facing.spread_pages(0, count), Some((0, 0)));
        rows.push(facts.facing.spread_count(count));
    }
    assert_eq!(rows, [2, 2, 4, 5, 4, 3]);
    Ok(())
}
