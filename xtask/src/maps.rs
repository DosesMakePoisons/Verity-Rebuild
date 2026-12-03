//! The living maps (build guide, section 22): the parts and what uses what, every file and
//! its size, and every public item.
//!
//! The maps are worked out from the repository each time. They are never the authority;
//! the code is (rule M6). The project map joins at build step 4, and the check that
//! used-by lists are true is not built yet.
//!
//! Used by: `gate.rs`.

use crate::parts::{Manifest, PARTS};
use crate::walk;

/// A line break, written as a real one so no escape is needed.
const NEWLINE: &str = "
";

/// The folder the maps are saved in. Its own files are left out of the file map, or the
/// map would have to describe itself.
pub const MAPS_FOLDER: &str = "maps/";

/// How a public item's line starts.
const ITEM_STARTS: &[&str] = &[
    "pub fn ",
    "pub struct ",
    "pub enum ",
    "pub trait ",
    "pub const ",
    "pub type ",
    "pub mod ",
];

/// One file's path and text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// The path from the repository's top folder, with forward slashes.
    pub path: String,
    /// The file's whole text.
    pub text: String,
}

/// The three maps, each as the text of one Markdown file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maps {
    /// The parts table and the crates that exist.
    pub architecture: String,
    /// Every file and how many lines it has.
    pub files: String,
    /// Every public item, by file.
    pub items: String,
}

/// Works out all three maps. The same inputs always give the same text.
pub fn build(manifests: &[Manifest], files: &[SourceFile]) -> Maps {
    Maps {
        architecture: architecture(manifests),
        files: file_map(files),
        items: item_map(files),
    }
}

/// Lists the public items declared in one file's text, in order. It reads line by line, so
/// an item whose declaration is split oddly across lines can be missed.
pub fn public_items(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| ITEM_STARTS.iter().any(|start| line.starts_with(start)))
        .map(|line| {
            line.split(['(', '{', '=', ';'])
                .next()
                .unwrap_or(line)
                .trim()
                .to_owned()
        })
        .collect()
}

fn push_line(out: &mut String, line: &str) {
    out.push_str(line);
    out.push_str(NEWLINE);
}

fn architecture(manifests: &[Manifest]) -> String {
    let mut out = String::new();
    push_line(&mut out, "# Architecture map");
    push_line(&mut out, "");
    push_line(&mut out, "Made by `cargo xtask maps`. Do not edit by hand.");
    push_line(&mut out, "");
    push_line(&mut out, "## The parts table");
    push_line(&mut out, "");
    push_line(&mut out, "| Part | May use |");
    push_line(&mut out, "|---|---|");
    for rule in PARTS {
        push_line(
            &mut out,
            &format!("| {} | {} |", rule.name, joined(rule.may_use)),
        );
    }
    push_line(&mut out, "");
    push_line(&mut out, "## The crates that exist");
    push_line(&mut out, "");
    push_line(&mut out, "| Crate | Uses | Tests also use |");
    push_line(&mut out, "|---|---|---|");
    for manifest in manifests {
        let uses: Vec<&str> = manifest.uses.iter().map(String::as_str).collect();
        let tests: Vec<&str> = manifest.test_uses.iter().map(String::as_str).collect();
        push_line(
            &mut out,
            &format!(
                "| {} | {} | {} |",
                manifest.name,
                joined(&uses),
                joined(&tests)
            ),
        );
    }
    out
}

fn joined(names: &[&str]) -> String {
    if names.is_empty() {
        "nothing".to_owned()
    } else {
        names.join(", ")
    }
}

fn file_map(files: &[SourceFile]) -> String {
    let mut out = String::new();
    push_line(&mut out, "# File map");
    push_line(&mut out, "");
    push_line(&mut out, "Made by `cargo xtask maps`. Do not edit by hand.");
    push_line(&mut out, "");
    push_line(&mut out, "| File | Lines |");
    push_line(&mut out, "|---|---|");
    for file in files
        .iter()
        .filter(|file| !file.path.starts_with(MAPS_FOLDER))
    {
        push_line(
            &mut out,
            &format!("| {} | {} |", file.path, file.text.lines().count()),
        );
    }
    out
}

fn item_map(files: &[SourceFile]) -> String {
    let mut out = String::new();
    push_line(&mut out, "# Public item map");
    push_line(&mut out, "");
    push_line(&mut out, "Made by `cargo xtask maps`. Do not edit by hand.");
    for file in files.iter().filter(|file| walk::is_rust_source(&file.path)) {
        let items = public_items(&file.text);
        if items.is_empty() {
            continue;
        }
        push_line(&mut out, "");
        push_line(&mut out, &format!("## {}", file.path));
        push_line(&mut out, "");
        for item in items {
            push_line(&mut out, &format!("- `{item}`"));
        }
    }
    out
}
