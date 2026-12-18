//! One scalar per line makes the boundary decisions observable without font metrics.
use super::*;
use verity_document::story::{Action, BreakBefore, ParagraphRules as Rules, Session};
fn layout(text: &str, actions: &[Action<'_>], lines: &[i64]) -> Result<Vec<usize>, String> {
    let mut start = fixture()?;
    start.style.formats.space_before = Length::ZERO;
    start.style.formats.space_after = Length::ZERO;
    let doc = ok(Document::new(start))?;
    let draft = source(text, &doc)?;
    let mut session = Session::new(draft);
    let edit = ok(session.preview(actions.iter().copied()))?;
    ok(session.accept(edit))?;
    let rooms = lines
        .iter()
        .map(|n| room(n.saturating_mul(609_600)))
        .collect::<Result<Vec<_>, _>>()?;
    let flow = ok(Flow::new(session.current(), &rooms, Direction::LeftToRight))?;
    let answer = ok(flow.compose(&One))?;
    ok(flow.check(&answer.rows, answer.remainder))?;
    assert_eq!(answer.remainder, None);
    assert_eq!(answer.rows, ok(flow.compose(&One))?.rows);
    Ok(answer.rows.iter().map(|r| r.slot.room).collect())
}

fn keep(i: usize) -> Action<'static> {
    Action::Rules(
        i,
        Rules {
            keep_next: true,
            ..Rules::default()
        },
    )
}

#[test]
fn chain_moves_as_a_unit_or_breaks_at_the_final_pair() -> Check {
    let edits = [
        Action::Split(Position(0, 1)),
        Action::Split(Position(1, 1)),
        Action::Split(Position(2, 1)),
        keep(1),
        keep(2),
    ];
    assert_eq!(layout("abcd", &edits, &[3, 3])?, [0, 1, 1, 1]);
    assert_eq!(layout("abcd", &edits, &[3, 2])?, [0, 0, 1, 1]);
    Ok(())
}

#[test]
fn explicit_break_beats_keep_and_no_extra_frame_is_skipped() -> Check {
    let actions = [
        Action::Split(Position(0, 1)),
        keep(0),
        Action::Rules(
            1,
            Rules {
                before: BreakBefore::Frame,
                ..Rules::default()
            },
        ),
    ];
    assert_eq!(layout("abc", &actions, &[3, 2])?, [0, 1, 1]);
    assert_eq!(layout("abc", &actions, &[1, 2])?, [0, 1, 1]);
    Ok(())
}

#[test]
fn whole_paragraph_moves_only_when_it_fits() -> Check {
    let actions = [
        Action::Split(Position(0, 1)),
        Action::Rules(
            1,
            Rules {
                together: true,
                ..Rules::default()
            },
        ),
    ];
    assert_eq!(layout("abcd", &actions, &[3, 3])?, [0, 1, 1, 1]);
    assert_eq!(layout("abcdef", &actions, &[3, 3])?, [0, 0, 0, 1, 1, 1]);
    Ok(())
}

#[test]
fn protect_both_sides_or_relax_if_impossible() -> Check {
    let both = Rules::read([0, 0, 0, 2, 2]).ok_or("limits")?;
    let actions = [Action::Split(Position(0, 1)), Action::Rules(1, both)];
    assert_eq!(layout("abcde", &actions, &[2, 4])?, [0, 1, 1, 1, 1]);
    assert_eq!(layout("abcde", &actions, &[4, 3])?, [0, 0, 0, 1, 1]);
    let oversized = Rules {
        together: true,
        ..both
    };
    let actions = [Action::Split(Position(0, 1)), Action::Rules(1, oversized)];
    assert_eq!(layout("abcde", &actions, &[4, 3])?, [0, 0, 0, 1, 1]);
    assert_eq!(
        layout("abc", &[Action::Rules(0, both)], &[2, 2])?,
        [0, 0, 1]
    );
    Ok(())
}

#[test]
fn split_inherits_keeps_without_copying_a_forced_start() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut session = Session::new(source("ab", &doc)?);
    let rule = Rules::read([2, 1, 1, 3, 2]).ok_or("rules")?;
    let change = ok(session.preview([Action::Rules(0, rule), Action::Split(Position(0, 1))]))?;
    ok(session.accept(change))?;
    let settings = |s: &Session<'_>| {
        s.current()
            .paragraphs()
            .iter()
            .map(|p| p.rules())
            .collect::<Vec<_>>()
    };
    let expected = [
        rule,
        Rules {
            before: BreakBefore::Natural,
            ..rule
        },
    ];
    assert_eq!(settings(&session), expected);
    assert!(session.undo());
    assert_eq!(settings(&session), [Rules::default()]);
    assert!(session.redo());
    assert_eq!(settings(&session), expected);
    Ok(())
}

#[test]
fn keep_can_move_the_last_line_of_a_long_paragraph() -> Check {
    let actions = [Action::Split(Position(0, 3)), keep(0)];
    assert_eq!(layout("abcd", &actions, &[3, 2])?, [0, 0, 1, 1]);
    Ok(())
}

// C7d. Two narrow cells become one line in a wide frame.
struct Cells;
impl Engine for Cells {
    fn identity(&self) -> (&'static str, u32) {
        ("cells", 1)
    }
    fn supports(&self, _: &Question<'_>, _: Direction) -> Result<(), Failure> {
        Ok(())
    }
    fn line(&self, question: &Question<'_>, byte: usize, width: Length) -> Result<Run, Failure> {
        let mut line = One.line(question, byte, width)?;
        if width.count() >= 100 && line.end == End::Cut {
            let next = byte.saturating_add(2);
            line.stops.push(stop(next, 2)?);
            line.end = kind(next == question.paragraph().text().len(), 'x');
        }
        Ok(line)
    }
}

