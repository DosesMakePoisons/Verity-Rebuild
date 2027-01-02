//! Differential cache checks with deterministic tab and note metrics.
use super::*;
use verity_document::story::Overrides;

#[derive(Default)]
struct Metrics(Arc<()>);

impl Engine for Metrics {
    fn identity(&self) -> (&'static str, u32) {
        ("tab-note", 1)
    }
    fn cache_token(&self) -> Option<Arc<()>> {
        Some(self.0.clone())
    }
    fn supports(&self, _: &Question<'_>, _: Direction) -> Result<(), Failure> {
        Ok(())
    }
    fn line(&self, q: &Question<'_>, byte: usize, width: Length) -> Result<Run, Failure> {
        measure(q, byte, width)
    }
}

fn measure(q: &Question<'_>, byte: usize, width: Length) -> Result<Run, Failure> {
    let p = q.paragraph();
    let mut stops = vec![stop(byte, 0)?];
    let mut x = 0_i64;
    let mut end = End::Paragraph;
    let mut last = ' ';
    for (at, c) in p.text().char_indices().filter(|(i, _)| *i >= byte) {
        let object = p.attachments().iter().any(|(i, _)| *i == at);
        let step = if c == '\t' {
            8_i64.saturating_sub(x.rem_euclid(8))
        } else if object {
            6
        } else {
            2
        };
        let next = x.saturating_add(step);
        if next > width.count() && x > 0 {
            end = kind(false, last);
            break;
        }
        x = next;
        stops.push(stop(at.saturating_add(c.len_utf8()), x)?);
        last = c;
    }
    Ok(Run {
        stops,
        end,
        overrun: (x > width.count()).then_some(Length::new(x.saturating_sub(width.count()))?),
        fallback: None,
    })
}

fn compare<'a>(
    cache: &Cache<'a>,
    draft: &Draft<'a>,
    plan: CompositionPlan<'_>,
    metrics: &Metrics,
) -> Check {
    let flow = ok(Flow::new(draft, plan.rooms, plan.direction))?.with_clearance(plan.clearance);
    let fresh = ok(flow.compose(metrics))?;
    let cached = ok(cache.compose(draft, plan, metrics))?;
    assert_eq!(cached.remainder, fresh.remainder);
    assert_eq!(cached.engine, fresh.engine);
    assert_eq!(&*cached.rows, fresh.rows);
    ok(flow.check(&cached.rows, cached.remainder))
}

fn actions() -> Result<[Action<'static>; 8], String> {
    let style = Overrides {
        before: Some(length(30_000)?),
        after: Some(length(80_000)?),
        first: Some(length(4)?),
        start: Some(length(8)?),
        end: Some(length(9)?),
        leading: Some(length(550_000)?),
        ..Overrides::default()
    };
    Ok([
        Action::Format(1, style),
        Action::LineAdvance(Position(1, 0), 30),
        Action::LineHeight(Position(1, 0), 130),
        Action::Replace(Position(1, 2), Position(1, 2), "X\t"),
        Action::Replace(Position(1, 0), Position(1, 4), ""),
        Action::Format(1, Overrides::default()),
        Action::Split(Position(1, 5)),
        Action::Move(2, 1),
    ])
}

fn exercises(width: i64, height: i64, clearance: &dyn Clearance) -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut session = Session::new(source(
        "IntroBody\twith notes and tabs\tmore hereEnd text",
        &doc,
    )?);
    edit(
        &mut session,
        &[
            Action::Split(Position(0, 5)),
            Action::Split(Position(1, 34)),
            Action::Note(Position(1, 10), "note"),
        ],
    )?;
    let cache = Cache::default();
    let metrics = Metrics::default();
    let mut rooms = [room(height)?, room(1_300_000)?, room(3_100_000)?];
    if let Some(r) = rooms.first_mut() {
        r.width = length(width)?;
    }
    let check = |draft, rooms: &[Room]| {
        compare(
            &cache,
            &draft,
            CompositionPlan {
                rooms,
                dedicated: false,
                direction: Direction::LeftToRight,
                clearance,
            },
            &metrics,
        )
    };
    check(session.current().clone(), &rooms)?;
    for (action, anchor) in actions()?.into_iter().zip([10, 10, 10, 12, 8, 8, 3, 3]) {
        edit(&mut session, &[action])?;
        let anchors = session
            .current()
            .paragraphs()
            .iter()
            .flat_map(|p| p.attachments().iter().map(|(at, _)| *at))
            .collect::<Vec<_>>();
        assert_eq!(anchors, [anchor]);
        check(session.current().clone(), &rooms)?;
        for w in [width, 38, 64, 100] {
            rooms.get_mut(1).ok_or("middle room")?.width = length(w)?;
            check(session.current().clone(), &rooms)?;
        }
    }
    Ok(())
}

#[test]
fn reflow_tabs_note_spacing_and_rooms() -> Check {
    for width in [26, 29, 35, 42, 60, 90] {
        for height in [
            1, 609_599, 609_600, 1_219_204, 1_300_000, 2_500_000, 5_000_000,
        ] {
            exercises(width, height, &Meter::default())?;
            exercises(width, height, &BlockTop(Arc::default()))?;
        }
    }
    Ok(())
}
