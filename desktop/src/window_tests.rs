use super::*;
use winit::event::{DeviceId, ElementState};
#[test]
fn routed_events() -> Result<(), String> {
    let cap = capture()?;
    let mut a = App {
        book: None,
        docks: Default::default(),
        editor: editor::sample(&cap)?,
        display: None,
        view: View::fit((1120, 640)),
        bar: Bar::default(),
        mods: ModifiersState::empty(),
        pointer: None,
        minimized: false,
        drag: false,
        feedback: Feedback::default(),
        error: None,
        original: None,
        smoke: None,
    };
    let mouse = |x, y| Event::CursorMoved {
        device_id: DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(x, y),
    };
    let button = |state| Event::MouseInput {
        device_id: DeviceId::dummy(),
        state,
        button: MouseButton::Left,
    };
    let click = |a: &mut App<'_>, x, y| -> Result<(), String> {
        a.input(mouse(x, y))?;
        a.input(button(ElementState::Pressed))?;
        a.input(button(ElementState::Released))
    };
    click(&mut a, 270., 125.)?;
    assert_eq!(a.editor.tools.mode, Mode::Gap);
    let original = a.editor.image()?;
    let (x, y) = a.view.screen(230, 194);
    let y = (y + i64::from(HEIGHT)) as f64;
    a.input(mouse(x as f64, y))?;
    a.input(button(ElementState::Pressed))?;
    assert!(a.editor.tools.adjusting());
    a.input(mouse(x as f64, y + 6.))?;
    a.input(button(ElementState::Released))?;
    assert_ne!(original, a.editor.image()?);
    a.editor.history(false)?;
    assert_eq!(original, a.editor.image()?);
    click(&mut a, 42., 125.)?;
    let (ex, ey) = a.view.screen(384, 240);
    let ey = (ey + i64::from(HEIGHT)) as f64;
    click(&mut a, ex as f64, ey)?;
    click(&mut a, ex as f64, ey)?;
    assert_eq!(a.editor.tools.edge, Some((1, (1, 0))));
    a.press(K::Character("g".into()), Some("g"))?;
    assert!(a.editor.tools.modal);
    a.input(mouse(ex as f64 - 24., ey + 20.))?;
    a.input(button(ElementState::Pressed))?;
    a.input(button(ElementState::Released))?;
    assert_eq!(
        a.editor.frame_at(a.view, a.view.screen(370, 220), false),
        None
    );
    a.editor.history(false)?;
    a.press(K::Named(N::Escape), None)?;
    let (gx, gy) = a.view.screen(384, 437);
    let gy = (gy + i64::from(HEIGHT)) as f64;
    a.input(mouse(gx as f64, gy))?;
    a.input(button(ElementState::Pressed))?;
    assert_eq!(a.editor.active_frame(), Some(1));
    a.input(mouse(gx as f64 - 30., gy + 12.))?;
    a.input(button(ElementState::Released))?;
    assert_eq!(a.editor.active_frame(), None);
    assert_eq!(
        a.editor.frame_at(a.view, a.view.screen(370, 180), false),
        None
    );
    a.editor.history(false)?;
    assert_eq!(
        a.editor.frame_at(a.view, a.view.screen(370, 180), false),
        Some(1)
    );
    click(&mut a, 900., 86.)?;
    assert!(a.bar.hide_frames);
    a.press(K::Named(N::F8), None)?;
    assert!(!a.bar.hide_frames);
    a.editor.point((48, 175), false)?;
    let unindented = a.editor.image()?;
    a.press(K::Named(N::Tab), Some("\t"))?;
    assert_ne!(a.editor.image()?, unindented);
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
    a.mods = ModifiersState::SHIFT;
    a.press(K::Named(N::Tab), None)?;
    assert_eq!(a.editor.image()?, unindented);
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
    a.mods = ModifiersState::empty();
    a.editor.click((56, 175), false, 2)?;
    let before = a.editor.image()?;
    click(&mut a, 510., 24.)?;
    assert_eq!(a.editor.state()?.0.flags, 1);
    click(&mut a, 213., 24.)?;
    click(&mut a, 233., 119.)?;
    assert_eq!(a.editor.state()?.0.family, 2);
    click(&mut a, 425., 24.)?;
    a.press(K::Character("2".into()), Some("2"))?;
    a.press(K::Character("3".into()), Some("3"))?;
    a.press(K::Named(N::Enter), None)?;
    assert_eq!(a.editor.state()?.0.size, 23);
    click(&mut a, 702., 23.)?;
    click(&mut a, 702., 155.)?;
    assert_eq!(a.editor.state()?.0.color, 3);
    click(&mut a, 1001., 78.)?;
    click(&mut a, 1001., 150.)?;
    assert_eq!(
        a.editor.state()?.1.composition,
        verity_door::story::Composition::Balanced
    );
    assert!(a.bar.report.contains("Applied to 1 paragraph"));
    a.mods = ModifiersState::CONTROL;
    a.press(K::Character("k".into()), Some("k"))?;
    assert_eq!(
        a.editor.state()?.1.composition,
        verity_door::story::Composition::KnuthPlass
    );
    a.mods = ModifiersState::empty();
    for _ in 0..6 {
        click(&mut a, 119., 22.)?
    }
    assert!(before == a.editor.image()?);
    a.editor.format(Format::First(18))?;
    click(&mut a, 310., 86.)?;
    assert!(a.bar.selected);
    a.press(K::Named(N::Delete), None)?;
    a.press(K::Named(N::Enter), None)?;
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
    a.editor.history(false)?;
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 18);
    click(&mut a, 310., 86.)?;
    assert!(a.bar.selected);
    a.press(K::Named(N::Backspace), None)?;
    click(&mut a, 930., 82.)?;
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
    a.editor.history(false)?;
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 18);

    click(&mut a, 832., 83.)?;
    assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
    a.editor.point((251, 82), false)?;
    let original = a.editor.image()?;
    a.input(mouse(304., 373.))?;
    a.input(button(ElementState::Pressed))?;
    assert!(a.drag);
    a.input(mouse(340., 405.))?;
    a.input(button(ElementState::Released))?;
    assert!(!a.drag);
    let marked = a.editor.image()?;
    assert_ne!(marked, original);
    a.press(K::Character("a".into()), Some("a"))?;
    let typed = a.editor.image()?;
    assert_ne!(typed, marked);
    a.mods = ModifiersState::CONTROL;
    a.press(K::Character("z".into()), Some("z"))?;
    assert_eq!(a.editor.image()?, marked);
    a.press(K::Character("y".into()), Some("y"))?;
    assert_eq!(a.editor.image()?, typed);
    a.input(button(ElementState::Pressed))?;
    a.input(Event::Focused(false))?;
    assert!(!a.drag && a.pointer.is_none() && a.mods.is_empty());
    a.input(Event::Resized(PhysicalSize::new(0, 0)))?;
    assert!(a.minimized);
    a.input(Event::Resized(PhysicalSize::new(1800, 1000)))?;
    assert_eq!(a.view.scale, 100);
    assert!(!a.minimized);
    Ok(())
}
#[test]
fn multiple_click_thresholds() {
    let mut f = Feedback::default();
    let t = Instant::now();
    for (ms, x, n) in [
        (0, 0, 1),
        (230, 2, 2),
        (400, 2, 3),
        (500, 2, 1),
        (600, 10, 1),
        (1100, 10, 1),
    ] {
        assert_eq!(f.count(t + Duration::from_millis(ms), (x, 0)), n);
    }
}

