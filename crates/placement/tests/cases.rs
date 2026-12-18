//! Synthetic composition on a Document fixture adapted from the public page cases.
//! Used by: placement tests.
use verity_document::{
    Alignment, BaseStyle, DocketFacts, Document, Facing, Formats, Identity, ProjectFacts,
    ProjectStart, Slant,
    story::{Draft, Position},
};
use verity_text_seam::{Clearance, Direction, Length, StripRequest};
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

use Direction::{LeftToRight as L, RightToLeft as R};
use std::num::NonZeroU64;
use verity_placement::{Error, Frame, Obstacle, Plan, Point, Size};
use verity_shapes::{Chain, Fill, Path, Piece};
use verity_stand_in::StandIn;
fn key(n: u64) -> Result<NonZeroU64, String> {
    NonZeroU64::new(n).ok_or("key".into())
}
fn frame(n: u64, w: i64, h: i64) -> Result<Frame<'static>, String> {
    Ok(Frame {
        key: key(n)?,
        page: Identity::new(n).ok_or("page")?,
        origin: Point::new(length(-5)?, length(10)?),
        size: ok(Size::new(length(w)?, length(h)?))?,
        obstacles: &[],
    })
}
fn rect(left: i64, top: i64, right: i64, bottom: i64) -> Result<Obstacle, String> {
    let a = length(left)?;
    let b = length(top)?;
    let c = length(right)?;
    let d = length(bottom)?;
    let edges = [
        Piece::Line(Point::new(c, b)),
        Piece::Line(Point::new(c, d)),
        Piece::Line(Point::new(a, d)),
    ];
    let path = ok(Path::new(Point::new(a, b), &edges, true))?;
    ok(Obstacle::new(
        &[path],
        Fill::EvenOdd,
        &ok(Chain::new(&[]))?,
        Length::ZERO,
        Length::ZERO,
    ))
}

#[test]
fn equal_columns_recompute_from_the_original_in_reading_order() -> Check {
    let body = frame(4, 392, 200)?;
    let keys = [key(10)?, key(11)?];
    for (gutter, width, x) in [(16, 188, 199), (24, 184, 203), (16, 188, 199)] {
        let cols = ok(body.columns(&keys, length(gutter)?, L))?;
        assert_eq!(
            cols.iter()
                .map(|f| (f.origin.x.count(), f.size.width().count()))
                .collect::<Vec<_>>(),
            [(-5, width), (x, width)]
        );
    }
    let three = [key(4)?, key(5)?, key(6)?];
    for (dir, expected) in [
        (L, [(-5, 131), (126, 131), (257, 130)]),
        (R, [(256, 131), (125, 131), (-5, 130)]),
    ] {
        let cols = ok(body.columns(&three, Length::ZERO, dir))?;
        assert_eq!(cols.iter().map(|f| f.key).collect::<Vec<_>>(), three);
        assert_eq!(
            cols.iter()
                .map(|f| (f.origin.x.count(), f.size.width().count()))
                .collect::<Vec<_>>(),
            expected
        );
    }
    assert_eq!(body.size.width(), length(392)?);
    assert!(body.columns(&keys, length(390)?, L).is_ok());
    for gutter in [-1, 391, 392] {
        assert_eq!(
            body.columns(&keys, length(gutter)?, L).err(),
            Some(Error::Columns)
        );
    }
    assert_eq!(
        body.columns(&[], Length::ZERO, L).err(),
        Some(Error::Columns)
    );
    assert_eq!(
        body.columns(&[body.key, body.key], Length::ZERO, L).err(),
        Some(Error::Duplicate(body.key))
    );
    assert_eq!(
        Plan::new(vec![body, body], L).err(),
        Some(Error::Duplicate(body.key))
    );
    let max = length(9_007_199_254_740_991)?;
    assert!(body.columns(&[body.key], max, L).is_ok());
    let far = Frame {
        origin: Point::new(max, max),
        ..body
    };
    assert_eq!(Plan::new(vec![far], L).err(), Some(Error::Range));
    Ok(())
}

