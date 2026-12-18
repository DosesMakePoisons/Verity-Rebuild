//! Synthetic composition on a Document fixture adapted from the public page cases.
//! Used by: stand-in tests.
use verity_document::{
    Alignment, BaseStyle, DocketFacts, Document, Facing, Formats, Identity, ProjectFacts,
    ProjectStart, Slant,
    story::{Action, Draft, Position, Session},
};
use verity_text_seam::{Direction, End, Engine, Failure, Flow, Length, Room};
type Check = Result<(), String>;
fn ok<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|e| format!("{e:?}"))
}
fn length(value: i64) -> Result<Length, String> {
    Length::new(value).map_err(|error| format!("{error:?}"))
}

fn fixture() -> Result<ProjectStart, String> {
    Ok(ProjectStart {
        project: ProjectFacts {
            title: "Rig notes".into(),
            author: "Ada".into(),
            language: "en".into(),
        },
        docket: DocketFacts {
            name: "Main".into(),
            pagination: verity_document::DocketPagination::legacy(Facing::Single, 1),
        },
        style: BaseStyle {
            name: "Base".into(),
            formats: Formats {
                family: "Text Serif".into(),
                size: length(11)?,
                weight: 400,
                slant: Slant::Upright,
                language: "en".into(),
                alignment: Alignment::Start,
                leading: length(20)?,
                start_indent: length(0)?,
                end_indent: length(0)?,
                first_indent: length(0)?,
                space_before: length(3)?,
                space_after: length(4)?,
                hyphenation: false,
            },
        },
    })
}

use verity_stand_in::StandIn;
fn room(w: i64, h: i64) -> Result<Room, String> {
    Ok(Room {
        width: length(w)?,
        height: length(h)?,
    })
}
fn draft<'a>(doc: &'a Document, text: &str) -> Result<Draft<'a>, String> {
    ok(Draft::new(doc, Identity::STARTING_DOCKET, text))
}
fn flow<'a>(d: &'a Draft<'a>, rooms: &'a [Room]) -> Result<Flow<'a>, String> {
    ok(Flow::new(d, rooms, Direction::LeftToRight))
}
fn stops(row: &verity_text_seam::Row) -> Vec<i64> {
    row.run
        .stops
        .iter()
        .map(|s| s.advance.result().count())
        .collect()
}

#[test]
fn sta8_exact_half_positions_height_and_remainder() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = draft(&doc, "ab cd ef")?;
    for (height, n, remaining) in [
        (19, 0, Some(Position(0, 0))),
        (39, 1, Some(Position(0, 6))),
        (40, 2, None),
        (45, 2, None),
    ] {
        let rooms = [room(30, height)?];
        let q = flow(&d, &rooms)?;
        let a = ok(q.compose(&StandIn))?;
        assert_eq!(a.engine, ("stand_in", 1));
        assert_eq!(a.rows.len(), n);
        assert_eq!(a.remainder, remaining);
        ok(q.check(&a.rows, a.remainder))?;
        if let Some(first) = a.rows.first() {
            assert_eq!(first.slot.baseline, length(20)?);
            assert_eq!(first.run.end, End::Space);
            assert_eq!(stops(first), [0, 6, 11, 17, 22, 28, 28]);
            assert_eq!(
                first.run.stops.iter().map(|s| s.byte).collect::<Vec<_>>(),
                [0, 1, 2, 3, 4, 5, 6]
            );
        }
        if let Some(second) = a.rows.get(1) {
            assert_eq!(second.slot.baseline, length(40)?);
            assert_eq!(second.start, Position(0, 6));
            assert_eq!(stops(second), [0, 6, 11]);
        }
    }
    Ok(())
}

#[test]
fn sta2_sta5_clusters_space_runs_and_emergency_progress() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    for (text, w, end, offset, advances, excess) in [
        ("", 11, End::Paragraph, 0, vec![0], None),
        ("fi", 10, End::Paragraph, 2, vec![0, 11], Some(1)),
        ("fix", 5, End::Cut, 2, vec![0, 11], Some(6)),
        ("ab", 5, End::Cut, 1, vec![0, 6], Some(1)),
        ("a\u{301}bc", 6, End::Cut, 3, vec![0, 6], None),
        ("a   b", 24, End::Space, 4, vec![0, 6, 6, 6, 6], None),
        (
            "ab   ",
            11,
            End::Paragraph,
            5,
            vec![0, 6, 11, 11, 11, 11],
            None,
        ),
        (
            "a  b c",
            28,
            End::Space,
            5,
            vec![0, 6, 11, 17, 22, 22],
            None,
        ),
        ("  a", 10, End::Space, 2, vec![0, 0, 0], None),
        ("if", 11, End::Paragraph, 2, vec![0, 6, 11], None),
        ("fa", 6, End::Cut, 1, vec![0, 6], None),
    ] {
        let d = draft(&doc, text)?;
        let rooms = [room(w, 200)?];
        let q = flow(&d, &rooms)?;
        let a = ok(q.compose(&StandIn))?;
        ok(q.check(&a.rows, None))?;
        let line = a.rows.first().ok_or("line")?;
        assert_eq!(line.run.end, end, "{text}");
        assert_eq!(stops(line), advances, "{text}");
        assert_eq!(
            line.run.stops.last().map(|s| s.byte),
            Some(offset),
            "{text}"
        );
        assert_eq!(line.run.overrun.map(Length::count), excess, "{text}");
    }
    Ok(())
}