// The sentence has to come and go as the pointer moves, and nothing else asks for the redraw.
#[test]
fn a_margin_mark_is_found_only_while_the_pointer_is_on_it() -> Result<(), String> {
    let cap = capture()?;
    let mut editor = editor::sample(&cap)?;
    editor.place_test_caret(1, 0)?;
    editor.format(Format::Compose(verity_door::story::Composition::KnuthPlass))?;
    editor.edit(Command::Text(&"floccinaucinihilipilification".repeat(2)))?;
    let mut a = launch::shell(editor, None, None);
    // The dot is 24 to 17 pixels left of the frame's edge, level with the first line.
    let (edge, baseline) = a.view.screen(48, 162 + 25);
    let (on, beside) = ((edge - 20, baseline - 4), (edge - 40, baseline - 4));
    let raw = |(x, y): (i64, i64)| (x, y + i64::from(HEIGHT));
    a.pointer_moved(raw(beside), HEIGHT)?;
    assert_eq!(a.hover(beside).mark, None);
    assert!(a.hover_changes(on));
    a.pointer_moved(raw(on), HEIGHT)?;
    assert_eq!(a.hover(on).mark, Some(0));
    assert!(!a.hover_changes((on.0 + 1, on.1)));
    assert!(a.hover_changes(beside));
    a.bar.hide_frames = true;
    assert_eq!(a.hover(on).mark, None);
    Ok(())
}