#[test]
fn independent_obstacles_ties_and_vertical_clearance() -> Check {
    let objects = [rect(5, 10, 15, 30)?, rect(5, 10, 15, 30)?];
    let f = Frame {
        obstacles: &objects,
        ..frame(4, 30, 80)?
    };
    let doc = ok(Document::new(fixture()?))?;
    let d = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "abcde"))?;
    let plan = ok(Plan::new(vec![f], L))?;
    ties(&plan)?;
    let placed = ok(plan.place(&d, &StandIn))?;
    assert_eq!(
        placed
            .rows()
            .iter()
            .map(|r| (r.slot.baseline.count(), r.slot.band.right.count()))
            .collect::<Vec<_>>(),
        [(20, 10), (40, 30)]
    );
    let reversed = [rect(0, 10, 15, 30)?];
    let right = ok(Plan::new(
        vec![Frame {
            obstacles: &reversed,
            ..f
        }],
        L,
    ))?;
    let shifted = ok(right.place(&d, &StandIn))?;
    assert_eq!(
        shifted.rows().first().ok_or("first")?.slot.band.left,
        length(20)?
    );
    assert_eq!(
        ok(shifted.carets(Position(0, 0)))?
            .first()
            .ok_or("start")?
            .point
            .x,
        length(15)?
    );
    let blocked = [rect(-10, 10, 30, 31)?];
    let full = ok(Plan::new(
        vec![Frame {
            obstacles: &blocked,
            ..f
        }],
        L,
    ))?;
    let after = ok(full.place(&d, &StandIn))?;
    assert_eq!(
        after.rows().first().ok_or("skip")?.slot.baseline,
        length(60)?
    );
    assert_eq!(after.remainder(), None);
    Ok(())
}

#[test]
fn source_and_page_reads_distinguish_soft_edges_unused_rooms_and_overset() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "abcdef"))?;
    let f = frame(4, 11, 20)?;
    let unused = Frame {
        page: f.page,
        ..frame(5, 11, 1)?
    };
    let plan = ok(Plan::new(vec![f, unused, frame(6, 11, 20)?], L))?;
    assert_eq!(plan.frames().len(), 3);
    let a = ok(plan.place(&d, &StandIn))?;
    assert_eq!(a.engine(), ("stand_in", 1));
    assert_eq!(a.remainder(), Some(Position(0, 4)));
    assert_eq!(a.page(f.page).map(|(i, _)| i).collect::<Vec<_>>(), [0, 1]);
    assert_eq!(a.page(Identity::PROJECT).count(), 0);
    assert_eq!(ok(a.frame(0))?.len(), 1);
    assert!(ok(a.frame(1))?.is_empty());
    assert_eq!(ok(a.frame(2))?.first().ok_or("row")?.start, Position(0, 2));
    assert_eq!(a.frame(3), Err(Error::Missing));
    let wrap = ok(a.carets(Position(0, 2)))?;
    assert_eq!(
        wrap.iter()
            .map(|c| (c.frame, c.line, c.point.x.count(), c.point.y.count()))
            .collect::<Vec<_>>(),
        [(key(4)?, 0, 6, 30), (key(6)?, 1, -5, 30)]
    );
    assert_eq!(ok(a.nearest(0, length(-2)?))?.source, Position(0, 0));
    assert_eq!(ok(a.nearest(0, length(-1)?))?.source, Position(0, 1));
    assert_eq!(ok(a.nearest(1, length(999)?))?.source, Position(0, 4));
    assert_eq!(a.nearest(2, Length::ZERO), Err(Error::Missing));
    assert!(ok(a.carets(Position(0, 5)))?.is_empty());
    assert!(ok(a.carets(Position(1, 1)))?.is_empty());
    let thin = ok(Plan::new(vec![frame(4, 5, 20)?], L))?;
    assert_eq!(thin.place(&d, &StandIn).err(), Some(Error::Overrun(0)));
    let none = ok(Plan::new(vec![], L))?;
    assert_eq!(
        ok(none.place(&d, &StandIn))?.remainder(),
        Some(Position(0, 0))
    );
    Ok(())
}

fn ties(plan: &Plan<'_>) -> Check {
    for (dir, x) in [(L, 0), (R, 20)] {
        let strip = StripRequest {
            room: 0,
            width: length(30)?,
            top: length(0)?,
            bottom: length(20)?,
            direction: dir,
        };
        let gap = ok(plan.clear(strip))?.ok_or("no gap")?;
        assert_eq!(gap.left, length(x)?);
        assert_eq!(ok(gap.right.minus(gap.left))?, length(10)?);
    }
    Ok(())
}

#[test]
fn long_proof_x10_repeated_gutter_changes_return_to_exact_page_positions() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let text = "abcde".repeat(20);
    let d = ok(Draft::new(&doc, Identity::STARTING_DOCKET, &text))?;
    let body = frame(4, 60, 100)?;
    let keys = [key(10)?, key(11)?];
    let base = ok(Plan::new(ok(body.columns(&keys, length(4)?, L))?, L))?;
    let original = ok(base.place(&d, &StandIn))?;
    assert_eq!(original.remainder(), Some(Position(0, 50)));
    for _ in 0..256 {
        let narrow = ok(Plan::new(ok(body.columns(&keys, length(16)?, L))?, L))?;
        let placed = ok(narrow.place(&d, &StandIn))?;
        assert_eq!(placed.remainder(), Some(Position(0, 40)));
        assert_eq!(ok(placed.nearest(5, Length::ZERO))?.point.x, length(33)?);
        let restored = ok(Plan::new(ok(body.columns(&keys, length(4)?, L))?, L))?;
        let back = ok(restored.place(&d, &StandIn))?;
        assert_eq!(back.rows(), original.rows());
        assert_eq!(back.remainder(), original.remainder());
        assert_eq!(ok(back.nearest(5, Length::ZERO))?.point.x, length(27)?);
    }
    Ok(())
}

