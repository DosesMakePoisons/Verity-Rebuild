//! Replay independent of the stand-in. The fixture gives each scalar a single grid step.
//! Used by: ordered coverage and corrupted answer checks.
use super::{
    Check, Direction, Document, Draft, Edit, Identity, Length, Question, fixture, length, ok,
};
use verity_document::story::Position;
use verity_numbers::{
    ratio::Ratio,
    rounding::{Cause, Direction as Round, Rounding},
};
use verity_text_seam::{End, Engine, Failure, Flow, Room, Row, Run, Stop};

struct One;
fn stop(byte: usize, x: i64) -> Result<Stop, Failure> {
    let advance = Length::new(x)?.scale(
        Ratio::new(1, 1)?,
        Rounding {
            direction: Round::Nearest,
            cause: Cause::LinePlace,
        },
    )?;
    Ok(Stop { byte, advance })
}

impl Engine for One {
    fn identity(&self) -> (&'static str, u32) {
        ("single", 1)
    }
    fn supports(&self, _: &Question<'_>, _: Direction) -> Result<(), Failure> {
        Ok(())
    }
    fn line(&self, q: &Question<'_>, byte: usize, _: Length) -> Result<Run, Failure> {
        let text = q.paragraph().text();
        let rest = text.get(byte..).ok_or(Failure::Invalid("fixture"))?;
        let mut stops = vec![stop(byte, 0)?];
        let mut end = End::Paragraph;
        if let Some(ch) = rest.chars().next() {
            let next = byte
                .checked_add(ch.len_utf8())
                .ok_or(Failure::Invalid("offset"))?;
            stops.push(stop(next, 1)?);
            end = kind(next == text.len(), ch);
        }
        Ok(Run {
            stops,
            end,
            overrun: None,
            fallback: None,
        })
    }
}
fn kind(last: bool, c: char) -> End {
    match (last, c) {
        (true, _) => End::Paragraph,
        (false, ' ') => End::Space,
        (false, _) => End::Cut,
    }
}
fn room(height: i64) -> Result<Room, String> {
    Ok(Room {
        width: length(100)?,
        height: length(height)?,
    })
}
fn source<'a>(text: &str, doc: &'a Document) -> Result<Draft<'a>, String> {
    ok(Draft::new(doc, Identity::STARTING_DOCKET, text))
}

#[test]
fn ordered_rooms_exact_bottom_empty_and_remainder() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = source("a b", &doc)?;
    let rooms = [room(1)?, room(1_219_200)?, room(609_599)?];
    let q = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?;
    assert_eq!(q.rooms(), rooms);
    let a = ok(q.compose(&One))?;
    assert_eq!(a.remainder, Some(Position(0, 2)));
    let facts = a
        .rows
        .iter()
        .map(|r| {
            (
                r.slot.room,
                r.slot.baseline.count(),
                r.slot.band.left.count(),
                r.run.end,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        facts,
        [(1, 609_600, 5, End::Cut), (1, 1_219_200, 12, End::Space)]
    );
    ok(q.check(&a.rows, a.remainder))?;
    assert!(q.check(&a.rows, None).is_err());
    assert!(q.check(&[], Some(Position(0, 0))).is_err());
    let empty = ok(Flow::new(&d, &[], Direction::LeftToRight))?;
    assert_eq!(ok(empty.compose(&One))?.remainder, Some(Position(0, 0)));
    ok(empty.check(&[], Some(Position(0, 0))))?;
    let blank = source("", &doc)?;
    let blank_flow = ok(Flow::new(&blank, &rooms, Direction::RightToLeft))?;
    let line = ok(blank_flow.compose(&One))?;
    assert_eq!(line.rows.len(), 1);
    ok(blank_flow.check(&line.rows, None))?;
    assert_eq!(line.rows.first().ok_or("blank")?.slot.band.left, length(6)?);
    assert!(Flow::new(&d, &[room(0)?], Direction::LeftToRight).is_err());
    assert!(
        Flow::new(
            &d,
            &[Room {
                width: Length::ZERO,
                ..room(1)?
            }],
            Direction::LeftToRight
        )
        .is_err()
    );
    let many = vec![room(1)?; 65_537];
    assert!(Flow::new(&d, &many, Direction::LeftToRight).is_err());
    assert!(
        Flow::new(
            &d,
            many.get(..65_536).ok_or("limit")?,
            Direction::LeftToRight
        )
        .is_ok()
    );
    Ok(())
}

#[test]
fn adjacent_spaces_suppress_only_at_natural_room_changes() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = source("ab", &doc)?;
    let p = ok(Question::new(&d, 0))?;
    let two = ok(d.edit(p.paragraph(), Edit::Split(1)))?;
    for (height, index, y) in [(1_219_207, 0, 1_219_207), (1_219_206, 1, 609_600)] {
        let rooms = [room(height)?, room(609_600)?];
        let flow = ok(Flow::new(&two, &rooms, Direction::LeftToRight))?;
        let a = ok(flow.compose(&One))?;
        let second = a.rows.get(1).ok_or("missing second")?;
        assert_eq!(second.start, Position(1, 0));
        assert_eq!((second.slot.room, second.slot.baseline.count()), (index, y));
        ok(flow.check(&a.rows, None))?;
        assert!(flow.check(&a.rows, Some(Position(2, 0))).is_err());
    }
    Ok(())
}

