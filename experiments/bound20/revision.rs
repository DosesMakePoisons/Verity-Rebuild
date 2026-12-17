//! Windows publication review fixture for the isolated Bound20 experiment.
#![forbid(unsafe_code)]
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use verity_door::{Capture, DraftChange, Facts, GroupReview, Question, Replay};
use verity_record::AppendOutcome;

fn check<T, E: std::fmt::Debug>(v: Result<T, E>) -> Result<T, String> {
    v.map_err(|e| format!("{e:?}"))
}

// Only for a host-owned ordinary directory beneath a fixed trusted root.
// The path is selected by the test driver. A pin is not an identity registry.
fn pin(path: &Path, directory: bool) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.read(true).share_mode(3);
    if directory {
        opts.custom_flags(0x02000000);
    }
    opts.open(path)
}

fn seal(head: verity_record::SealedRecord) -> String {
    head.seal.iter().map(|v| format!("{v:02x}")).collect()
}

fn encode(text: &str) -> String {
    text.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

fn run(path: &Path, mode: &str, title: &str) -> Result<(), String> {
    let parent = path.parent().ok_or("no parent")?;
    let _dir = check(pin(parent, true))?;
    if mode == "directory" {
        println!("held");
        check(io::stdout().flush())?;
        check(io::stdin().read_line(&mut String::new()))?;
        return Ok(());
    }
    let _file = check(pin(path, false))?;
    let book = check(Capture::open(path))?;
    let rev = book.revision().ok_or("unavailable")?;
    let answer = check(book.ask(rev, Replay::Complete, Question::Title))?;
    let Facts::Title(current) = answer.facts() else {
        return Err("projection".into());
    };
    let report = book.report();
    if !report.findings.is_empty()
        || report.state_at != report.last_joined
        || report.verified_end != report.captured_len
    {
        return Err("incomplete".into());
    }
    let head = report.state_at.ok_or("missing head")?;
    if mode == "read" {
        use verity_document::{Identity, Own};
        let opened = check(verity_record::open_file(path))?;
        let Some(Own::Project(facts)) = opened.document.row(Identity::PROJECT).map(|r| &r.own)
        else {
            return Err("project".into());
        };
        if opened.report.state_at != Some(head) || facts.title != *current {
            return Err("changed".into());
        }
        println!(
            "read {} {} {} {} {}",
            head.number,
            report.verified_end,
            seal(head),
            encode(current),
            encode(&facts.author)
        );
        return Ok(());
    }
    let mut decision = check(book.decision(rev))?;
    check(decision.use_answer(&answer))?;
    let group = check(book.group(decision))?;
    let group = check(group.apply(DraftChange::SetTitle(title.into())))?;
    let preview = check(group.apply(DraftChange::SetAuthor("Mira".into())))?.finish();
    let GroupReview::Ready(review) = check(preview.review_group(path, 1, Some(712)))? else {
        return Err("not ready".into());
    };
    let expected = review.writes().to_vec();
    println!(
        "ready {} {} {} {} {} {}",
        head.number,
        report.verified_end,
        seal(head),
        encode(title),
        encode("Mira"),
        encode(&path.to_string_lossy())
    );
    check(io::stdout().flush())?;
    let mut line = String::new();
    check(io::stdin().read_line(&mut line))?;
    match line.trim() {
        "confirm" | "lose" => (),
        _ => {
            println!("cancelled");
            return Ok(());
        }
    }
    let started = std::time::Instant::now();
    let prepared = check(review.prepare())?;
    let plan = prepared.attempt();
    println!(
        "plan {} {} {} {}",
        plan.head.number,
        plan.start,
        plan.end,
        seal(plan.head)
    );
    check(io::stdout().flush())?;
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut answer = String::new();
        if io::stdin().read_line(&mut answer).is_ok() {
            let _ = tx.send(answer);
        }
    });
    let Ok(answer) = rx.recv_timeout(std::time::Duration::from_secs(3)) else {
        println!("expired");
        return Ok(());
    };
    if answer.trim_end() != "publish" {
        println!("dropped");
        return Ok(());
    }
    match check(prepared.publish())? {
        AppendOutcome::Accepted {
            change,
            byte_len,
            writes,
            ..
        } if writes == expected
            && change == plan.head
            && byte_len == plan.end
            && change.number == head.number + 1 =>
        {
            if line.trim() == "lose" {
                std::process::exit(42)
            }
            println!(
                "accepted {} {} {}",
                change.number,
                byte_len,
                started.elapsed().as_micros()
            );
            Ok(())
        }
        other => Err(format!("inspect {other:?}")),
    }
}
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 || !matches!(args[1].as_str(), "guard" | "read" | "directory") {
        return Err("arguments".into());
    }
    run(Path::new(&args[2]), &args[1], &args[3])
}
