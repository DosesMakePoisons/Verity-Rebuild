//! Interpret a launch request before constructing the requested editor.
use crate::{App, Bar, Feedback, ModifiersState, View, book, editor};
use intent::{Launch, Request, RunMode, parse};
use std::ffi::OsString;

mod intent;
#[cfg(test)]
mod requests;

type R<T> = Result<T, String>;

/// Opens what the command line asks for. `None` means a preview or check completed.
pub(crate) fn start<'a>(cap: &'a verity_door::Capture, args: &[OsString]) -> R<Option<App<'a>>> {
    let spec = parse(args).or_else(|msg| fail(!headless(args), msg))?;
    let cycles = spec.cycles;
    match spec.mode {
        RunMode::Trial => sample_app(cap, cycles, None).map(Some),
        RunMode::Smoke => sample_app(cap, cycles, Some(0)).map(Some),
        RunMode::Preview(path) => {
            let mut app = sample_app(cap, cycles, None)?;
            crate::preview::render(&mut app, path, &spec.extras)?;
            Ok(None)
        }
        _ => book_app(cap, spec),
    }
}

fn book_app(cap: &verity_door::Capture, spec: Launch) -> R<Option<App<'_>>> {
    let gui = spec.mode == RunMode::Run;
    let (book, editor) = open(cap, spec.publication()).or_else(|msg| fail(gui, msg))?;
    let smoke = (spec.mode == RunMode::StudioSmoke).then_some(0);
    let mut app = shell(editor, Some(book), smoke);
    match spec.mode {
        RunMode::Check(folder) => app.check_issue(&folder, &spec.extras).map(|()| None),
        _ => Ok(Some(app)),
    }
}

fn open<'a>(
    cap: &'a verity_door::Capture,
    request: Request,
) -> R<(book::Book<'a>, editor::Editor<'a>)> {
    match request {
        Request::New => book::Book::fresh(cap),
        Request::Tideline => book::Book::tideline(cap),
        Request::File(path) => {
            let name = path.display().to_string();
            book::Book::open_file(cap, path).map_err(|e| format!("Cannot open {name}. {e}"))
        }
    }
}

/// The sample editor, used only by trial, smoke and preview runs.
fn sample_app(cap: &verity_door::Capture, cycles: u8, smoke: Option<u8>) -> R<App<'_>> {
    let mut app = shell(editor::sample(cap)?, None, smoke);
    for _ in 0..cycles {
        app.editor.cycle_story()?;
    }
    app.editor.point((48, 175), false)?;
    Ok(app)
}

pub(super) fn shell<'a>(
    editor: editor::Editor<'a>,
    book: Option<book::Book<'a>>,
    smoke: Option<u8>,
) -> App<'a> {
    App {
        book,
        docks: Default::default(),
        editor,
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
        smoke,
    }
}

/// Runs that must report by returning `Err` alone, never through a window.
fn headless(args: &[OsString]) -> bool {
    args.iter().filter_map(|a| a.to_str()).any(|a| {
        a.starts_with("--check=") || matches!(a, "--smoke" | "--studio-smoke" | "--preview")
    })
}

/// Fails with `msg`, first showing it to the user when this is a normal GUI launch.
fn fail<T>(gui: bool, msg: String) -> R<T> {
    match gui.then(|| book::launch_error(&msg)) {
        Some(Err(shown)) => Err(format!("{msg} ({shown})")),
        _ => Err(msg),
    }
}
