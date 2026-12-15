//! Compare direct Document construction with Door, on the same opening.
//! Used by: the 3A construction experiment, outside product builds.
use std::{
    path::Path,
    time::{Duration, Instant},
};
use verity_document::{Change, Document, Identity, Outcome, PageSize, Write};
use verity_door::{Capture, DraftChange as Edit, Facts, Question};
use verity_numbers::length::Length;

const FIRST: Identity = Identity::STARTING_DOCKET;
fn style() -> Identity {
    Identity::new(8).unwrap()
}
fn size() -> PageSize {
    PageSize {
        width: Length::new(30_240_000).unwrap(),
        height: Length::new(42_768_000).unwrap(),
    }
}

fn direct(start: &Document, n: usize) -> (Duration, Vec<(Identity, Identity)>) {
    let then = Instant::now();
    let mut doc = start.clone();
    let mut pages = Vec::with_capacity(n);
    for pos in 3..n + 3 {
        let Outcome::Done(next, writes, _) =
            doc.apply(Change::AddPage(FIRST, pos, size())).unwrap()
        else {
            panic!()
        };
        pages.push(
            writes
                .into_iter()
                .find_map(|w| {
                    if let Write::Made(row) = w {
                        Some(row.id)
                    } else {
                        None
                    }
                })
                .unwrap(),
        );
        doc = next;
    }
    let Outcome::Done(done, _, _) = doc.apply(Change::LinkFormat(pages, Some(style()))).unwrap()
    else {
        panic!()
    };
    let elapsed = then.elapsed();
    let rows = done
        .pages()
        .filter(|&p| done.page_format(p).unwrap() == Some(style()))
        .map(|p| (p, style()))
        .collect();
    (elapsed, rows)
}

fn through(capture: &Capture, n: usize) -> (Duration, Vec<(Identity, Identity)>) {
    let then = Instant::now();
    let mut draft = capture.draft(capture.revision().unwrap()).unwrap();
    let docket = draft.original(FIRST).unwrap();
    let format = draft.original(style()).unwrap();
    for pos in 3..n + 3 {
        draft = draft.apply(Edit::AddPage(&docket, pos, size())).unwrap();
    }
    let pages = (1..=n)
        .map(|i| draft.made(i, 1).unwrap())
        .collect::<Vec<_>>();
    let done = draft
        .apply(Edit::LinkFormat(&pages, Some(&format)))
        .unwrap();
    let elapsed = then.elapsed();
    let ids = [style()];
    assert_eq!(
        done.ask(&done.state(), Question::CountFormatUsers(&ids)),
        Ok(Facts::UserCount(n + 3))
    );
    let Facts::Users(rows) = done
        .ask(&done.state(), Question::FormatUsers(&ids))
        .unwrap()
    else {
        panic!()
    };
    (elapsed, rows)
}

fn main() {
    let path = Path::new("crates/door/tests/fixtures/shared.bin");
    let doc = verity_record::open_file(path).unwrap().document;
    assert_eq!(doc.row(FIRST).unwrap().order().count(), 3);
    let capture = Capture::open(path).unwrap();
    println!("added pages,Document median us,Door median us");
    for n in [64, 400, 1600, 3200, 16384] {
        let mut a = Vec::new();
        let mut b = Vec::new();
        for i in 0..12 {
            let (x, y) = if i % 2 == 0 {
                (direct(&doc, n), through(&capture, n))
            } else {
                let y = through(&capture, n);
                (direct(&doc, n), y)
            };
            assert_eq!(x.1, y.1);
            if i >= 2 {
                a.push(x.0);
                b.push(y.0);
            }
        }
        a.sort_unstable();
        b.sort_unstable();
        println!(
            "{n},{},{}",
            ((a[4] + a[5]) / 2).as_micros(),
            ((b[4] + b[5]) / 2).as_micros()
        );
    }
}
