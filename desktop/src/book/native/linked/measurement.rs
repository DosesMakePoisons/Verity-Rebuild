//! Read-only placement with the desktop font engine.
use super::*;
use verity_door::story::{Composition, Overrides};

fn geometry(hosts: &[(Identity, Identity)], heights: [i64; 3], width: i64) -> Test<Plan<'static>> {
    let mut frames = plan(hosts)?.frames().to_vec();
    for (f, h) in frames.iter_mut().zip(heights) {
        f.size = ok(Size::new(ok(Length::new(width))?, ok(Length::new(h))?))?;
    }
    ok(Plan::new(frames, Direction::LeftToRight))
}

fn style() -> Test<Action<'static>> {
    Ok(Action::Format(
        0,
        Overrides {
            composition: Composition::Greedy,
            alignment: None,
            size: Some(ok(Length::new(14))?),
            leading: Some(ok(Length::new(20))?),
            start: Some(Length::ZERO),
            end: Some(Length::ZERO),
            first: Some(Length::ZERO),
            before: Some(Length::ZERO),
            after: Some(Length::ZERO),
        },
    ))
}

#[test]
fn skipped_page_does_not_steal_the_next_boundary() -> Test {
    let cap = capture()?;
    let s = publication(&cap)?;
    let story = ok(cap.linked_story(s.doc.clone(), s.a, "caf\u{e9}"))?;
    let stamp = story.stamp();
    let hosts = ok(story.hosts(&stamp))?;
    let plan = geometry(hosts.frames, [19, 19, 20], 240)?;
    let edit = ok(story.preview(&stamp, [style()?]))?;
    let trial = ok(story.measure_linked(&edit, &plan, &Fonts::load()?))?;
    assert_eq!(trial.placed.rows().first().ok_or("row")?.slot.room, 2);
    let run = Demand {
        owner: trial.hosts.generator,
        docket: trial.hosts.docket,
        start: None,
        ends: &trial.ends,
    };
    assert_eq!(trial.ends, [6]);
    assert!(trial.frames[0].is_empty() && trial.frames[1].is_empty());
    let result = ok(verity_studio::pagination::measured_fragments(
        trial.hosts.document,
        run,
        &trial.pages,
    ))?;
    assert_eq!(result.first().ok_or("missing fragment")?.page, s.second);
    Ok(())
}

#[test]
fn unicode_empty_paragraph_exact_fit_and_one_line_over() -> Test {
    let cap = capture()?;
    let s = publication(&cap)?;
    let source = "caf\u{e9}?";
    let story = ok(cap.linked_story(s.doc.clone(), s.a, source))?;
    let stamp = story.stamp();
    let hosts = ok(story.hosts(&stamp))?;
    let plan = geometry(hosts.frames, [20; 3], 240)?;
    let engine = Count(Cell::new(0), Fonts::load()?);
    let split = [
        style()?,
        Action::Split(Position(0, 5)),
        Action::Split(Position(1, 0)),
    ];
    let edit = ok(story.preview(&stamp, split))?;
    let exact = ok(story.measure_linked(&edit, &plan, &engine))?;
    assert_eq!(exact.placed.remainder(), None);
    assert_eq!(
        exact.frames,
        [
            Position(0, 0)..Position(1, 0),
            Position(1, 0)..Position(2, 0),
            Position(2, 0)..Position(3, 0)
        ]
    );
    assert_eq!(exact.pages, [s.first, s.second]);
    assert_eq!(exact.ends, [7, 9]);
    let warm = ok(story.trial_place(&edit, &plan, &engine))?;
    assert_eq!(warm.rows(), exact.placed.rows());
    engine.0.set(0);
    let cold = ok(story.measure_linked(&edit, &plan, &engine))?;
    assert!(engine.0.get() > 0);
    assert_eq!(cold.placed.rows(), warm.rows());
    assert_eq!(cold.frames, exact.frames);
    let more = ok(story.preview(
        &stamp,
        split.into_iter().chain([Action::Split(Position(2, 1))]),
    ))?;
    let overflow = ok(story.measure_linked(&more, &plan, &engine))?;
    assert_eq!(overflow.placed.remainder(), Some(Position(3, 0)));
    assert_eq!(overflow.ends, exact.ends);
    assert_eq!(overflow.frames, exact.frames);
    assert_eq!(ok(ok(story.read(&stamp))?.paragraph(0))?.text(), source);
    assert_eq!(story.history(false).count(), 0);
    assert_eq!(story.history(true).count(), 0);
    assert_eq!(s.doc.as_ref(), hosts.document);
    Ok(())
}