#[test]
fn widow_count_uses_rebroken_lines_and_preserves_orphans() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut wide = room(1_219_200)?;
    wide.width = length(200)?;
    let both = Rules::read([0, 0, 0, 2, 2]).ok_or("limits")?;
    // Four plus one cells can become two plus three. Three plus one
    // cannot spare two cells, so keep the greedy split.
    for (text, capacity, starts) in [
        ("abcde", 4_i64, vec![(0, 0), (0, 1), (1, 2), (1, 4)]),
        ("abcd", 3, vec![(0, 0), (0, 1), (0, 2), (1, 3)]),
    ] {
        let mut session = Session::new(source(text, &doc)?);
        let change = ok(session.preview([Action::Rules(0, both)]))?;
        ok(session.accept(change))?;
        let rooms = [room(capacity.saturating_mul(609_600))?, wide];
        let flow = ok(Flow::new(session.current(), &rooms, Direction::LeftToRight))?;
        let answer = ok(flow.compose(&Cells))?;
        ok(flow.check(&answer.rows, None))?;
        let actual = answer
            .rows
            .iter()
            .map(|row| (row.slot.room, row.start.1))
            .collect::<Vec<_>>();
        assert_eq!(actual, starts);
    }
    Ok(())
}

#[derive(Debug)]
struct Columns;
impl verity_text_seam::Clearance for Columns {
    fn same_page(&self, from: usize, to: usize) -> bool {
        from < 2 && to < 2
    }
    fn clear(
        &self,
        request: verity_text_seam::StripRequest,
    ) -> Result<Option<verity_text_seam::Band>, Failure> {
        Ok(Some(verity_text_seam::Band {
            left: Length::ZERO,
            right: request.width,
        }))
    }
}

#[test]
fn page_break_skips_columns_and_suppresses_both_spaces() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    for (before, expected) in [(BreakBefore::Frame, 1), (BreakBefore::Page, 2)] {
        let mut session = Session::new(source("abc", &doc)?);
        let change = ok(session.preview([
            Action::Split(Position(0, 1)),
            Action::Split(Position(1, 1)),
            Action::Rules(
                1,
                Rules {
                    before,
                    ..Rules::default()
                },
            ),
        ]))?;
        ok(session.accept(change))?;
        let rooms = [room(1_219_207)?; 3];
        let flow = ok(Flow::new(session.current(), &rooms, Direction::LeftToRight))?
            .with_clearance(&Columns);
        let answer = ok(flow.compose(&One))?;
        ok(flow.check(&answer.rows, None))?;
        let baselines = answer
            .rows
            .iter()
            .map(|row| (row.slot.room, row.slot.baseline.count()))
            .collect::<Vec<_>>();
        assert_eq!(
            baselines,
            [(0, 609_600), (expected, 609_600), (expected, 1_219_207)]
        );
        if before == BreakBefore::Page {
            let short = ok(Flow::new(
                session.current(),
                rooms.split_at(2).0,
                Direction::LeftToRight,
            ))?
            .with_clearance(&Columns);
            let cut = ok(short.compose(&One))?;
            assert_eq!(cut.remainder, Some(Position(1, 0)));
            ok(short.check(&cut.rows, cut.remainder))?;
        }
    }
    Ok(())
}

#[test]
fn voluntary_advance_requires_original_position_and_rule() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut session = Session::new(source("abc", &doc)?);
    let change = ok(session.preview([Action::Split(Position(0, 2))]))?;
    ok(session.accept(change))?;
    let original = session.current().clone();
    let change = ok(session.preview([keep(0)]))?;
    ok(session.accept(change))?;
    let rooms = [room(1_219_200)?, room(1_219_207)?];
    let flow = ok(Flow::new(session.current(), &rooms, Direction::LeftToRight))?;
    let mut answer = ok(flow.compose(&One))?;
    ok(flow.check(&answer.rows, None))?;
    let plain = ok(Flow::new(&original, &rooms, Direction::LeftToRight))?;
    let refusal = Some(Failure::Invalid("frame advance"));
    assert_eq!(plain.check(&answer.rows, None).err(), refusal);
    answer.rows.get_mut(1).ok_or("moved row")?.start = Position(0, 0);
    assert_eq!(flow.check(&answer.rows, None).err(), refusal);
    Ok(())
}

#[test]
fn split_limits_apply_to_one_room_and_one_paragraph() -> Check {
    let both = Rules::read([0, 0, 0, 2, 2]).ok_or("limits")?;
    let edits = [Action::Split(Position(0, 1)), Action::Rules(1, both)];
    assert_eq!(layout("abcde", &edits, &[3, 2])?, [0, 0, 0, 1, 1]);
    assert_eq!(layout("abcdef", &edits, &[2, 2, 3])?, [0, 1, 1, 2, 2, 2]);
    assert_eq!(layout("abcdef", &edits, &[2, 1, 5])?, [0, 0, 1, 2, 2, 2]);
    let edits = [Action::Split(Position(0, 4)), Action::Rules(0, both)];
    assert_eq!(layout("abcde", &edits, &[3, 3])?, [0, 0, 1, 1, 1]);
    let unlinked = [
        Action::Split(Position(0, 1)),
        Action::Split(Position(1, 1)),
        keep(2),
    ];
    assert_eq!(layout("abc", &unlinked, &[2, 2])?, [0, 0, 1]);
    let linked = [
        Action::Split(Position(0, 2)),
        Action::Rules(
            0,
            Rules {
                keep_next: true,
                ..both
            },
        ),
    ];
    assert_eq!(layout("abc", &linked, &[2, 2])?, [0, 0, 1]);
    Ok(())
}

#[path = "retry.rs"]
mod retry;
