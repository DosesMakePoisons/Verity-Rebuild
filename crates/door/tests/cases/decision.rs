//! Decisions use only selected answers and fail closed on any change of base.
//! Used by: the public Door cases.

use super::{Check, files, fixture, id, open};
use verity_door::{Decision, DocketGrant, Facts, Input, Question, ReadError, Replay, Scope};

fn read<T>(result: Result<T, ReadError>) -> Result<T, String> {
    result.map_err(|error| format!("{error:?}"))
}

fn membership(name: &str, expected: &[u64], indexed: bool) -> Result<Decision, String> {
    let (capture, base) = open(&fixture(name))?;
    let current = if indexed {
        capture.with_page_links()
    } else {
        capture
    };
    let mut decision = read(current.decision(base))?;
    let formats = [id(8)?];
    let listing = read(current.ask(base, Replay::Complete, Question::FormatUsers(&formats)))?;
    let users = expected
        .iter()
        .map(|&page| Ok((id(page)?, id(8)?)))
        .collect::<Result<Vec<_>, String>>()?;
    assert_eq!(listing.facts(), &Facts::Users(users));
    assert!(decision.inputs().is_empty());
    read(decision.use_answer(&listing))?;
    assert_eq!(
        decision.inputs(),
        &[Input::FormatUsers {
            complete_in: Scope::Project,
            formats: formats.to_vec(),
            matches: expected.len(),
        }]
    );
    Ok(decision)
}

#[test]
fn new_members_absence_and_order_matter_even_when_the_old_rows_survive() -> Check {
    for indexed in [false, true] {
        let two = membership("two-users", &[4, 12], indexed)?;
        let none = membership("no-users", &[], indexed)?;
        let (same, _) = open(&fixture("two-users"))?;
        read(two.check(&same))?;
        assert_eq!(none.check(&same), Err(ReadError::DifferentRevision));
        for (name, users) in [("three-users", &[4, 12, 18][..]), ("reordered", &[12, 4])] {
            let other = membership(name, users, !indexed)?;
            assert_eq!(two.base().project, other.base().project);
            assert_eq!(two.base().applied.number, other.base().applied.number);
            assert_ne!(two.base().applied.seal, other.base().applied.seal);
            let (changed, _) = open(&fixture(name))?;
            assert_eq!(two.check(&changed), Err(ReadError::DifferentRevision));
        }
    }
    Ok(())
}

#[test]
fn local_absence_stays_local_and_a_project_count_is_only_a_count() -> Check {
    let (capture, base) = open(&fixture("two-users"))?;
    let current = capture.with_page_links();
    let formats = [id(8)?];
    let docket = id(9)?;
    let scope = Scope::Docket(docket);
    let grant = DocketGrant {
        docket,
        formats: &formats,
    };
    let view = read(current.docket_view(base, Replay::Complete, grant))?;
    let mut decision = read(current.decision(base))?;
    let users = read(view.format_users(scope, &formats))?;
    let count = read(view.count_format_users(scope, &formats))?;
    let total = read(current.ask(base, Replay::Complete, Question::CountFormatUsers(&formats)))?;
    read(decision.use_users(&users))?;
    read(decision.use_count(&count))?;
    read(decision.use_answer(&total))?;
    assert_eq!(
        decision.inputs(),
        &[
            Input::FormatUsers {
                complete_in: scope,
                formats: formats.to_vec(),
                matches: 0
            },
            Input::FormatCount {
                complete_in: scope,
                formats: formats.to_vec(),
                count: 0
            },
            Input::FormatCount {
                complete_in: Scope::Project,
                formats: formats.to_vec(),
                count: 2
            },
        ]
    );
    let mut foreign = membership("reordered", &[12, 4], false)?;
    assert_eq!(foreign.use_count(&count), Err(ReadError::DifferentRevision));
    assert_eq!(foreign.use_users(&users), Err(ReadError::DifferentRevision));
    assert_eq!(
        foreign.use_answer(&total),
        Err(ReadError::DifferentRevision)
    );
    assert_eq!(foreign.inputs().len(), 1);
    Ok(())
}