fn corrupt(q: &Flow<'_>, original: &[Row], change: impl FnOnce(&mut Row)) -> Check {
    let mut rows = original.to_vec();
    change(rows.first_mut().ok_or("empty")?);
    assert!(q.check(&rows, None).is_err(), "{rows:?}");
    Ok(())
}

#[test]
fn reject_forged_coverage_stops_and_geometry() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = source("a\u{e9}b", &doc)?;
    let rooms = [room(2_000_000)?];
    let q = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?;
    let a = ok(q.compose(&One))?;
    ok(q.check(&a.rows, None))?;
    let rows = &a.rows;
    corrupt(&q, rows, |r| r.start = Position(1, 0))?;
    corrupt(&q, rows, |r| r.slot.baseline = Length::ZERO)?;
    corrupt(&q, rows, |r| {
        std::sync::Arc::make_mut(&mut r.run).end = End::Paragraph;
    })?;
    corrupt(&q, rows, |r| {
        std::sync::Arc::make_mut(&mut r.run).end = End::Space;
    })?;
    corrupt(&q, rows, |r| {
        std::sync::Arc::make_mut(&mut r.run).overrun = Some(Length::ZERO);
    })?;
    let mut wrong = ok(stop(1, 1))?;
    wrong.advance = ok(length(1)?.scale(
        ok(Ratio::new(1, 1))?,
        Rounding {
            direction: Round::Nearest,
            cause: Cause::Scale,
        },
    ))?;
    let zero = ok(stop(0, 0))?;
    let t = ok(stop(1, 1))?;
    for bad in [
        vec![],
        vec![zero],
        vec![ok(stop(1, 0))?, t],
        vec![ok(stop(0, 1))?, t],
        vec![zero, wrong],
        vec![zero, zero, t],
        vec![zero, ok(stop(2, 1))?, ok(stop(3, 2))?],
        vec![zero, ok(stop(1, -1))?],
        vec![zero, ok(stop(1, 90))?],
    ] {
        corrupt(&q, rows, |r| {
            std::sync::Arc::make_mut(&mut r.run).stops = bad;
        })?;
    }
    let mut changed = rows.clone();
    let first = changed.first_mut().ok_or("missing")?;
    std::sync::Arc::make_mut(&mut first.run).stops = vec![zero, ok(stop(1, 89))?];
    ok(q.check(&changed, None))?;
    let first = changed.first_mut().ok_or("missing")?;
    let first_run = std::sync::Arc::make_mut(&mut first.run);
    first_run.stops = vec![zero, ok(stop(1, 90))?];
    first_run.overrun = Some(length(1)?);
    ok(q.check(&changed, None))?;
    let first = changed.first_mut().ok_or("missing")?;
    let first_run = std::sync::Arc::make_mut(&mut first.run);
    first_run.stops = vec![zero, ok(stop(1, 0))?];
    first_run.overrun = None;
    ok(q.check(&changed, None))?;
    Ok(())
}

#[test]
fn a_reported_overrun_cannot_hide_a_second_group() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = source("ab", &doc)?;
    let rooms = [room(609_600)?];
    let q = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?;
    let mut a = ok(q.compose(&One))?;
    let row = a.rows.first_mut().ok_or("line")?;
    let run = std::sync::Arc::make_mut(&mut row.run);
    run.end = End::Paragraph;
    run.stops.push(ok(stop(2, 90))?);
    run.overrun = Some(length(1)?);
    assert_eq!(
        q.check(&a.rows, None),
        Err(Failure::Invalid("multiple groups overrun"))
    );
    let row = a.rows.first_mut().ok_or("line")?;
    let run = std::sync::Arc::make_mut(&mut row.run);
    run.overrun = None;
    *run.stops.last_mut().ok_or("stop")? = ok(stop(2, 2))?;
    ok(q.check(&a.rows, None))?;
    Ok(())
}

