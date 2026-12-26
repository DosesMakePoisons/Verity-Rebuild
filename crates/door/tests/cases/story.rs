//! Public story calls on retained captures.
//! Used by: the Door acceptance suite.
use super::{Check, fixture, id, open};
use verity_document::{Identity, Refusal};
use verity_door::ReadError;
use verity_door::story::{Error, Role, TextError};
fn ok<T, E: std::fmt::Debug>(answer: Result<T, E>) -> Result<T, String> {
    answer.map_err(|e| format!("{e:?}"))
}

#[test]
fn reads_are_pinned_to_both_capture_and_story() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let owner = id(9)?;
    let mut wrong = base;
    wrong.project = [91; 32];
    assert_eq!(
        capture.story(wrong, id(500)?, "").err(),
        Some(Error::Base(ReadError::DifferentRevision))
    );
    assert_eq!(
        capture.story(base, Identity::PROJECT, "").err(),
        Some(Error::Text(TextError::Document(Refusal::WrongKind(
            Identity::PROJECT
        ))))
    );
    let story = ok(capture.story(base, owner, "one"))?;
    let sibling = ok(capture.story(base, owner, "one"))?;
    let stamp = story.stamp();
    assert_eq!(stamp.base(), base);
    assert_eq!(stamp.owner(), owner);
    assert_eq!(sibling.read(&stamp).err(), Some(Error::Stale));
    let view = ok(story.read(&stamp))?;
    assert_eq!(view.paragraphs().len(), 1);
    assert_eq!(ok(view.paragraph(0))?.text(), "one");
    assert_eq!(ok(view.paragraph(0))?.role(), Role::Body);
    assert_eq!(view.headings().count(), 0);
    assert_eq!(
        view.paragraph(1).err(),
        Some(Error::Text(TextError::MissingParagraph))
    );
    assert_eq!(
        view.resolved(1).err(),
        Some(Error::Text(TextError::MissingParagraph))
    );
    assert!(ok(view.resolved(0))?.formats.size.count() > 0);
    let (partial, earlier) = open(&fixture("later"))?;
    assert_eq!(
        partial.story(earlier, owner, "").err(),
        Some(Error::Base(ReadError::IncompleteReplay))
    );
    Ok(())
}

use verity_door::story::{Position as Pos, Span};
fn range(a: usize, b: usize) -> Span {
    Span(Pos(0, a), Pos(0, b))
}
#[test]
fn disjoint_selections_validate_every_scalar_before_reading() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let story = ok(capture.story(base, id(1)?, "abédef"))?;
    let stamp = story.stamp();
    let selection = ok(story.select(&stamp, &[range(7, 5), range(2, 0), range(2, 4)]))?;
    assert_eq!(selection.ranges(), [range(0, 2), range(2, 4), range(5, 7)]);
    assert_eq!(
        ok(story.fragments(&selection))?,
        [vec!["ab"], vec!["é"], vec!["ef"]]
    );
    assert_eq!(story.select(&stamp, &[]).err(), Some(Error::EmptySelection));
    for bad in [range(3, 4), range(0, 3), range(4, 8)] {
        assert_eq!(
            story.select(&stamp, &[range(0, 1), bad]).err(),
            Some(Error::Text(TextError::Boundary))
        );
    }
    for pair in [
        [range(0, 4), range(2, 5)],
        [range(1, 1), range(1, 2)],
        [range(0, 2), range(2, 2)],
        [range(1, 1), range(1, 1)],
    ] {
        assert_eq!(story.select(&stamp, &pair).err(), Some(Error::Overlap));
    }
    let sibling = ok(capture.story(base, id(1)?, "unrelated"))?;
    assert_eq!(sibling.fragments(&selection).err(), Some(Error::Stale));
    assert_eq!(
        story.select(&sibling.stamp(), &[]).err(),
        Some(Error::Stale)
    );
    let carets = ok(story.select(&stamp, &[range(0, 0), range(7, 7)]))?;
    assert_eq!(ok(story.fragments(&carets))?, [vec![""], vec![""]]);
    assert_eq!(ok(story.read(&stamp))?.placements().count(), 0);
    Ok(())
}
use super::files;
use std::num::NonZeroU8;
use verity_door::story::{Action as A, Overrides, Placement};
use verity_numbers::length::Length;

