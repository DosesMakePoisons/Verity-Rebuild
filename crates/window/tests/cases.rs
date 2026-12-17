//! Pixel oracles on an actual Door capture with in-memory drafts.
//! Used by: F8 and drawing regression tests.
use std::{
    num::{NonZeroU32, NonZeroU64},
    path::Path,
};
use verity_door::{
    Capture,
    story::{
        Action, Identity, Overrides, Position as P, Span,
        measure::{Direction, Engine, Failure, Length, Question, Run},
        placement::{Frame, Placed, Plan, Point, Size},
    },
};
use verity_stand_in::StandIn;
use verity_window::{Camera, Error, Image, Marks};
type Check = Result<(), String>;
fn ok<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|e| format!("{e:?}"))
}
fn id(n: u64) -> Result<Identity, String> {
    Identity::new(n).ok_or("id".into())
}
fn len(n: i64) -> Result<Length, String> {
    ok(Length::new(n))
}
fn camera() -> Camera {
    Camera {
        origin: Point::new(Length::ZERO, Length::ZERO),
        step: NonZeroU32::MIN,
        size: (12, 18),
    }
}
fn sample(
    text: &str,
    engine: &impl Engine,
    check: impl FnOnce(&Placed<'_>, Identity) -> Check,
) -> Check {
    let cap = ok(Capture::open(Path::new(
        "../door/tests/fixtures/shared.bin",
    )))?;
    let story = prepared(&cap, text)?;
    let plan = frames(18)?;
    let placed = ok(story.place(&story.stamp(), &plan, engine))?;
    check(&placed, id(4)?)
}
fn prepared<'a>(cap: &'a Capture, text: &str) -> Result<verity_door::story::Story<'a>, String> {
    let split = text.find('|');
    let text = text.replace('|', "");
    let mut story = ok(cap.story(cap.revision().ok_or("revision")?, id(1)?, &text))?;
    let format = Overrides {
        composition: verity_door::story::Composition::default(),
        alignment: None,
        size: Some(len(12)?),
        leading: Some(len(9)?),
        start: Some(Length::ZERO),
        end: Some(Length::ZERO),
        first: Some(Length::ZERO),
        before: Some(Length::ZERO),
        after: Some(Length::ZERO),
    };
    let mut actions = vec![Action::Format(0, format)];
    if let Some(i) = split {
        actions.push(Action::Split(P(0, i)));
    }
    let edit = ok(story.preview(&story.stamp(), actions))?;
    assert!(ok(story.accept(edit))?);
    Ok(story)
}
fn frames(height: i64) -> Result<Plan<'static>, String> {
    let frame = Frame {
        key: NonZeroU64::MIN,
        page: id(4)?,
        origin: camera().origin,
        size: ok(Size::new(len(12)?, len(height)?))?,
        obstacles: &[],
    };
    let plan = ok(Plan::new(vec![frame], Direction::LeftToRight))?;
    Ok(plan)
}
#[path = "cases/input.rs"]
mod input;
fn chart(img: &Image) -> String {
    img.rows()
        .map(|row| {
            row.iter()
                .map(|p| match p {
                    [255, 255, 255] => '.',
                    [25, 43, 62] => '#',
                    [186, 224, 244] => '+',
                    [194, 62, 35] => '|',
                    _ => '?',
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn long_proof_f8_exact_pixels_and_repeated_crops() -> Check {
    sample("A", &StandIn, |p, page| {
        let full = camera();
        let plain = Marks::default();
        let expected = ok(full.draw(p, page, plain))?;
        let crop = Camera {
            size: (6, 9),
            origin: Point::new(len(3)?, len(0)?),
            ..full
        };
        let pattern = [
            "......", ".###..", "#...#.", "#...#.", "#####.", "#...#.", "#...#.", "#...#.",
            "......",
        ]
        .join("\n");
        assert_eq!(chart(&ok(crop.draw(p, page, plain))?), pattern);
        repeat(p, page, &expected)
    })
}

fn repeat(p: &Placed<'_>, page: Identity, expected: &Image) -> Check {
    for x in -12..=12 {
        let crop = Camera {
            size: (9, 11),
            origin: Point::new(len(x)?, len(x)?),
            ..camera()
        };
        let image = ok(crop.draw(p, page, Marks::default()))?;
        compare(expected, &image, x);
        assert_eq!(&ok(camera().draw(p, page, Marks::default()))?, expected);
    }
    Ok(())
}
fn compare(full: &Image, image: &Image, x: i64) {
    for (y, row) in (x..).zip(image.rows()) {
        for (col, pixel) in (x..).zip(row) {
            let wanted = usize::try_from(y)
                .ok()
                .and_then(|i| full.rows().nth(i))
                .and_then(|r| r.get(usize::try_from(col).ok()?))
                .copied()
                .unwrap_or([255; 3]);
            assert_eq!(*pixel, wanted);
        }
    }
}

#[test]
fn long_proof_f8_overlays_respect_wrap_affinity_and_selection_direction() -> Check {
    sample("ABfi", &StandIn, |p, page| {
        let end = ok(p.line(1))?.first;
        let marks = Marks {
            selection: Some(Span(P(0, 4), P(0, 1))),
            cursor: Some(end),
        };
        let image = ok(camera().draw(p, page, marks))?;
        let text = chart(&image);
        assert_eq!(text.lines().next(), Some("......++++++"));
        assert_eq!(text.lines().nth(9), Some("|+++++++++++"));
        assert_eq!(text.lines().nth(10), Some("|+##++++#+++"));
        let forward = Marks {
            selection: Some(Span(P(0, 1), P(0, 4))),
            ..marks
        };
        assert_eq!(ok(camera().draw(p, page, forward))?, image);
        let mut bad = end;
        bad.page = id(9)?;
        assert_eq!(
            camera().draw(
                p,
                page,
                Marks {
                    cursor: Some(bad),
                    ..marks
                }
            ),
            Err(Error::Cursor)
        );
        let split = Marks {
            selection: Some(Span(P(0, 0), P(0, 3))),
            ..marks
        };
        assert!(matches!(
            camera().draw(p, page, split),
            Err(Error::Layout(_))
        ));
        Ok(())
    })
}

#[test]
fn camera_limits_and_missing_pages() -> Check {
    sample("A", &StandIn, |p, page| {
        for size in [(0, 1), (1, 0), (u32::MAX, 2), (16_000_001, 1)] {
            assert_eq!(
                Camera { size, ..camera() }.draw(p, page, Marks::default()),
                Err(Error::Size)
            );
        }
        assert_eq!(camera().draw(p, id(9)?, Marks::default()), Err(Error::Page));
        let zoom = Camera {
            size: (6, 5),
            step: NonZeroU32::new(2).ok_or("step")?,
            ..camera()
        };
        let small = ok(zoom.draw(p, page, Marks::default()))?;
        assert_eq!(small.rows().len(), 5);
        assert_eq!(small.rows().next().ok_or("row")?.len(), 6);
        assert_ne!(chart(&small), ["......"; 5].join("\n"));
        Ok(())
    })
}

struct Alternate;
impl Engine for Alternate {
    fn identity(&self) -> (&'static str, u32) {
        ("stand_in", 2)
    }
    fn supports(&self, q: &Question<'_>, dir: Direction) -> Result<(), Failure> {
        StandIn.supports(q, dir)
    }
    fn line(&self, q: &Question<'_>, start: usize, width: Length) -> Result<Run, Failure> {
        StandIn.line(q, start, width)
    }
}

#[test]
fn other_engine_rules_cannot_silently_change_the_image() -> Check {
    sample("A", &Alternate, |p, page| {
        assert_eq!(camera().draw(p, page, Marks::default()), Err(Error::Engine));
        Ok(())
    })
}

struct WithDash;
impl Engine for WithDash {
    fn identity(&self) -> (&'static str, u32) {
        StandIn.identity()
    }
    fn supports(&self, q: &Question<'_>, dir: Direction) -> Result<(), Failure> {
        StandIn.supports(q, dir)
    }
    fn line(&self, q: &Question<'_>, start: usize, width: Length) -> Result<Run, Failure> {
        let mut run = StandIn.line(q, start, width)?;
        if start == 0 {
            run.end = verity_door::story::measure::End::Hyphen;
            run.stops.remove(1);
            run.stops.last_mut().ok_or(Failure::Invalid("end"))?.byte = 1;
        }
        Ok(run)
    }
}

#[test]
fn long_proof_f8_inserted_dash_and_unknown_cluster_are_distinct() -> Check {
    sample("AB", &WithDash, |p, page| {
        assert_eq!(ok(p.line(0))?.text, "A");
        let img = ok(camera().draw(p, page, Marks::default()))?;
        assert_eq!(chart(&img).lines().nth(4), Some("#####.#####."));
        Ok(())
    })?;
    sample("a\u{301}", &StandIn, |p, page| {
        let img = ok(camera().draw(p, page, Marks::default()))?;
        assert_eq!(chart(&img).lines().nth(1), Some("...#####...."));
        Ok(())
    })
}

#[test]
fn long_proof_f8_separator_at_blank_paragraph_and_empty_page() -> Check {
    sample("|A", &StandIn, |p, page| {
        let m = Marks {
            cursor: None,
            selection: Some(Span(P(0, 0), P(1, 0))),
        };
        let text = chart(&ok(camera().draw(p, page, m))?);
        assert_eq!(text.lines().next(), Some("......++...."));
        assert_eq!(text.lines().nth(9), Some("............"));
        assert_eq!(text.lines().nth(10), Some("....###....."));
        Ok(())
    })?;
    sample("", &StandIn, |p, page| {
        let plain = ok(camera().draw(p, page, Marks::default()))?;
        assert!(plain.rows().flatten().all(|&px| px == [255; 3]));
        let cursor = Some(ok(p.line(0))?.first);
        let marked = ok(camera().draw(
            p,
            page,
            Marks {
                cursor,
                selection: None,
            },
        ))?;
        assert_eq!(chart(&marked).lines().next(), Some("......|....."));
        Ok(())
    })
}
