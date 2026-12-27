//! Exercise captured pointer and window exits through the desktop dispatcher.
use super::*;
fn button(left: bool, press: bool) -> Event {
    Event::MouseInput {
        device_id: DeviceId::dummy(),
        state: if press { Pressed } else { Released },
        button: if left {
            MouseButton::Left
        } else {
            MouseButton::Right
        },
    }
}
fn motion(y: i64) -> Event {
    Event::CursorMoved {
        device_id: DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(
            384.,
            (y + 20 + i64::from(bar::MAGAZINE_HEIGHT)) as f64,
        ),
    }
}
fn begin(a: &mut App) -> R<()> {
    a.input(motion(120))?;
    a.input(button(true, true))?;
    assert_eq!(a.editor.active_frame(), Some(0));
    a.input(motion(88))?;
    assert_eq!(a.editor.binding().1.len(), 3);
    Ok(())
}
#[derive(Debug, Clone, Copy)]
enum Exit {
    Escape,
    Right,
    Focus,
    Leave,
    Size,
    Release,
    Enter,
    Modal,
}
use Exit::*;
fn exit(a: &mut App, how: Exit) -> R<()> {
    match how {
        Escape => a.finish_layout(false),
        Right => a.input(button(false, true)),
        Focus => a.input(Event::Focused(false)),
        Leave => a.input(Event::CursorLeft {
            device_id: DeviceId::dummy(),
        }),
        Size => a.input(Event::Resized(winit::dpi::PhysicalSize::new(1100, 900))),
        Release => a.input(button(true, false)),
        Enter => a.finish_layout(true),
        Modal => {
            a.editor.tools.modal = true;
            a.input(button(true, true))
        }
    }
}
fn case(how: Exit, fault: Option<Fault>) -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    prior(&mut a)?;
    let b = a.book.as_ref().unwrap();
    let history = a.editor.entire_history(&b.work.doc.stories[b.active])?;
    let old = a.editor.binding();
    let basis = (
        b.work.live.document.clone(),
        b.changes.dirty,
        b.changes.history_dirty,
        b.page,
        a.editor.revision,
    );
    begin(&mut a)?;
    if matches!(how, Release | Enter | Modal) {
        a.input(motion(120))?;
    }
    arm(fault);
    let first = exit(&mut a, how);
    println!("{how:?} {fault:?} {first:?}");
    if fault.is_some() {
        assert_eq!(hits(), 1);
        assert!(a.editor.active_frame().is_some());
        if matches!(how, Focus) {
            assert!(!a.feedback.active);
        }
        if matches!(how, Size) {
            assert_eq!(a.view.size.0, 1100);
        }
        a.input(Event::Focused(true))?;
        a.input(button(true, false))?;
        assert_eq!(hits(), 1);
        assert!(key(&mut a, N::Escape).is_err());
        assert_eq!(hits(), 2);
        arm(None);
        key(
            &mut a,
            if matches!(how, Escape) {
                N::Escape
            } else {
                N::F5
            },
        )?;
    } else {
        first?;
    }
    a.frame_key(&K::Named(N::F5))?;
    a.input(button(true, false))?;
    assert!(a.editor.active_frame().is_none() && !a.editor.tools.modal);
    assert_eq!(a.editor.binding(), old);
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        (
            b.work.live.document.clone(),
            b.changes.dirty,
            b.changes.history_dirty,
            b.page,
            a.editor.revision
        ),
        basis
    );
    assert!(history == a.editor.entire_history(&b.work.doc.stories[b.active])?);
    a.editor.check_geometry()
}
#[test]
fn resize21_events() -> R<()> {
    for how in [Escape, Right, Focus, Leave, Size, Release, Enter, Modal] {
        case(how, None)?;
    }
    Ok(())
}
#[test]
fn resize21_failed_exits() -> R<()> {
    for how in [Escape, Right, Focus, Leave, Size, Release, Enter, Modal] {
        for f in [Rebuild, Adopt] {
            case(how, Some(f))?;
        }
    }
    Ok(())
}

mod recovery;

#[test]
fn resize21_block_direct_navigation() -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    begin(&mut a)?;
    arm(Some(Rebuild));
    assert!(a.finish_layout(false).is_err());
    let b = a.book.as_mut().unwrap();
    assert!(b.go(&mut a.editor, 3).is_err());
    assert!(b.focus(&mut a.editor, 0, b.active).is_err());
    arm(None);
    key(&mut a, N::Escape)?;
    Ok(())
}

mod accept;
