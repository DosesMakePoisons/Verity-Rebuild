//! Compare cold, indexed and released captures through the public API.
//! Used by: the Door integration tests.

use super::{Check, fixture, id, open};
use std::sync::Arc;
use verity_document::{Identity, Refusal};
use verity_door::{Facts, Question, ReadError, Replay};

#[test]
fn batches_keep_evidence_order_repetitions_and_the_old_revision() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let keep = Arc::new(capture.with_page_links().with_page_links());
    let reader = Arc::clone(&keep);
    let (_, foreign) = open(&fixture("applied"))?;
    let selected = [id(8)?];
    let pages = [id(20)?];
    let assets = [id(21)?];
    let questions = [
        Question::Title,
        Question::Locate(&pages),
        Question::FormatUsers(&selected),
        Question::AssetSources(&assets),
        Question::Title,
    ];
    assert_eq!(
        reader
            .ask_batch(foreign, Replay::Complete, &questions)
            .err(),
        Some(ReadError::DifferentRevision)
    );
    drop(keep);
    let answers = reader
        .ask_batch(base, Replay::Complete, &questions)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(answers.len(), questions.len());
    let (walk, _) = open(&fixture("shared"))?;
    for (answer, q) in answers.iter().zip(questions) {
        let expected = walk
            .ask(base, Replay::Complete, q)
            .map_err(|e| format!("{e:?}"))?;
        assert_eq!(answer.facts(), expected.facts());
        assert_eq!(answer.question(), q);
        assert_eq!(answer.capture().revision(), Some(base));
        assert_eq!(answer.capture().report(), walk.report());
    }
    drop(answers);
    let released = Arc::try_unwrap(reader)
        .map_err(|_| "leaked reader")?
        .without_page_links()
        .without_page_links();
    assert_eq!(released.report(), walk.report());
    Ok(())
}

#[test]
fn a_refused_question_stops_the_batch() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let (indexed, _) = open(&fixture("shared"))?;
    for current in [capture, indexed.with_page_links()] {
        let missing = [Identity::PROJECT, id(80)?];
        let wrong = [id(4)?];
        let queries = [
            Question::Title,
            Question::FormatUsers(&missing),
            Question::AssetSources(&wrong),
        ];
        assert_eq!(
            current.ask_batch(base, Replay::Complete, &queries).err(),
            Some(ReadError::Document(Refusal::NoSuchThing(id(80)?)))
        );
    }
    Ok(())
}

#[test]
fn empty_batches_still_check_state_and_replay_before_lookup() -> Check {
    let (capture, base) = open(&fixture("after-edit"))?;
    let (_, wrong) = open(&fixture("later"))?;
    let current = capture.with_page_links();
    assert_eq!(
        current.ask_batch(wrong, Replay::Complete, &[]).err(),
        Some(ReadError::DifferentRevision)
    );
    assert_eq!(
        current.ask_batch(base, Replay::Complete, &[]).err(),
        Some(ReadError::IncompleteReplay)
    );
    assert!(
        current
            .ask_batch(base, Replay::AllowPrefix, &[])
            .map_err(|e| format!("{e:?}"))?
            .is_empty()
    );
    let answers = current
        .ask_batch(base, Replay::AllowPrefix, &[Question::Title])
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        answers.first().ok_or("title")?.facts(),
        &Facts::Title("New")
    );
    Ok(())
}