#[test]
fn disjoint_edits_are_atomic_and_old_plans_stay_expired() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let mut s = ok(capture.story(base, id(1)?, "abcdef"))?;
    let old = s.stamp();
    assert!(!ok(s.undo(&old))?);
    assert!(!ok(s.redo(&old))?);
    let targets = ok(s.select(&old, &[range(0, 2), range(5, 4)]))?;
    let first = ok(s.replace(&targets, "XYZ"))?;
    let second = ok(s.replace(&targets, ""))?;
    assert_eq!(ok(first.proposed().paragraph(0))?.text(), "XYZcdXYZf");
    assert_eq!(ok(ok(s.read(&old))?.paragraph(0))?.text(), "abcdef");
    assert_eq!(
        s.preview(&old, [A::Copy(0, 1), A::Move(0, 2)]).err(),
        Some(Error::Text(TextError::MissingParagraph))
    );
    assert!(ok(s.accept(first))?);
    assert_eq!(s.undo(&old), Err(Error::Stale));
    assert_eq!(s.redo(&old), Err(Error::Stale));
    assert_eq!(s.replace(&targets, "").err(), Some(Error::Stale));
    let edited = s.stamp();
    assert!(ok(s.undo(&edited))?);
    assert_eq!(s.read(&edited).err(), Some(Error::Stale));
    assert_eq!(s.accept(second), Err(Error::Stale));
    assert_eq!(s.read(&old).err(), Some(Error::Stale));
    let restored = s.stamp();
    let noop = ok(s.preview(&restored, []))?;
    assert!(!ok(s.accept(noop))?);
    assert!(ok(s.redo(&restored))?);
    assert_eq!(s.read(&restored).err(), Some(Error::Stale));
    assert_eq!(
        ok(ok(s.read(&s.stamp()))?.paragraph(0))?.text(),
        "XYZcdXYZf"
    );
    Ok(())
}

#[test]
fn offscreen_reads_keep_empty_paragraphs_and_attachment_slots() -> Check {
    let (capture, base) = open(&files("copy-retained"))?;
    let mut s = ok(capture.story(base, id(1)?, "abcd"))?;
    let asset = id(6)?;
    let at = Pos(2, 1);
    let plan = ok(s.preview(
        &s.stamp(),
        [
            A::Split(Pos(0, 2)),
            A::Split(Pos(1, 0)),
            A::Image(at, asset),
            A::Note(at, "note"),
            A::Image(at, asset),
        ],
    ))?;
    assert!(ok(s.accept(plan))?);
    let sel = ok(s.select(&s.stamp(), &[Span(at, Pos(0, 1))]))?;
    assert_eq!(ok(s.fragments(&sel))?, [vec!["b", "", "c"]]);
    let v = ok(s.read(&s.stamp()))?;
    assert_eq!(
        v.placements().collect::<Vec<_>>(),
        [
            Placement { at, slot: 1, asset },
            Placement { at, slot: 2, asset }
        ]
    );
    assert_eq!(ok(v.paragraph(2))?.attachments().len(), 3);
    assert!(s.replace(&sel, "").is_err());
    Ok(())
}

