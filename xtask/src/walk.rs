//! Finding the text files of the repository, in a fixed order. Another checkout inside the
//! repository, such as a nested repository or a git worktree, is left out whole.
//!
//! Used by: `gate.rs`, `hygiene.rs`, `maps.rs`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::GateError;

/// Folders the gate never looks inside, by name.
const SKIPPED_FOLDERS: &[&str] = &["target", ".git"];

/// The kinds of file the gate reads, by ending.
const TEXT_KINDS: &[&str] = &["rs", "toml", "md", "cases"];

/// Lists every text file under `root`, sorted, so two runs always agree. A folder below
/// `root` that holds an entry named `.git` is another checkout and is not entered. `root`
/// itself is always entered.
///
/// # Errors
///
/// Fails if a folder cannot be listed.
pub fn text_files(root: &Path) -> Result<Vec<PathBuf>, GateError> {
    let mut found = BTreeSet::new();
    let mut waiting = vec![root.to_path_buf()];
    while let Some(folder) = waiting.pop() {
        for path in list(&folder)? {
            sort_entry(path, &mut waiting, &mut found);
        }
    }
    Ok(found.into_iter().collect())
}

/// Shows `path` as text relative to `root`, with forward slashes on every system.
pub fn shown(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let backslash = char::from(92_u8);
    relative.to_string_lossy().replace(backslash, "/")
}

/// Says whether `path` names a Rust source file, whatever the case of its ending.
pub fn is_rust_source(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|kind| kind.eq_ignore_ascii_case("rs"))
}

fn list(folder: &Path) -> Result<Vec<PathBuf>, GateError> {
    let failed = |cause: std::io::Error| GateError::Io {
        path: folder.to_string_lossy().into_owned(),
        cause: cause.to_string(),
    };
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder).map_err(failed)? {
        paths.push(entry.map_err(failed)?.path());
    }
    Ok(paths)
}

fn sort_entry(path: PathBuf, waiting: &mut Vec<PathBuf>, found: &mut BTreeSet<PathBuf>) {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    if path.is_dir() {
        let is_skipped = SKIPPED_FOLDERS.contains(&name) || is_other_checkout(&path);
        if !is_skipped {
            waiting.push(path);
        }
        return;
    }
    let kind = path
        .extension()
        .and_then(|kind| kind.to_str())
        .unwrap_or_default();
    if TEXT_KINDS.iter().any(|ext| kind.eq_ignore_ascii_case(ext)) {
        found.insert(path);
    }
}

/// Says whether `folder` holds an entry named `.git` of any kind: a folder in a nested
/// repository, a file in a git worktree. A link named `.git` counts, wherever it points.
///
/// Used by: `sort_entry`.
fn is_other_checkout(folder: &Path) -> bool {
    fs::symlink_metadata(folder.join(".git")).is_ok()
}
