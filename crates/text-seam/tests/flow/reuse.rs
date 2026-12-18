//! Incremental work and replay boundaries with a cacheable one-scalar engine.
//! Used by the flow integration cases.
use super::*;
use std::{cell::Cell, sync::Arc};
use verity_document::story::{Action, BreakBefore, ParagraphRules, Session};
use verity_text_seam::{Band, Cache, Checked, Clearance, CompositionPlan, StripRequest};

#[derive(Default, Debug)]
struct Meter {
    token: Arc<()>,
    lines: Cell<usize>,
    strips: Cell<usize>,
    supports: Cell<usize>,
    shared_page: bool,
}

impl Engine for Meter {
    fn identity(&self) -> (&'static str, u32) {
        One.identity()
    }
    fn cache_token(&self) -> Option<Arc<()>> {
        Some(self.token.clone())
    }
    fn supports(&self, q: &Question<'_>, dir: Direction) -> Result<(), Failure> {
        self.supports.set(self.supports.get().saturating_add(1));
        if q.paragraph().text().contains('!') {
            return Err(Failure::Invalid("unsupported"));
        }
        One.supports(q, dir)
    }
    fn line(&self, q: &Question<'_>, byte: usize, width: Length) -> Result<Run, Failure> {
        self.lines.set(self.lines.get().saturating_add(1));
        One.line(q, byte, width)
    }
}

impl Clearance for Meter {
    fn same_page(&self, _a: usize, _b: usize) -> bool {
        self.shared_page
    }
    fn geometry_token(&self) -> Option<Arc<()>> {
        Some(self.token.clone())
    }
    fn unobstructed(&self) -> bool {
        true
    }
    fn clear(&self, strip: StripRequest) -> Result<Option<Band>, Failure> {
        self.strips.set(self.strips.get().saturating_add(1));
        Ok(Some(Band {
            left: Length::ZERO,
            right: strip.width,
        }))
    }
}

impl Meter {
    fn plan<'a>(&'a self, rooms: &'a [Room]) -> CompositionPlan<'a> {
        CompositionPlan {
            rooms,
            direction: Direction::LeftToRight,
            dedicated: false,
            clearance: self,
        }
    }
    fn compare<'a>(
        &self,
        cache: &Cache<'a>,
        draft: &Draft<'a>,
        rooms: &[Room],
    ) -> Result<Checked, String> {
        self.compare_plan(cache, draft, self.plan(rooms))
    }
    fn compare_plan<'a>(
        &self,
        cache: &Cache<'a>,
        draft: &Draft<'a>,
        plan: CompositionPlan<'_>,
    ) -> Result<Checked, String> {
        let flow = ok(Flow::new(draft, plan.rooms, plan.direction))?
            .dedicated_first(plan.dedicated)
            .with_clearance(plan.clearance);
        let fresh = ok(flow.compose(&One))?;
        self.lines.set(0);
        self.supports.set(0);
        self.strips.set(0);
        let answer = ok(cache.compose(draft, plan, self))?;
        assert_eq!(&*answer.rows, fresh.rows);
        assert_eq!(answer.remainder, fresh.remainder);
        assert_eq!(answer.engine, fresh.engine);
        Ok(answer)
    }
}

fn edit(session: &mut Session<'_>, actions: &[Action<'_>]) -> Check {
    let next = ok(session.preview(actions.iter().copied()))?;
    ok(session.accept(next))?;
    Ok(())
}

#[test]
fn change_in_middle_replays_both_joins_and_skips_distant_rows() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut s = Session::new(source("abcdefghijklm", &doc)?);
    edit(
        &mut s,
        &[Action::Split(Position(0, 3)), Action::Split(Position(1, 4))],
    )?;
    let rooms = [room(10_000_000)?];
    let cache = Cache::default();
    let m = Meter::default();
    let before = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(m.lines.get(), 13);
    edit(
        &mut s,
        &[Action::Replace(Position(1, 0), Position(1, 4), "wxyz")],
    )?;
    let after = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(m.lines.get(), 4);
    assert_eq!(m.supports.get(), 1);
    // Four changed strips and a rejoin probe. Verify the last prefix row,
    // all four new rows, the first reused row and its outgoing slot.
    // Debug builds additionally check every row independently.
    let audit = if cfg!(debug_assertions) { 13 } else { 0 };
    assert_eq!(m.strips.get(), 12_usize.saturating_add(audit));
    for (a, b) in before.rows.iter().zip(after.rows.iter()) {
        assert_eq!(Arc::ptr_eq(&a.run, &b.run), a.start.0 != 1);
    }
    let hit = m.compare(&cache, s.current(), &rooms)?;
    assert!(Arc::ptr_eq(&after.rows, &hit.rows));
    assert_eq!((m.lines.get(), m.strips.get()), (0, 0));
    Ok(())
}

