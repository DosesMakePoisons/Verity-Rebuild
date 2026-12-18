//! Shared pagination across the six-docket publication.
use super::*;

#[test]
fn alternating_manual_remainders_identify_the_generator() -> Test {
    let doc = book()?;
    let later = doc.dockets().nth(1).ok_or("later")?;
    let first = doc.pages().next().ok_or("first")?;
    let next = doc.pages().nth(2).ok_or("next")?;
    let doc = story::with_story(&doc, 101, &[first, next])?;
    let owner = id(101)?;
    let session = Session::new(doc.clone(), Some(first)).map_err(|e| format!("{e:?}"))?;
    let mut flip = false;
    let error = session.prepare(&[], LIMITS, |input| {
        flip = !flip;
        let short: &[usize] = &[1, 2];
        let long: &[usize] = &[1, 2, 3];
        let (a, b) = if flip { (short, long) } else { (long, short) };
        flow(
            &input,
            vec![
                run(owner, a),
                Demand {
                    docket: later,
                    ..run(owner, b)
                },
            ],
            DEFAULTS,
            |_, _| Err(Error::PassLimit),
        )
    });
    assert_eq!(
        error.err(),
        Some(Error::Cycle {
            target: Some(owner),
            folios: vec![]
        })
    );
    assert_eq!(session.document(), &doc);
    assert_eq!(session.history_depth(), (0, 0));
    Ok(())
}

use verity_studio::pagination::{Review, output_plan, protection::Intent};

struct Book {
    doc: Document,
    body: Identity,
    pages: [Identity; 6],
    a: Identity,
    b: Identity,
}

fn publication() -> Test<Book> {
    let doc = book()?;
    let body = doc.dockets().nth(2).ok_or("Part II")?;
    let pages: [Identity; 6] = doc
        .row(body)
        .ok_or("body")?
        .order()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "six pages")?;
    let [first, middle, blank, other, foreign, _] = pages;
    let front = doc.pages().next().ok_or("front")?;
    let doc = story::with_story(&doc, 101, &[front, first, middle])?;
    let mut doc = story::with_story(&doc, 201, &[other])?;
    let (a, b) = (id(101)?, id(201)?);
    let Some(Own::Docket(facts)) = doc.row(body).map(|r| &r.own) else {
        return Err("policy".into());
    };
    let policy = DocketPagination {
        overflow: Overflow::Automatic,
        ..facts.pagination
    };
    doc = done(&doc, Change::SetPagination(body, policy))?.0;
    for (page, role) in [
        (middle, PageRole::Continuation { owner: a }),
        (
            blank,
            PageRole::Reserved {
                purpose: None,
                allowed_owner: None,
            },
        ),
        (
            foreign,
            PageRole::Reserved {
                purpose: None,
                allowed_owner: Some(a),
            },
        ),
    ] {
        doc = done(&doc, Change::SetPageRole(page, role))?.0;
    }
    Ok(Book {
        doc,
        body,
        pages,
        a,
        b,
    })
}

impl Book {
    fn review(&self, session: &Session, fail: bool) -> Result<Review, Error> {
        let edits = Intent::PlaceObject(self.pages[1]).protection(session.document())?;
        let mut runs = vec![
            Demand {
                docket: self.body,
                ..run(self.b, &[3, 7])
            },
            run(self.a, &[4, 8, 12]),
            Demand {
                docket: self.body,
                ..run(self.a, &[5, 9, 13])
            },
        ];

        let build = |doc: &Document, f: &Fragment| self.frame(doc, f, fail);
        session.prepare(edits.as_slice(), LIMITS, |input| {
            runs.reverse();
            flow(&input, runs.clone(), DEFAULTS, build)
        })
    }

    fn frame(&self, draft: &Document, f: &Fragment, fail: bool) -> Result<Frame, Error> {
        let mut frame = make(f);
        if fail && f.owner == self.b {
            assert_eq!(draft.page_count(self.body)?, 8);
            assert_eq!(draft.page_facts(self.pages[1])?.role, PageRole::Authored);
            frame.rect[2] = 0;
        }
        Ok(frame)
    }

