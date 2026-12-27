use super::*;
use page_order::Sequence;
use pages::Action::*;
use serde_json::json;

const INVALID: &str = "Invalid page sequence";

fn seq(pages: &[usize], removed: &[usize]) -> Sequence {
    Sequence {
        pages: pages.to_vec(),
        removed: removed.to_vec(),
    }
}

fn cover(b: &mut Book, s: Option<Sequence>) -> (R<()>, R<Vec<usize>>) {
    b.work.doc.pages[0].sequence = s;
    (
        page_order::validate(&b.work.doc, &b.work.doc.pages[0]),
        page_order::initial(&b.work.doc),
    )
}

#[test]
fn cl01_initial_absent_uses_default_and_present_uses_saved_pages() -> R<()> {
    let cap = capture()?;
    let (mut b, _e) = Book::tideline(&cap)?;
    assert!(Sequence::default() == seq(&[0, 1, 2, 3, 4, 5, 6, 7], &[]));
    let (valid, order) = cover(&mut b, None);
    assert_eq!((valid, order), (Ok(()), Ok((0..8).collect())));
    let (valid, order) = cover(&mut b, Some(seq(&[7, 0, 3], &[1, 5])));
    assert_eq!((valid, order), (Ok(()), Ok(vec![7, 0, 3])));
    let last = b.work.doc.pages.len() - 1;
    let rest: Vec<_> = (0..last).collect();
    let (valid, order) = cover(&mut b, Some(seq(&[last], &rest)));
    assert_eq!((valid, order), (Ok(()), Ok(vec![last])));
    Ok(())
}

#[test]
fn cl01_delete_and_move_survive_save_and_reopen() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    for n in [3, 1] {
        a.visit(n)?;
        a.page_action(Delete)?;
    }
    a.page_action(Move(5, 0, false))?;
    let expected = seq(&[5, 0, 2, 4, 6, 7], &[3, 1]);
    let path = transform_dir()?.join("cl01.v11");
    let b = a.book.as_mut().unwrap();
    assert!(b.work.doc.pages[0].sequence.as_ref() == Some(&expected));
    assert_eq!(b.work.paging.order, expected.pages);
    b.write(&a.editor, &path)?;
    drop(a);
    let (b, _e) = Book::load(&cap, Some(path))?;
    assert_eq!(b.work.doc.pages.len(), 8);
    assert!(b.work.doc.pages[0].sequence.as_ref() == Some(&expected));
    assert!(b.work.doc.pages[1..].iter().all(|p| p.sequence.is_none()));
    assert!(b.work.sequence() == expected);
    assert_eq!(
        page_order::validate(&b.work.doc, &b.work.doc.pages[0]),
        Ok(())
    );
    assert_eq!(page_order::initial(&b.work.doc)?, expected.pages);
    assert_eq!(b.work.paging.order, expected.pages);
    Ok(())
}

#[test]
fn cl01_manual_movement_keeps_removed_and_names_missing_ends() -> R<()> {
    let mut s = seq(&[0, 1, 2, 3], &[9, 4]);
    s.move_manual(3, 1, false)?;
    assert!(s == seq(&[0, 3, 1, 2], &[9, 4]));
    s.move_manual(0, 2, true)?;
    assert!(s == seq(&[3, 1, 2, 0], &[9, 4]));
    s.move_manual(2, 3, false)?;
    assert!(s == seq(&[2, 3, 1, 0], &[9, 4]));
    assert_eq!(s.move_manual(9, 1, true).unwrap_err(), "Missing moved page");
    assert!(s == seq(&[2, 3, 1, 0], &[9, 4]));
    assert_eq!(
        s.move_manual(1, 9, true).unwrap_err(),
        "Missing move target"
    );
    assert_eq!(s.removed, [9, 4]);
    Ok(())
}

#[test]
fn cl01_serialized_fields_are_pages_and_removed_on_the_cover() -> R<()> {
    let saved = seq(&[2, 0], &[1]);
    let value = ok(serde_json::to_value(&saved))?;
    assert_eq!(value, json!({"pages": [2, 0], "removed": [1]}));
    assert!(ok(serde_json::from_value::<Sequence>(value.clone()))? == saved);
    assert_eq!(
        ok(serde_json::to_value(Sequence::default()))?,
        json!({"pages": [0, 1, 2, 3, 4, 5, 6, 7], "removed": []})
    );
    for partial in [json!({"pages": [0]}), json!({"removed": []}), json!([0])] {
        assert!(serde_json::from_value::<Sequence>(partial).is_err());
    }
    let cap = capture()?;
    let (mut b, _e) = Book::tideline(&cap)?;
    b.work.doc.pages[0].sequence = None;
    let absent = ok(serde_json::to_value(&b.work.doc.pages[0]))?;
    assert!(absent.get("sequence").is_none());
    b.work.doc.pages[0].sequence = Some(saved.clone());
    let mut present = ok(serde_json::to_value(&b.work.doc.pages[0]))?;
    assert_eq!(present.get("sequence"), Some(&value));
    let page: Page = ok(serde_json::from_value(present.clone()))?;
    assert!(page.sequence == Some(saved));
    present.as_object_mut().unwrap().remove("sequence");
    assert_eq!(present, absent);
    Ok(())
}

#[test]
fn cl01_invalid_cover_sequences_share_one_exact_error() -> R<()> {
    let cap = capture()?;
    let (mut b, _e) = Book::tideline(&cap)?;
    let n = b.work.doc.pages.len();
    for (name, bad) in [
        ("empty", seq(&[], &[])),
        ("empty with removed", seq(&[], &[0, 1])),
        ("repeated page", seq(&[0, 1, 0], &[])),
        ("repeated removed", seq(&[0], &[2, 2])),
        ("page out of range", seq(&[0, n], &[])),
        ("removed out of range", seq(&[0], &[n])),
        ("far out of range", seq(&[usize::MAX], &[])),
        ("overlap", seq(&[0, 1], &[1])),
    ] {
        let (valid, order) = cover(&mut b, Some(bad));
        assert_eq!(valid.unwrap_err(), INVALID, "{name}");
        assert_eq!(order.unwrap_err(), INVALID, "{name}");
    }
    Ok(())
}

#[test]
fn cl01_wrong_sheet_is_refused_beside_a_valid_first_page() -> R<()> {
    let cap = capture()?;
    let (mut b, _e) = Book::tideline(&cap)?;
    for first in [None, Some(seq(&[1, 0], &[2]))] {
        let expected = first.clone().unwrap_or_default().pages;
        b.work.doc.pages[0].sequence = first;
        for sheet in [1, b.work.doc.pages.len() - 1] {
            b.work.doc.pages[sheet].sequence = Some(Sequence::default());
            let wrong = page_order::validate(&b.work.doc, &b.work.doc.pages[sheet]);
            assert_eq!(wrong.unwrap_err(), INVALID, "sheet {sheet}");
            assert_eq!(
                page_order::validate(&b.work.doc, &b.work.doc.pages[0]),
                Ok(())
            );
            assert_eq!(page_order::initial(&b.work.doc)?, expected);
            b.work.doc.pages[sheet].sequence = None;
            assert_eq!(
                page_order::validate(&b.work.doc, &b.work.doc.pages[sheet]),
                Ok(())
            );
        }
    }
    Ok(())
}