#[test]
fn sta5_hyphen_fits_only_with_two_letters_on_both_sides() -> Check {
    let mut start = fixture()?;
    start.style.formats.hyphenation = true;
    let doc = ok(Document::new(start))?;
    for (text, width, end, byte, advance) in [
        ("abcdef", 22, End::Hyphen, 3, 22),
        ("abcd", 17, End::Hyphen, 2, 17),
        ("abc", 11, End::Cut, 2, 11),
        ("abcde", 16, End::Cut, 2, 11),
        ("a bcd", 22, End::Space, 2, 6),
        ("abcdef", 33, End::Paragraph, 6, 33),
    ] {
        let d = draft(&doc, text)?;
        let rooms = [room(width, 20)?];
        let q = flow(&d, &rooms)?;
        let a = ok(q.compose(&StandIn))?;
        let first = a.rows.first().ok_or("first")?;
        assert_eq!(first.run.end, end, "{text}");
        assert_eq!(
            first
                .run
                .stops
                .last()
                .map(|s| (s.byte, s.advance.result().count())),
            Some((byte, advance))
        );
    }
    Ok(())
}

#[test]
fn unsupported_sources_refuse_even_outside_the_last_room() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    for text in ["\t", "\u{301}a", "a \u{300}", "\u{5d0}", "\u{fffd}"] {
        let d = draft(&doc, text)?;
        assert_eq!(
            flow(&d, &[])?.compose(&StandIn).err(),
            Some(Failure::Unsupported("character"))
        );
    }
    let d = draft(&doc, "ok")?;
    let rtl = ok(Flow::new(&d, &[], Direction::RightToLeft))?;
    assert!(rtl.compose(&StandIn).is_err());
    let session = Session::new(d);
    let plan = ok(session.preview([
        Action::Split(Position(0, 1)),
        Action::Note(Position(1, 0), "note"),
    ]))?;
    let rooms = [room(20, 20)?];
    assert_eq!(
        flow(plan.proposed(), &rooms)?.compose(&StandIn).err(),
        Some(Failure::Unsupported("attachments"))
    );
    let mut f = fixture()?;
    f.style.formats.alignment = Alignment::Justified;
    let other = ok(Document::new(f))?;
    assert!(
        flow(&draft(&other, "a")?, &rooms)?
            .compose(&StandIn)
            .is_err()
    );
    assert_eq!(StandIn.identity(), ("stand_in", 1));
    Ok(())
}

#[test]
fn long_proof_x10_reflow_does_not_feed_rounded_stops_back_into_the_source() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let text = "abcde".repeat(41);
    let d = draft(&doc, &text)?;
    let origin = d.paragraphs().first().ok_or("source")?;
    let large = [room(2000, 20)?];
    let base = flow(&d, &large)?;
    let saved = ok(base.compose(&StandIn))?;
    for cycle in 0_i64..512 {
        let w = cycle
            .checked_rem(73)
            .and_then(|i| i.checked_add(6))
            .ok_or("width")?;
        let rooms = [room(w, 5000)?];
        let q = flow(&d, &rooms)?;
        let a = ok(q.compose(&StandIn))?;
        ok(q.check(&a.rows, None))?;
        let count =
            usize::try_from(w.checked_mul(2).ok_or("width")? / 11).map_err(|e| e.to_string())?;
        assert_eq!(a.rows.len(), text.len().div_ceil(count));
        for row in &a.rows {
            check_row(row, count, text.len())?;
        }
        let back = ok(base.compose(&StandIn))?;
        assert_eq!(back.rows, saved.rows);
        assert_eq!(back.remainder, None);
        assert_eq!(origin.text(), text);
    }
    Ok(())
}

fn check_row(row: &verity_text_seam::Row, count: usize, total: usize) -> Check {
    let n = total.checked_sub(row.start.1).ok_or("offset")?.min(count);
    assert_eq!(row.run.stops.len(), n.checked_add(1).ok_or("count")?);
    for (i, s) in row.run.stops.iter().enumerate() {
        let units = i64::try_from(i)
            .map_err(|e| e.to_string())?
            .checked_mul(11)
            .ok_or("step")?;
        let exact = units.checked_add(1).ok_or("round")? / 2;
        assert_eq!(s.byte, row.start.1.checked_add(i).ok_or("byte")?);
        assert_eq!(s.advance.result().count(), exact);
        assert_eq!(s.advance.cause().name(), "line_place");
    }
    Ok(())
}

#[test]
fn repeated_narrow_and_wide_rooms_change_only_their_own_lines() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = draft(&doc, "abcdefgh")?;
    let rooms = [room(11, 20)?, room(11, 1)?, room(22, 20)?, room(6, 40)?];
    let q = flow(&d, &rooms)?;
    let a = ok(q.compose(&StandIn))?;
    ok(q.check(&a.rows, None))?;
    assert_eq!(
        a.rows
            .iter()
            .map(|r| (r.slot.room, r.start.1, r.slot.baseline.count()))
            .collect::<Vec<_>>(),
        [(0, 0, 20), (2, 2, 20), (3, 6, 20), (3, 7, 40)]
    );
    assert_eq!(a.remainder, None);
    Ok(())
}
