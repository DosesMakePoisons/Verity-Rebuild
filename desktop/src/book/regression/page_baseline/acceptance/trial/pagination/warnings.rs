//! Standing warnings remain visible to proof and are never insert clearance.
use super::*;

pub(super) fn siblings<'a>(cap: &'a verity_door::Capture) -> R<App<'a>> {
    let mut a = issue(cap)?;
    let active = a.book.as_ref().unwrap().active;
    for j in 0..36 {
        a.execute(Do::AddText)?;
        type_in(&mut a, &format!("Section {j}"))?;
        a.assign(fields::Action::Heading(2))?;
    }
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.book.as_mut().unwrap().focus(&mut a.editor, 2, active)?;
    a.visit(8)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
    Ok(a)
}

pub(super) fn warn(a: &mut App, f: Fault) -> R<String> {
    let b = a.book.as_mut().unwrap();
    let ((), s) = play([f, None, None], || b.repaginate());
    assert!(s.hit);
    b.work
        .check_overflow()
        .err()
        .ok_or("No standing warning".into())
}

fn standing(f: Fault) -> R<()> {
    let cap = capture()?;
    let mut a = siblings(&cap)?;
    let warning = warn(&mut a, f)?;
    let prior = history(a.book.as_ref().unwrap())?;
    let (result, s) = play([None, f, f], || a.page_action(Add));
    result?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 8, 9, 10, 2, 3, 4, 5, 6, 7]);
    assert_eq!(b.work.sequence().pages, [0, 1, 10, 2, 3, 4, 5, 6, 7]);
    assert_eq!(b.work.check_overflow().unwrap_err(), warning);
    assert!(a.bar.report.contains(&warning), "{}", a.bar.report);
    let trial = Trial::new()?;
    assert_eq!(
        b.export_pages(&a.editor, &trial.path()).unwrap_err(),
        warning
    );
    assert_eq!(s.pass, 2);
    assert_eq!(history(b)?, [prior[0] + 1, 0]);
    assert_eq!(b.visible_page(), 10);
    Ok(())
}
#[test]
fn paginate13_standing_zero_fit() -> R<()> {
    standing(Zero(1))
}
#[test]
fn paginate13_standing_unsettled() -> R<()> {
    standing(Exhaust)
}

#[test]
fn paginate13_identical_message_cannot_hide_different_problem() -> R<()> {
    let cap = capture()?;
    let mut a = siblings(&cap)?;
    for (old, new) in [
        (Exhaust, Alter),
        (Zero(1), Zero(2)),
        (Exhaust, Zero(1)),
        (Exhaust, Lose(8)),
        (Exhaust, Lose(9)),
        (Exhaust, Swap),
    ] {
        let warning = warn(&mut a, old)?;
        for faults in [[None, new, old], [None, old, new]] {
            let (result, s) = play(faults, || a.page_action(Add));
            assert!(result.is_err() && s.hit, "{faults:?} {result:?}");
            restored(&a)?;
            assert_eq!(
                a.book.as_ref().unwrap().work.check_overflow().unwrap_err(),
                warning
            );
        }
    }
    a.page_action(Add)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 8, 9, 10, 2, 3, 4, 5, 6, 7]);
    b.work.check_overflow()
}
#[test]
fn paginate13_changed_table_must_clear_every_warning() -> R<()> {
    let cap = capture()?;
    let mut a = siblings(&cap)?;
    a.visit(2)?;
    for f in [Exhaust, Zero(1)] {
        let warning = warn(&mut a, f)?;
        for faults in [[None, f, None], [None, None, f], [None, f, f]] {
            let (result, s) = play(faults, || insert(&mut a));
            assert!(result.is_err() && s.hit, "{faults:?} {result:?}");
            restored(&a)?;
            assert_eq!(
                a.book.as_ref().unwrap().work.check_overflow().unwrap_err(),
                warning
            );
        }
    }
    insert(&mut a)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), 12);
    b.work.check_overflow()
}

#[test]
fn paginate13_linked_cancel_preserves_siblings_and_warning() -> R<()> {
    let cap = capture()?;
    let mut a = siblings(&cap)?;
    a.visit(2)?;
    let b = a.book.as_mut().unwrap();
    let active = b
        .work
        .doc
        .stories
        .iter()
        .position(|t| t.frames.len() == 2)
        .ok_or("No linked frame")?;
    b.focus(&mut a.editor, 2, active)?;
    a.set_mode(Mode::Text);
    crate::book::regression::growth::automatic(a.book.as_mut().unwrap())?;
    let warning = warn(&mut a, Exhaust)?;
    let b = a.book.as_ref().unwrap();
    let old = orders(b);
    let prior = history(b)?;
    let live = b.work.live.clone();
    let rev = a.editor.revision;
    let prior_text = bytes(&mut a)?;
    a.view = View {
        size: (1280, 880),
        offset: (320, 20),
        scale: 100,
        paper_size: (640, 840),
    };
    move_pointer(&mut a, (914, 668))?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (860, 668))?;
    assert!(a.editor.active_frame().is_some(), "No frame drag");
    assert!(a.editor.flow.is_some(), "No linked flow");
    use crate::editor::resize_fault::{Fault::Adopt, arm, hits};
    arm(Some(Adopt));
    let cancelled = a.input(Event::MouseInput {
        device_id: winit::event::DeviceId::dummy(),
        state: winit::event::ElementState::Pressed,
        button: MouseButton::Right,
    });
    assert!(cancelled.is_err() && hits() == 1);
    arm(Option::None);
    a.finish_layout(false)?;
    assert!(a.editor.active_frame().is_none());
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b), old);
    assert_eq!(history(b)?, prior);
    assert!(b.work.live == live && rev == a.editor.revision);
    assert_eq!(b.work.check_overflow().unwrap_err(), warning);
    assert_eq!(bytes(&mut a)?, prior_text);
    Ok(())
}

#[test]
fn paginate13_insert_without_growth_needs_fresh_final_check() -> R<()> {
    let cap = capture()?;
    let mut a = siblings(&cap)?;
    a.visit(2)?;
    let warning = warn(&mut a, Exhaust)?;
    let (result, s) = play([None, Exhaust, None], || {
        a.book
            .as_mut()
            .unwrap()
            .install(&a.editor, insert::Model::new("Table"), uid())
    });
    assert_eq!(result.unwrap_err(), warning);
    assert!(s.hit && s.pass == 1);
    restored(&a)?;
    let b = a.book.as_mut().unwrap();
    b.install(&a.editor, insert::Model::new("Table"), uid())?;
    assert_eq!(b.work.total(), 10);
    b.work.check_overflow()
}

#[test]
fn paginate13_actual_capacity_distinguishes_bad_frame_and_no_room() -> R<()> {
    let cap = capture()?;
    let a = issue(&cap)?;
    let b = a.book.as_ref().unwrap();
    let mut body = overflow::frame(8, [44, 100, 552, 676], " ", 16);
    let lines = vec!["A short entry".to_string()];
    assert_eq!(b.capacity(&body, &lines)?, 1);
    body.frames[0].rect = [44, 100, 52, 30];
    let lines = vec!["A contents entry that needs several lines in a narrow frame".to_string()];
    assert_eq!(b.capacity(&body, &lines)?, 0);
    body.frames[0].rect[2] = -1;
    assert!(b.capacity(&body, &lines).is_err());
    Ok(())
}
