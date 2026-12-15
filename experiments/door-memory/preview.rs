//! Run one mode and size per fresh process from the project root.
use std::{env, hint::black_box, path::Path, time::Instant};
use verity_document::Identity;
use verity_door::{Capture, Choice, DraftChange as Change};
use verity_record::TrialOutcome;
fn main() {
    let pairs: usize = env::args().nth(1).unwrap().parse().unwrap();
    let mode = env::var("PROBE").unwrap();
    let path = Path::new("crates/record/tests/fixtures/atlas.bin");
    let book = Capture::open(path).unwrap();
    let decision = book.decision(book.revision().unwrap()).unwrap();
    let mut group = book.group(decision).unwrap();
    let docket = group.draft().original(Identity::STARTING_DOCKET).unwrap();
    let start = Instant::now();
    let text = env::var("TEXT").unwrap_or_else(|_| "\u{1f35c}".repeat(4_000));
    group = group.apply(Change::SetTitle(text.clone())).unwrap();
    group = group.apply(Change::SetAuthor(text)).unwrap();
    for index in 0..pairs {
        let (name, tag) = if index % 2 == 0 {
            ("D0", "de")
        } else {
            ("D1", "en")
        };
        group = group
            .apply(Change::RenameDocket(&docket, name.into()))
            .unwrap();
        group = group.apply(Change::SetLanguage(tag.into())).unwrap();
    }
    let preview = group.finish();
    let count = preview.members().len();
    assert_eq!(count, 2 + 2 * pairs);
    if mode == "visit" || mode == "borrow" {
        let mut seen = 0;
        let mut accept = |write: &verity_document::Write| {
            black_box(write);
            seen += 1;
        };
        if mode == "visit" {
            preview.visit_writes(&mut accept);
        } else {
            preview.writes().for_each(&mut accept);
        }
        assert_eq!(seen, count);
        black_box(&preview);
        println!("{pairs} pairs {mode} {:?}", start.elapsed());
        return;
    }
    assert!(matches!(mode.as_str(), "preview" | "trial" | "select"));
    if mode == "preview" {
        black_box(&preview);
        println!("{pairs} pairs preview {:?}", start.elapsed());
        return;
    }
    let trial = if mode == "select" {
        let proposal = preview
            .propose(vec![Choice {
                label: "All".into(),
                through: count,
                requires: vec![],
            }])
            .unwrap();
        let chosen = proposal.select(Some(&book), &[], &[true]).unwrap().finish();
        let result = chosen.trial_group(path, 1, None);
        black_box((&proposal, &chosen));
        result
    } else {
        preview.trial_group(path, 1, None)
    };
    let verdict = match trial.unwrap().outcome {
        TrialOutcome::Ready(_) => "ready".to_owned(),
        other => format!("{other:?}"),
    };
    println!("{pairs} pairs {verdict} {:?}", start.elapsed());
}
