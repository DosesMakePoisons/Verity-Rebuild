//! Cross-paragraph editing, semantic roles and one-step history.
//! Used by: Document draft acceptance.

use super::{apply, at, done, fixture, id, length, start, story};
use Action::{Copy, Format, HeadingSize, Move, Replace, Split};
use std::num::NonZeroU8;
use verity_document::story::{
    Action, Attachment, Draft, Edit, Error, Overrides, Position as Pos, Role, Session,
};
use verity_document::{Change, Refusal};
use verity_numbers::length::Length;

const H: NonZeroU8 = NonZeroU8::MIN;
fn ok<T>(result: Result<T, Error>) -> Result<T, String> {
    result.map_err(|e| format!("{e:?}"))
}
fn commit(
    session: &mut Session<'_>,
    actions: impl IntoIterator<Item = Action<'static>>,
) -> Result<(), String> {
    let review = ok(session.preview(actions))?;
    assert!(ok(session.accept(review))?);
    Ok(())
}
fn words<'a>(draft: &'a Draft<'_>) -> Vec<&'a str> {
    draft.paragraphs().iter().map(|p| p.text()).collect()
}
fn size(draft: &Draft<'_>, index: usize) -> Result<Length, String> {
    Ok(ok(draft.resolved(index))?.formats.size)
}

#[test]
fn scalar_endpoints_reverse_and_empty_ranges() -> Result<(), String> {
    let doc = start()?;
    let base = story(&doc, "aé🙂z")?;
    let mut session = Session::new(base.clone());
    for index in [2, 4, 5, 6, 9, usize::MAX] {
        for action in [
            Replace(Pos(0, 0), Pos(0, index), ""),
            Replace(Pos(0, index), Pos(0, index), "a"),
        ] {
            assert_eq!(session.preview([action]).err(), Some(Error::Boundary));
        }
    }
    for text in ["\t\n", "\u{fffc}", "\u{2029}"] {
        assert_eq!(
            session.preview([Replace(Pos(0, 0), Pos(0, 0), text)]).err(),
            Some(Error::Document(Refusal::CharacterNotAllowed(None)))
        );
    }
    commit(&mut session, [Replace(Pos(0, 7), Pos(0, 1), "界")])?;
    assert_eq!(words(session.current()), ["a界z"]);
    commit(
        &mut session,
        [
            Replace(Pos(0, 1), Pos(0, 1), "é"),
            Replace(Pos(0, 3), Pos(0, 6), ""),
        ],
    )?;
    assert_eq!(words(session.current()), ["aéz"]);
    assert!(at(&base, 0)?.same_paragraph(at(session.current(), 0)?));
    assert!(session.undo());
    assert_eq!(words(session.current()), ["a界z"]);
    assert!(session.undo());
    assert_eq!(words(session.current()), ["aé🙂z"]);
    Ok(())
}

#[test]
fn reverse_drag_through_blank_and_undo_restores_each_identity() -> Result<(), String> {
    let doc = start()?;
    let mut session = Session::new(story(&doc, "abcde")?);
    commit(
        &mut session,
        [Split(Pos(0, 4)), Split(Pos(0, 2)), Split(Pos(1, 0))],
    )?;
    let before = session.current().clone();
    assert_eq!(words(&before), ["ab", "", "cd", "e"]);
    let forward = ok(session.preview([Replace(Pos(0, 1), Pos(2, 1), "é")]))?;
    assert_eq!(words(forward.proposed()), ["aéd", "e"]);
    commit(&mut session, [Replace(Pos(2, 1), Pos(0, 1), "é")])?;
    assert_eq!(words(session.current()), ["aéd", "e"]);
    assert!(at(&before, 0)?.same_paragraph(at(session.current(), 0)?));
    assert!(std::ptr::eq(at(&before, 3)?, at(session.current(), 1)?));
    assert!(session.undo());
    for (i, original) in before.paragraphs().iter().enumerate() {
        assert!(std::ptr::eq(original.as_ref(), at(session.current(), i)?));
    }
    assert!(session.redo());
    assert_eq!(words(session.current()), ["aéd", "e"]);
    Ok(())
}