#[test]
fn only_consumed_answers_and_the_exact_outside_bytes_are_kept() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let mut decision = read(capture.decision(base))?;
    let pages = [id(20)?];
    let assets = [id(21)?];
    let queries = [
        Question::Title,
        Question::Locate(&pages),
        Question::AssetSources(&assets),
    ];
    let answers = read(capture.ask_batch(base, Replay::Complete, &queries))?;
    for answer in &answers {
        read(decision.use_answer(answer))?;
    }
    decision.use_outside(b"menu");
    decision.use_outside(b"Menu");
    assert_eq!(
        decision.inputs(),
        &[
            Input::Title,
            Input::Places(pages.to_vec()),
            Input::AssetSources {
                assets: assets.to_vec(),
                matches: 2
            },
            Input::Outside(verity_record::fingerprint(b"menu")),
            Input::Outside(verity_record::fingerprint(b"Menu")),
        ]
    );
    Ok(())
}

#[test]
fn unrelated_rename_and_same_seal_with_incomplete_replay_both_refuse() -> Check {
    let (atlas, base) = open(&files("atlas"))?;
    let (renamed, _) = open(&fixture("applied"))?;
    let (prefix, same) = open(&fixture("damaged"))?;
    assert_eq!(same, base);
    let mut decision = read(atlas.decision(base))?;
    decision.use_outside(b"menu image");
    assert_eq!(decision.check(&renamed), Err(ReadError::DifferentRevision));
    assert_eq!(decision.check(&prefix), Err(ReadError::IncompleteReplay));
    assert_eq!(
        prefix.decision(base).err(),
        Some(ReadError::IncompleteReplay)
    );
    let title = read(prefix.ask(base, Replay::AllowPrefix, Question::Title))?;
    assert_eq!(
        decision.use_answer(&title),
        Err(ReadError::IncompleteReplay)
    );
    assert_eq!(decision.inputs().len(), 1);
    let mut foreign = base;
    *foreign.project.first_mut().ok_or("project")? ^= 1;
    assert_eq!(
        atlas.decision(foreign).err(),
        Some(ReadError::DifferentRevision)
    );
    Ok(())
}

#[test]
fn partial_local_answers_cannot_be_used_at_the_same_applied_seal() -> Check {
    let (complete, base) = open(&files("atlas"))?;
    let docket = verity_document::Identity::STARTING_DOCKET;
    let grant = DocketGrant {
        docket,
        formats: &[],
    };
    let scope = Scope::Docket(docket);
    for name in ["damaged", "later", "actor", "supplied"] {
        let (prefix, applied) = open(&fixture(name))?;
        assert_eq!(applied, base);
        let view = read(prefix.docket_view(base, Replay::AllowPrefix, grant))?;
        let users = read(view.format_users(scope, &[]))?;
        let count = read(view.count_format_users(scope, &[]))?;
        let mut decision = read(complete.decision(base))?;
        assert_eq!(decision.use_users(&users), Err(ReadError::IncompleteReplay));
        assert_eq!(decision.use_count(&count), Err(ReadError::IncompleteReplay));
        assert!(decision.inputs().is_empty());
    }
    Ok(())
}

#[test]
fn local_evidence_preserves_repeated_subjects_and_counts_distinct_users() -> Check {
    let (capture, base) = open(&fixture("two-users"))?;
    let current = capture.with_page_links();
    let docket = id(1)?;
    let formats = [id(8)?, id(8)?];
    let grant = DocketGrant {
        docket,
        formats: &formats[..1],
    };
    let scope = Scope::Docket(docket);
    let view = read(current.docket_view(base, Replay::Complete, grant))?;
    let users = read(view.format_users(scope, &formats))?;
    let count = read(view.count_format_users(scope, &formats))?;
    let mut decision = read(current.decision(base))?;
    read(decision.use_users(&users))?;
    read(decision.use_count(&count))?;
    assert_eq!(users.users(), &[(id(4)?, id(8)?), (id(12)?, id(8)?)]);
    assert_eq!(
        decision.inputs(),
        &[
            Input::FormatUsers {
                complete_in: scope,
                formats: formats.to_vec(),
                matches: 2
            },
            Input::FormatCount {
                complete_in: scope,
                formats: formats.to_vec(),
                count: 2
            },
        ]
    );
    Ok(())
}
