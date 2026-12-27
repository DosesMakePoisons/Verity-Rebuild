//! G2 follow-up. Use real desktop routes for the publisher's shortcuts and clicks.
use super::*;
use crate::editing::interruption::{Point, stop};

#[test]
fn g2_artwork_history_reveals_only_after_success() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.enter_select();
    a.book.as_mut().unwrap().viewing.browse = Some(1);
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 2);
    let b = a.book.as_mut().unwrap();
    let paper = b.work.doc.pages[2].paper;
    b.work.doc.pages[2].paper = paper ^ 0xff;
    b.publish(&a.editor)?;
    assert_eq!(history(b)?, [1, 0]);
    for key in ["z", "y"] {
        a.book.as_mut().unwrap().viewing.browse = Some(1);
        let prior = view(&a);
        stop(Point::AfterFlow, || shortcut(&mut a, key));
        assert_eq!(view(&a), prior);
        shortcut(&mut a, key)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.visible_page(), 2);
        assert_eq!(
            b.work.doc.pages[2].paper,
            if key == "z" { paper } else { paper ^ 0xff }
        );
    }
    Ok(())
}

#[test]
fn g2_assets_without_an_editor_cannot_select_on_another_page() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    for frame in b
        .work
        .doc
        .stories
        .iter_mut()
        .flat_map(|t| &mut t.frames)
        .filter(|f| f.page == 3)
    {
        frame.page = 4;
    }
    let prior = view(&a);
    let old = a.book.as_ref().unwrap().single_art();
    let reason = a.asset_action(assets::Action::Jump(3, 0)).unwrap_err();
    assert!(reason.contains("no text frame"), "{reason}");
    assert_eq!(prior, view(&a));
    assert_eq!(a.book.as_ref().unwrap().single_art(), old);
    Ok(())
}

#[test]
fn g2_pointer_and_search_keep_the_original_editor() -> R<()> {
    let cap = capture()?;
    for route in 0..5 {
        let mut a = issue(&cap)?;
        prepare(&mut a, route)?;
        a.editor.place_test_caret(0, 0)?;
        a.editor.paste("Text before navigation")?;
        let prior = view(&a);
        let stamp = a.editor.draft_stamp();
        let selection = a.editor.locations();
        stop(Point::AfterFlow, || match route {
            0 => key(&mut a, N::Enter),
            _ => a.route_input(Event::MouseInput {
                device_id: winit::event::DeviceId::dummy(),
                button: MouseButton::Left,
                state: if route == 1 {
                    winit::event::ElementState::Released
                } else {
                    winit::event::ElementState::Pressed
                },
            }),
        });
        assert_eq!(view(&a), prior, "Route {route}");
        assert!(a.editor.matches_draft(&stamp));
        assert_eq!(selection, a.editor.locations());
    }
    Ok(())
}

fn prepare(a: &mut App, route: usize) -> R<()> {
    match route {
        0 => a.execute(Do::Palette(workspace::Picker::Commands("Page 2"))),
        1 => {
            let (_, p) = a.book.as_ref().unwrap().sheet_at(&a.docks, a.view, 1)?;
            move_pointer(a, (p.0 + 10, p.1 - 24))?;
            hold(a, true)?;
            assert!(a.docks.sheet.is_some());
            Ok(())
        }
        2 => {
            a.canvas_pan((0, a.view.sheet_height() + 36));
            let b = a.book.as_ref().unwrap();
            let p = b.shift(&a.docks, a.view, 1).screen(160, 552);
            assert_eq!(b.under(&a.docks, a.view, p), 1);
            move_pointer(a, p)
        }
        3 => move_pointer(a, a.view.screen(159, 552)),
        _ => {
            context_at(a, 159, 552)?;
            let (x, y) = a.book.as_ref().unwrap().menu_point("Edit text");
            move_pointer(a, (x, y - i64::from(bar::MAGAZINE_HEIGHT)))
        }
    }
}
