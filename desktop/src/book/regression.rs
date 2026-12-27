//! Integration cases for the actual magazine, including both input routes.
mod cl01;
mod cl02;
mod cl03;
mod cl04;
mod cl05;
mod growth;
mod installation;
mod installation_dialogs;
mod installation_paths;
mod installation_race;
mod journal_retry;
mod launch;
mod new_pages;
mod optional;
use super::*;
pub(super) fn issue(cap: &Capture) -> R<App<'_>> {
    let (mut book, mut editor) = Book::tideline(cap)?;
    let target = book
        .work
        .doc
        .stories
        .iter()
        .position(|s| s.frames.len() == 2)
        .unwrap();
    book.focus(&mut editor, 2, target)?;
    Ok(App {
        book: Some(book),
        docks: Default::default(),
        editor,
        display: None,
        view: View::portrait((1280, 740)),
        bar: Bar::default(),
        mods: ModifiersState::empty(),
        pointer: None,
        minimized: false,
        drag: false,
        feedback: Feedback::default(),
        error: None,
        original: None,
        smoke: None,
    })
}
fn current(a: &mut App) -> R<Text> {
    let b = a.book.as_mut().unwrap();
    let mut t = b.work.doc.stories[b.active].clone();
    a.editor.snapshot(&mut t)?;
    Ok(t)
}
fn bytes(a: &mut App) -> R<Vec<u8>> {
    ok(serde_json::to_vec(&current(a)?))
}
fn key(a: &mut App, k: N) -> R<()> {
    a.press(K::Named(k), None)
}
fn type_in(a: &mut App, s: &str) -> R<()> {
    a.press(K::Character(s.into()), Some(s))
}
fn shortcut(a: &mut App, s: &str) -> R<()> {
    a.mods = ModifiersState::CONTROL;
    let result = type_in(a, s);
    a.mods = ModifiersState::empty();
    result
}
fn visible(a: &App) {
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        b.page,
        b.work.doc.stories[b.active].frames[a.editor.slot_index()].page,
        "off-page caret"
    )
}
fn focus(a: &mut App, page: usize) -> R<()> {
    let b = a.book.as_mut().unwrap();
    b.focus(&mut a.editor, page, b.active)
}
use verity_door::story::Composition;
fn modes() -> [Composition; 3] {
    [
        Composition::Greedy,
        Composition::Balanced,
        Composition::KnuthPlass,
    ]
}
fn compose(a: &mut App, mode: Composition) -> R<()> {
    shortcut(a, "a")?;
    a.tool(Tool::Set(Format::Compose(mode)))?;
    focus(a, 2)?;
    a.editor.place_test_caret(0, 0)
}
fn paragraphs(a: &mut App) -> R<Vec<String>> {
    Ok(current(a)?.paragraphs.into_iter().map(|p| p.text).collect())
}
fn differential_step(a: &mut App, step: usize) -> R<()> {
    match step {
        0 => key(a, N::ArrowLeft)?,
        1 => key(a, N::ArrowRight)?,
        2 => type_in(a, "é")?,
        3 => key(a, N::Backspace)?,
        4 => key(a, N::Tab)?,
        5 | 9 | 12 | 15 | 23 => a.tool(Tool::Undo)?,
        6 => key(a, N::Delete)?,
        7 => shortcut(a, "z")?,
        8 => key(a, N::Enter)?,
        10 => a.tool(Tool::Redo)?,
        11 => key(a, N::Backspace)?,
        13 => focus(a, 2)?,
        14 => type_in(a, "Lantern ")?,
        16 => shortcut(a, "a")?,
        17 => a.tool(Tool::Set(Format::Family(1)))?,
        18 => a.tool(Tool::Set(Format::Flag(1)))?,
        19 => {
            focus(a, 2)?;
            a.editor.place_test_caret(0, 0)?
        }
        20 => type_in(a, "A")?,
        21 => type_in(a, "b")?,
        _ => key(a, N::Delete)?,
    }
    visible(a);
    Ok(())
}

