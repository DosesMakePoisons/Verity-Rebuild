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
    use super::fixtures::{SECTIONS, book};
    use verity_document::{Document, Own};

    let book = book()?;
    let reopened = Document::open(book.snapshot()).map_err(|e| format!("{e:?}"))?;
    assert_eq!(reopened.pages().count(), 30);
    assert_eq!(reopened.dockets().count(), 6);
    assert!(book.pages().eq(reopened.pages()));
    let mut rows = Vec::new();
    for (id, (name, count, number)) in reopened.dockets().zip(SECTIONS) {
        let docket = reopened.row(id).ok_or("missing docket after reopen")?;
        let Own::Docket(facts) = &docket.own else {
            return Err("wrong row kind".into());
        };
        assert_eq!(facts.name, name);
        assert_eq!(
            facts.pagination.numbering,
            verity_document::Numbering::Start(number)
        );
        assert_eq!(docket.order().count(), count);
        assert_eq!(facts.pagination.facing.spread_pages(0, count), Some((0, 0)));
        rows.push(facts.pagination.facing.spread_count(count));
    }
    assert_eq!(rows, [2, 2, 4, 5, 4, 3]);
    Ok(())
}
