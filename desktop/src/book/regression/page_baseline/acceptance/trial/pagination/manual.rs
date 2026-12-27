//! R1.08, R1.20–21. Keep automatic siblings visible, even under a proven warning.
use super::super::manual::round_trip;
use super::*;
use crate::editing::interruption::{Point::ReplayOrder, failure};
use pages::Action::Duplicate;

fn setup<'a>(cap: &'a verity_door::Capture, cmd: Action) -> R<App<'a>> {
    let mut a = warnings::siblings(cap)?;
    if matches!(cmd, Delete) {
        a.page_action(Move(1, 7, true))?;
        a.visit(9)?;
        a.page_action(Add)?;
        assert!(
            a.book
                .as_ref()
                .unwrap()
                .work
                .paging
                .order
                .ends_with(&[1, 8, 9, 10])
        );
    }
    Ok(a)
}
fn check(b: &Book, cmd: Action) {
    let o = orders(b);
    match cmd {
        Add | Duplicate => {
            assert_eq!(o.manual, [0, 1, 10, 2, 3, 4, 5, 6, 7]);
            assert_eq!(o.display, [0, 1, 8, 9, 10, 2, 3, 4, 5, 6, 7]);
            assert_eq!(
                o.native.iter().position(|&n| n == 10),
                o.native.iter().position(|&n| n == 8).map(|n| n + 1)
            );
            if matches!(cmd, Duplicate) {
                let copy = &b.work.doc.pages[10];
                assert!(
                    copy.auto.is_none()
                        && !copy.fields.values().any(|role| matches!(
                            role,
                            fields::Role::Continue(_) | fields::Role::Contents(_)
                        ))
                );
                let body = b
                    .work
                    .doc
                    .stories
                    .iter()
                    .find(|t| t.frames[0].page == 10 && t.frames[0].rect[1] == 100)
                    .unwrap();
                assert!(body.frames.len() == 1 && body.paragraphs.len() > 1);
            }
        }
        Move(..) => {
            assert_eq!(o.manual, [0, 1, 2, 8, 3, 4, 5, 6, 7]);
            assert_eq!(o.display, [0, 1, 9, 2, 8, 3, 4, 5, 6, 7]);
        }
        Delete => {
            assert_eq!(o.manual, [0, 2, 3, 4, 5, 6, 7, 1]);
            assert_eq!(o.display, [0, 2, 3, 4, 5, 6, 7, 1, 8, 9]);
            assert_eq!(b.work.sequence().removed, [10]);
            assert_eq!(b.visible_page(), 9);
        }
    }
}

fn standing(cmd: Action, warning: Fault) -> R<()> {
    let cap = capture()?;
    let mut a = setup(&cap, cmd)?;
    let reason = warnings::warn(&mut a, warning)?;
    let b = a.book.as_ref().unwrap();
    let old = orders(b);
    let steps = history(b)?;
    for bad in [Lose(8), Lose(9), Swap] {
        let (result, s) = play([None, bad, warning], || a.page_action(cmd));
        assert!(s.hit && result.is_err());
        restored(&a)?;
    }
    let (result, s) = play([None, warning, warning], || a.page_action(cmd));
    result?;
    assert!(s.hit);
    let b = a.book.as_ref().unwrap();
    assert_eq!(history(b)?, [steps[0] + 1, 0]);
    assert_eq!(b.work.check_overflow().unwrap_err(), reason);
    check(b, cmd);
    let before = Before::read(b, &a.editor)?;
    let b = a.book.as_mut().unwrap();
    failure(ReplayOrder, || b.object_history(&mut a.editor, false));
    before.check(b, &a.editor)?;
    let (result, s) = play([warning, None, None], || shortcut(&mut a, "z"));
    result?;
    assert!(s.hit);
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b).display, old.display);
    assert_eq!(b.work.check_overflow().unwrap_err(), reason);
    let (result, s) = play([warning, None, None], || shortcut(&mut a, "y"));
    result?;
    assert!(s.hit);
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.check_overflow().unwrap_err(), reason);
    assert_eq!(orders(b), before.orders);
    Ok(())
}
#[test]
fn manual17_add_zero() -> R<()> {
    standing(Add, Zero(1))
}
#[test]
fn manual17_add_unsettled() -> R<()> {
    standing(Add, Exhaust)
}
#[test]
fn manual17_copy_zero() -> R<()> {
    standing(Duplicate, Zero(1))
}
#[test]
fn manual17_copy_unsettled() -> R<()> {
    standing(Duplicate, Exhaust)
}
#[test]
fn manual17_move_zero() -> R<()> {
    standing(Move(8, 2, true), Zero(1))
}
#[test]
fn manual17_move_unsettled() -> R<()> {
    standing(Move(8, 2, true), Exhaust)
}
#[test]
fn manual17_delete_zero() -> R<()> {
    standing(Delete, Zero(1))
}
#[test]
fn manual17_delete_unsettled() -> R<()> {
    standing(Delete, Exhaust)
}

#[test]
fn manual17_automatic_copy_and_movement() -> R<()> {
    let cap = capture()?;
    for cmd in [Duplicate, Move(8, 2, true), Move(3, 8, true)] {
        let mut a = setup(&cap, cmd)?;
        let b = a.book.as_ref().unwrap();
        let before = Before::read(b, &a.editor)?;
        a.page_action(Move(2, 8, false))?;
        before.check(a.book.as_ref().unwrap(), &a.editor)?;
        a.page_action(cmd)?;
        let b = a.book.as_ref().unwrap();
        if matches!(cmd, Move(3, ..)) {
            assert_eq!(b.work.sequence().pages, [0, 1, 3, 2, 4, 5, 6, 7]);
            assert_eq!(b.work.paging.order, [0, 1, 8, 9, 3, 2, 4, 5, 6, 7]);
        } else {
            check(b, cmd);
        }
        if matches!(cmd, Move(..)) {
            assert_eq!(b.work.live.document, before.doc);
        }
        round_trip(&mut a, &before.orders)?;
    }
    Ok(())
}
