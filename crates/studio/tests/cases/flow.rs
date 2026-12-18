//! Settlement rebuilds the full story proposal on every pass.
#[path = "flow/exit.rs"]
mod exit;
#[path = "flow/spill.rs"]
mod spill;
use super::story;
use verity_document::fixtures::{book, done};
use verity_document::{
    Change, Direction, DocketPagination, Document, Facing, Identity, Outcome, Overflow, Own,
    PageRole, Refusal, publication::Frame,
};
use verity_studio::pagination::{Demand, Error, Fragment, Limits, Session, flow};
type Test<T = ()> = Result<T, String>;
const FRONT: Identity = Identity::STARTING_DOCKET;
const DEFAULTS: DocketPagination = DocketPagination::legacy(Facing::Single, 1);
const LIMITS: Limits = Limits {
    pages: 3,
    passes: 6,
};
fn id(n: u64) -> Test<Identity> {
    Identity::new(n).ok_or_else(|| "identity".into())
}
fn setup() -> Test<Document> {
    let doc = book()?;
    let doc = done(
        &doc,
        Change::SetPagination(
            FRONT,
            DocketPagination {
                overflow: Overflow::Automatic,
                ..DEFAULTS
            },
        ),
    )?
    .0;
    let doc = story::with_story(&doc, 101, &[doc.pages().next().ok_or("first")?])?;
    story::with_story(&doc, 201, &[doc.pages().nth(1).ok_or("second")?])
}

fn make(fragment: &Fragment) -> Frame {
    Frame {
        key: format!(
            "story-{}-page-{}",
            fragment.owner.value(),
            fragment.page.value()
        ),
        page: fragment.page,
        rect: [1, 2, 32, 40],
        anchor: None,
    }
}
fn run(owner: Identity, ends: &[usize]) -> Demand<'_> {
    Demand {
        owner,
        docket: FRONT,
        start: None,
        ends,
    }
}
fn chain(doc: &Document, owner: Identity) -> Test<Vec<Identity>> {
    let Some(Own::Story(story)) = doc.row(owner).map(|r| &r.own) else {
        return Err("owner".into());
    };
    story
        .frames
        .iter()
        .map(|&id| match doc.row(id).map(|r| &r.own) {
            Some(Own::Frame(frame)) => Ok(frame.page),
            _ => Err("missing frame".into()),
        })
        .collect()
}
fn verify(review: &verity_studio::pagination::Review, after: &Document) -> Test<Identity> {
    let owner = id(101)?;
    let second = id(201)?;
    let pages = review
        .layout()
        .fragments
        .iter()
        .map(|f| f.page)
        .collect::<Vec<_>>();
    let [start, middle, end, other, last] = pages.as_slice() else {
        return Err("five pages".into());
    };
    assert_eq!(chain(after, owner)?, [*start, *middle, *end]);
    assert_eq!(chain(after, second)?, [*other, *last]);
    for (page, owner) in [(*middle, owner), (*end, owner), (*last, second)] {
        assert_eq!(
            after.page_facts(page).map_err(Refusal::sentence)?.role,
            PageRole::Continuation { owner }
        );
    }
    Ok(*last)
}
#[test]
fn retries_keep_growth() -> Test {
    let doc = setup()?;
    let owner = id(101)?;
    let second = id(201)?;
    let first = doc.pages().next().ok_or("first")?;
    let mut session = Session::new(doc.clone(), Some(first)).map_err(|e| format!("{e:?}"))?;
    let mut counts = vec![];
    let review = session
        .prepare(&[Change::SetTitle("Growth".into())], LIMITS, |input| {
            let count = input.candidate.page_count(FRONT)?;
            counts.push(count);
            assert_eq!(input.source.page_count(FRONT)?, 2);
            let ends: &[usize] = if count == 2 { &[10, 20] } else { &[10, 18, 20] };
            let mut runs = vec![run(second, &[4, 8]), run(owner, ends)];
            if count == 5 {
                runs.reverse();
            }
            flow(&input, runs, DEFAULTS, |_, f| Ok(make(f)))
        })
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(counts, [2, 4, 5, 5]);
    let Outcome::Done(after, ..) = review.outcome() else {
        return Err("growth".into());
    };
    let saved = after.clone();
    assert_eq!(
        saved.snapshot().counter,
        doc.snapshot().counter.saturating_add(6)
    );
    assert_eq!(Document::open(saved.snapshot()), Ok(saved.clone()));
    let last = verify(&review, after)?;
    assert_eq!(session.document(), &doc);
    assert_eq!(session.apply(review, Some(last)), Ok(true));
    assert_eq!(session.history_depth(), (1, 0));
    assert_eq!(session.replay(Direction::Backward), Ok(true));
    assert_eq!(session.document().snapshot().rows, doc.snapshot().rows);
    assert_eq!(session.focus(), Some(first));
    assert_eq!(session.replay(Direction::Forward), Ok(true));
    assert_eq!(session.document(), &saved);
    assert_eq!(session.focus(), Some(last));
    let same = session
        .prepare(&[], LIMITS, |input| {
            flow(
                &input,
                vec![run(owner, &[10, 18, 20]), run(second, &[4, 8])],
                DEFAULTS,
                |_, _| Err(Error::PassLimit),
            )
        })
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(session.apply(same, None), Ok(false));
    assert_eq!(session.history_depth(), (1, 0));
    Ok(())
}

