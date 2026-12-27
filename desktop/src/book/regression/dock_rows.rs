//! Exercise the painted row and its click through the real dock event path.
use super::*;

#[test]
fn dock_type_rows_reflow_at_bottom_and_scroll_without_editing() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let initial = bytes(&mut a)?;
    a.execute(workspace::Do::Preset(1))?;
    dock_drag(&mut a, (1100, 15), (640, 720))?;
    // At two columns the gap command sits to the right of the heading.
    check_gap(&mut a, (660, 570))?;
    a.view = View::portrait((1090, 432));
    // At one column the command moves below the heading.
    check_gap(&mut a, (445, 292))?;
    move_pointer(&mut a, (520, 315))?;
    scroll_by(&mut a, -30.)?;
    check_gap(&mut a, (445, 262))?;
    scroll_by(&mut a, -10000.)?;
    workspace_pixels(&a)?;
    assert_eq!(bytes(&mut a)?, initial);
    Ok(())
}

fn check_gap(a: &mut App, point: (i64, i64)) -> R<()> {
    let (w, h) = a.view.size;
    let mut pixels = vec![0; (w * h) as usize];
    a.book
        .as_ref()
        .unwrap()
        .draw_docks((&a.editor, &a.docks), (a.view, &mut pixels))?;
    assert_eq!(
        pixels[point.1 as usize * w as usize + point.0 as usize],
        0xe6eef1
    );
    dock_drag(a, point, point)?;
    assert_eq!(a.editor.tools.mode, Mode::Gap);
    a.set_mode(Mode::Text);
    Ok(())
}

fn right_press(a: &mut App) -> R<()> {
    a.input(Event::MouseInput {
        device_id: winit::event::DeviceId::dummy(),
        button: MouseButton::Right,
        state: winit::event::ElementState::Pressed,
    })
}

#[test]
fn dock_does_not_intercept_transform_cancel() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.enter_select();
    pick(&mut a, 230, 300, false)?;
    let start = a.view.screen(230, 300);
    let orig = page_art(&a).rect;
    move_pointer(&mut a, start)?;
    hold(&mut a, true)?;
    move_pointer(&mut a, (1110, 200))?;
    right_press(&mut a)?;
    assert!(a.book.as_ref().unwrap().transform.drag.is_none());
    hold(&mut a, false)?;
    assert_eq!(page_art(&a).rect, orig);
    Ok(())
}

#[test]
fn direct_artwork_drag_right_press_restores_original() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let orig = page_art(&a).rect;
    let start = a.view.screen(230, 300);
    move_pointer(&mut a, start)?;
    hold(&mut a, true)?;
    assert!(a.book.as_ref().unwrap().gesture.is_some());
    move_pointer(&mut a, (start.0 + 16, start.1))?;
    assert_ne!(page_art(&a).rect, orig);
    right_press(&mut a)?;
    assert!(a.book.as_ref().unwrap().gesture.is_none());
    hold(&mut a, false)?;
    assert_eq!(page_art(&a).rect, orig);
    Ok(())
}

#[test]
fn dock_inspector_focus_loss_discards_pending_input() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let initial = bytes(&mut a)?;
    studio_press(&mut a, 1100, 200)?;
    type_in(&mut a, "47")?;
    assert!(a.book.as_ref().unwrap().field_active());
    a.input(Event::Focused(false))?;
    a.input(Event::Focused(true))?;
    assert!(!a.book.as_ref().unwrap().field_active());
    a.finish_transform_field()?;
    assert_eq!(bytes(&mut a)?, initial);
    Ok(())
}

#[test]
fn dock_asset_reuse_only_inside_painted_button() -> R<()> {
    use assets::Action::{Jump, Reuse};
    use workspace::Do::Asset;
    let cap = capture()?;
    let a = issue(&cap)?;
    let b = a.book.as_ref().unwrap();
    let list = b.work.placements();
    let hit = |p| assets::hit(b, p, &list);
    assert!(matches!(hit((195, 374)), Some(Asset(Reuse(..)))));
    assert!(matches!(hit((219, 399)), Some(Asset(Reuse(..)))));
    assert!(matches!(hit((195, 373)), Some(Asset(Jump(..)))));
    assert!(matches!(hit((220, 399)), Some(Asset(Jump(..)))));
    assert!(hit((205, 414)).is_none());
    Ok(())
}
