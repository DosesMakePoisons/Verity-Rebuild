//! C6b acceptance on real Document stories in the six-docket book.
use super::story;
use verity_document::fixtures::{book, done, length};
use verity_document::{
    Change, Contraction, Direction, DocketPagination, Document, Facing, Identity, Outcome,
    Overflow, Own, PageFormat, PageRole, Write,
};
use verity_studio::pagination::{Allocation, Demand, Error, Limits, allocate, allocate_contents};

type Test<T = ()> = Result<T, String>;
const LIMITS: Limits = Limits {
    passes: 4,
    pages: 2,
};
const DEFAULTS: DocketPagination = DocketPagination::legacy(Facing::Single, 1);
fn owner() -> Test<Identity> {
    Identity::new(101).ok_or_else(|| "story".into())
}
fn at(doc: &Document, n: usize) -> Test<Identity> {
    doc.pages()
        .nth(n.saturating_sub(1))
        .ok_or_else(|| "page".into())
}
fn demand<'a>(doc: &Document, ends: &'a [usize]) -> Test<Demand<'a>> {
    Ok(Demand {
        owner: owner()?,
        docket: doc.dockets().nth(3).ok_or("docket")?,
        start: None,
        ends,
    })
}
fn setup(indices: &[usize]) -> Test<Document> {
    let mut doc = book()?;
    let docket = demand(&doc, &[])?.docket;
    let policy = DocketPagination {
        overflow: Overflow::Automatic,
        contraction: Contraction::Remove,
        ..DEFAULTS
    };
    doc = done(&doc, Change::SetPagination(docket, policy))?.0;
    let hosts = indices
        .iter()
        .map(|&n| at(&doc, n))
        .collect::<Test<Vec<_>>>()?;
    story::with_story(&doc, 101, &hosts)
}
fn role(doc: &Document, n: usize, role: PageRole) -> Test<Document> {
    Ok(done(doc, Change::SetPageRole(at(doc, n)?, role))?.0)
}
fn plan(doc: &Document, ends: &[usize]) -> Test<Allocation> {
    allocate(doc, demand(doc, ends)?, DEFAULTS, LIMITS).map_err(|e| format!("{e:?}"))
}
fn apply(doc: &Document, plan: &Allocation) -> Test<Document> {
    let Outcome::Done(next, writes, _) = doc
        .apply_group(plan.changes.clone())
        .map_err(|e| format!("{e:?}"))?
    else {
        return Err("missing growth".into());
    };
    let undo = next
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(undo.snapshot().rows, doc.snapshot().rows);
    assert_eq!(undo.replay(&writes, Direction::Forward), Ok(next.clone()));
    Ok(next)
}
fn targets(plan: &Allocation) -> Vec<Identity> {
    plan.fragments.iter().map(|f| f.page).collect()
}

#[test]
fn growth_after_thirteen_pushes_the_protected_photo_to_fifteen() -> Test {
    let source = setup(&[12, 13, 14])?;
    let source = role(&source, 13, PageRole::Continuation { owner: owner()? })?;
    let photo = at(&source, 14)?;
    let shrink = plan(&source, &[10, 20])?;
    assert_eq!(shrink.released, [photo]);
    assert!(shrink.surplus.is_empty() && shrink.changes.is_empty());
    // Release only the final generator frame, leaving its authored host.
    let mut snapshot = source.snapshot();
    let row = snapshot
        .rows
        .iter_mut()
        .find(|r| matches!(r.own, Own::Story(_)))
        .ok_or("story")?;
    let Own::Story(story) = &mut row.own else {
        return Err("kind".into());
    };
    let removed = story.frames.pop().ok_or("last")?;
    snapshot.rows.retain(|r| r.id != removed);
    let doc = Document::open(snapshot).map_err(|e| format!("{e:?}"))?;
    let before = doc.snapshot();
    let growth = plan(&doc, &[10, 20, 30])?;
    assert_eq!(growth, plan(&doc, &[10, 20, 30])?);
    assert_eq!(before, doc.snapshot());
    let next = apply(&doc, &growth)?;
    assert_eq!(at(&next, 15)?, photo);
    assert_eq!(
        targets(&growth),
        [at(&doc, 12)?, at(&doc, 13)?, at(&next, 14)?]
    );
    assert!(at(&next, 14)? > removed);
    let repeat = plan(&next, &[10, 20, 30])?;
    assert_eq!(repeat.fragments, growth.fragments);
    assert!(repeat.changes.is_empty());
    Ok(())
}

