//! Scope, completeness and author order through the public Door interface.
//! Used by: the Door integration tests.

use super::{Check, files, fixture, id, open};
use verity_document::{Identity, PagePlace, PageSource, Refusal};
use verity_door::{DocketGrant, Facts, Question, ReadError, Replay, Scope};

#[test]
fn two_views_of_one_revision_have_different_complete_answers() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let formats = [id(23)?, id(8)?, id(24)?];
    let requested = [id(8)?, id(23)?, id(8)?];
    let first = id(9)?;
    let second = id(1)?;
    let front_users = vec![(id(19)?, id(23)?), (id(18)?, id(8)?)];
    let back_users = vec![(id(12)?, id(8)?), (id(20)?, id(23)?), (id(4)?, id(8)?)];
    let full = capture
        .ask(base, Replay::Complete, Question::FormatUsers(&requested))
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        full.facts(),
        &Facts::Users([front_users.clone(), back_users.clone()].concat())
    );
    for (docket, expected) in [(first, front_users), (second, back_users)] {
        let grant = DocketGrant {
            docket,
            formats: &formats,
        };
        let view = capture
            .docket_view(base, Replay::Complete, grant)
            .map_err(|e| format!("{e:?}"))?;
        for ids in [&requested, &formats] {
            let result = view
                .format_users(Scope::Docket(docket), ids)
                .map_err(|e| format!("{e:?}"))?;
            assert_eq!(result.complete_in(), Scope::Docket(docket));
            assert_eq!(result.subjects(), ids);
            assert_eq!(result.users(), expected);
            assert!(result.replay_complete());
        }
        let unused = [id(24)?];
        let result = view
            .format_users(Scope::Docket(docket), &unused)
            .map_err(|e| format!("{e:?}"))?;
        assert!(result.users().is_empty());
    }
    Ok(())
}

#[test]
fn restricted_questions_refuse_the_whole_batch_without_probing_other_ids() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let allowed = [id(8)?];
    let docket = id(1)?;
    let grant = DocketGrant {
        docket,
        formats: &allowed,
    };
    let view = capture
        .docket_view(base, Replay::Complete, grant)
        .map_err(|e| format!("{e:?}"))?;
    let denied = Some(ReadError::OutsideGrant);
    for other in [id(9)?, id(23)?, id(80)?, id(4)?] {
        assert_eq!(
            view.format_users(Scope::Docket(other), &allowed).err(),
            denied
        );
        assert_eq!(
            view.format_users(Scope::Docket(docket), &[id(8)?, other])
                .err(),
            denied
        );
    }
    assert_eq!(view.format_users(Scope::Project, &[]).err(), denied);
    assert_eq!(view.format_users(Scope::Project, &allowed).err(), denied);
    assert_eq!(ReadError::OutsideGrant.part(), "door");
    assert_eq!(ReadError::OutsideGrant.name(), "outside_grant");
    let result = view
        .format_users(Scope::Docket(docket), &allowed)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(result.users(), &[(id(12)?, id(8)?), (id(4)?, id(8)?)]);
    Ok(())
}

#[test]
fn empty_docket_is_complete_even_when_another_docket_has_a_match() -> Check {
    let (capture, base) = open(&files("copy-retained"))?;
    let formats = [id(8)?];
    let docket = id(9)?;
    let view = capture
        .docket_view(
            base,
            Replay::Complete,
            DocketGrant {
                docket,
                formats: &formats,
            },
        )
        .map_err(|e| format!("{e:?}"))?;
    let result = view
        .format_users(Scope::Docket(docket), &formats)
        .map_err(|e| format!("{e:?}"))?;
    assert!(result.users().is_empty());
    assert_eq!(result.complete_in(), Scope::Docket(docket));
    let all = capture
        .ask(base, Replay::Complete, Question::FormatUsers(&formats))
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(all.facts(), &Facts::Users(vec![(id(4)?, id(8)?)]));
    Ok(())
}

