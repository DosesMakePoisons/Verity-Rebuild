//! Native chain and volatile history must agree before changing hosts.
use super::{A, Check, Error, Length, Pos, Refusal, TextError, fixture, id, ok, open};
use std::{num::NonZeroU64, sync::Arc};
use verity_document::fixtures::with_story;
use verity_door::story::{
    PlaceError,
    measure::Direction,
    placement::{Frame, Plan, Point, Size},
};
use verity_stand_in::StandIn;

#[test]
fn adoption_requires_owned_unlinked_pages_on_the_same_revision() -> Check {
    let (cap, base) = open(&fixture("shared"))?;
    let (peer, _) = open(&fixture("reordered"))?;
    let doc = Arc::new(with_story(&cap.publication_base(), 101, &[id(4)?])?);
    let docket = id(1)?;
    let mut target = ok(cap.story(base, docket, "text"))?;
    let stamp = target.stamp();
    let preview = ok(cap.publication_story(doc.clone(), docket, "text"))?;
    let mut linked = ok(cap.linked_story(doc.clone(), id(101)?, "text"))?;
    let borrowed = ok(cap.story(base, docket, "text"))?;
    let foreign = ok(peer.publication_story(doc.clone(), docket, "text"))?;
    let other = ok(cap.publication_story(doc.clone(), id(9)?, "text"))?;
    for stale in [&borrowed, &foreign, &other, &linked] {
        assert_eq!(target.adopt_hosts(stale), Err(Error::Stale));
        ok(target.read(&stamp))?;
    }
    assert_eq!(linked.adopt_hosts(&preview), Err(Error::Stale));
    assert_eq!(
        linked.install_history(vec![], vec![preview]),
        Err(Error::Stale)
    );
    let earlier = ok(cap.linked_story(doc.clone(), id(101)?, "earlier"))?;
    ok(linked.install_history(vec![earlier], vec![]))?;
    assert!(ok(linked.undo(&linked.stamp()))?);
    let owned = ok(cap.publication_story(doc, docket, "text"))?;
    ok(target.adopt_hosts(&owned))?;
    assert_eq!(target.read(&stamp).err(), Some(Error::Stale));
    Ok(())
}

#[test]
fn measurement_counts_paragraphs_once_per_occupied_page() -> Check {
    let (cap, _) = open(&fixture("shared"))?;
    let owner = id(101)?;
    let p = id(12)?;
    let q = id(20)?;
    let mixed = with_story(&cap.publication_base(), 101, &[p, id(18)?])?;
    assert_eq!(
        cap.linked_story(Arc::new(mixed), owner, "ab").err(),
        Some(Error::Text(TextError::Document(Refusal::PlaceOutOfRange(
            owner
        ))))
    );
    let doc = Arc::new(with_story(&cap.publication_base(), 101, &[p, p, q, q])?);
    let story = ok(cap.linked_story(doc, owner, "abcde"))?;
    let edit = ok(story.preview(&story.stamp(), (0..4).map(|i| A::Split(Pos(i, 1)))))?;
    let leading = ok(ok(story.read(&story.stamp()))?.resolved(0))?
        .formats
        .leading;
    let mut frames = Vec::new();
    for (k, page) in [(103, p), (104, p), (105, q), (106, q)] {
        frames.push(Frame {
            key: NonZeroU64::new(k).ok_or("key")?,
            page,
            origin: Point::new(Length::ZERO, Length::ZERO),
            size: ok(Size::new(ok(Length::new(20_000_000))?, leading))?,
            obstacles: &[],
        });
    }
    let plan = ok(Plan::new(frames, Direction::LeftToRight))?;
    let m = ok(story.measure_linked(&edit, &plan, &StandIn))?;
    assert_eq!(m.pages, [p, q]);
    assert_eq!(m.ends, [4, 8]);
    assert_eq!(
        m.frames,
        (0..4)
            .map(|i| Pos(i, 0)..Pos(i.saturating_add(1), 0))
            .collect::<Vec<_>>()
    );
    assert_eq!(m.placed.remainder(), Some(Pos(4, 0)));
    ok(m.require_progress(Pos(3, 0)))?;
    assert_eq!(
        m.require_progress(Pos(4, 0)),
        Err(PlaceError::NoProgress(Pos(4, 0)))
    );
    let short = ok(story.preview(&story.stamp(), []))?;
    let fit = ok(story.measure_linked(&short, &plan, &StandIn))?;
    assert_eq!(fit.pages, [p]);
    assert_eq!(fit.ends, [6]);
    assert_eq!(fit.frames.last(), Some(&(Pos(1, 0)..Pos(1, 0))));
    Ok(())
}