#[derive(Debug)]
struct Fixed(Option<verity_text_seam::Band>);
impl verity_text_seam::Clearance for Fixed {
    fn clear(
        &self,
        _: verity_text_seam::StripRequest,
    ) -> Result<Option<verity_text_seam::Band>, Failure> {
        Ok(self.0)
    }
}
#[test]
fn only_valid_clear_bands_can_place_or_replay_a_line() -> Check {
    use verity_text_seam::Band;
    let doc = ok(Document::new(fixture()?))?;
    let d = source("ab", &doc)?;
    let rooms = [room(1_219_200)?];
    let ordinary = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?;
    let raw = ok(ordinary.compose(&One))?;
    for (a, b) in [(-1, 80), (1, 101), (1, 1), (5, 4)] {
        let bad = Fixed(Some(Band {
            left: length(a)?,
            right: length(b)?,
        }));
        let q = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?.with_clearance(&bad);
        assert_eq!(q.compose(&One).err(), Some(Failure::Clearance));
    }
    let allowed = Fixed(Some(Band {
        left: length(10)?,
        right: length(90)?,
    }));
    let q = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?.with_clearance(&allowed);
    let result = ok(q.compose(&One))?;
    let bands = result
        .rows
        .iter()
        .map(|r| (r.slot.band.left.count(), r.slot.band.right.count()))
        .collect::<Vec<_>>();
    assert_eq!(bands, [(15, 84), (22, 84)]);
    assert!(q.check(&raw.rows, None).is_err());
    ok(q.check(&result.rows, None))?;
    for width in [10, 11, 12] {
        let narrow = Fixed(Some(Band {
            left: Length::ZERO,
            right: length(width)?,
        }));
        let q = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?.with_clearance(&narrow);
        assert_eq!(ok(q.compose(&One))?.rows.len(), usize::from(width == 12));
    }
    let all = Fixed(Some(Band {
        left: Length::ZERO,
        right: length(100)?,
    }));
    let clear = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?.with_clearance(&all);
    assert_eq!(ok(clear.compose(&One))?.rows, raw.rows);
    Ok(())
}
#[test]
fn fully_blocked_strips_have_a_finite_budget() -> Check {
    let mut f = fixture()?;
    f.style.formats.leading = length(1)?;
    let doc = ok(Document::new(f))?;
    let d = source("x", &doc)?;
    let blocked = Fixed(None);
    let rooms = [room(65_536)?];
    let q = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?.with_clearance(&blocked);
    assert_eq!(ok(q.compose(&One))?.remainder, Some(Position(0, 0)));
    let rooms = [room(65_537)?];
    let q = ok(Flow::new(&d, &rooms, Direction::LeftToRight))?.with_clearance(&blocked);
    assert_eq!(q.compose(&One).err(), Some(Failure::SearchLimit));
    Ok(())
}

#[test]
fn alignment_offsets_are_checked_in_both_directions() -> Check {
    use verity_document::Alignment;
    let rooms = [room(609_600)?];
    for (mode, dir, want) in [
        (Alignment::Start, Direction::LeftToRight, 0),
        (Alignment::Start, Direction::RightToLeft, 88),
        (Alignment::Centre, Direction::LeftToRight, 44),
        (Alignment::End, Direction::RightToLeft, 0),
        (Alignment::End, Direction::LeftToRight, 88),
    ] {
        let mut setup = fixture()?;
        setup.style.formats.alignment = mode;
        let doc = ok(Document::new(setup))?;
        let d = source("a", &doc)?;
        let q = ok(Flow::new(&d, &rooms, dir))?;
        let result = ok(q.compose(&One))?;
        assert_eq!(
            result.rows.first().ok_or("first")?.offset.result().count(),
            want
        );
        ok(q.check(&result.rows, None))?;
        let wrong = ok(stop(1, 3))?.advance;
        corrupt(&q, &result.rows, |row| row.offset = wrong)?;
    }
    Ok(())
}

#[path = "rules.rs"]
mod rules;

#[path = "reuse.rs"]
mod reuse;
