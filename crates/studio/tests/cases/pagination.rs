//! Headless publication trials on the real six-docket page tree.
use std::collections::BTreeSet;
use verity_document::fixtures::{book, page};
use verity_document::{Change, Direction, Document, Identity, Outcome};
use verity_studio::pagination::{Error, Fragment, Input, Limits, Pass, Reference, Session};

type Test<T = ()> = Result<T, String>;
const FRONT: Identity = Identity::STARTING_DOCKET;
const LIMITS: Limits = Limits {
    passes: 8,
    pages: 3,
};

const EXPLAIN: fn(Error) -> String = |e| e.message(|_| None);
fn first(doc: &Document) -> Test<Identity> {
    doc.pages()
        .next()
        .ok_or_else(|| "Missing first page".into())
}
fn open() -> Test<Session> {
    let doc = book()?;
    let focus = first(&doc)?;
    Session::new(doc, Some(focus)).map_err(EXPLAIN)
}

fn rename() -> Change {
    Change::RenameDocket(FRONT, "Introduction".into())
}

#[test]
fn stable_group_replays_with_focus_and_fresh_branch_ids() -> Test {
    let mut live = open()?;
    let original = live.document().snapshot();
    let focus = live.focus();
    let size = page()?;
    let mut impacts = vec![];
    let mut proposed = vec![];
    let review = live
        .prepare(&[rename()], LIMITS, |input| {
            impacts.push(input.page_count_changed.clone());
            proposed.push(input.candidate.pages().nth(2));
            assert_eq!(input.source.pages().count(), 30);
            let mut pass = Pass::default();
            pass.layout.continuations.insert(FRONT, 1);
            pass.changes.push(Change::AddPage(FRONT, 2, size));
            Ok(pass)
        })
        .map_err(EXPLAIN)?;
    assert_eq!(
        impacts,
        [BTreeSet::new(), BTreeSet::from([FRONT]), BTreeSet::new()]
    );
    let Outcome::Done(next, _, _) = review.outcome() else {
        return Err("Missing proposal".into());
    };
    let added = next.pages().nth(2).ok_or("Missing continuation")?;
    assert_eq!(
        proposed,
        [live.document().pages().nth(2), Some(added), Some(added)]
    );
    assert_eq!(live.document().snapshot(), original);
    assert!(live.apply(review, Some(added)).map_err(EXPLAIN)?);
    let after = live.document().snapshot();
    assert_eq!(live.history_depth(), (1, 0));
    assert_eq!(live.focus(), Some(added));
    assert!(live.replay(Direction::Backward).map_err(EXPLAIN)?);
    assert_eq!(live.document().snapshot().rows, original.rows);
    assert_eq!(live.focus(), focus);
    assert!(live.replay(Direction::Forward).map_err(EXPLAIN)?);
    assert_eq!(live.document().snapshot(), after);
    assert_eq!(live.focus(), Some(added));
    assert!(live.replay(Direction::Backward).map_err(EXPLAIN)?);
    let branch = live
        .prepare(&[Change::AddPage(FRONT, 0, size)], LIMITS, |_| {
            Ok(Pass::default())
        })
        .map_err(EXPLAIN)?;
    assert!(live.apply(branch, focus).map_err(EXPLAIN)?);
    assert!(first(live.document())? > added);
    assert_eq!(live.history_depth(), (1, 0));
    Ok(())
}

#[test]
fn different_breaks_and_pending_work_require_confirmation() -> Test {
    let live = open()?;
    let host = first(live.document())?;
    let mut ends = [8, 11, 11, 11].into_iter();
    let mut passes = 0usize;
    let review = live
        .prepare(&[rename()], LIMITS, |_| {
            passes = passes.saturating_add(1);
            let end = ends.next().ok_or(Error::PassLimit)?;
            let mut pass = Pass::default();
            pass.layout.fragments.push(Fragment {
                owner: FRONT,
                page: host,
                end,
            });
            pass.pending = passes == 3;
            Ok(pass)
        })
        .map_err(EXPLAIN)?;
    assert_eq!(passes, 4);
    assert_eq!(review.layout().fragments.first().map(|f| f.end), Some(11));
    Ok(())
}