#[test]
fn roles_moves_copies_and_formatting_share_one_history_step() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let mut s = ok(capture.story(base, id(1)?, "ab"))?;
    let level = NonZeroU8::MIN;
    let size = ok(Length::new(500_000))?;
    let local = ok(Length::new(510_000))?;
    let group = ok(s.preview(
        &s.stamp(),
        [
            A::Split(Pos(0, 1)),
            A::Role(0, Role::Heading(level)),
            A::Copy(0, 2),
            A::Move(0, 1),
            A::HeadingSize(level, Some(size)),
            A::Format(
                2,
                Overrides {
                    size: Some(local),
                    ..Overrides::default()
                },
            ),
        ],
    ))?;
    let view = group.proposed();
    assert_eq!(
        view.headings()
            .map(|(l, p)| (l, p.text()))
            .collect::<Vec<_>>(),
        [(level, "a"), (level, "a")]
    );
    assert_eq!(ok(view.paragraph(0))?.text(), "b");
    assert!(!ok(view.paragraph(1))?.same_paragraph(ok(view.paragraph(2))?));
    assert_eq!(ok(view.resolved(1))?.formats.size, size);
    assert_eq!(ok(view.resolved(2))?.formats.size, local);
    assert!(ok(s.accept(group))?);
    assert!(ok(s.undo(&s.stamp()))?);
    assert!(!ok(s.undo(&s.stamp()))?);
    assert_eq!(ok(ok(s.read(&s.stamp()))?.paragraph(0))?.text(), "ab");
    Ok(())
}
use verity_door::story::Dependency as D;
#[test]
fn reuse_checks_only_the_requested_answers_even_when_empty() -> Check {
    let (capture, base) = open(&files("copy-retained"))?;
    let mut s = ok(capture.story(base, id(1)?, "start"))?;
    let other = ok(capture.story(base, id(1)?, "start"))?;
    let old = s.stamp();
    let nothing = ok(s.observe(&old, &[]))?;
    assert_eq!(other.reusable(&nothing), Err(Error::Stale));
    let headings = ok(s.observe(&old, &[D::Headings]))?;
    let assets = ok(s.observe(&old, &[D::Placements]))?;
    let count = ok(s.observe(&old, &[D::Count]))?;
    let missing = ok(s.observe(&old, &[D::Paragraph(1)]))?;
    let missing_style = ok(s.observe(&old, &[D::Format(1)]))?;
    let first = ok(s.observe(&old, &[D::Paragraph(0), D::Format(0)]))?;
    for obs in [&missing, &missing_style, &count, &assets, &first, &headings] {
        assert!(ok(s.reusable(obs))?);
    }
    let copy = ok(s.preview(&old, [A::Copy(0, 1)]))?;
    assert!(ok(s.accept(copy))?);
    assert_eq!(s.observe(&old, &[]).err(), Some(Error::Stale));
    for obs in [&missing, &missing_style, &count] {
        assert!(!ok(s.reusable(obs))?);
    }
    for obs in [&assets, &headings, &first, &nothing] {
        assert!(ok(s.reusable(obs))?);
    }
    let level = NonZeroU8::MIN;
    let group = ok(s.preview(
        &s.stamp(),
        [
            A::Role(1, Role::Heading(level)),
            A::Image(Pos(1, 0), id(6)?),
        ],
    ))?;
    assert!(ok(s.accept(group))?);
    assert!(!ok(s.reusable(&assets))?);
    assert!(!ok(s.reusable(&headings))?);
    assert!(ok(s.reusable(&first))?);
    let listed = ok(s.observe(&s.stamp(), &[D::Headings, D::Placements, D::Paragraph(1)]))?;
    let style = ok(s.observe(&s.stamp(), &[D::Paragraph(1), D::Format(1)]))?;
    let change = ok(s.preview(
        &s.stamp(),
        [A::HeadingSize(level, Some(ok(Length::new(512_345))?))],
    ))?;
    assert!(ok(s.accept(change))?);
    assert!(ok(s.reusable(&listed))?);
    assert!(!ok(s.reusable(&style))?);
    let edit = ok(s.preview(&s.stamp(), [A::Replace(Pos(1, 1), Pos(1, 1), "x")]))?;
    assert!(ok(s.accept(edit))?);
    assert!(!ok(s.reusable(&listed))?);
    assert!(ok(s.undo(&s.stamp()))?);
    assert!(ok(s.reusable(&listed))?);
    Ok(())
}

#[test]
fn headless_actions_and_reversed_drag_agree() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let mut keyboard = ok(capture.story(base, id(1)?, "abcdef"))?;
    let mut script = ok(capture.story(base, id(1)?, "abcdef"))?;
    let drag = ok(keyboard.select(&keyboard.stamp(), &[range(5, 3), range(1, 0)]))?;
    let plan = ok(keyboard.replace(&drag, "-"))?;
    let actions = [
        A::Replace(Pos(0, 3), Pos(0, 5), "-"),
        A::Replace(Pos(0, 0), Pos(0, 1), "-"),
    ];
    let batch = ok(script.preview(&script.stamp(), actions))?;
    let foreign = ok(script.preview(&script.stamp(), actions))?;
    assert_eq!(keyboard.accept(foreign), Err(Error::Stale));
    assert!(ok(keyboard.accept(plan))?);
    assert!(ok(script.accept(batch))?);
    for s in [&keyboard, &script] {
        let v = ok(s.read(&s.stamp()))?;
        assert_eq!(ok(v.paragraph(0))?.text(), "-bc-f");
        assert_eq!(s.stamp().base(), base);
    }
    Ok(())
}