#[test]
fn late_frame_failure_preserves_redo_and_counters() -> Test {
    let doc = setup()?;
    let first = id(101)?;
    let second = id(201)?;
    let focus = doc.pages().next();
    let mut session = Session::new(doc.clone(), focus).map_err(|e| format!("{e:?}"))?;
    let title = session
        .prepare(&[Change::SetTitle("New".into())], LIMITS, |_| {
            Ok(verity_studio::pagination::Pass::default())
        })
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(session.apply(title, None), Ok(true));
    assert_eq!(session.replay(Direction::Backward), Ok(true));
    session.mark_saved();
    let runs = vec![run(second, &[2, 4]), run(first, &[1, 3])];
    let fail = session.prepare(&[], LIMITS, |input| {
        flow(&input, runs.clone(), DEFAULTS, |_, f| {
            let mut frame = make(f);
            frame.rect = [1, 2, i64::from(f.owner != second), 20];
            Ok(frame)
        })
    });
    assert_eq!(
        fail.err(),
        Some(Error::Refused(Refusal::SizeNotPositive(None)))
    );
    let budget = session.prepare(&[], Limits { pages: 1, ..LIMITS }, |input| {
        flow(&input, runs.clone(), DEFAULTS, |_, f| Ok(make(f)))
    });
    assert_eq!(budget.err(), Some(Error::PageLimit));
    assert_eq!(session.document(), &doc);
    assert_eq!(session.history_depth(), (0, 1));
    assert_eq!(session.focus(), focus);
    assert!(!session.dirty());
    Ok(())
}

#[test]
fn manual_and_reserved_capacity() -> Test {
    let doc = setup()?;
    let owner = id(101)?;
    let measured = run(owner, &[10, 20, 31]);
    let manual = done(&doc, Change::SetPagination(FRONT, DEFAULTS))?.0;
    let session = Session::new(manual, None).map_err(|e| format!("{e:?}"))?;
    let review = session
        .prepare(&[], LIMITS, |input| {
            flow(&input, vec![measured], DEFAULTS, |_, _| {
                Err(Error::PassLimit)
            })
        })
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(review.layout().unplaced.get(&(owner, FRONT)), Some(&2));
    assert_eq!(review.outcome(), &Outcome::NothingToDo);
    let doc = done(
        &doc,
        Change::AddPage(FRONT, 1, verity_document::fixtures::page()?),
    )?
    .0;
    let reserved = doc.pages().nth(1).ok_or("reservation")?;
    let role = PageRole::Reserved {
        purpose: None,
        allowed_owner: Some(owner),
    };
    let doc = done(&doc, Change::SetPageRole(reserved, role.clone()))?.0;
    let session = Session::new(doc.clone(), None).map_err(|e| format!("{e:?}"))?;
    let review = session
        .prepare(&[], Limits { pages: 1, ..LIMITS }, |input| {
            flow(&input, vec![measured], DEFAULTS, |_, f| Ok(make(f)))
        })
        .map_err(|e| format!("{e:?}"))?;
    let Outcome::Done(after, ..) = review.outcome() else {
        return Err("capacity".into());
    };
    assert_eq!(chain(after, owner)?.get(1), Some(&reserved));
    assert_eq!(
        after.page_facts(reserved).map_err(Refusal::sentence)?.role,
        role
    );
    assert_eq!(after.page_count(FRONT), Ok(4));
    Ok(())
}

