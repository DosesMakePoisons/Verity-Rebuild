//! Constraints on speculative keeps in unequal frames.
use super::*;
#[test]
fn keep_counts_rebroken_lines_in_the_new_room() -> Check {
    let mut start = fixture()?;
    start.style.formats.space_before = Length::ZERO;
    start.style.formats.space_after = Length::ZERO;
    let doc = ok(Document::new(start))?;
    let mut session = Session::new(source("abcdef", &doc)?);
    let edits = [
        Action::Split(Position(0, 5)),
        Action::Rules(0, Rules::read([0, 1, 0, 2, 2]).ok_or("rules")?),
    ];
    let change = ok(session.preview(edits))?;
    ok(session.accept(change))?;
    let mut wide = room(1_828_800)?;
    wide.width = length(200)?;
    let rooms = [room(3_048_000)?, wide];
    let flow = ok(Flow::new(session.current(), &rooms, Direction::LeftToRight))?;
    let ans = ok(flow.compose(&Cells))?;
    ok(flow.check(&ans.rows, None))?;
    assert_eq!(
        ans.rows
            .iter()
            .map(|r| (r.slot.room, r.start))
            .collect::<Vec<_>>(),
        [
            (0, Position(0, 0)),
            (0, Position(0, 1)),
            (1, Position(0, 2)),
            (1, Position(0, 4)),
            (1, Position(1, 0))
        ]
    );
    Ok(())
}
#[derive(Debug)]
struct Many;
impl verity_text_seam::Clearance for Many {
    fn clear(
        &self,
        r: verity_text_seam::StripRequest,
    ) -> Result<Option<verity_text_seam::Band>, Failure> {
        if (r.room == 0 && r.bottom.count() <= 39_950_745_600)
            || (r.room == 1 && r.bottom.count() == 1_219_200)
        {
            return Ok(None);
        }
        Ok(Some(verity_text_seam::Band {
            left: Length::ZERO,
            right: r.width,
        }))
    }
}
#[test]
fn advance_respects_the_budget_spent_in_prior_frames() -> Check {
    let mut start = fixture()?;
    start.style.formats.space_before = Length::ZERO;
    start.style.formats.space_after = Length::ZERO;
    let doc = ok(Document::new(start))?;
    let mut session = Session::new(source("abc", &doc)?);
    let edits = [Action::Split(Position(0, 2)), keep(0)];
    let change = ok(session.preview(edits))?;
    ok(session.accept(change))?;
    let rooms = [room(39_951_964_800)?, room(1_828_800)?];
    let flow =
        ok(Flow::new(session.current(), &rooms, Direction::LeftToRight))?.with_clearance(&Many);
    let ans = ok(flow.compose(&One))?;
    assert_eq!(ans.rows.len(), 3);
    ok(flow.check(&ans.rows, None))
}
#[test]
fn impossible_continuation_indent_preserves_the_original_fit() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut session = Session::new(source("abc", &doc)?);
    let edits = [Action::Split(Position(0, 2)), keep(0)];
    let change = ok(session.preview(edits))?;
    ok(session.accept(change))?;
    let mut narrow = room(1_219_207)?;
    narrow.width = length(15)?;
    let rooms = [room(1_219_200)?, narrow];
    let flow = ok(Flow::new(session.current(), &rooms, Direction::LeftToRight))?;
    let ans = ok(flow.compose(&One))?;
    ok(flow.check(&ans.rows, None))
}

#[test]
fn keep_chain_moves_every_line_of_the_linked_heading() -> Check {
    let edits = [
        Action::Split(Position(0, 1)),
        Action::Split(Position(1, 2)),
        Action::Split(Position(2, 1)),
        keep(1),
        keep(2),
    ];
    assert_eq!(layout("abcde", &edits, &[4, 4])?, [0, 1, 1, 1, 1]);
    Ok(())
}

#[test]
fn a_narrow_room_must_cover_more_than_just_the_relocated_bytes() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut session = Session::new(source("abcde", &doc)?);
    let rules = Rules::read([0, 0, 0, 2, 1]).ok_or("limits")?;
    let change = ok(session.preview([Action::Rules(0, rules)]))?;
    ok(session.accept(change))?;
    let mut wide = room(1_219_200)?;
    wide.width = length(200)?;
    let rooms = [wide, room(1_219_200)?, room(1_219_200)?];
    let flow = ok(Flow::new(session.current(), &rooms, Direction::LeftToRight))?;
    let ans = ok(flow.compose(&Cells))?;
    ok(flow.check(&ans.rows, None))?;
    assert_eq!(
        ans.rows
            .iter()
            .map(|r| (r.slot.room, r.start.1))
            .collect::<Vec<_>>(),
        [(0, 0), (0, 2), (1, 4)]
    );
    Ok(())
}

#[test]
fn a_short_kept_heading_cannot_donate_its_only_orphan() -> Check {
    let rule = Rules::read([0, 1, 0, 1, 2]).ok_or("limits")?;
    let edits = [Action::Split(Position(0, 2)), Action::Rules(0, rule)];
    assert_eq!(layout("abc", &edits, &[2, 2])?, [0, 0, 1]);
    Ok(())
}

#[test]
fn an_intact_one_line_heading_can_move_even_with_a_two_line_minimum() -> Check {
    let edits = [
        Action::Split(Position(0, 1)),
        Action::Split(Position(1, 1)),
        Action::Rules(1, Rules::read([0, 1, 0, 2, 2]).ok_or("rules")?),
    ];
    assert_eq!(layout("abc", &edits, &[2, 2])?, [0, 1, 1]);
    Ok(())
}