#[test]
fn adjacent_capacity_then_growth_keeps_links_order_and_docket_boundaries() -> Test {
    let doc = setup(&[12, 12])?;
    let doc = role(&doc, 13, PageRole::Continuation { owner: owner()? })?;
    let doc = role(
        &doc,
        14,
        PageRole::Reserved {
            purpose: Some("Contents".into()),
            allowed_owner: Some(owner()?),
        },
    )?;
    let (doc, writes) = done(
        &doc,
        Change::MakeFormat(PageFormat {
            border_width: length(6)?,
        }),
    )?;
    let [Write::Made(format)] = writes.as_slice() else {
        return Err("format".into());
    };
    let run = demand(&doc, &[1, 4, 9, 20, 40])?;
    let inherited = DocketPagination {
        overflow: Overflow::Inherit,
        contraction: Contraction::Inherit,
        ..DEFAULTS
    };
    let doc = done(&doc, Change::SetPagination(run.docket, inherited))?.0;
    let defaults = DocketPagination {
        overflow: Overflow::Automatic,
        continuation_format: Some(format.id),
        ..DEFAULTS
    };
    let result = allocate(&doc, run, defaults, LIMITS).map_err(|e| format!("{e:?}"))?;
    assert_eq!(result.contraction, Contraction::Retain);
    assert_eq!(result.unplaced, 0);
    let next = apply(&doc, &result)?;
    assert_eq!(next.pages().count(), 32);
    assert_eq!(next.row(at(&doc, 14)?), doc.row(at(&doc, 14)?));
    assert_eq!(
        result.fragments.iter().map(|f| f.end).collect::<Vec<_>>(),
        run.ends
    );
    for (n, f) in (12..).zip(&result.fragments) {
        assert_eq!(f.page, at(&next, n)?);
        assert_eq!(f.owner, run.owner);
    }
    for id in targets(&result).into_iter().skip(3) {
        let Some(Own::Page(p)) = next.row(id).map(|r| &r.own) else {
            return Err("page".into());
        };
        assert_eq!(p.working, Some(format.id));
        assert_eq!(p.role, PageRole::Continuation { owner: run.owner });
    }
    for id in doc.dockets().filter(|id| *id != run.docket) {
        assert_eq!(doc.row(id), next.row(id));
    }
    Ok(())
}

#[test]
fn manual_overflow_and_surplus_never_delete_or_claim_pages() -> Test {
    let doc = setup(&[12, 13, 14])?;
    let doc = role(&doc, 13, PageRole::Continuation { owner: owner()? })?;
    let doc = role(
        &doc,
        14,
        PageRole::Reserved {
            purpose: None,
            allowed_owner: Some(owner()?),
        },
    )?;
    let small = plan(&doc, &[2])?;
    assert_eq!(small.released, [at(&doc, 13)?, at(&doc, 14)?]);
    assert_eq!(small.surplus, [at(&doc, 13)?]);
    assert_eq!(small.contraction, Contraction::Remove);
    assert!(small.changes.is_empty());
    let zero = plan(&doc, &[])?;
    assert_eq!(zero.released.len(), 3);
    assert_eq!(zero.surplus, small.surplus);
    let docket = demand(&doc, &[])?.docket;
    let manual = done(&doc, Change::SetPagination(docket, DEFAULTS))?.0;
    let more = plan(&manual, &[1, 2, 3, 4, 5, 6])?;
    assert_eq!(more.unplaced, 3);
    assert_eq!(more.fragments.len(), 3);
    assert!(more.changes.is_empty());
    Ok(())
}

