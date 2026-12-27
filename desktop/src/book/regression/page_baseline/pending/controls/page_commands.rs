//! R1.05. A page request must not finish a drag or publish earlier text.
use super::*;
use pages::Action::Duplicate;

const COMMANDS: [Action; 4] = [Add, Duplicate, Delete, Move(0, 1, true)];

fn blocked(a: &mut App, cmd: Action) -> R<()> {
    let draft = stage(a)?;
    let b = a.book.as_ref().unwrap();
    let before = b.work.live.clone();
    let prior = history(b)?;
    let order = orders(b);
    let result = without_storage(|| a.execute(Do::Page(cmd)));
    assert_eq!(result.unwrap_err(), "Finish the drag first", "{cmd:?}");
    let b = a.book.as_ref().unwrap();
    assert!(b.work.live == before && !b.recovery_active());
    assert_eq!(history(b)?, prior);
    assert_eq!(orders(b), order);
    assert_eq!(parked(a)?, draft);
    Ok(())
}

#[test]
fn r1_05_private_drag_or_resize_blocks_all_page_commands() -> R<()> {
    let cap = capture()?;
    for control in [Artwork, Frame, Transform, Spacing] {
        for cmd in COMMANDS {
            let mut a = issue(&cap)?;
            begin(&mut a, control)?;
            blocked(&mut a, cmd)?;
            assert!(active(&a, control));
            finish(&mut a, control, false)?;
            assert!(!active(&a, control));
            retry(&mut a, cmd)?;
        }
    }
    Ok(())
}

#[test]
fn r1_05_selection_panel_and_sheet_capture_block_page_commands() -> R<()> {
    let cap = capture()?;
    for route in 0..3 {
        for cmd in COMMANDS {
            check_capture(&cap, route, cmd)?;
        }
    }
    Ok(())
}

fn check_capture(cap: &Capture, route: usize, cmd: Action) -> R<()> {
    let mut a = issue(cap)?;
    let point = match route {
        0 => a.view.screen(159, 552),
        1 => (1100, 15),
        _ => {
            let (_, p) = a.book.as_ref().unwrap().sheet_at(&a.docks, a.view, 1)?;
            (p.0 + 10, p.1 - 24)
        }
    };
    move_pointer(&mut a, point)?;
    hold(&mut a, true)?;
    let held = |a: &App| {
        if route == 0 {
            a.drag
        } else {
            a.docks.dragging()
        }
    };
    assert!(held(&a));
    blocked(&mut a, cmd)?;
    assert!(held(&a));
    hold(&mut a, false)?;
    assert!(!held(&a));
    retry(&mut a, cmd)?;
    Ok(())
}

fn retry(a: &mut App, cmd: Action) -> R<()> {
    a.execute(Do::Page(cmd))?;
    let b = a.book.as_ref().unwrap();
    match cmd {
        Add | Duplicate => assert_eq!(b.work.total(), 9),
        Delete => assert_eq!(b.work.total(), 7),
        Move(..) => assert_eq!(&b.work.paging.order[..2], &[1, 0]),
    }
    assert!(
        b.work.doc.stories[PARKED].paragraphs[0]
            .text
            .starts_with("Lantern")
    );
    Ok(())
}