#[test]
fn soft_wrap_and_empty_middle_frame_keep_both_carets() -> Test {
    let cap = capture()?;
    let s = publication(&cap)?;
    let source = "caf\u{e9} caf\u{e9} caf\u{e9} caf\u{e9}";
    let story = ok(cap.linked_story(s.doc.clone(), s.a, source))?;
    let stamp = story.stamp();
    let hosts = ok(story.hosts(&stamp))?;
    let plan = geometry(hosts.frames, [20, 19, 100], 48)?;
    let edit = ok(story.preview(&stamp, [style()?]))?;
    let engine = Fonts::load()?;
    let trial = ok(story.measure_linked(&edit, &plan, &engine))?;
    let short = geometry(hosts.frames, [20, 19, 20], 48)?;
    let over = ok(story.measure_linked(&edit, &short, &engine))?;
    let next = over.placed.remainder().ok_or("missing overflow")?;
    assert_eq!(next.0, 0);
    assert!(source.is_char_boundary(next.1) && next.1 < source.len());
    assert_eq!(over.ends.last(), Some(&next.1));
    assert_eq!(over.frames.last().ok_or("tail")?.end, next);
    assert_eq!(trial.require_progress(next), Ok(()));
    let cut = trial.frames[0].end;
    assert_eq!(cut.0, 0);
    assert!(cut.1 > 0 && cut.1 < source.len() && source.is_char_boundary(cut.1));
    assert_eq!(trial.frames[1], cut..cut);
    assert_eq!(trial.frames[2], cut..Position(1, 0));
    assert_eq!(trial.ends, [cut.1, source.len() + 1]);
    let carets = ok(trial.placed.carets(cut))?;
    assert_eq!(
        carets.iter().map(|c| c.frame.get()).collect::<Vec<_>>(),
        [hosts.frames[0].0.value(), hosts.frames[2].0.value()]
    );
    assert_eq!(trial.placed.remainder(), None);
    Ok(())
}

#[test]
fn blocked_fresh_frame_stops_at_the_unplaced_item() -> Test {
    let cap = capture()?;
    let s = publication(&cap)?;
    let story = ok(cap.linked_story(s.doc.clone(), s.a, "AB"))?;
    let stamp = story.stamp();
    let hosts = ok(story.hosts(&stamp))?;
    let short = geometry(hosts.frames, [19; 3], 240)?;
    let fresh = geometry(hosts.frames, [20; 3], 240)?;
    let edit = ok(story.preview(
        &stamp,
        [
            style()?,
            Action::Split(Position(0, 1)),
            Action::LineAdvance(Position(1, 0), 30),
        ],
    ))?;
    let engine = Fonts::load()?;
    assert_eq!(
        story.measure_linked(&edit, &short, &engine).err(),
        Some(PlaceError::NoProgress(Position(0, 0)))
    );
    let trial = ok(story.measure_linked(&edit, &fresh, &engine))?;
    assert_eq!(trial.placed.remainder(), Some(Position(1, 0)));
    assert_eq!(trial.ends, [2]);
    assert_eq!(
        trial.require_progress(Position(1, 0)),
        Err(PlaceError::NoProgress(Position(1, 0)))
    );
    assert_eq!(s.doc.as_ref(), trial.hosts.document);
    Ok(())
}

#[test]
fn heading_at_foot_moves_with_its_body() -> Test {
    let cap = capture()?;
    let s = publication(&cap)?;
    let story = ok(cap.linked_story(s.doc.clone(), s.a, "xHeadingbody"))?;
    let stamp = story.stamp();
    let hosts = ok(story.hosts(&stamp))?;
    let plan = geometry(hosts.frames, [40, 19, 40], 240)?;
    let edit = ok(story.preview(
        &stamp,
        [
            style()?,
            Action::Split(Position(0, 1)),
            Action::Split(Position(1, 7)),
            Action::Rules(
                1,
                verity_door::story::ParagraphRules {
                    keep_next: true,
                    ..Default::default()
                },
            ),
        ],
    ))?;
    let trial = ok(story.measure_linked(&edit, &plan, &Fonts::load()?))?;
    assert_eq!(trial.frames[0].end, Position(1, 0));
    Ok(())
}

#[test]
fn frame_and_page_breaks_leave_real_gaps() -> Test {
    use verity_door::story::{BreakBefore, ParagraphRules};
    let cap = capture()?;
    let s = publication(&cap)?;
    let story = ok(cap.linked_story(s.doc.clone(), s.a, "AB"))?;
    let stamp = story.stamp();
    let hosts = ok(story.hosts(&stamp))?;
    let plan = geometry(hosts.frames, [60; 3], 240)?;
    let fonts = Fonts::load()?;
    for (before, room) in [(BreakBefore::Frame, 1), (BreakBefore::Page, 2)] {
        let actions = [
            style()?,
            Action::Split(Position(0, 1)),
            Action::Rules(
                1,
                ParagraphRules {
                    before,
                    ..Default::default()
                },
            ),
        ];
        let edit = ok(story.preview(&stamp, actions))?;
        let trial = ok(story.measure_linked(&edit, &plan, &fonts))?;
        assert_eq!(trial.placed.rows()[1].slot.room, room);
        let direct = ok(story.trial_place(&edit, &plan, &fonts))?;
        assert_eq!(trial.placed.rows(), direct.rows());
        if room == 2 {
            assert_eq!(trial.pages, [s.first, s.second]);
            assert_eq!(trial.ends, [2, 4]);
            assert!(trial.frames[1].is_empty());
        } else {
            assert_eq!(trial.pages, [s.first]);
            assert_eq!(trial.ends, [4]);
        }
    }
    Ok(())
}
