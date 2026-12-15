//! Compare direct Document construction with Door, on the same opening.
//! Used by: the 3A construction experiment, outside product builds.
use std::{
    path::Path,
    time::{Duration, Instant},
};
use verity_document::{Change, Document, Identity, Outcome, PageSize, Write};
use verity_door::{Capture, Choice, Draft, DraftChange as Edit, Facts, Question};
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
    (elapsed, check(&done, n))
}

fn check(done: &Draft, n: usize) -> Vec<(Identity, Identity)> {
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
    rows
}

fn recorded(capture: &Capture, n: usize) -> (Duration, Duration, Vec<(Identity, Identity)>) {
    let then = Instant::now();
    let decision = capture.decision(capture.revision().unwrap()).unwrap();
    let mut group = capture.group(decision).unwrap();
    let docket = group.draft().original(FIRST).unwrap();
    let format = group.draft().original(style()).unwrap();
    for pos in 3..n + 3 {
        group = group.apply(Edit::AddPage(&docket, pos, size())).unwrap();
    }
    let pages = (1..=n)
        .map(|i| group.draft().made(i, 1).unwrap())
        .collect::<Vec<_>>();
    let done = group
        .apply(Edit::LinkFormat(&pages, Some(&format)))
        .unwrap();
    let built = then.elapsed();
    let rows = check(done.draft(), n);
    let offer = done
        .finish()
        .propose(vec![Choice {
            label: "Add and link".into(),
            through: n + 1,
            requires: vec![],
        }])
        .unwrap();
    let again = Instant::now();
    let full = offer.select(Some(capture), &[], &[true]).unwrap();
    let rebuilt = again.elapsed();
    assert_eq!(check(full.draft(), n), rows);
    (built, rebuilt, rows)
}

fn median(mut times: Vec<Duration>) -> u128 {
    times.sort_unstable();
    ((times[4] + times[5]) / 2).as_micros()
}

fn main() {
    let path = Path::new("crates/door/tests/fixtures/shared.bin");
    let doc = verity_record::open_file(path).unwrap().document;
    assert_eq!(doc.row(FIRST).unwrap().order().count(), 3);
    let capture = Capture::open(path).unwrap();
    println!("added pages,Document median us,Draft median us,Recorded median us,Rebuild median us");
    for n in [64, 400, 1600, 3200, 16384] {
        let mut a = Vec::new();
        let mut b = Vec::new();
        let mut c = Vec::new();
        let mut d = Vec::new();
        for i in 0..12 {
            let (x, y, z) = if i % 2 == 0 {
                (direct(&doc, n), through(&capture, n), recorded(&capture, n))
            } else {
                let z = recorded(&capture, n);
                let y = through(&capture, n);
                (direct(&doc, n), y, z)
            };
            assert_eq!(x.1, y.1);
            assert_eq!(z.2, x.1);
            if i >= 2 {
                a.push(x.0);
                b.push(y.0);
                c.push(z.0);
                d.push(z.1);
            }
        }
        println!(
            "{n},{},{},{},{}",
            median(a),
            median(b),
            median(c),
            median(d)
        );
    }
}
