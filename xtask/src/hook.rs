//! Guards the tooling runs by itself before an action (agent roster, section 7).
//!
//! A guard does not depend on any agent behaving well. Each one reads what the tool is
//! about to do and either lets it pass or blocks it with a reason. The tool call arrives as
//! JSON; the few fields a guard needs are read here by hand, so the gate program takes no
//! outside code.
//!
//! Used by: `main.rs`, through `.claude/settings.json`.

use std::fs::{OpenOptions, TryLockError};
use std::path::{Component, Path, PathBuf};
use std::str::Chars;

/// The file the gate holds open and locked while it runs. It lives in the build folder of
/// the worktree under test, so a gate in one worktree never locks another.
pub const GATE_LOCK: &str = "target/gate.lock";

/// The build folder of a worktree. The gate writes its logs there while it runs.
///
/// Used by: `locked_worktree`, `gate::GateLock::take`.
pub(crate) const BUILD_FOLDER: &str = "target";

/// Folders that hold the old code and the old notes. Only seers, the supervisor and the
/// owner read them (build guide A2), and no agent working in this repository is one. Each
/// name is written in pieces so that this file does not itself name an old folder.
const OLD_PLACES: &[&str] = &[
    concat!("verity", "-design"),
    concat!("verity", "-design-app"),
    concat!("verity", "-builds"),
    concat!("verity", "-typst-only"),
    concat!("verity", "-audit-reports"),
    concat!("pub", "spike"),
];

/// The git commands that make a commit or move a branch. Only the lead runs them, on the
/// owner's word (agent roster, rule A7). The order is the order they are reported in.
const HISTORY_WORDS: &[&str] = &[
    "commit",
    "commit-tree",
    "merge",
    "pull",
    "push",
    "rebase",
    "cherry-pick",
    "revert",
    "am",
    "reset",
    "update-ref",
];

/// Finds the old folder a tool request names, if any, and returns its name.
///
/// The request is the tool's input as the tooling hands it over. Its JSON escapes are
/// undone first, then a name counts in any letter case wherever the character before it is
/// not a letter, digit, `-` or `_`: as part of a path with either slash, relative or not,
/// with or without a trailing slash, or as a bare word in a command. The first name in the
/// list that matches is returned.
///
/// Known limit: a name a command assembles at run time is not in the text and is not found.
///
/// Used by: `main.rs`, and the test cases in `tests/cases.rs`.
pub fn names_old_place(request: &str) -> Option<&'static str> {
    let plain = without_escapes(request).to_lowercase();
    OLD_PLACES
        .iter()
        .copied()
        .find(|place| is_named(&plain, place))
}

/// Says whether a tool request was made by a subagent rather than by the lead.
///
/// The tooling gives a subagent's request the text fields `agent_id` and `agent_type`, and
/// gives the lead's request neither. Returns true when the request has either field as a
/// text field, whatever its value, an empty one included.
///
/// Used by: `main.rs`, and the test cases in `tests/cases.rs`.
pub fn is_subagent(request: &str) -> bool {
    text_field(request, "agent_id").is_some() || text_field(request, "agent_type").is_some()
}

/// Finds the git command a shell request would use to make a commit or move a branch
/// (agent roster, rule A7), and returns it.
///
/// It reads the request's `command` text field, undoes its escapes and lowercases it. The
/// command counts only when the word `git` appears in it as a whole word. The first word of
/// this list that also appears as a whole word is returned: `commit`, `commit-tree`,
/// `merge`, `pull`, `push`, `rebase`, `cherry-pick`, `revert`, `am`, `reset`, `update-ref`.
/// A whole word has no letter, digit, `-` or `_` just before it or just after it. Returns
/// `None` when the request has no `command` field, when `git` is not in it, or when none of
/// the words is.
///
/// Known limits: a command that assembles these words at run time, or that runs a script
/// file which commits, is not caught. And a command naming git and one of these words is
/// caught even when it only reads, such as `git log --grep commit`; that is accepted,
/// because no agent but the lead needs such a command.
///
/// Used by: `main.rs`, and the test cases in `tests/cases.rs`.
pub fn history_change(request: &str) -> Option<&'static str> {
    let command = text_field(request, "command")?.to_lowercase();
    if !is_whole_word(&command, "git") {
        return None;
    }
    HISTORY_WORDS
        .iter()
        .copied()
        .find(|word| is_whole_word(&command, word))
}

