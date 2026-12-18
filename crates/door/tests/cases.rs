//! Native project and docket reads through the public Door boundary.
//! Used by: cargo test.

use std::path::{Path, PathBuf};
use verity_document::{Identity, PageLinks, PagePlace, PageSource, Refusal};
use verity_door::{Capture, Facts, Question, ReadError, Replay, Revision};
use verity_record::{Coverage, Position, open_file};

#[path = "cases/batch.rs"]
mod batch;

#[path = "cases/decision.rs"]
mod decision;

#[path = "cases/scope.rs"]
mod scope;

#[path = "cases/written.rs"]
mod written;

#[path = "cases/discovery.rs"]
mod discovery;

#[path = "cases/program.rs"]
mod program;

#[path = "cases/draft.rs"]
mod draft;

#[path = "cases/confirmation.rs"]
mod confirmation;

#[path = "cases/trial.rs"]
mod trial;

type Check = Result<(), String>;

fn fixture(name: &str) -> PathBuf {
    Path::new("tests/fixtures").join(format!("{name}.bin"))
}

fn files(name: &str) -> PathBuf {
    Path::new("../record/tests/fixtures").join(format!("{name}.bin"))
}

fn open(path: &Path) -> Result<(Capture, Revision), String> {
    let captured = Capture::open(path).map_err(|error| format!("{error:?}"))?;
    let revision = captured.revision().ok_or("missing applied revision")?;
    Ok((captured, revision))
}

fn id(number: u64) -> Result<Identity, String> {
    Identity::new(number).ok_or_else(|| format!("invalid identity {number}"))
}

#[test]
fn complete_replay_and_missing_bytes_are_independent() -> Check {
    let (capture, revision) = open(&fixture("missing"))?;
    let ids = [id(3)?];
    let question = Question::AssetSources(&ids);
    let answer = capture
        .ask(revision, Replay::Complete, question)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(answer.facts(), &Facts::Sources(vec![]));
    assert_eq!(answer.question(), question);
    let evidence = answer.capture();
    assert_eq!(evidence.coverage(), Coverage::Current);
    assert_eq!(evidence.revision(), Some(revision));
    assert_eq!(evidence.report().state_at, evidence.report().last_joined);
    assert_eq!(evidence.report().first_unapplied, None);
    assert!(evidence.unsupported().is_none());
    let finding = evidence
        .report()
        .findings
        .first()
        .ok_or("missing finding")?;
    assert_eq!(finding.refusal.name, "asset_bytes_missing");
    assert!(!evidence.report().word_needed());
    Ok(())
}

#[test]
fn later_joins_do_not_advance_the_applied_state() -> Check {
    for (name, applied, title, offset, stop, joined, kind) in [
        ("actor", 2, "Atlas", 1337, 3, 3, 1),
        ("supplied", 2, "Atlas", 1337, 3, 3, 3),
        ("later", 2, "Atlas", 1337, 3, 4, 1),
        ("after-edit", 3, "New", 1708, 4, 5, 1),
    ] {
        let path = fixture(name);
        let before = std::fs::read(&path).map_err(|e| e.to_string())?;
        let (capture, base) = open(&path)?;
        assert_eq!(base.applied.number, applied);
        assert!(matches!(
            capture.ask(base, Replay::Complete, Question::Title),
            Err(ReadError::IncompleteReplay)
        ));
        let answer = capture
            .ask(base, Replay::AllowPrefix, Question::Title)
            .map_err(|e| format!("{e:?}"))?;
        assert_eq!(answer.facts(), &Facts::Title(title));
        let evidence = answer.capture();
        assert_eq!(evidence.coverage(), Coverage::Prefix);
        let report = evidence.report();
        assert_eq!(report.state_at, Some(base.applied));
        assert_eq!(report.last_joined.ok_or("no join")?.number, joined);
        assert_eq!(
            report.first_unapplied,
            Some(Position {
                number: Some(stop),
                offset
            })
        );
        assert!(report.warning.is_none() && report.findings.is_empty() && !report.word_needed());
        let boundary = evidence.unsupported().ok_or("missing boundary")?;
        assert_eq!(
            (boundary.head.number, boundary.kind, boundary.offset),
            (stop, kind, offset)
        );
        assert_eq!(std::fs::read(path).map_err(|e| e.to_string())?, before);
    }
    Ok(())
}

#[test]
fn same_base_can_have_different_recovery_evidence() -> Check {
    let (current, base) = open(&files("atlas"))?;
    let (damaged, earlier) = open(&fixture("damaged"))?;
    assert_eq!(earlier, base);
    let title = Question::Title;
    assert!(current.ask(base, Replay::Complete, title).is_ok());
    assert!(matches!(
        damaged.ask(base, Replay::Complete, title),
        Err(ReadError::IncompleteReplay)
    ));
    let answer = damaged
        .ask(base, Replay::AllowPrefix, title)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(answer.facts(), &Facts::Title("Atlas"));
    let report = answer.capture().report();
    assert!(report.word_needed() && report.warning.is_some());
    assert_eq!(report.state_at, report.last_joined);
    assert!(report.first_unapplied.is_some());
    assert!(answer.capture().unsupported().is_none());
    Ok(())
}