#[test]
fn headings_inherit_except_local_sizes_and_follow_flow() -> Result<(), String> {
    let doc = start()?;
    let mut session = Session::new(story(&doc, "ABC")?);
    let sub = NonZeroU8::new(2).ok_or("level")?;
    let base = fixture()?.style.formats.size;
    let local = Overrides {
        size: Some(length(999)?),
        ..Overrides::default()
    };
    commit(
        &mut session,
        [
            Split(Pos(0, 2)),
            Split(Pos(0, 1)),
            Action::Role(0, Role::Heading(H)),
            Action::Role(1, Role::Heading(sub)),
            Copy(0, 3),
            Format(3, local),
            HeadingSize(H, Some(length(1000)?)),
        ],
    )?;
    assert_eq!(size(session.current(), 0)?, length(1000)?);
    let enlarged = length(1080)?;
    commit(&mut session, [HeadingSize(H, Some(enlarged)), Move(1, 0)])?;
    let current = session.current();
    let outline: Vec<_> = current
        .headings()
        .map(|(level, p)| (level, p.text()))
        .collect();
    assert_eq!(outline, [(sub, "B"), (H, "A"), (H, "A")]);
    assert_eq!(at(current, 0)?.role(), Role::Heading(sub));
    assert_eq!(at(current, 2)?.role(), Role::Body);
    assert_eq!(
        [
            size(current, 0)?,
            size(current, 1)?,
            size(current, 2)?,
            size(current, 3)?
        ],
        [base, enlarged, base, length(999)?]
    );
    assert_eq!(current.resolved(4).err(), Some(Error::MissingParagraph));
    assert_eq!(
        session.preview([HeadingSize(H, Some(length(0)?))]).err(),
        Some(Error::Document(Refusal::FormatOutOfRange(None)))
    );
    commit(&mut session, [Format(3, Overrides::default())])?;
    assert_eq!(size(session.current(), 3)?, enlarged);
    commit(&mut session, [HeadingSize(H, None)])?;
    assert_eq!(size(session.current(), 1)?, base);
    assert!(session.undo());
    assert_eq!(size(session.current(), 1)?, enlarged);
    Ok(())
}

#[test]
fn atomic_preview_cancel_stale_and_redo_branch() -> Result<(), String> {
    let doc = start()?;
    let initial = story(&doc, "ab")?;
    let mut session = Session::new(initial.clone());
    let foreign = Session::new(initial);
    let change = [Split(Pos(0, 1)), Action::Role(1, Role::Heading(H))];
    let old = ok(session.preview(change))?;
    assert_eq!(words(old.proposed()), ["a", "b"]);
    drop(ok(session.preview(change))?);
    assert_eq!(words(session.current()), ["ab"]);
    assert!(!session.undo());
    assert!(!session.redo());
    assert_eq!(
        session.accept(ok(foreign.preview(change))?),
        Err(Error::Stale)
    );
    assert_eq!(
        session.preview([change[0], Move(1, 2)]).err(),
        Some(Error::MissingParagraph)
    );
    assert_eq!(words(session.current()), ["ab"]);
    commit(&mut session, change)?;
    assert_eq!(session.accept(old), Err(Error::Stale));
    let stale = ok(session.preview([Move(1, 0)]))?;
    assert!(session.undo());
    assert!(!session.undo());
    let noop = ok(session.preview([Split(Pos(0, 1)), Replace(Pos(0, 1), Pos(1, 0), "")]))?;
    assert!(!ok(session.accept(noop))?);
    assert!(session.redo());
    assert_eq!(session.accept(stale), Err(Error::Stale));
    assert_eq!(words(session.current()), ["a", "b"]);
    assert!(!session.redo());
    assert!(session.undo());
    commit(&mut session, [Replace(Pos(0, 1), Pos(0, 1), "x")])?;
    assert!(!session.redo());
    assert_eq!(words(session.current()), ["axb"]);
    Ok(())
}

