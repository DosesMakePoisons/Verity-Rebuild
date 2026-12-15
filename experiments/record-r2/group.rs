//! Run each size in a fresh process. See docs/handoffs/DOOR_R2_TRIAL.md.
use std::{env, path::Path, time::Instant};
use verity_document::{Change, Identity};
use verity_record::{EditBasis, GroupEdit, TrialOutcome, open_file};

fn main() {
    let pairs: usize = env::args().nth(1).unwrap().parse().unwrap();
    let path = Path::new("crates/record/tests/fixtures/atlas.bin");
    let state = open_file(path).unwrap();
    let basis = EditBasis {
        project: state.project,
        report: &state.report,
    };
    let text = "\u{1f35c}".repeat(4_000);
    let mut commands = vec![Change::SetTitle(text.clone()), Change::SetAuthor(text)];
    for index in 0..pairs {
        let (name, tag) = if index % 2 == 0 {
            ("D0", "de")
        } else {
            ("D1", "en")
        };
        commands.push(Change::RenameDocket(Identity::STARTING_DOCKET, name.into()));
        commands.push(Change::SetLanguage(tag.into()));
    }
    let group = GroupEdit {
        expected: state.report.state_at.unwrap(),
        actor: 1,
        time: None,
        commands,
        worked_from: vec![],
    };
    let start = Instant::now();
    let result = basis.trial_group(path, group);
    let elapsed = start.elapsed();
    let verdict = match result {
        Ok(trial) => match trial.outcome {
            TrialOutcome::Ready(_) => "ready".into(),
            other => format!("{other:?}"),
        },
        Err(error) => error.refusal.name.to_owned(),
    };
    println!("{pairs} pairs {verdict} {elapsed:?}");
}
