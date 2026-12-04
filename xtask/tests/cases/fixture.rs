//! Throwaway folders for the cases that need files on disk.
//!
//! Each folder lives under the system's temporary folder and is named for this process and
//! for the case that made it, so no two cases ever share one (build guide X5). The case
//! removes its folder when it ends, and a folder that cannot be made, written or removed is
//! reported as a failing case rather than ignored. It also writes a fixture's paths the way
//! a tool request carries them, for the guard cases.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;

/// `path` written as the inside of a JSON string, as a tool request carries it: each
/// backslash doubled.
pub(crate) fn json_path(path: &Path) -> String {
    path.display().to_string().replace('\\', "\\\\")
}

/// An edit request as the tooling hands it over, with `file_path` already written as JSON.
pub(crate) fn edit_request(file_path: &str) -> String {
    format!("{{\"tool_name\":\"Edit\",\"tool_input\":{{\"file_path\":\"{file_path}\"}}}}")
}

/// One throwaway folder, standing in for the top folder of a repository.
pub(crate) struct Fixture {
    root: PathBuf,
}

impl Fixture {
    /// Makes an empty folder for the case called `name`.
    pub(crate) fn new(failures: &mut Vec<String>, name: &str) -> Fixture {
        let folder = format!("verity-xtask-{}-{name}", process::id());
        let root = std::env::temp_dir().join(folder);
        if root.exists()
            && let Err(error) = fs::remove_dir_all(&root)
        {
            failures.push(format!("{name}: old fixture not removed: {error}"));
        }
        if let Err(error) = fs::create_dir_all(&root) {
            failures.push(format!("{name}: fixture not made: {error}"));
        }
        Fixture { root }
    }

    /// The top folder.
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    /// The path of `relative`, written with forward slashes, under the top folder.
    pub(crate) fn at(&self, relative: &str) -> PathBuf {
        relative
            .split('/')
            .fold(self.root.clone(), |path, piece| path.join(piece))
    }

    /// Writes `text` to `relative`, making the folders above it.
    pub(crate) fn write(&self, failures: &mut Vec<String>, relative: &str, text: &str) {
        let path = self.at(relative);
        if let Some(parent) = path.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            failures.push(format!("fixture folder for {relative} not made: {error}"));
        }
        if let Err(error) = fs::write(&path, text) {
            failures.push(format!("fixture file {relative} not written: {error}"));
        }
    }

    /// Makes the empty folder `relative`.
    pub(crate) fn folder(&self, failures: &mut Vec<String>, relative: &str) {
        if let Err(error) = fs::create_dir_all(self.at(relative)) {
            failures.push(format!("fixture folder {relative} not made: {error}"));
        }
    }

    /// Makes the smallest tree the gate accepts as a repository's top folder: a workspace
    /// manifest with no members and an empty maps folder.
    pub(crate) fn repository(failures: &mut Vec<String>, name: &str) -> Fixture {
        let fixture = Fixture::new(failures, name);
        fixture.write(
            failures,
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = []\n",
        );
        fixture.folder(failures, "maps");
        fixture
    }

    /// Removes the folder and everything in it.
    pub(crate) fn remove(self, failures: &mut Vec<String>) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            failures.push(format!(
                "fixture {} not removed: {error}",
                self.root.display()
            ));
        }
    }
}