#[test]
fn preserve_or_refuse_attachments_across_selection_edges() -> Result<(), String> {
    let (doc, _) = done(&start()?, Change::AddAsset([15; 32], "original".into()))?;
    let note = Attachment::Note("source".into());
    let image = Attachment::Image(id(3)?);
    let first = apply(&story(&doc, "abcde")?, 0, Edit::Attach(1, note.clone()))?;
    let both = apply(&first, 0, Edit::Attach(1, image.clone()))?;
    let mut session = Session::new(both);
    let same = ok(session.preview([Replace(Pos(0, 0), Pos(0, 5), "abcde")]))?;
    assert!(!ok(session.accept(same))?);
    for (a, b) in [(0, 1), (1, 3), (0, 5)] {
        assert_eq!(
            session.preview([Replace(Pos(0, a), Pos(0, b), "")]).err(),
            Some(Error::AttachedContent)
        );
    }
    commit(&mut session, [Replace(Pos(0, 1), Pos(0, 1), "é")])?;
    assert_eq!(
        at(session.current(), 0)?.attachments(),
        &[(1, note.clone()), (3, image.clone())]
    );
    commit(&mut session, [Replace(Pos(0, 1), Pos(0, 3), "")])?;
    assert_eq!(
        at(session.current(), 0)?.attachments(),
        &[(1, note.clone()), (1, image.clone())]
    );
    let start = apply(&first, 0, Edit::Attach(4, image.clone()))?;
    let mut cross = Session::new(start);
    commit(
        &mut cross,
        [
            Split(Pos(0, 3)),
            Split(Pos(0, 2)),
            Replace(Pos(0, 1), Pos(2, 0), "XYZ"),
        ],
    )?;
    assert_eq!(words(cross.current()), ["aXYZde"]);
    assert_eq!(
        at(cross.current(), 0)?.attachments(),
        &[(1, note), (5, image)]
    );
    Ok(())
}

#[test]
fn do_not_erase_attachments_roles_or_formatting_in_middle() -> Result<(), String> {
    let doc = start()?;
    let pair = apply(&story(&doc, "abc")?, 0, Edit::Split(2))?;
    let three = apply(&pair, 0, Edit::Split(1))?;
    let remove = Replace(Pos(0, 0), Pos(2, 1), "");
    for i in 0..3 {
        let with_note = apply(&three, i, Edit::Attach(1, Attachment::Note("note".into())))?;
        assert_eq!(
            Session::new(with_note).preview([remove]).err(),
            Some(Error::AttachedContent)
        );
    }
    let session = Session::new(three);
    assert_eq!(
        session
            .preview([Action::Role(1, Role::Heading(H)), remove])
            .err(),
        Some(Error::DifferentRoles)
    );
    assert_eq!(
        session
            .preview([
                Format(
                    1,
                    Overrides {
                        first: Some(length(7)?),
                        ..Overrides::default()
                    }
                ),
                remove
            ])
            .err(),
        Some(Error::DifferentFormats)
    );
    let headed = apply(&pair, 0, Edit::Role(Role::Heading(H)))?;
    assert_eq!(
        headed
            .edit(at(&headed, 0)?, Edit::Join(at(&headed, 1)?))
            .err(),
        Some(Error::DifferentRoles)
    );
    let split = apply(&headed, 0, Edit::Split(1))?;
    assert_eq!(at(&split, 1)?.role(), Role::Heading(H));
    let same = apply(&headed, 0, Edit::Role(Role::Heading(H)))?;
    assert!(std::ptr::eq(at(&headed, 0)?, at(&same, 0)?));
    Ok(())
}

