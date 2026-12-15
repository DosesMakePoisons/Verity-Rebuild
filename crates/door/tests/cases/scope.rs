//! Scope, completeness and author order through the public Door interface.
//! Used by: the Door integration tests.

use super::{Check, fixture, id, open};
use verity_document::{Identity, PagePlace, PageSource};
use verity_door::{Facts, Question, Replay};

#[test]
fn page_positions_restart_in_author_order() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    assert_eq!(capture.report().findings.len(), 2);
    let pages = [id(4)?, id(18)?, id(19)?, id(12)?, id(20)?, id(19)?];
    let answer = capture
        .ask(base, Replay::Complete, Question::Locate(&pages))
        .map_err(|e| format!("{e:?}"))?;
    let first = id(9)?;
    let a = |position| PagePlace {
        docket: first,
        position,
    };
    let b = |position| PagePlace {
        docket: Identity::STARTING_DOCKET,
        position,
    };
    assert_eq!(
        answer.facts(),
        &Facts::Places(vec![
            (id(19)?, a(0)),
            (id(18)?, a(1)),
            (id(12)?, b(0)),
            (id(20)?, b(1)),
            (id(4)?, b(2))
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