/// Says whether a gate is running in the worktree at `root`.
///
/// A running gate holds `target/gate.lock` open with an exclusive lock from the operating
/// system (`gate::GateLock`). This opens the file without changing it and tries a shared
/// lock, which that exclusive lock refuses and another probe's shared lock does not: true
/// when the shared lock is refused, false when there is no file or the lock is granted, as
/// it is when a gate was ended before it could remove the file. The shared lock is released
/// at once. The file's contents are never read, because on Windows the lock bars reading.
///
/// When the file exists but cannot be opened, or the lock cannot be tried or released for
/// another reason, this answers true, so the guard blocks. That is the one case that still
/// needs a person to clear the file.
///
/// Used by: `locked_for_shell`, and the test cases in `tests/cases.rs`.
pub fn gate_is_running(root: &Path) -> bool {
    let path = root.join(GATE_LOCK);
    let Ok(file) = OpenOptions::new().write(true).open(&path) else {
        return path.exists();
    };
    match file.try_lock_shared() {
        Ok(()) => file.unlock().is_err(),
        Err(TryLockError::WouldBlock | TryLockError::Error(_)) => true,
    }
}

/// Reads the path of the file an edit or write will change from the tool request.
///
/// It takes the `file_path` field and, if that is relative, puts it under the request's
/// `cwd` field, or under this program's own folder when the request has none. `.` and `..`
/// are then resolved by reading the path, without asking the file system. Returns `None`
/// when the request has no `file_path` text field.
///
/// Used by: `main.rs`, and the test cases in `tests/cases.rs`.
pub fn edited_path(request: &str) -> Option<PathBuf> {
    let file = PathBuf::from(text_field(request, "file_path")?);
    Some(without_dots(&request_folder(request).join(file)))
}

/// Reads the working folder of a shell command from the tool request.
///
/// A request is a shell command when its `tool_name` field is `Bash`, or when it has a
/// `command` text field and no `file_path` text field. The folder is the request's `cwd`
/// field, or this program's own folder when the request has none, with `.` and `..`
/// resolved by reading the path. Returns `None` when the request is not a shell command.
///
/// Used by: `main.rs`, and the test cases in `tests/cases.rs`.
pub fn shell_folder(request: &str) -> Option<PathBuf> {
    let is_bash = text_field(request, "tool_name").is_some_and(|tool| tool == "Bash");
    let is_command =
        text_field(request, "command").is_some() && text_field(request, "file_path").is_none();
    if is_bash || is_command {
        Some(without_dots(&request_folder(request)))
    } else {
        None
    }
}

/// Finds the worktree whose running gate blocks a shell command run from `folder` (build
/// guide B7, ruled 2026-12-03).
///
/// It walks up from `folder` to the nearest folder where `gate_is_running` is true and
/// returns it, or `None` when no gate is running at or above `folder`. Unlike
/// `locked_worktree`, a folder inside the gate's own build folder is still blocked, because
/// a command's text cannot show which files it changes. The gate itself is not blocked: it is started by a
/// shell command, and it takes the lock inside that command after this guard has run.
///
/// Known limit: a command run from a folder outside the worktree that changes the worktree
/// by an absolute path is not caught.
///
/// Used by: `locked_worktree`, `main.rs`, and the test cases in `tests/cases.rs`.
pub fn locked_for_shell(folder: &Path) -> Option<&Path> {
    folder.ancestors().find(|above| gate_is_running(above))
}