#[test]
fn copy_allocates_move_retains_and_invalid_slots_refuse() -> Result<(), String> {
    let doc = start()?;
    let initial = apply(
        &story(&doc, "A")?,
        0,
        Edit::Attach(0, Attachment::Note("1".into())),
    )?;
    let mut session = Session::new(initial.clone());
    for action in [
        Move(1, 0),
        Move(0, 1),
        Copy(1, 0),
        Copy(0, 2),
        Split(Pos(1, 0)),
        Replace(Pos(0, 0), Pos(1, 0), ""),
    ] {
        assert_eq!(
            session.preview([action]).err(),
            Some(Error::MissingParagraph)
        );
    }
    commit(&mut session, [Copy(0, 1)])?;
    let copy = session.current().clone();
    let original = at(&initial, 0)?;
    let duplicate = at(&copy, 1)?;
    assert!(!duplicate.same_paragraph(original));
    assert_eq!(duplicate.attachments(), original.attachments());
    commit(&mut session, [Move(0, 1)])?;
    assert!(std::ptr::eq(at(session.current(), 1)?, original));
    assert!(std::ptr::eq(at(session.current(), 0)?, duplicate));
    commit(&mut session, [Replace(Pos(0, 0), Pos(0, 1), "new")])?;
    assert_eq!(words(session.current()), ["new", "A"]);
    assert!(session.undo());
    assert!(session.undo());
    assert!(session.undo());
    assert_eq!(words(session.current()), ["A"]);
    assert!(session.redo());
    assert!(session.redo());
    assert!(session.redo());
    assert_eq!(words(session.current()), ["new", "A"]);
    Ok(())
}

#[path = "story_sequences.rs"]
mod sequences;

#[test] // R3. A failed import leaves both branches and the held review intact.
fn history_requires_the_same_source_and_docket() -> Result<(), String> {
    let (doc, _) = done(
        &start()?,
        Change::AddDocket(crate::pages::docket("Other"), 1),
    )?;
    let other = doc.clone();
    let mut session = Session::new(story(&doc, "current")?);
    let mut past = Session::new(story(&doc, "past")?);
    let mut future = Session::new(story(&doc, "future")?);
    assert!(session.current().same_styles(past.current()));
    commit(&mut past, [HeadingSize(H, Some(length(1000)?))])?;
    assert!(!session.current().same_styles(past.current()));
    past.reserve_fragments(11);
    future.reserve_fragments(17);
    let expired = ok(session.preview([]))?;
    ok(session.install_history(vec![past], vec![future]))?;
    assert_eq!(session.accept(expired), Err(Error::Stale));
    let held = ok(session.preview([]))?;
    let foreign = story(&other, "current")?;
    let peer = ok(Draft::new(&doc, id(3)?, "current"))?;
    assert!(!session.current().same_styles(&foreign));
    assert!(!session.current().same_styles(&peer));
    let mut wrong = Session::new(peer);
    wrong.reserve_fragments(99);
    assert_eq!(
        session.install_history(vec![Session::new(foreign)], vec![]),
        Err(Error::Stale)
    );
    assert_eq!(
        session.install_history(vec![], vec![wrong]),
        Err(Error::Stale)
    );
    assert_eq!(session.accept(held), Ok(false));
    assert_eq!(session.fragment_floor(), 17);
    assert!(session.undo());
    assert_eq!(words(session.current()), ["past"]);
    assert_eq!(session.fragment_floor(), 17);
    assert!(session.redo());
    assert_eq!(words(session.current()), ["current"]);
    assert!(session.redo());
    assert_eq!(words(session.current()), ["future"]);
    Ok(())
}

#[test]
fn withdrawal_discards_only_provisional_fragment_allocations() -> Result<(), String> {
    let doc = start()?;
    let mut session = Session::new(story(&doc, "ab")?);
    let start = session.fragment_floor();
    let plan = ok(session.preview([Split(Pos(0, 1))]))?;
    let mut pending = ok(session.accept_pending(plan))?.ok_or("Missing split")?;
    assert!(session.fragment_floor() > start);
    ok(session.withdraw_pending(&mut pending))?;
    assert_eq!(session.fragment_floor(), start);
    assert_eq!(words(session.current()), ["ab"]);
    assert!(!session.redo());
    Ok(())
}