#[test]
fn revision_is_checked_before_coverage_and_subjects() -> Check {
    let (capture, base) = open(&fixture("after-edit"))?;
    let (_, previous) = open(&files("atlas"))?;
    let (_, same_number) = open(&fixture("missing"))?;
    let (complete, applied) = open(&fixture("applied"))?;
    assert_eq!(base, applied);
    assert_eq!(same_number.applied.number, base.applied.number);
    assert_ne!(same_number.applied.seal, base.applied.seal);
    let mut foreign = base;
    *foreign.project.first_mut().ok_or("no project")? ^= 1;
    let ids = [Identity::PROJECT];
    let question = Question::Locate(&ids);
    for bad in [foreign, previous, same_number] {
        assert!(matches!(
            capture.ask(bad, Replay::Complete, question),
            Err(ReadError::DifferentRevision)
        ));
        assert!(matches!(
            complete.ask(bad, Replay::AllowPrefix, question),
            Err(ReadError::DifferentRevision)
        ));
    }
    assert!(matches!(
        capture.ask(base, Replay::Complete, question),
        Err(ReadError::IncompleteReplay)
    ));
    Ok(())
}

#[test]
fn invalid_batches_refuse_as_a_whole_and_empty_batches_succeed() -> Check {
    let (capture, base) = open(&files("copy-retained"))?;
    let read = |q| capture.ask(base, Replay::Complete, q);
    let wrong = [id(4)?, id(8)?, id(1)?];
    let missing = [id(1)?, id(90)?, id(4)?, id(80)?];
    let reversed = [id(80)?, id(4)?, id(90)?, id(1)?];
    assert_eq!(
        read(Question::Locate(&wrong)).err(),
        Some(ReadError::Document(Refusal::WrongKind(id(1)?)))
    );
    for ids in [&missing, &reversed] {
        for q in [
            Question::Locate(ids),
            Question::FormatUsers(ids),
            Question::AssetSources(ids),
        ] {
            assert_eq!(
                read(q).err(),
                Some(ReadError::Document(Refusal::NoSuchThing(id(80)?)))
            );
        }
    }
    for (q, empty) in [
        (Question::Locate(&[]), Facts::Places(vec![])),
        (Question::FormatUsers(&[]), Facts::Users(vec![])),
        (Question::AssetSources(&[]), Facts::Sources(vec![])),
    ] {
        let answer = read(q).map_err(|e| format!("{e:?}"))?;
        assert_eq!(answer.question(), q);
        assert_eq!(answer.facts(), &empty);
    }
    Ok(())
}

#[test]
fn author_order_and_real_imports_survive_cold_open() -> Check {
    let docket = id(1)?;
    let page = id(4)?;
    let asset = id(6)?;
    let original = id(7)?;
    let format = id(8)?;
    let other = id(12)?;
    let pages = [page, other, page];
    let assets = [asset, asset];
    let formats = [format, format];
    for name in [
        "copy-retained",
        "copy-missing",
        "copy-fallback",
        "copy-all-corrupt",
    ] {
        let path = files(name);
        let (capture, base) = open(&path)?;
        let links = PageLinks::new(open_file(&path).map_err(|e| format!("{e:?}"))?.document);
        let place = |position| PagePlace { docket, position };
        let places = vec![(other, place(0)), (page, place(1))];
        let sources = vec![PageSource {
            page,
            format,
            original,
            asset,
        }];
        assert_eq!(
            links.asset_sources(asset).map_err(|e| format!("{e:?}"))?,
            sources
        );
        assert_eq!(
            links.format_users(format).map_err(|e| format!("{e:?}"))?,
            vec![page]
        );
        for (q, expected) in [
            (Question::Locate(&pages), Facts::Places(places)),
            (
                Question::FormatUsers(&formats),
                Facts::Users(vec![(page, format)]),
            ),
            (Question::AssetSources(&assets), Facts::Sources(sources)),
        ] {
            let answer = capture
                .ask(base, Replay::Complete, q)
                .map_err(|e| format!("{e:?}"))?;
            assert_eq!(answer.facts(), &expected, "{name}");
            assert_eq!(answer.question(), q);
            assert_eq!(answer.capture().revision(), Some(base));
        }
    }
    Ok(())
}

#[test]
fn an_unreadable_file_retains_the_record_diagnostic() -> Check {
    let path = files("empty");
    let original = open_file(&path).err().ok_or("expected Record refusal")?;
    let error = Capture::open(&path).err().ok_or("expected Door refusal")?;
    assert_eq!(error.refusal, original.refusal);
    assert_eq!(error.report, original.report);
    Ok(())
}

#[test]
fn read_diagnostics_preserve_the_origin_and_fixed_name() -> Check {
    let (partial, revision) = open(&fixture("later"))?;
    let (current, newer) = open(&fixture("missing"))?;
    assert!(!partial.replay_complete());
    assert!(current.replay_complete());
    let ids = [Identity::PROJECT];
    let absent = [id(80)?];
    for (file, base, question, part, name) in [
        (&partial, newer, Question::Title, "door", "out_of_date"),
        (
            &partial,
            revision,
            Question::Title,
            "door",
            "incomplete_replay",
        ),
        (
            &current,
            newer,
            Question::Locate(&ids),
            "document",
            "wrong_kind",
        ),
        (
            &current,
            newer,
            Question::Locate(&absent),
            "document",
            "no_such_thing",
        ),
    ] {
        let error = file
            .ask(base, Replay::Complete, question)
            .err()
            .ok_or("expected a refusal")?;
        assert_eq!((error.part(), error.name()), (part, name));
    }
    Ok(())
}

#[path = "cases/caption.rs"]
mod caption;
#[path = "cases/story.rs"]
mod story;