fn studio_press(a: &mut App, x: i64, y: i64) -> R<()> {
    use winit::event::{DeviceId, ElementState};
    a.input(Event::CursorMoved {
        device_id: DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(x as f64, y as f64),
    })?;
    for state in [ElementState::Pressed, ElementState::Released] {
        a.input(Event::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Left,
        })?;
    }
    Ok(())
}
fn workspace_pixels(a: &App) -> R<Vec<u32>> {
    let (w, h) = a.view.size;
    let mut out = vec![0; (w * (h + bar::MAGAZINE_HEIGHT + bar::FOOT)) as usize];
    a.book.as_ref().unwrap().workspace(
        (&a.editor, &a.bar, &a.docks),
        (a.view, &mut out),
        (true, true, None),
    )?;
    Ok(out)
}
fn pick(a: &mut App, x: i64, y: i64, extend: bool) -> R<()> {
    let (l, t) = a.view.screen(x, y);
    if extend {
        a.mods = ModifiersState::SHIFT;
    }
    let result = studio_press(a, l, t + i64::from(bar::MAGAZINE_HEIGHT));
    a.mods = ModifiersState::empty();
    result
}
fn number(a: &mut App, i: i64, value: &str) -> R<()> {
    studio_press(a, 210 + 128 * i, 66)?;
    type_in(a, value)?;
    key(a, N::Enter)
}
fn page_art<'a>(a: &'a App) -> &'a Object {
    &a.book.as_ref().unwrap().work.doc.pages[2].objects[1]
}
fn caption<'a>(a: &'a App) -> &'a Room {
    a.book
        .as_ref()
        .unwrap()
        .work
        .doc
        .stories
        .iter()
        .flat_map(|t| &t.frames)
        .find(|r| r.page == 2 && r.anchor.is_some())
        .unwrap()
}
fn transform_dir() -> R<PathBuf> {
    let folder = std::env::temp_dir().join(format!("verity-selection-{}", uid()));
    ok(fs::create_dir(&folder))?;
    println!("Studio evidence {}", folder.display());
    Ok(folder)
}
fn full_page(a: &App, n: usize) -> R<Vec<u32>> {
    let v = View {
        size: (1280, 1680),
        offset: (0, 0),
        paper_size: (640, 840),
        scale: 200,
    };
    let mut out = vec![0; 1280 * 1680];
    a.book
        .as_ref()
        .unwrap()
        .render_page(&a.editor, (v, &mut out), (n, None))?;
    Ok(out)
}
fn move_pointer(a: &mut App, (x, y): (i64, i64)) -> R<()> {
    a.input(Event::CursorMoved {
        device_id: winit::event::DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(
            x as f64,
            (y + i64::from(bar::MAGAZINE_HEIGHT)) as f64,
        ),
    })
}
fn hold(a: &mut App, down: bool) -> R<()> {
    use winit::event::ElementState;
    a.input(Event::MouseInput {
        device_id: winit::event::DeviceId::dummy(),
        state: if down {
            ElementState::Pressed
        } else {
            ElementState::Released
        },
        button: MouseButton::Left,
    })
}
fn context_at(a: &mut App, x: i64, y: i64) -> R<(i64, i64)> {
    use winit::event::{DeviceId, ElementState};
    let p = a.view.screen(x, y);
    move_pointer(a, p)?;
    for state in [ElementState::Pressed, ElementState::Released] {
        a.input(Event::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Right,
        })?;
    }
    Ok(p)
}
fn start_box(a: &mut App, from: (i64, i64), to: (i64, i64)) -> R<()> {
    move_pointer(a, a.view.screen(from.0, from.1))?;
    hold(a, true)?;
    move_pointer(a, a.view.screen(to.0, to.1))
}
fn menu_click(a: &mut App, name: &str) -> R<()> {
    let section = match name {
        "Reset rotation" | "Move horizontally    G X" => Some("Move and rotate    >"),
        "Indent first line" => Some("Paragraph options    >"),
        _ => None,
    };
    if let Some(header) = section {
        let (x, y) = a.book.as_ref().unwrap().menu_point(header);
        studio_press(a, x, y)?;
    }
    let (x, y) = a.book.as_ref().unwrap().menu_point(name);
    studio_press(a, x, y)
}
fn art_angle(a: &App) -> i32 {
    transform::angle(
        &a.book.as_ref().unwrap().work.doc.pages[2],
        &page_art(a).id,
        false,
    )
}
fn scroll_by(a: &mut App, dy: f64) -> R<()> {
    a.input(Event::MouseWheel {
        device_id: winit::event::DeviceId::dummy(),
        delta: MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition::new(0., dy)),
        phase: winit::event::TouchPhase::Moved,
    })
}
fn dock_drag(a: &mut App, from: (i64, i64), to: (i64, i64)) -> R<()> {
    move_pointer(a, from)?;
    hold(a, true)?;
    move_pointer(a, to)?;
    hold(a, false)
}
fn field_menu(a: &mut App, query: &str) -> R<()> {
    studio_press(a, 602, 882)?;
    assert!(a.bar.palette.is_some());
    type_in(a, query)?;
    key(a, N::Enter)?;
    assert!(a.bar.palette.is_none());
    Ok(())
}
fn continued(b: &Book, n: usize) -> R<Vec<threads::Dest>> {
    let t = b
        .work
        .doc
        .stories
        .iter()
        .find(|t| {
            t.frames[0].page == n && matches!(b.work.role(t), Some(fields::Role::Continue(_)))
        })
        .ok_or("Missing continuation")?;
    Ok(b.partition(t)?.1)
}

fn asset_render(b: &Book, e: &Editor) -> R<Vec<u32>> {
    let mut pixels = vec![0; 640 * 840];
    let v = View {
        size: (640, 840),
        scale: 100,
        offset: (0, 0),
        paper_size: (640, 840),
    };
    paint_page(b, e, (v, &mut pixels), (2, None, true))?;
    Ok(pixels)
}

mod dock_rows;
mod keyboard;
mod object_actions;
mod ownership;

mod docket;
mod equation;
mod lengths;
mod persisted;

mod canvas;
mod components;
mod controls;
mod docking;
mod dragging;
mod fields_and_links;
mod front_matter;
mod inserts;
mod journal;
mod linked_editing;
mod one_row;
pub(super) mod page_baseline;
mod page_edits;
mod pagination;
mod photos;
mod publishing;
mod reflow;
mod round_trip;
mod scrolling;
mod selection;
mod spacing;
mod spreads;
mod transforms;