#[test]
fn invalid_frame_targets_fail() -> Test {
    let doc = setup()?;
    let owner = id(101)?;
    let page = doc.pages().next().ok_or("page")?;
    let before = doc.snapshot();
    let frame = make(&Fragment {
        owner,
        page,
        end: 1,
    });
    for (op, reason) in [
        (
            Change::AttachFrame(owner, 2, frame.clone()),
            Refusal::PlaceOutOfRange(owner),
        ),
        (
            Change::AttachFrame(page, 1, frame.clone()),
            Refusal::WrongKind(page),
        ),
        (
            Change::AttachFrame(
                owner,
                1,
                Frame {
                    page: owner,
                    ..frame.clone()
                },
            ),
            Refusal::WrongKind(owner),
        ),
        (
            Change::AttachFrame(
                owner,
                1,
                Frame {
                    key: "Frame 103".into(),
                    ..frame.clone()
                },
            ),
            Refusal::NameTaken(id(103)?),
        ),
        (
            Change::AttachFrame(
                owner,
                1,
                Frame {
                    rect: [i64::MAX, 0, 1, 1],
                    ..frame.clone()
                },
            ),
            Refusal::FormatOutOfRange(None),
        ),
    ] {
        assert_eq!(doc.apply(op), Err(reason));
    }
    assert_eq!(doc.snapshot(), before);
    Ok(())
}
#[test]
fn foreign_hosts_and_duplicate_runs_fail() -> Test {
    let doc = setup()?;
    let owner = id(101)?;
    let page = doc.pages().next().ok_or("page")?;
    let before = doc.snapshot();
    let frame = make(&Fragment {
        owner,
        page,
        end: 1,
    });
    let protected = done(
        &doc,
        Change::SetPageRole(page, PageRole::Continuation { owner: id(201)? }),
    )?
    .0;
    assert_eq!(
        protected.apply(Change::AttachFrame(owner, 1, frame.clone())),
        Err(Refusal::PageProtected(page))
    );
    let session = Session::new(doc.clone(), None).map_err(|e| format!("{e:?}"))?;
    let demand = run(owner, &[1, 2]);
    let duplicate = session.prepare(&[], LIMITS, |input| {
        flow(&input, vec![demand, demand], DEFAULTS, |_, f| Ok(make(f)))
    });
    assert_eq!(duplicate.err(), Some(Error::InvalidPlacement(owner)));
    let wrong = session.prepare(&[], LIMITS, |input| {
        flow(&input, vec![demand], DEFAULTS, |_, _| Ok(frame.clone()))
    });
    assert_eq!(wrong.err(), Some(Error::InvalidPlacement(page)));
    assert_eq!(session.document().snapshot(), before);
    Ok(())
}

#[test]
fn repeated_hosts_and_later_docket_keep_their_chain_positions() -> Test {
    let doc = setup()?;
    let first = doc.pages().next().ok_or("first")?;
    let later = doc.pages().nth(2).ok_or("later")?;
    let owner = id(301)?;
    let doc = story::with_story(&doc, 301, &[first, first, later])?;
    let session = Session::new(doc.clone(), None).map_err(|e| format!("{e:?}"))?;
    let measured = run(owner, &[5, 10]);
    let add = Change::AddPage(FRONT, 2, verity_document::fixtures::page()?);
    let over = session.prepare(&[add], Limits { pages: 1, ..LIMITS }, |input| {
        assert_eq!(input.limits.pages, 0);
        flow(&input, vec![measured], DEFAULTS, |_, f| Ok(make(f)))
    });
    assert_eq!(over.err(), Some(Error::PageLimit));
    let review = session
        .prepare(&[], LIMITS, |input| {
            flow(&input, vec![measured], DEFAULTS, |_, f| Ok(make(f)))
        })
        .map_err(|e| format!("{e:?}"))?;
    let Outcome::Done(after, ..) = review.outcome() else {
        return Err("growth".into());
    };
    let new = after.pages().nth(1).ok_or("new")?;
    assert_eq!(chain(after, owner)?, [first, first, new, later]);
    assert_eq!(
        after.page_place(new).map_err(Refusal::sentence)?.docket,
        FRONT
    );
    assert_eq!(session.document(), &doc);
    Ok(())
}