#[test]
fn foreign_and_unassigned_pages_are_barriers_even_before_retained_capacity() -> Test {
    let base = setup(&[12])?;
    let other = Identity::new(201).ok_or("owner")?;
    let base = story::with_story(&base, other.value(), &[at(&base, 18)?])?;
    let base = role(&base, 14, PageRole::Continuation { owner: owner()? })?;
    for barrier in [
        PageRole::Reserved {
            purpose: None,
            allowed_owner: None,
        },
        PageRole::Reserved {
            purpose: None,
            allowed_owner: Some(other),
        },
        PageRole::Continuation { owner: other },
    ] {
        let doc = role(&base, 13, barrier.clone())?;
        let result = plan(&doc, &[1, 2])?;
        let next = apply(&doc, &result)?;
        assert_eq!(at(&next, 14)?, at(&base, 13)?);
        assert_eq!(result.surplus, [at(&base, 14)?]);
        assert_eq!(targets(&result), [at(&base, 12)?, at(&next, 13)?]);
        let conflict = role(&doc, 12, barrier)?;
        assert!(plan(&conflict, &[1]).is_err());
    }
    Ok(())
}

#[test]
fn invalid_measurements_stale_hosts_and_budget_leave_the_source_intact() -> Test {
    let doc = setup(&[19])?;
    let source = doc.snapshot();
    for ends in [&[0, 1], &[1, 1], &[2, 1]] {
        assert!(matches!(
            allocate(&doc, demand(&doc, ends)?, DEFAULTS, LIMITS),
            Err(Error::Measurement(_))
        ));
    }
    assert_eq!(
        allocate(&doc, demand(&doc, &[1, 2, 3, 4])?, DEFAULTS, LIMITS),
        Err(Error::PageLimit)
    );
    let run = demand(&doc, &[1, 2])?;
    for bad in [
        Demand {
            owner: at(&doc, 19)?,
            ..run
        },
        Demand {
            docket: Identity::STARTING_DOCKET,
            ..run
        },
        Demand {
            start: Some(at(&doc, 18)?),
            ..run
        },
    ] {
        assert!(matches!(
            allocate(&doc, bad, DEFAULTS, LIMITS),
            Err(Error::InvalidPlacement(_))
        ));
    }
    assert!(plan(&setup(&[13, 12])?, &[1, 2]).is_err());
    assert_eq!(source, doc.snapshot());
    let next = apply(&doc, &plan(&doc, &[1, 2])?)?;
    assert_eq!(at(&next, 21)?, at(&doc, 20)?);
    Ok(())
}

#[test]
fn new_local_run_needs_an_explicit_start_in_the_requested_docket() -> Test {
    let doc = setup(&[1])?;
    let mut run = demand(&doc, &[5, 8])?;
    run.start = Some(at(&doc, 1)?);
    assert!(allocate(&doc, run, DEFAULTS, LIMITS).is_err());
    run.start = Some(at(&doc, 15)?);
    let empty = allocate(&doc, Demand { ends: &[], ..run }, DEFAULTS, LIMITS)
        .map_err(|e| format!("{e:?}"))?;
    assert!(empty.released.is_empty() && empty.changes.is_empty());
    let result = allocate(&doc, run, DEFAULTS, LIMITS).map_err(|e| format!("{e:?}"))?;
    let next = apply(&doc, &result)?;
    assert_eq!(targets(&result), [at(&doc, 15)?, at(&next, 16)?]);
    Ok(())
}