#[test]
fn resizing_a_middle_room_resumes_inside_a_paragraph() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let draft = source("abcdefghijklm", &doc)?;
    let cache = Cache::default();
    let m = Meter::default();
    let mut rooms = [room(1_828_800)?, room(1_219_200)?, room(4_267_200)?];
    let first = m.compare(&cache, &draft, &rooms)?;
    assert_eq!(first.remainder, Some(Position(0, 12)));
    rooms.get_mut(1).ok_or("middle")?.width = length(90)?;
    m.compare(&cache, &draft, &rooms)?;
    assert_eq!((m.lines.get(), m.supports.get()), (2, 0));
    rooms.get_mut(1).ok_or("middle")?.height = length(1_828_800)?;
    let grown = m.compare(&cache, &draft, &rooms)?;
    assert_eq!(grown.remainder, None);
    assert_eq!(m.lines.get(), 10);
    Ok(())
}

#[test]
fn changes_at_and_beyond_overset_still_validate_source() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut s = Session::new(source("abcdef", &doc)?);
    edit(&mut s, &[Action::Split(Position(0, 4))])?;
    let rooms = [room(1_219_200)?];
    let cache = Cache::default();
    let m = Meter::default();
    let initial = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(initial.remainder, Some(Position(0, 2)));
    edit(
        &mut s,
        &[Action::Replace(Position(1, 0), Position(1, 1), "g")],
    )?;
    m.compare(&cache, s.current(), &rooms)?;
    assert_eq!((m.lines.get(), m.supports.get()), (0, 1));
    edit(
        &mut s,
        &[Action::Replace(Position(1, 0), Position(1, 1), "!")],
    )?;
    assert_eq!(
        cache.compose(s.current(), m.plan(&rooms), &m).err(),
        Some(Failure::Invalid("unsupported"))
    );
    assert!(s.undo());
    edit(
        &mut s,
        &[Action::Replace(Position(0, 0), Position(0, 1), "é")],
    )?;
    let changed = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(changed.remainder, Some(Position(0, 3)));
    assert_eq!(m.lines.get(), 2);
    Ok(())
}

#[test]
fn adding_and_removing_a_rule_rebuilds_balanced_rows() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut s = Session::new(source("abc", &doc)?);
    edit(
        &mut s,
        &[Action::Split(Position(0, 1)), Action::Split(Position(1, 1))],
    )?;
    let rooms = [room(1_219_207)?, room(1_219_207)?];
    let cache = Cache::default();
    let m = Meter::default();
    let initial = m.compare(&cache, s.current(), &rooms)?;
    let keep = ParagraphRules {
        keep_next: true,
        ..ParagraphRules::default()
    };
    edit(&mut s, &[Action::Rules(1, keep)])?;
    let balanced = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(balanced.rows.get(1).ok_or("second")?.slot.room, 1);
    assert!(s.undo());
    let restored = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(initial.rows, restored.rows);
    assert_eq!(m.lines.get(), 3);
    let page = ParagraphRules {
        before: BreakBefore::Page,
        ..ParagraphRules::default()
    };
    edit(&mut s, &[Action::Rules(1, page)])?;
    let forced = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(forced.rows.get(1).ok_or("new page")?.slot.room, 1);
    let repeat = m.compare(&cache, s.current(), &rooms)?;
    assert!(Arc::ptr_eq(&repeat.rows, &forced.rows));
    assert_eq!(m.lines.get(), 0);
    let joined = Meter {
        shared_page: true,
        ..Meter::default()
    };
    let mut plan = m.plan(&rooms);
    plan.clearance = &joined;
    let moved = m.compare_plan(&cache, s.current(), plan)?;
    assert_eq!(moved.remainder, Some(Position(1, 0)));
    Ok(())
}

#[test]
fn replay_resumes_after_a_completed_paragraph_and_preserves_spacing() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut s = Session::new(source("abc", &doc)?);
    edit(
        &mut s,
        &[Action::Split(Position(0, 1)), Action::Split(Position(1, 1))],
    )?;
    let rooms = [room(1_828_814)?];
    let cache = Cache::default();
    let m = Meter::default();
    m.compare(&cache, s.current(), &rooms)?;
    edit(
        &mut s,
        &[Action::Replace(Position(2, 0), Position(2, 1), "de")],
    )?;
    let changed = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(changed.remainder, Some(Position(2, 1)));
    assert_eq!(
        changed.rows.last().ok_or("third")?.slot.baseline,
        length(1_828_814)?
    );
    assert_eq!((m.lines.get(), m.supports.get()), (1, 1));
    Ok(())
}

#[test]
fn unchanged_tail_must_move_when_a_prior_paragraph_grows() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut s = Session::new(source("abcd", &doc)?);
    edit(&mut s, &[Action::Split(Position(0, 1))])?;
    let rooms = [room(4_267_200)?];
    let m = Meter::default();
    let cache = Cache::default();
    let original = m.compare(&cache, s.current(), &rooms)?;
    edit(
        &mut s,
        &[Action::Replace(Position(0, 0), Position(0, 1), "xy")],
    )?;
    let moved = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(moved.rows.len(), 5);
    assert_eq!(original.rows.len(), 4);
    assert_ne!(
        original.rows.last().ok_or("old")?.slot,
        moved.rows.last().ok_or("new")?.slot
    );
    Ok(())
}