/// Finds the worktree whose running gate forbids changing `file` (build guide B7).
///
/// It walks up from `file` to the nearest folder where `gate_is_running` is true. Returns
/// that folder if one is found and `file` is not inside its build folder; returns `None`
/// when no gate is running above `file` or when `file` is inside its build folder. The
/// letter case of the path is compared exactly, so a differently cased build folder is
/// blocked.
///
/// Used by: `main.rs`, and the test cases in `tests/cases.rs`.
pub fn locked_worktree(file: &Path) -> Option<&Path> {
    let worktree = locked_for_shell(file)?;
    if file.starts_with(worktree.join(BUILD_FOLDER)) {
        None
    } else {
        Some(worktree)
    }
}

/// The request's `cwd` field, or this program's own folder when the request has none.
fn request_folder(request: &str) -> PathBuf {
    text_field(request, "cwd")
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default()
}

/// Whether `name` appears in `text` with no letter, digit, `-` or `_` just before it.
fn is_named(text: &str, name: &str) -> bool {
    text.match_indices(name)
        .any(|(at, _)| is_clear_before(text, at))
}

/// Whether `word` appears in `text` with no letter, digit, `-` or `_` just before it or
/// just after it.
fn is_whole_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let after = text
            .get(at..)
            .and_then(|rest| rest.strip_prefix(word))
            .and_then(|rest| rest.chars().next());
        is_clear_before(text, at) && !after.is_some_and(is_part_of_name)
    })
}

/// Whether the character just before byte `at` of `text`, if any, cannot belong to a name.
fn is_clear_before(text: &str, at: usize) -> bool {
    let before = text.get(..at).and_then(|start| start.chars().next_back());
    !before.is_some_and(is_part_of_name)
}

/// Whether `letter` can belong to a folder name, so that a match right after it is only
/// the tail of a longer name.
fn is_part_of_name(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '-' || letter == '_'
}

/// The request with every JSON escape replaced by the character it stands for. A backslash
/// that does not start a valid escape is kept as it is, so it still parts two names.
fn without_escapes(request: &str) -> String {
    let mut plain = String::with_capacity(request.len());
    let mut chars = request.chars();
    while let Some(letter) = chars.next() {
        let mut ahead = chars.clone();
        let escaped = if letter == '\\' {
            unescape(&mut ahead)
        } else {
            None
        };
        match escaped {
            Some(meant) => {
                plain.push(meant);
                chars = ahead;
            }
            None => plain.push(letter),
        }
    }
    plain
}

/// The text of the first `"key": "..."` pair in the request, with its escapes undone.
fn text_field(request: &str, key: &str) -> Option<String> {
    let quoted = format!("\"{key}\"");
    request.match_indices(&quoted).find_map(|(at, _)| {
        let after_key = request.get(at..)?.strip_prefix(quoted.as_str())?;
        let after_colon = after_key.trim_start().strip_prefix(':')?;
        read_string(after_colon.trim_start().strip_prefix('"')?)
    })
}

/// Reads a JSON string up to its closing quote. `body` starts just after the opening quote.
fn read_string(body: &str) -> Option<String> {
    let mut text = String::new();
    let mut chars = body.chars();
    loop {
        match chars.next()? {
            '"' => return Some(text),
            '\\' => text.push(unescape(&mut chars)?),
            letter => text.push(letter),
        }
    }
}

/// Reads one JSON escape whose backslash has just been taken from `chars`. Returns `None`
/// for a letter JSON does not allow after a backslash, or a `\u` escape that is not a
/// whole character.
fn unescape(chars: &mut Chars<'_>) -> Option<char> {
    let letter = match chars.next()? {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        'b' => '\u{8}',
        'f' => '\u{c}',
        'u' => {
            let digits: String = chars.by_ref().take(4).collect();
            return u32::from_str_radix(&digits, 16)
                .ok()
                .and_then(char::from_u32);
        }
        same @ ('"' | '\\' | '/') => same,
        _ => return None,
    };
    Some(letter)
}

/// `path` with `.` dropped and each `..` taking away the part before it.
fn without_dots(path: &Path) -> PathBuf {
    let mut tidy = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                tidy.pop();
            }
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => tidy.push(part),
        }
    }
    tidy
}
