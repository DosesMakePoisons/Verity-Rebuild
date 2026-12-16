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

/// The words that name an item's kind. `const` is a kind and not a qualifier because
/// `pub const NAME` and `pub const fn` are both items; `crate` is the kind in
/// `pub extern crate`.
const ITEM_KINDS: &[&str] = &[
    "fn", "struct", "enum", "union", "trait", "type", "const", "static", "mod", "use", "crate",
];

/// The words that may stand between `pub` and an item's kind, as in `pub async unsafe fn`
/// or `pub unsafe extern "C" fn`. An ABI such as `"C"` is known by its opening quote.
const QUALIFIERS: &[&str] = &["async", "unsafe", "safe", "extern"];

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

/// Lists the public items declared in one file's text, in order, each as its declaration
/// up to the first `(`, `{`, `=` or `;` (for a `pub use`, up to the `;` only, so the paths in
/// its braces are kept), trimmed.
///
/// An item is public when its visibility is exactly `pub`: a line that, once trimmed,
/// starts with `pub` and a space, then any of `async`, `unsafe`, `safe`, `extern` and an
/// ABI such as `"C"`, then one of `fn`, `struct`, `enum`, `union`, `trait`, `type`,
/// `const`, `static`, `mod`, `use` or `crate` (as in `pub extern crate`). So
/// `pub const unsafe fn`, `pub async unsafe fn` and `pub unsafe extern "C" fn` are items,
/// and a public field such as `pub name: String` is not. Items marked `pub(crate)`,
/// `pub(super)` or `pub(in ...)` are left out until it is ruled whether they count.
///
/// It reads line by line, so an item whose declaration does not start on one line, or
/// whose line starts with an attribute, is missed, and a line inside a string that looks
/// like a declaration is listed.
///
/// Used by: `build` (the item map), and the test cases in `tests/cases.rs`.
pub fn public_items(text: &str) -> Vec<String> {
    let mut items = Vec::new();
    for line in text.lines().map(str::trim) {
        let Some(kind) = item_kind(line) else {
            continue;
        };
        let ends: &[char] = if kind == "use" {
            &[';']
        } else {
            &['(', '{', '=', ';']
        };
        let declaration = line.split(ends).next().unwrap_or(line).trim();
        items.push(declaration.to_owned());
    }
    items
}

/// The kind word of the item declared on `line` if its visibility is exactly `pub`.
fn item_kind(line: &str) -> Option<&str> {
    let after_pub = line.strip_prefix("pub")?;
    let is_plain_pub = after_pub.starts_with(char::is_whitespace);
    let kind = after_pub
        .split_whitespace()
        .find(|word| !QUALIFIERS.contains(word) && !word.starts_with('"'))?;
    (is_plain_pub && ITEM_KINDS.contains(&kind)).then_some(kind)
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
