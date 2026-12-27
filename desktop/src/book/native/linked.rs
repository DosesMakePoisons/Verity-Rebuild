//! Follow a linked draft through Door and Studio without measuring invalid plans.
mod measurement;
mod spill;
use super::{Book, Change, Document, Identity, Outcome, local, model};
use crate::{capture, font::Fonts};
use verity_document::{DocketPagination, Facing, Refusal};
use verity_studio::pagination::Limits;
const DEFAULTS: DocketPagination = DocketPagination::legacy(Facing::Single, 1);
const LIMITS: Limits = Limits {
    pages: 2,
    passes: 4,
};
type Test<T = ()> = Result<T, String>;
use std::{cell::Cell, num::NonZeroU64, sync::Arc};

use verity_door::{
    Capture,
    story::{
        Action, Error, PlaceError, Position, TextError,
        measure::{Direction, Engine, Failure, Question, Run},
        placement::{Frame, Plan, Point, Size},
    },
};
use verity_numbers::length::Length;

use verity_studio::pagination::{Demand, allocate};

fn ok<T, E: std::fmt::Debug>(value: Result<T, E>) -> Test<T> {
    value.map_err(|e| format!("{e:?}"))
}
struct Count(Cell<usize>, Fonts);
impl Engine for Count {
    fn cache_token(&self) -> Option<Arc<()>> {
        self.1.cache_token()
    }
    fn identity(&self) -> (&'static str, u32) {
        self.1.identity()
    }
    fn supports(&self, q: &Question<'_>, d: Direction) -> Result<(), Failure> {
        self.0.set(self.0.get().saturating_add(1));
        self.1.supports(q, d)
    }
    fn line(&self, q: &Question<'_>, start: usize, width: Length) -> Result<Run, Failure> {
        self.0.set(self.0.get().saturating_add(1));
        self.1.line(q, start, width)
    }
}

fn plan(hosts: &[(Identity, Identity)]) -> Test<Plan<'static>> {
    let side = ok(Length::new(20_000_000))?;
    let mut frames = vec![];
    for &(key, page) in hosts {
        frames.push(Frame {
            key: NonZeroU64::new(key.value()).ok_or("key")?,
            page,
            origin: Point::new(Length::ZERO, Length::ZERO),
            size: ok(Size::new(side, side))?,
            obstacles: &[],
        });
    }
    ok(Plan::new(frames, Direction::LeftToRight))
}

struct Sample {
    doc: Arc<Document>,
    a: Identity,
    b: Identity,
    docket: Identity,
    first: Identity,
    second: Identity,
    foreign: Identity,
}

fn changed(doc: &Document, change: Change) -> Test<Document> {
    let Outcome::Done(doc, ..) = ok(doc.apply(change))? else {
        return Err("change".into());
    };
    Ok(doc)
}
fn attach(doc: &Document, owner: Identity, at: usize, page: Identity) -> Test<Document> {
    let frame = model::Frame {
        key: format!("added-{}", doc.snapshot().counter),
        page,
        rect: [40, 60, 240, 120],
        anchor: None,
    };
    changed(doc, Change::AttachFrame(owner, at, frame))
}

fn publication(cap: &Capture) -> Test<Sample> {
    let (book, _) = Book::load(cap, None)?;
    let live = &book.work.live;
    let mut stories = book
        .work
        .doc
        .stories
        .iter()
        .filter(|t| t.frames.len() == 1 && t.frames[0].page == 0);
    let mut next = || local(live.bases[&stories.next().ok_or("cover story")?.id], 0);
    let (a, b) = (next()?, next()?);
    let first = live.slots[0];
    let second = live.slots[1];
    let foreign = live.slots[2];
    let docket = ok(live.document.page_place(first))?.docket;
    let doc = attach(&live.document, a, 1, first)?;
    let doc = Arc::new(attach(&doc, a, 2, second)?);
    Ok(Sample {
        doc,
        a,
        b,
        docket,
        first,
        second,
        foreign,
    })
}