// P2, P4. Three paragraphs fit per room. Only the second keep crosses a page.
#[test]
fn keep_next_reuses_shaping_inside_a_page_and_across_a_break() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let rooms = [room(1_828_814)?; 4];
    let splits: Vec<_> = (0..10).map(|i| Action::Split(Position(i, 1))).collect();
    let keep = ParagraphRules {
        keep_next: true,
        ..ParagraphRules::default()
    };
    // Allow one probe and, if the pair moves, the six rows from the break onward.
    for (paragraph, destination, max_lines) in [(4, 1, 1), (5, 2, 7)] {
        let mut s = Session::new(source("abcdefghijk", &doc)?);
        edit(&mut s, &splits)?;
        let cache = Cache::default();
        let m = Meter::default();
        let before = m.compare(&cache, s.current(), &rooms)?;
        assert_eq!(before.rows.get(paragraph).ok_or("before")?.slot.room, 1);
        assert_eq!(m.lines.get(), 11);
        edit(&mut s, &[Action::Rules(paragraph, keep)])?;
        let after = m.compare(&cache, s.current(), &rooms)?;
        assert_eq!(
            after.rows.get(paragraph).ok_or("kept")?.slot.room,
            destination
        );
        assert_eq!(after.remainder, None);
        if paragraph == 4 {
            // One new strip and a join probe, then independent replay of all eleven rows.
            assert_eq!(m.strips.get(), 13);
        }
        assert!(
            m.lines.get() <= max_lines,
            "keep at {paragraph} shaped {} lines",
            m.lines.get()
        );
        assert!(s.undo());
        let restored = m.compare(&cache, s.current(), &rooms)?;
        assert_eq!(restored.rows, before.rows);
    }
    Ok(())
}

#[derive(Debug)]
struct BlockTop(Arc<()>);

impl Clearance for BlockTop {
    fn geometry_token(&self) -> Option<Arc<()>> {
        Some(self.0.clone())
    }
    fn clear(&self, strip: StripRequest) -> Result<Option<Band>, Failure> {
        Ok(
            (strip.room != 0 || strip.top != Length::ZERO).then_some(Band {
                left: Length::ZERO,
                right: strip.width,
            }),
        )
    }
}

// P2, P4. The title cannot spill into the body, even after a keep or a resize.
#[test]
fn dedicated_title_recovers_from_resize_and_clearance_overset() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut s = Session::new(source("abcde", &doc)?);
    edit(
        &mut s,
        &[
            Action::Split(Position(0, 2)),
            Action::Split(Position(1, 1)),
            Action::Split(Position(2, 1)),
        ],
    )?;
    let cache = Cache::default();
    let m = Meter::default();
    let rooms = [room(1_828_814)?, room(1_219_207)?, room(1_828_814)?];
    let small = [room(609_600)?, room(1_219_207)?, room(1_828_814)?];
    let shared = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(shared.rows.get(2).ok_or("body")?.slot.room, 0);
    let plan = CompositionPlan {
        dedicated: true,
        ..m.plan(&rooms)
    };
    let title = m.compare_plan(&cache, s.current(), plan)?;
    assert_eq!(title.rows.get(2).ok_or("body")?.slot.room, 1);
    assert_eq!(title.rows.get(3).ok_or("before keep")?.slot.room, 1);
    let short = CompositionPlan {
        rooms: &small,
        ..plan
    };
    let cut = m.compare_plan(&cache, s.current(), short)?;
    assert_eq!(cut.remainder, Some(Position(0, 1)));
    let keep = ParagraphRules {
        keep_next: true,
        ..ParagraphRules::default()
    };
    edit(&mut s, &[Action::Rules(2, keep)])?;
    let hidden = m.compare_plan(&cache, s.current(), short)?;
    assert_eq!(hidden.remainder, cut.remainder);
    let moved = m.compare_plan(&cache, s.current(), plan)?;
    assert_eq!(moved.rows.get(3).ok_or("kept body")?.slot.room, 2);
    assert!(s.undo());
    m.compare_plan(&cache, s.current(), short)?;
    let blocked = BlockTop(Arc::default());
    let obstructed = CompositionPlan {
        clearance: &blocked,
        ..short
    };
    let empty = m.compare_plan(&cache, s.current(), obstructed)?;
    assert_eq!(empty.remainder, Some(Position(0, 0)));
    let clear = m.compare_plan(&cache, s.current(), short)?;
    assert_eq!(clear.remainder, cut.remainder);
    let restored = m.compare_plan(&cache, s.current(), plan)?;
    assert_eq!(restored.rows, title.rows);
    Ok(())
}

#[path = "mixed.rs"]
mod mixed;