#[test]
fn local_edit_preserves_every_unaffected_paragraph() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    for n in [40, 400, 4000] {
        let mut s = ok(capture.story(base, id(1)?, "abc"))?;
        let group = ok(s.preview(&s.stamp(), (1..n).map(|i| A::Copy(0, i))))?;
        assert!(ok(s.accept(group))?);
        let before = ok(s.read(&s.stamp()))?;
        let last = n.checked_sub(1).ok_or("empty")?;
        let plan = ok(s.preview(&s.stamp(), [A::Replace(Pos(last, 1), Pos(last, 2), "x")]))?;
        let after = plan.proposed();
        assert_eq!(after.paragraphs().len(), n);
        assert_eq!(ok(after.paragraph(last))?.text(), "axc");
        assert_eq!(ok(before.paragraph(last))?.text(), "abc");
        let shared = before
            .paragraphs()
            .iter()
            .zip(after.paragraphs())
            .filter(|(a, b)| std::sync::Arc::ptr_eq(a, b))
            .count();
        assert_eq!(shared, last);
        assert!(ok(s.accept(plan))?);
        assert_eq!(ok(ok(s.read(&s.stamp()))?.paragraph(last))?.text(), "axc");
    }
    Ok(())
}
#[path = "story/bulk.rs"]
mod bulk;
#[path = "story/drift.rs"]
mod drift;

#[test]
fn only_the_selected_view_supplies_flow_source_and_resolved_style() -> Check {
    use verity_door::story::measure::{Direction, Room};
    let (capture, base) = open(&fixture("shared"))?;
    let s = ok(capture.story(base, id(1)?, "before"))?;
    let stamp = s.stamp();
    let size = ok(Length::new(820_000))?;
    let plan = ok(s.preview(
        &stamp,
        [
            A::Replace(Pos(0, 0), Pos(0, 6), "after"),
            A::Role(0, Role::Heading(NonZeroU8::MIN)),
            A::HeadingSize(NonZeroU8::MIN, Some(size)),
        ],
    ))?;
    let rooms = [Room {
        width: size,
        height: size,
    }];
    let current = ok(s.read(&stamp))?;
    let old = ok(current.flow(&rooms, Direction::LeftToRight))?;
    let proposed = ok(plan.proposed().flow(&rooms, Direction::LeftToRight))?;
    assert_eq!(ok(old.question(0))?.paragraph().text(), "before");
    assert_eq!(ok(proposed.question(0))?.paragraph().text(), "after");
    assert_eq!(ok(proposed.question(0))?.formats().size, size);
    assert!(std::ptr::eq(
        ok(old.question(0))?.paragraph(),
        ok(current.paragraph(0))?
    ));
    assert!(proposed.question(1).is_err());
    Ok(())
}

#[path = "story/placement.rs"]
mod placement;

#[path = "story/hosts.rs"]
mod hosts;

#[test]
fn pending_story_restores_earlier_redo_but_rejects_a_foreign_or_expired_step() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let mut s = ok(capture.story(base, id(1)?, "abc"))?;
    let mut other = ok(capture.story(base, id(1)?, "abc"))?;
    let change = |text| A::Replace(Pos(0, 0), Pos(0, 1), text);
    for text in ["x", "y"] {
        let plan = ok(s.preview(&s.stamp(), [change(text)]))?;
        assert!(ok(s.accept(plan))?);
    }
    assert!(ok(s.undo(&s.stamp()))?);
    let original = s.stamp();
    let stale = ok(s.preview(&original, [change("w")]))?;
    let edit = ok(s.preview(&original, [change("z")]))?;
    let mut prior = ok(s.accept_pending(edit))?.ok_or("Missing step")?;
    assert_eq!(other.withdraw_pending(&mut prior), Err(Error::Stale));
    ok(s.withdraw_pending(&mut prior))?;
    assert_eq!(s.withdraw_pending(&mut prior), Err(Error::Stale));
    assert_eq!(ok(ok(s.read(&original))?.paragraph(0))?.text(), "xbc");
    assert!(s.accept(stale).is_err());
    assert!(ok(s.redo(&original))?);
    assert_eq!(ok(ok(s.read(&s.stamp()))?.paragraph(0))?.text(), "ybc");
    let edit = ok(s.preview(&s.stamp(), [change("q")]))?;
    let mut prior = ok(s.accept_pending(edit))?.ok_or("Missing second step")?;
    assert!(ok(s.undo(&s.stamp()))?);
    assert_eq!(s.withdraw_pending(&mut prior), Err(Error::Stale));
    Ok(())
}