#[test]
fn docket_is_not_the_generator() -> Test {
    let cap = capture()?;
    let sample = publication(&cap)?;
    let doc = &sample.doc;
    let mut a = ok(cap.linked_story(doc.clone(), sample.a, "alpha"))?;
    let b = ok(cap.linked_story(doc.clone(), sample.b, "beta"))?;
    let stamp = a.stamp();
    assert_eq!(stamp.owner(), sample.docket);
    assert_eq!(b.stamp().owner(), stamp.owner());
    assert_eq!(a.hosts(&b.stamp()).err(), Some(PlaceError::Stale));
    let hosts = ok(a.hosts(&stamp))?;
    assert_eq!(hosts.document, doc.as_ref());
    let Some(verity_document::Own::Story(row)) = doc.row(sample.a).map(|r| &r.own) else {
        return Err("generator".into());
    };
    assert!(
        hosts
            .frames
            .iter()
            .map(|v| v.0)
            .eq(row.frames.iter().copied())
    );
    assert!(
        hosts
            .frames
            .iter()
            .map(|v| v.1)
            .eq([sample.first, sample.first, sample.second])
    );
    assert_eq!(hosts.generator, sample.a);
    assert_eq!(ok(b.hosts(&b.stamp()))?.generator, sample.b);
    check_allocation(&hosts, &sample)?;
    let good = plan(hosts.frames)?;
    let counter = Count(Cell::new(0), Fonts::load()?);
    let edit = ok(a.preview(
        &stamp,
        [Action::Replace(Position(0, 0), Position(0, 1), "X")],
    ))?;
    ok(a.trial_place(&edit, &good, &counter))?;
    assert!(counter.0.get() > 0);
    assert!(ok(a.accept(edit))?);
    counter.0.set(0);
    assert_eq!(a.hosts(&stamp).err(), Some(PlaceError::Stale));
    assert_eq!(
        a.place(&stamp, &good, &counter).err(),
        Some(PlaceError::Stale)
    );
    assert_eq!(a.install_history(vec![b], vec![]), Err(Error::Stale));
    assert_eq!(counter.0.get(), 0);
    Ok(())
}

#[test]
fn reject_incorrect_occurrences_before_measurement() -> Test {
    let cap = capture()?;
    let sample = publication(&cap)?;
    let doc = &sample.doc;
    let a = ok(cap.linked_story(doc.clone(), sample.a, "alpha"))?;
    let stamp = a.stamp();
    let edit = ok(a.preview(
        &stamp,
        [Action::Replace(Position(0, 0), Position(0, 1), "Y")],
    ))?;
    let [x, y, z] = *ok(a.hosts(&stamp))?.frames else {
        return Err("chain".into());
    };
    let counter = Count(Cell::new(0), Fonts::load()?);
    for changed in [
        vec![z, y, x],
        vec![y, x, z],
        vec![x, y],
        vec![x, y, (z.0, sample.foreign)],
        vec![
            (ok(doc.story_hosts(sample.b, sample.docket))?[0].0, x.1),
            y,
            z,
        ],
    ] {
        let bad = plan(&changed)?;
        assert_eq!(
            a.place(&stamp, &bad, &counter).err(),
            Some(PlaceError::Page)
        );
        assert_eq!(
            a.trial_place(&edit, &bad, &counter).err(),
            Some(PlaceError::Page)
        );
    }
    assert_eq!(counter.0.get(), 0);
    for (page, reason) in [
        (sample.first, Refusal::PlaceOutOfRange(sample.first)),
        (sample.foreign, Refusal::PlaceOutOfRange(sample.a)),
    ] {
        let invalid = attach(doc, sample.a, 3, page)?;
        assert_eq!(
            cap.linked_story(Arc::new(invalid), sample.a, "beta").err(),
            Some(Error::Text(TextError::Document(reason)))
        );
    }
    Ok(())
}

fn check_allocation(hosts: &verity_door::story::Hosts<'_>, sample: &Sample) -> Test {
    let request = Demand {
        owner: hosts.generator,
        docket: hosts.docket,
        start: None,
        ends: &[2, 5],
    };
    let result = ok(allocate(hosts.document, request, DEFAULTS, LIMITS))?;
    assert!(result.fragments.iter().all(|f| f.owner == hosts.generator));
    assert!(
        result
            .fragments
            .iter()
            .map(|f| f.page)
            .eq([sample.first, sample.second])
    );
    assert!(
        allocate(
            hosts.document,
            Demand {
                owner: hosts.docket,
                ..request
            },
            DEFAULTS,
            LIMITS
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn retention_keeps_old_assignments_separate() -> Test {
    use verity_document::{Change, PageRole};
    let cap = capture()?;
    let sample = publication(&cap)?;
    let doc = &sample.doc;
    let old = ok(cap.linked_story(doc.clone(), sample.a, "alpha"))?;
    let stamp = old.stamp();
    let page = sample.second;
    let role = PageRole::Continuation { owner: sample.b };
    let changed = changed(doc, Change::SetPageRole(page, role))?;
    assert_eq!(
        cap.linked_story(Arc::new(changed), sample.a, "alpha").err(),
        Some(Error::Text(TextError::Document(Refusal::PageProtected(
            page
        ))))
    );
    let hosts = ok(old.hosts(&stamp))?;
    assert_eq!(hosts.document, doc.as_ref());
    check_allocation(&hosts, &sample)
}
