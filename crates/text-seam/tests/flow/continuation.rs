//! Compare chain growth, release and repeated keeps against fresh layout.
//! Used by: flow integration cases.
use super::*;

#[test]
fn append_resumes_at_unicode_remainder_and_release_preserves_prefix() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let draft = source("abédefg", &doc)?;
    let m = Meter::default();
    let cache = Cache::default();
    let room = room(1_828_800)?;
    let first = m.compare(&cache, &draft, &[room])?;
    assert_eq!(first.remainder, Some(Position(0, 4)));
    let next = m.compare(&cache, &draft, &[room; 2])?;
    assert_eq!(m.lines.get(), 3);
    assert_eq!(next.remainder, Some(Position(0, 7)));
    let last = m.compare(&cache, &draft, &[room; 3])?;
    assert_eq!(m.lines.get(), 1);
    assert_eq!(last.remainder, None);
    let back = m.compare(&cache, &draft, &[room])?;
    assert_eq!(m.lines.get(), 0);
    assert_eq!(back.rows, first.rows);
    let empty = m.compare(&cache, &draft, &[])?;
    assert_eq!(empty.remainder, Some(Position(0, 0)));
    let whole = m.compare(&cache, &draft, &[room; 3])?;
    assert_eq!(whole.rows, last.rows);
    Ok(())
}

#[test]
fn edit_and_resize_reconsider_both_sides_of_a_repaired_chain() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut s = Session::new(source("abcdefghi", &doc)?);
    let splits: Vec<_> = (0..8).map(|i| Action::Split(Position(i, 1))).collect();
    edit(&mut s, &splits)?;
    let keep = ParagraphRules {
        keep_next: true,
        ..ParagraphRules::default()
    };
    edit(&mut s, &[Action::Rules(4, keep), Action::Rules(5, keep)])?;
    let m = Meter::default();
    let cache = Cache::default();
    let mut rooms = [room(1_828_814)?; 4];
    let first = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(first.rows.get(4).ok_or("heading")?.slot.room, 2);
    edit(
        &mut s,
        &[Action::Replace(Position(6, 0), Position(6, 1), "x")],
    )?;
    let after = m.compare(&cache, s.current(), &rooms)?;
    assert!(m.lines.get() < after.rows.len());
    assert!(Arc::ptr_eq(
        &first.rows.first().ok_or("first")?.run,
        &after.rows.first().ok_or("after")?.run
    ));
    for height in [2_500_000, 1_828_814, 1_300_000] {
        rooms.get_mut(1).ok_or("room")?.height = length(height)?;
        m.compare(&cache, s.current(), &rooms)?;
        m.compare(&cache, s.current(), rooms.get(..2).ok_or("two rooms")?)?;
        m.compare(&cache, s.current(), &rooms)?;
    }
    let hard = ParagraphRules {
        before: BreakBefore::Frame,
        ..keep
    };
    edit(&mut s, &[Action::Rules(5, hard)])?;
    m.compare(&cache, s.current(), &rooms)?;
    assert!(s.undo());
    m.compare(&cache, s.current(), &rooms)?;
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
    let shared = Meter {
        shared_page: true,
        ..Meter::default()
    };
    let joined_keep = m.compare_plan(&cache, s.current(), shared.plan(&rooms))?;
    assert!(Arc::ptr_eq(&joined_keep.rows, &balanced.rows));
    assert_eq!(m.lines.get(), 0);
    assert!(s.undo());
    let restored = m.compare(&cache, s.current(), &rooms)?;
    assert_eq!(initial.rows, restored.rows);
    assert_eq!(m.lines.get(), 1);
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
    let moved = m.compare_plan(&cache, s.current(), shared.plan(&rooms))?;
    assert_eq!(moved.remainder, Some(Position(1, 0)));
    Ok(())
}

#[test]
fn editing_the_prefix_while_growing_the_chain_never_reuses_old_text() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let mut session = Session::new(source("abcdef", &doc)?);
    let m = Meter::default();
    let cache = Cache::default();
    let first = room(1_828_800)?;
    let before = m.compare(&cache, session.current(), &[first])?;
    assert_eq!(before.remainder, Some(Position(0, 3)));
    edit(
        &mut session,
        &[Action::Replace(Position(0, 0), Position(0, 1), "é")],
    )?;
    let after = m.compare(&cache, session.current(), &[first, first])?;
    assert_eq!(after.remainder, None);
    assert_eq!(after.rows.get(1).ok_or("second")?.start, Position(0, 2));
    assert_eq!(m.lines.get(), 6);
    Ok(())
}