#[test]
fn host_checks_base_and_replay_before_issuing_a_view() -> Check {
    let (capture, base) = open(&fixture("later"))?;
    let (_, foreign) = open(&fixture("shared"))?;
    let docket = Identity::STARTING_DOCKET;
    let bad = [id(80)?];
    let grant = DocketGrant {
        docket,
        formats: &bad,
    };
    assert_eq!(
        capture.docket_view(foreign, Replay::Complete, grant).err(),
        Some(ReadError::DifferentRevision)
    );
    assert_eq!(
        capture.docket_view(base, Replay::Complete, grant).err(),
        Some(ReadError::IncompleteReplay)
    );
    assert_eq!(
        capture.docket_view(base, Replay::AllowPrefix, grant).err(),
        Some(ReadError::Document(Refusal::NoSuchThing(id(80)?)))
    );
    let grant = DocketGrant {
        docket,
        formats: &[],
    };
    let view = capture
        .docket_view(base, Replay::AllowPrefix, grant)
        .map_err(|e| format!("{e:?}"))?;
    let answer = view
        .format_users(Scope::Docket(docket), &[])
        .map_err(|e| format!("{e:?}"))?;
    assert!(!answer.replay_complete());
    assert_eq!(answer.complete_in(), Scope::Docket(docket));
    assert!(answer.users().is_empty());
    Ok(())
}

#[test]
fn page_positions_restart_in_author_order() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    assert_eq!(capture.report().findings.len(), 2);
    let pages = [id(4)?, id(18)?, id(19)?, id(12)?, id(20)?, id(19)?];
    let answer = capture
        .ask(base, Replay::Complete, Question::Locate(&pages))
        .map_err(|e| format!("{e:?}"))?;
    let first = id(9)?;
    let front_place = |position| PagePlace {
        docket: first,
        position,
    };
    let back_place = |position| PagePlace {
        docket: Identity::STARTING_DOCKET,
        position,
    };
    assert_eq!(
        answer.facts(),
        &Facts::Places(vec![
            (id(19)?, front_place(0)),
            (id(18)?, front_place(1)),
            (id(12)?, back_place(0)),
            (id(20)?, back_place(1)),
            (id(4)?, back_place(2))
        ])
    );
    Ok(())
}

#[test]
fn native_import_paths_follow_page_order_even_with_a_hidden_original() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let old = PageSource {
        page: id(18)?,
        format: id(8)?,
        original: id(7)?,
        asset: id(6)?,
    };
    let new = PageSource {
        page: id(19)?,
        format: id(23)?,
        original: id(22)?,
        asset: id(21)?,
    };
    let expected = Facts::Sources(vec![
        new,
        old,
        PageSource {
            page: id(12)?,
            ..old
        },
        PageSource {
            page: id(20)?,
            ..new
        },
        PageSource {
            page: id(4)?,
            ..old
        },
    ]);
    for assets in [
        [old.asset, new.asset, old.asset],
        [new.asset, old.asset, new.asset],
    ] {
        let answer = capture
            .ask(base, Replay::Complete, Question::AssetSources(&assets))
            .map_err(|e| format!("{e:?}"))?;
        assert_eq!(answer.facts(), &expected);
    }
    Ok(())
}

#[test]
fn only_the_host_can_diagnose_an_invalid_grant() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let invalid = id(80)?;
    let page = id(4)?;
    let valid_docket = id(9)?;
    for (docket, format, refusal) in [
        (invalid, page, Refusal::NoSuchThing(invalid)),
        (page, invalid, Refusal::WrongKind(page)),
        (valid_docket, page, Refusal::WrongKind(page)),
        (valid_docket, invalid, Refusal::NoSuchThing(invalid)),
    ] {
        let grant = DocketGrant {
            docket,
            formats: &[format],
        };
        assert_eq!(
            capture.docket_view(base, Replay::Complete, grant).err(),
            Some(ReadError::Document(refusal))
        );
    }
    Ok(())
}

#[test]
fn a_narrower_question_filters_the_grant_before_returning_pages() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let docket = id(1)?;
    let both = [id(8)?, id(23)?];
    let view = capture
        .docket_view(
            base,
            Replay::Complete,
            DocketGrant {
                docket,
                formats: &both,
            },
        )
        .map_err(|e| format!("{e:?}"))?;
    let subset = [id(23)?, id(23)?];
    let answer = view
        .format_users(Scope::Docket(docket), &subset)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(answer.users(), &[(id(20)?, id(23)?)]);
    assert_eq!(answer.subjects(), subset);
    let empty = view
        .format_users(Scope::Docket(docket), &[])
        .map_err(|e| format!("{e:?}"))?;
    assert!(empty.users().is_empty());
    assert_eq!(empty.complete_in(), Scope::Docket(docket));
    Ok(())
}