#[test]
fn cold_four_and_twenty_four_page_chains_have_exact_reading_order() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let text = "ab".repeat(24);
    let d = ok(Draft::new(&doc, Identity::STARTING_DOCKET, &text))?;
    for (pages, expected) in [(4, Some(Position(0, 8))), (24, None)] {
        let fs = (10..)
            .take(pages)
            .map(|n| frame(n, 11, 20))
            .collect::<Result<Vec<_>, _>>()?;
        let plan = ok(Plan::new(fs, L))?;
        let placed = ok(plan.place(&d, &StandIn))?;
        assert_eq!(placed.remainder(), expected);
        assert_eq!(placed.rows().len(), pages);
        for (i, row) in placed.rows().iter().enumerate() {
            assert_eq!(row.slot.room, i);
            assert_eq!(row.start, Position(0, i.checked_mul(2).ok_or("index")?));
            assert_eq!(
                ok(placed.nearest(i, length(-5)?))?.page,
                plan.frames().get(i).ok_or("frame")?.page
            );
        }
    }
    Ok(())
}

#[test]
fn centre_and_end_shift_the_same_measured_run_without_moving_the_frame() -> Check {
    for (mode, start, end) in [
        (Alignment::Start, -5, 6),
        (Alignment::Centre, -1, 10),
        (Alignment::End, 4, 15),
    ] {
        let mut setup = fixture()?;
        setup.style.formats.alignment = mode;
        let doc = ok(Document::new(setup))?;
        let draft = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "ab"))?;
        let plan = ok(Plan::new(vec![frame(4, 20, 20)?], L))?;
        let result = ok(plan.place(&draft, &StandIn))?;
        assert_eq!(
            ok(result.nearest(0, length(start)?))?.point.x,
            length(start)?
        );
        assert_eq!(ok(result.nearest(0, length(end)?))?.point.x, length(end)?);
        assert_eq!(
            ok(result.carets(Position(0, 2)))?
                .first()
                .ok_or("caret")?
                .point
                .x,
            length(end)?
        );
    }
    Ok(())
}

#[test]
fn overlapping_frame_candidates_retain_empty_frames_and_exclude_edges() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "abcdef"))?;
    let first = frame(4, 11, 50)?;
    let second = Frame {
        key: key(6)?,
        ..first
    };
    let blank = Frame {
        key: key(7)?,
        ..first
    };
    let p = ok(Plan::new(vec![first, second, blank], L))?;
    let placed = ok(p.place(&d, &StandIn))?;
    let query = |x, y| ok(placed.candidates(first.page, Point::new(length(x)?, length(y)?)));
    for (x, y) in [(-6, 10), (-5, 9), (6, 10), (-5, 60)] {
        assert!(query(x, y)?.is_empty());
    }
    for (y, line) in [(10, 0), (30, 0), (40, 0), (41, 1), (50, 1), (59, 1)] {
        let choices = query(-5, y)?;
        assert_eq!(
            choices
                .iter()
                .map(|c| (c.frame, c.caret.map(|v| v.line)))
                .collect::<Vec<_>>(),
            [(key(4)?, Some(line)), (key(6)?, Some(2)), (key(7)?, None)]
        );
    }
    assert!(ok(placed.candidates(Identity::PROJECT, first.origin))?.is_empty());
    Ok(())
}

#[test]
fn a_wider_left_opening_wins_even_in_reverse_order() -> Check {
    let obstacles = [rect(10, 10, 20, 30)?];
    let f = Frame {
        obstacles: &obstacles,
        ..frame(4, 30, 20)?
    };
    let plan = ok(Plan::new(vec![f], R))?;
    let request = StripRequest {
        room: 0,
        width: length(30)?,
        top: length(0)?,
        bottom: length(20)?,
        direction: R,
    };
    let clear = ok(plan.clear(request))?.ok_or("gap")?;
    assert_eq!((clear.left.count(), clear.right.count()), (0, 15));
    Ok(())
}

#[path = "cases/view.rs"]
mod view;