#[test]
fn feedback_cycle_names_the_destination_and_folios() -> Test {
    let live = open()?;
    let target = first(live.document())?;
    let size = page()?;
    let mut passes = 0usize;
    let result = live.prepare(&[rename()], LIMITS, |input| {
        passes = passes.saturating_add(1);
        let mut pass = Pass::default();
        let short = input.candidate.page_count(FRONT)? == 2;
        let folio = if short { 99 } else { 100 };
        pass.layout.references.insert(
            target,
            Reference {
                page: target,
                folio,
                label: folio.to_string(),
            },
        );
        if short {
            pass.changes.push(Change::AddPage(FRONT, 2, size));
        }
        Ok(pass)
    });
    let error = result.err().ok_or("Cycle accepted")?;
    assert_eq!(passes, 3);
    assert_eq!(
        error,
        Error::Cycle {
            target: Some(target),
            folios: vec![99, 100]
        }
    );
    let message = error.message(|id| (id == target).then(|| "Appendix".into()));
    assert!(message.contains("Appendix") && message.contains("99 / 100"));
    assert_eq!(live.document().pages().count(), 30);
    assert!(!live.dirty());
    Ok(())
}

const STABLE: fn(Input<'_>) -> Result<Pass, Error> = |_| Ok(Pass::default());

#[test]
fn rejection_preserves_clean_revision_focus_and_redo() -> Test {
    let mut live = open()?;
    let focus = live.focus();
    let review = live.prepare(&[rename()], LIMITS, STABLE).map_err(EXPLAIN)?;
    assert!(live.apply(review, focus).map_err(EXPLAIN)?);
    assert!(live.replay(Direction::Backward).map_err(EXPLAIN)?);
    live.mark_saved();
    let before = live.document().snapshot();
    let invalid = Change::MovePage(Identity::PROJECT, 0);
    assert!(matches!(
        live.prepare(&[rename(), invalid.clone()], LIMITS, STABLE),
        Err(Error::Refused(_))
    ));
    let failed = live.prepare(&[rename()], LIMITS, |_| {
        Ok(Pass {
            changes: vec![invalid.clone()],
            ..Pass::default()
        })
    });
    assert!(matches!(failed, Err(Error::Refused(_))));
    let ready = live.prepare(&[rename()], LIMITS, STABLE).map_err(EXPLAIN)?;
    assert_eq!(
        live.apply(ready, Some(FRONT)),
        Err(Error::Navigation(FRONT))
    );
    let unchanged = live
        .prepare(
            &[rename(), Change::RenameDocket(FRONT, "Front matter".into())],
            LIMITS,
            STABLE,
        )
        .map_err(EXPLAIN)?;
    assert!(!live.apply(unchanged, focus).map_err(EXPLAIN)?);
    assert_eq!(live.document().snapshot(), before);
    assert_eq!(live.focus(), focus);
    assert_eq!(live.history_depth(), (0, 1));
    assert!(!live.dirty());
    assert!(live.replay(Direction::Forward).map_err(EXPLAIN)?);
    Ok(())
}

#[test]
fn review_expires_even_when_undo_restores_identical_document() -> Test {
    let mut live = open()?;
    let before = live.document().clone();
    let held = live.prepare(&[rename()], LIMITS, STABLE).map_err(EXPLAIN)?;
    let fresh = live.prepare(&[rename()], LIMITS, STABLE).map_err(EXPLAIN)?;
    assert!(live.apply(fresh, None).map_err(EXPLAIN)?);
    assert!(live.replay(Direction::Backward).map_err(EXPLAIN)?);
    assert_eq!(live.document(), &before);
    assert_eq!(live.apply(held, None), Err(Error::Stale));
    assert_eq!(live.history_depth(), (0, 1));
    Ok(())
}

#[test]
fn budgets_measurement_and_bad_placement_fail_independently() -> Test {
    let live = open()?;
    let size = page()?;
    let excess = live.prepare(&[rename()], LIMITS, |_| {
        Ok(Pass {
            changes: vec![Change::AddPage(FRONT, 0, size); 4],
            ..Pass::default()
        })
    });
    assert!(matches!(excess, Err(Error::PageLimit)));
    let mut n = 0usize;
    let drifting = live.prepare(&[rename()], LIMITS, |_| {
        n = n.saturating_add(1);
        let mut pass = Pass::default();
        pass.layout.continuations.insert(FRONT, n);
        Ok(pass)
    });
    assert!(matches!(drifting, Err(Error::PassLimit)));
    assert_eq!(n, LIMITS.passes);
    let failed = live.prepare(&[rename()], LIMITS, |_| {
        Err(Error::Measurement("No room".into()))
    });
    assert_eq!(failed.err(), Some(Error::Measurement("No room".into())));
    let bad = live.prepare(&[rename()], LIMITS, |_| {
        let mut pass = Pass::default();
        pass.layout.fragments.push(Fragment {
            owner: FRONT,
            page: FRONT,
            end: 5,
        });
        Ok(pass)
    });
    assert!(matches!(bad, Err(Error::InvalidPlacement(FRONT))));
    assert!(!live.dirty());
    Ok(())
}

#[test]
fn unchanged_counts_do_not_hide_order_cycles() -> Test {
    let live = open()?;
    let original = first(live.document())?;
    let result = live.prepare(&[], LIMITS, |input| {
        assert!(input.page_count_changed.is_empty());
        let mut pass = Pass::default();
        if input.candidate.pages().next() == Some(original) {
            pass.changes.push(Change::MovePage(original, 1));
        }
        Ok(pass)
    });
    assert_eq!(
        result.err(),
        Some(Error::Cycle {
            target: Some(FRONT),
            folios: vec![]
        })
    );
    assert_eq!(first(live.document())?, original);
    Ok(())
}

#[test]
fn no_op_spends_no_identity_and_repeated_candidates_do_not_exhaust_page_limit() -> Test {
    let mut live = open()?;
    let before = live.document().snapshot();
    let id = before
        .counter
        .checked_add(1)
        .and_then(Identity::new)
        .ok_or("Missing test identity")?;
    let create = Change::AddPage(FRONT, 0, page()?);
    let review = live
        .prepare(&[create.clone(), Change::DeletePage(id)], LIMITS, STABLE)
        .map_err(EXPLAIN)?;
    assert!(!live.apply(review, None).map_err(EXPLAIN)?);
    assert_eq!(live.document().snapshot(), before);
    let review = live
        .prepare(
            &[],
            Limits {
                passes: 3,
                pages: 1,
            },
            |_| {
                Ok(Pass {
                    changes: vec![create.clone()],
                    ..Pass::default()
                })
            },
        )
        .map_err(EXPLAIN)?;
    assert!(live.apply(review, Some(id)).map_err(EXPLAIN)?);
    assert_eq!(first(live.document())?, id);
    Ok(())
}

#[test]
fn late_dependency_failure_preserves_both_stacks_and_selection() -> Test {
    let mut live = open()?;
    for command in [rename(), Change::SetTitle("Other title".into())] {
        let review = live.prepare(&[command], LIMITS, STABLE).map_err(EXPLAIN)?;
        assert!(live.apply(review, live.focus()).map_err(EXPLAIN)?);
    }
    assert!(live.replay(Direction::Backward).map_err(EXPLAIN)?);
    let snapshot = live.document().snapshot();
    let focus = live.focus();
    let size = page()?;
    let result = live.prepare(&[Change::SetTitle("Draft".into())], LIMITS, |input| {
        if input.candidate.page_count(FRONT)? > 2 {
            return Err(Error::Measurement("Last page refused".into()));
        }
        Ok(Pass {
            changes: vec![Change::AddPage(FRONT, 2, size)],
            ..Pass::default()
        })
    });
    assert_eq!(
        result.err(),
        Some(Error::Measurement("Last page refused".into()))
    );
    assert_eq!(live.document().snapshot(), snapshot);
    assert_eq!(live.focus(), focus);
    assert_eq!(live.history_depth(), (1, 1));
    assert!(live.dirty());
    Ok(())
}

#[test]
fn group_retains_format_dependencies_through_replay() -> Test {
    use verity_document::PageFormat;
    use verity_document::fixtures::{done, length};
    let original = PageFormat {
        border_width: length(3)?,
    };
    let (doc, _) = done(&book()?, Change::MakeFormat(original))?;
    let format = Identity::new(doc.snapshot().counter).ok_or("No format")?;
    let page = first(&doc)?;
    let (doc, _) = done(&doc, Change::LinkFormat(vec![page], Some(format)))?;
    let mut live = Session::new(doc, Some(page)).map_err(EXPLAIN)?;
    let variation = PageFormat {
        border_width: length(4)?,
    };
    let review = live
        .prepare(&[rename()], LIMITS, |_| {
            Ok(Pass {
                changes: vec![Change::VaryFormat(format, vec![page], variation)],
                ..Pass::default()
            })
        })
        .map_err(EXPLAIN)?;
    assert!(live.apply(review, Some(page)).map_err(EXPLAIN)?);
    assert_eq!(live.last_reads(), [format]);
    assert_eq!(live.document().page_definition(page), Ok(Some(variation)));
    assert!(live.replay(Direction::Backward).map_err(EXPLAIN)?);
    assert_eq!(live.document().page_definition(page), Ok(Some(original)));
    assert!(live.replay(Direction::Forward).map_err(EXPLAIN)?);
    assert_eq!(live.last_reads(), [format]);
    assert_eq!(live.document().page_definition(page), Ok(Some(variation)));
    Ok(())
}

#[path = "projection.rs"]
mod projection;
