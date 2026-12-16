//! Compare cold, indexed and released captures through the public API.
//! Used by: the Door integration tests.

use super::{Check, fixture, id, open};
use std::sync::Arc;
use verity_document::{Identity, Refusal};
use verity_door::{Capture, DocketGrant, Facts, Question, ReadError, Replay, Revision, Scope};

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
        Question::CountFormatUsers(&selected),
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
    check_counts(&released, base)
}

fn check_counts(capture: &Capture, base: Revision) -> Check {
    let front = id(9)?;
    let formats = [id(8)?, id(23)?, id(24)?];
    let grant = DocketGrant {
        docket: front,
        formats: &formats,
    };
    let view = capture
        .docket_view(base, Replay::Complete, grant)
        .map_err(|e| format!("{e:?}"))?;
    let mixed = [id(23)?, id(8)?, id(8)?];
    let spare = [id(24)?];
    let shared = [id(8)?];
    for (subjects, project, local) in [
        (mixed.as_slice(), 5, 2),
        (&[id(8)?, id(23)?], 5, 2),
        (&[id(24)?, id(23)?], 2, 1),
        (&shared, 3, 1),
        (&spare, 0, 0),
        (&[], 0, 0),
    ] {
        let answer = capture
            .ask(base, Replay::Complete, Question::CountFormatUsers(subjects))
            .map_err(|e| format!("{e:?}"))?;
        let listing = capture
            .ask(base, Replay::Complete, Question::FormatUsers(subjects))
            .map_err(|e| format!("{e:?}"))?;
        let Facts::Users(users) = listing.facts() else {
            return Err("expected project users".into());
        };
        assert_eq!(users.len(), project);
        assert_eq!(answer.facts(), &Facts::UserCount(users.len()));
        let count = view
            .count_format_users(Scope::Docket(front), subjects)
            .map_err(|e| format!("{e:?}"))?;
        let pairs = view
            .format_users(Scope::Docket(front), subjects)
            .map_err(|e| format!("{e:?}"))?;
        assert_eq!(count.count(), local);
        assert_eq!(count.count(), pairs.users().len());
        assert_eq!(count.subjects(), subjects);
        assert_eq!(count.complete_in(), Scope::Docket(front));
        assert!(count.replay_complete());
        assert_eq!(format!("{count:?}"), "DocketAnswer { .. }");
        assert_eq!(format!("{pairs:?}"), "DocketAnswer { .. }");
    }
    assert_eq!(format!("{grant:?}"), "DocketGrant { .. }");
    assert_eq!(format!("{view:?}"), "DocketView { .. }");
    Ok(())
}

#[test]
fn project_and_docket_summaries_count_each_matching_page_once() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    check_counts(&capture, base)?;
    check_counts(&capture.with_page_links(), base)
}

#[test]
fn no_scope_expansion_through_summaries_or_empty_questions() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let granted = [id(8)?];
    let docket = id(9)?;
    let grant = DocketGrant {
        docket,
        formats: &granted,
    };
    let (indexed, _) = open(&fixture("shared"))?;
    for current in [capture, indexed.with_page_links()] {
        let view = current
            .docket_view(base, Replay::Complete, grant)
            .map_err(|e| format!("{e:?}"))?;
        for scope in [Scope::Project, Scope::Docket(id(1)?)] {
            assert_eq!(
                view.count_format_users(scope, &[]).err(),
                Some(ReadError::OutsideGrant)
            );
        }
        for extra in [id(23)?, id(19)?, id(90)?] {
            assert_eq!(
                view.count_format_users(Scope::Docket(docket), &[id(8)?, extra])
                    .err(),
                Some(ReadError::OutsideGrant)
            );
        }
        let missing = [Identity::PROJECT, id(80)?];
        let wrong = [id(4)?];
        let queries = [
            Question::Title,
            Question::CountFormatUsers(&missing),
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
        .ask_batch(
            base,
            Replay::AllowPrefix,
            &[Question::Title, Question::CountFormatUsers(&[])],
        )
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        answers.first().ok_or("title")?.facts(),
        &Facts::Title("New")
    );
    assert_eq!(answers.last().ok_or("count")?.facts(), &Facts::UserCount(0));
    let docket = Identity::STARTING_DOCKET;
    let view = current
        .docket_view(
            base,
            Replay::AllowPrefix,
            DocketGrant {
                docket,
                formats: &[],
            },
        )
        .map_err(|e| format!("{e:?}"))?;
    let count = view
        .count_format_users(Scope::Docket(docket), &[])
        .map_err(|e| format!("{e:?}"))?;
    assert!(!count.replay_complete());
    assert_eq!(count.complete_in(), Scope::Docket(docket));
    Ok(())
}

#[test]
fn mixed_counts_skip_unselected_formats_in_the_same_docket() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let indexed = capture.with_page_links();
    let subjects = [id(23)?, id(24)?];
    let docket = id(1)?;
    let answer = indexed
        .ask(
            base,
            Replay::Complete,
            Question::CountFormatUsers(&subjects),
        )
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(answer.facts(), &Facts::UserCount(2));
    let view = indexed
        .docket_view(
            base,
            Replay::Complete,
            DocketGrant {
                docket,
                formats: &subjects,
            },
        )
        .map_err(|e| format!("{e:?}"))?;
    let count = view
        .count_format_users(Scope::Docket(docket), &subjects)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(count.count(), 1);
    Ok(())
}

#[test]
fn distinct_subjects_determine_page_and_asset_results() -> Check {
    let (walk, base) = open(&fixture("shared"))?;
    let indexed = open(&fixture("shared"))?.0.with_page_links();
    let pages = [id(20)?, id(20)?, id(18)?];
    let assets = [id(21)?, id(21)?, id(6)?];
    for (distinct, repeated) in [
        (Question::Locate(&pages[..1]), Question::Locate(&pages[..2])),
        (Question::Locate(&pages[1..]), Question::Locate(&pages)),
        (
            Question::AssetSources(&assets[..1]),
            Question::AssetSources(&assets[..2]),
        ),
        (
            Question::AssetSources(&assets[1..]),
            Question::AssetSources(&assets),
        ),
    ] {
        let expected = walk
            .ask(base, Replay::Complete, distinct)
            .map_err(|e| format!("{e:?}"))?;
        let answer = indexed
            .ask(base, Replay::Complete, repeated)
            .map_err(|e| format!("{e:?}"))?;
        assert_eq!(answer.facts(), expected.facts());
        assert_eq!(answer.question(), repeated);
    }
    Ok(())
}