    fn check(&self, doc: &Document) -> Test<Identity> {
        let [first, middle, blank, other, foreign, last] = self.pages;
        let order = doc
            .row(self.body)
            .ok_or("body")?
            .order()
            .collect::<Vec<_>>();
        let [_, _, x, _, _, y, _, _] = order.as_slice() else {
            return Err("growth".into());
        };
        assert_eq!(order, [first, middle, *x, blank, other, *y, foreign, last]);
        let front = doc.pages().next().ok_or("front")?;
        assert_eq!(chain(doc, self.a)?, [front, first, middle, *x]);
        assert_eq!(chain(doc, self.b)?, [other, *y]);
        assert_eq!(
            doc.page_facts(middle).map_err(Refusal::sentence)?.role,
            PageRole::Authored
        );
        for (page, owner) in [(*x, self.a), (*y, self.b)] {
            assert_eq!(
                doc.page_facts(page).map_err(Refusal::sentence)?.role,
                PageRole::Continuation { owner }
            );
        }
        for page in [blank, foreign] {
            assert_eq!(doc.row(page), self.doc.row(page));
        }
        for docket in self.doc.dockets().filter(|&d| d != self.body) {
            assert_eq!(doc.row(docket), self.doc.row(docket));
        }
        Ok(*y)
    }
}

#[test]
fn two_generators_protection_and_reservations_replay_together() -> Test {
    let fixture = publication()?;
    let focus = Some(fixture.pages[1]);
    let mut session = Session::new(fixture.doc.clone(), focus).map_err(|e| format!("{e:?}"))?;
    let review = fixture
        .review(&session, false)
        .map_err(|e| format!("{e:?}"))?;
    let layout = review.layout().clone();
    assert_eq!(layout.unplaced.len(), 1);
    assert_eq!(layout.unplaced.get(&(fixture.a, FRONT)), Some(&2));
    assert_eq!(layout.fragments.len(), 6);
    let Outcome::Done(after, ..) = review.outcome() else {
        return Err("missing growth".into());
    };
    let target = Some(fixture.check(after)?);
    let saved = after.clone();
    assert_eq!(session.document(), &fixture.doc);
    assert_eq!(session.apply(review, target), Ok(true));
    assert_eq!(session.document(), &saved);
    assert_eq!(session.history_depth(), (1, 0));
    assert_eq!(session.replay(Direction::Backward), Ok(true));
    let mut before = fixture.doc.snapshot();
    before.counter = saved.snapshot().counter;
    assert_eq!(session.document().snapshot(), before);
    assert_eq!(session.focus(), focus);
    session.mark_saved();
    assert_eq!(
        fixture.review(&session, true).err(),
        Some(Error::Refused(Refusal::SizeNotPositive(None)))
    );
    assert_eq!(session.document().snapshot(), before);
    assert_eq!(session.focus(), focus);
    assert_eq!(session.history_depth(), (0, 1));
    assert!(!session.dirty());
    assert_eq!(session.replay(Direction::Forward), Ok(true));
    assert_eq!(session.document(), &saved);
    assert_eq!(session.focus(), target);
    let reopened = Document::open(saved.snapshot()).map_err(|e| format!("{e:?}"))?;
    assert_eq!(reopened, saved);
    let sides = output_plan(&reopened, DEFAULTS).map_err(|e| format!("{e:?}"))?;
    assert_eq!(sides.len(), 32);
    assert!(sides.iter().filter_map(|side| side.page).eq(saved.pages()));
    assert_eq!(output_plan(&saved, DEFAULTS), Ok(sides));
    let mut again = Session::new(reopened, target).map_err(|e| format!("{e:?}"))?;
    let same = fixture
        .review(&again, false)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(same.layout(), &layout);
    assert_eq!(same.outcome(), &Outcome::NothingToDo);
    assert_eq!(again.apply(same, target), Ok(false));
    assert_eq!(again.history_depth(), (0, 0));
    assert!(!again.dirty());
    Ok(())
}
