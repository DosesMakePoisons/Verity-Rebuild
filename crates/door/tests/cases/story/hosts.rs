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
    let docket = ok(doc.page_place(p))?.docket;
    let live = ok(cap.publication_story(doc.clone(), docket, "abcde"))?;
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
    check_reflow(&cap, live, &story, (&plan, &m))?;
    let short = ok(story.preview(&story.stamp(), []))?;
    let fit = ok(story.measure_linked(&short, &plan, &StandIn))?;
    assert_eq!(fit.pages, [p]);
    assert_eq!(fit.ends, [6]);
    assert_eq!(fit.frames.last(), Some(&(Pos(1, 0)..Pos(1, 0))));
    Ok(())
}

fn check_reflow(
    cap: &verity_door::Capture,
    mut live: verity_door::story::Story<'_>,
    story: &verity_door::story::Story<'_>,
    (plan, m): (&Plan<'_>, &verity_door::story::Measurement<'_>),
) -> Check {
    let proposed = ok(live.preview(&live.stamp(), (0..4).map(|i| A::Split(Pos(i, 1)))))?;
    let reuse = ok(live.reflow(&proposed, &StandIn))?;
    let warm = ok(reuse.measure(story, plan))?;
    assert_eq!(warm.frames, m.frames);
    assert_eq!(warm.pages, m.pages);
    assert_eq!(warm.ends, m.ends);
    assert_eq!(warm.placed.rows(), m.placed.rows());
    assert_eq!(warm.placed.remainder(), m.placed.remainder());
    assert_eq!(reuse.measure(&live, plan).err(), Some(PlaceError::Page));
    let mut reversed = plan.frames().to_vec();
    reversed.reverse();
    let wrong = ok(Plan::new(reversed, Direction::LeftToRight))?;
    assert_eq!(reuse.measure(story, &wrong).err(), Some(PlaceError::Page));
    let docket = live.stamp().owner();
    let other_id = if docket == id(1)? { id(9)? } else { id(1)? };
    let other = ok(cap.publication_story(Arc::new(cap.publication_base()), other_id, ""))?;
    assert_eq!(reuse.place(&other, plan).err(), Some(PlaceError::Stale));
    let stale = ok(live.preview(&live.stamp(), []))?;
    assert!(ok(live.accept(proposed))?);
    assert!(matches!(
        live.reflow(&stale, &StandIn),
        Err(PlaceError::Stale)
    ));
    Ok(())
}

#[test]
fn a_reflow_requires_owned_pages_and_matching_capture_at_both_ends() -> Check {
    let (cap, base) = open(&fixture("shared"))?;
    let (peer, _) = open(&fixture("reordered"))?;
    let docket = id(1)?;
    let page = id(4)?;
    let doc = Arc::new(with_story(&cap.publication_base(), 101, &[page])?);
    let borrowed = ok(cap.story(base, docket, "old"))?;
    let bound = ok(cap.linked_story(doc.clone(), id(101)?, "old"))?;
    for source in [&borrowed, &bound] {
        let proposal = ok(source.preview(&source.stamp(), []))?;
        assert_eq!(
            source.reflow(&proposal, &StandIn).err(),
            Some(PlaceError::Page)
        );
    }
    let source = ok(cap.publication_story(doc.clone(), docket, "live"))?;
    let other = ok(peer.publication_story(doc, docket, ""))?;
    let proposal = ok(source.preview(&source.stamp(), []))?;
    let reflow = ok(source.reflow(&proposal, &StandIn))?;
    let side = ok(Length::new(20_000_000))?;
    let plan = ok(Plan::new(
        vec![Frame {
            key: NonZeroU64::MIN,
            page,
            origin: Point::new(Length::ZERO, Length::ZERO),
            size: ok(Size::new(side, side))?,
            obstacles: &[],
        }],
        Direction::LeftToRight,
    ))?;
    for target in [&borrowed, &other] {
        assert_eq!(reflow.place(target, &plan).err(), Some(PlaceError::Stale));
    }
    let placed = ok(reflow.place(&source, &plan))?;
    assert_eq!(placed.remainder(), None);
    assert_eq!(ok(placed.line(0))?.text, "live");
    Ok(())
}