fn two_runs(
    source: &Document,
    runs: [Demand<'_>; 2],
) -> Result<verity_studio::pagination::Pass, Error> {
    use verity_studio::pagination::Pass;
    let mut draft = source.clone();
    let mut pass = Pass::default();
    for run in runs {
        let allocation = allocate(&draft, run, DEFAULTS, LIMITS)?;
        let Outcome::Done(next, ..) = draft.apply_group(allocation.changes.clone())? else {
            return Err(Error::InvalidPlacement(run.owner));
        };
        draft = next;
        pass.changes.extend(allocation.changes);
        pass.layout.fragments.extend(allocation.fragments);
    }
    Ok(pass)
}

#[test]
fn two_runs_on_one_draft_keep_distinct_ids_through_retries_and_undo() -> Test {
    use verity_studio::pagination::Session;
    let doc = setup(&[12])?;
    let other = Identity::new(201).ok_or("other")?;
    let doc = story::with_story(&doc, other.value(), &[at(&doc, 17)?])?;
    let first = demand(&doc, &[10, 20])?;
    let second = Demand {
        owner: other,
        ..first
    };
    let explain = |e: Error| e.message(|_| None);
    let mut session = Session::new(doc.clone(), None).map_err(explain)?;
    let review = session
        .prepare(&[], LIMITS, |input| two_runs(input.source, [first, second]))
        .map_err(explain)?;
    assert_eq!(session.document(), &doc);
    let [_, a, _, b] = review.layout().fragments.as_slice() else {
        return Err("placements".into());
    };
    let (a, b) = (a.page, b.page);
    assert_ne!(a, b);
    assert!(session.apply(review, Some(b)).map_err(explain)?);
    assert_eq!(session.history_depth(), (1, 0));
    assert_eq!(at(session.document(), 13)?, a);
    assert_eq!(at(session.document(), 19)?, b);
    assert!(session.replay(Direction::Backward).map_err(explain)?);
    assert_eq!(session.document().snapshot().rows, doc.snapshot().rows);
    assert!(session.replay(Direction::Forward).map_err(explain)?);
    assert_eq!(session.focus(), Some(b));
    Ok(())
}

#[test]
fn measured_pages_follow_only_occupied_occurrences() -> Test {
    use verity_studio::pagination::measured_fragments;
    let doc = setup(&[12, 12, 13, 14, 15])?;
    let before = doc.snapshot();
    let run = demand(&doc, &[6, 12])?;
    let (first, third) = (at(&doc, 12)?, at(&doc, 14)?);
    let measured = measured_fragments(&doc, run, &[first, third]).map_err(|e| format!("{e:?}"))?;
    let parts = measured
        .iter()
        .map(|f| (f.owner, f.page, f.end))
        .collect::<Vec<_>>();
    assert_eq!(parts, [(owner()?, first, 6), (owner()?, third, 12)]);
    for pages in [
        [third, first],
        [first, first],
        [first, at(&doc, 16)?],
        [first, at(&doc, 20)?],
    ] {
        assert!(measured_fragments(&doc, run, &pages).is_err());
    }
    assert!(measured_fragments(&doc, run, &[first]).is_err());
    let stale = Demand {
        start: Some(third),
        ..run
    };
    assert_eq!(
        measured_fragments(&doc, stale, &[first, third]),
        Err(Error::InvalidPlacement(third))
    );
    for ends in [[0, 2], [1, 1], [2, 1]] {
        assert!(matches!(
            measured_fragments(&doc, Demand { ends: &ends, ..run }, &[first, third]),
            Err(Error::Measurement(_))
        ));
    }
    assert_eq!(doc.snapshot(), before);
    Ok(())
}

#[test]
fn contents_leave_undo_capacity_and_other_dockets_alone() -> Test {
    let doc = setup(&[13])?;
    let doc = role(&doc, 14, PageRole::Continuation { owner: owner()? })?;
    let held = at(&doc, 14)?;
    let policy = DocketPagination {
        overflow: Overflow::Automatic,
        ..DEFAULTS
    };
    let mut run = demand(&doc, &[1])?;
    run.start = Some(at(&doc, 13)?);
    let available = allocate_contents(&doc, run, policy, &[]).map_err(|e| format!("{e:?}"))?;
    assert_eq!(targets(&available), [held]);
    let blocked = allocate_contents(&doc, run, policy, &[held]).map_err(|e| format!("{e:?}"))?;
    assert!(!blocked.changes.is_empty());
    assert!(!targets(&blocked).contains(&held));
    let foreign = at(&doc, 1)?;
    run.start = Some(foreign);
    assert_eq!(
        allocate_contents(&doc, run, policy, &[]).err(),
        Some(Error::InvalidPlacement(foreign))
    );
    Ok(())
}
