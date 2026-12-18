//! Command handling with explicit confirmation for outside changes. Parse the whole command before opening a project.
//! Used by: the verity binary and headless callers.
#![forbid(unsafe_code)]

mod exchange;
mod output;
use exchange::Request;

use output::Output;
use std::{
    ffi::{OsStr, OsString},
    fmt, io,
    path::Path,
};
use verity_door::{Capture, FormatUsers, NotAsked, Projection, ReadError};

/// Commands are deliberately closed. Every request has already passed the Door parser.
/// Used by: argument validation and dispatch.
enum Command<'a> {
    Help,
    Version,
    Inspect,
    Exchange(Request<'a>),
    Discover(Option<&'a str>),
    Read(Vec<FormatUsers>, Projection),
}

/// The selected command and its native path, if needed.
/// Used by: one invocation of the tool.
struct Run<'a> {
    command: Command<'a>,
    path: Option<&'a Path>,
}

/// Run against a single captured revision. Arguments exclude the executable name.
/// Returns 0 on success, 1 on refusal, 2 for syntax and 3 for file or output failure.
/// Used by: the program entry point and process tests.
pub fn run(
    args: impl IntoIterator<Item = OsString>,
    out: &mut impl io::Write,
    err: &mut impl io::Write,
) -> u8 {
    let arguments: Vec<_> = args.into_iter().collect();
    let lines = arguments.iter().any(|arg| arg == "--lines");
    let mut output = Output::new(out, err, lines);
    let result = match parse(&arguments) {
        Ok(run) => execute(run, &mut output),
        Err(problem) => output.syntax(&problem),
    };
    match result {
        Ok(code) if output.finish().is_ok() => code,
        _ => 3,
    }
}

/// Opening the file is the only way to obtain a project handle. One batch opens it once.
/// Used by: the command runner.
fn execute(run: Run<'_>, output: &mut Output<'_>) -> Result<u8, fmt::Error> {
    let Some(path) = run.path else {
        return output.about(matches!(run.command, Command::Version));
    };
    if let Command::Exchange(request) = run.command {
        return output.exchange(exchange::run(path, request));
    }
    let capture = match Capture::open(path) {
        Ok(capture) => capture,
        Err(error) => {
            return output.open_failure(
                error.refusal.part,
                error.refusal.name,
                error.refusal.sentence,
            );
        }
    };
    let code = match run.command {
        Command::Inspect => return output.inspect(&capture),
        Command::Discover(detail) => output.discover(&capture, detail),
        Command::Read(requests, projection) => {
            let result = capture
                .revision()
                .ok_or(ReadError::IncompleteReplay)
                .and_then(|base| capture.written_batch(base, &requests, projection));
            match result {
                Ok(batch) => output.answers(&batch),
                Err(reason) => output.refusal(&capture, &reason),
            }
        }
        Command::Help | Command::Version | Command::Exchange(_) => Err(fmt::Error),
    }?;
    output.opening(&capture, code)
}

/// Reject unknown commands and options, including repeated flags.
/// Used by: the command runner before any file access.
fn parse(args: &[OsString]) -> Result<Run<'_>, NotAsked<'_>> {
    let Some((name, tail)) = args.split_first() else {
        return Err(problem("unknown_command", ""));
    };
    let name = text(name)?;
    let mut lines = false;
    let mut count = false;
    let mut values = Vec::new();
    for arg in tail {
        match arg.to_str() {
            Some("--lines") if !lines => lines = true,
            Some("--count") if !count => count = true,
            Some(flag @ ("--lines" | "--count")) => return Err(problem("option_twice", flag)),
            Some(flag) if flag.starts_with("--") => return Err(problem("unknown_option", flag)),
            _ if lines || count => {
                return Err(problem("option_not_allowed", "arguments after options"));
            }
            _ => values.push(arg.as_os_str()),
        }
    }
    if count && !matches!(name, "read" | "batch") {
        return Err(problem("option_not_allowed", "--count"));
    }
    let projection = if count {
        Projection::Count
    } else {
        Projection::Rows
    };
    let command = select(name, &values, projection)?;
    Ok(Run {
        command,
        path: values.first().copied().map(Path::new),
    })
}
fn select<'a>(
    name: &'a str,
    values: &[&'a OsStr],
    projection: Projection,
) -> Result<Command<'a>, NotAsked<'a>> {
    let command = match (name, values) {
        ("help", []) => Command::Help,
        ("version", []) => Command::Version,
        ("view-mm", [_, key]) => Command::Exchange(Request::Length(text(key)?)),
        ("view", [_, key]) => Command::Exchange(Request::View(
            text(key)?
                .parse()
                .map_err(|_| problem("invalid_caption", ""))?,
        )),
        ("preview", [_, file, actor]) => {
            Command::Exchange(Request::Review(Path::new(*file), text(actor)?, None))
        }
        ("accept", [_, file, actor, token]) => Command::Exchange(Request::Review(
            Path::new(*file),
            text(actor)?,
            Some(text(token)?),
        )),
        ("measure", [_, name, value, actor]) => Command::Exchange(Request::Measure(
            verity_door::measure::Change {
                name: text(name)?,
                value: text(value)?,
                actor: text(actor)?,
            },
            None,
        )),
        ("apply-mm", [_, name, value, actor, token]) => Command::Exchange(Request::Measure(
            verity_door::measure::Change {
                name: text(name)?,
                value: text(value)?,
                actor: text(actor)?,
            },
            Some(text(token)?),
        )),
        ("inspect", [_]) => Command::Inspect,
        ("discover", [_]) => Command::Discover(None),
        ("discover", [_, detail]) => {
            let name = text(detail)?;
            if !Capture::PROJECT_READ_NAMES.contains(&name) {
                return Err(problem("unknown_kind", name));
            }
            Command::Discover(Some(name))
        }
        ("read", [_, request]) => {
            Command::Read(vec![FormatUsers::parse(text(request)?)?], projection)
        }
        ("batch", [_, first, rest @ ..]) => {
            let requests = std::iter::once(first)
                .chain(rest)
                .map(|arg| FormatUsers::parse(text(arg)?))
                .collect::<Result<_, _>>()?;
            Command::Read(requests, projection)
        }
        ("read" | "batch", [] | [_]) => return Err(problem("no_request", name)),
        ("help" | "version" | "inspect" | "discover" | "read", _) => {
            return Err(problem("option_not_read", name));
        }
        _ => return Err(problem("unknown_command", name)),
    };
    Ok(command)
}

/// Commands and requests use UTF-8. Paths stay in the platform representation.
/// Used by: the argument reader.
fn text(value: &OsStr) -> Result<&str, NotAsked<'_>> {
    value.to_str().ok_or_else(|| problem("not_text", ""))
}

/// Use the same bounded diagnostic writer as a rejected written request.
/// Used by: CLI syntax diagnostics.
fn problem<'a>(name: &'static str, word: &'a str) -> NotAsked<'a> {
    NotAsked { name, word }
}
