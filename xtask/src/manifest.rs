//! Reading the few facts the gate needs out of a crate's `Cargo.toml`.
//!
//! This is not a full reader of the format. It reads tables and keys line by line. Whatever
//! it cannot follow it reports instead of skipping, so a use between parts cannot hide from
//! the parts test (build guide H8).
//!
//! Used by: `gate.rs`.

use crate::parts::{Manifest, Violation};

/// Whether a dependency table's crates are used by the crate itself or only by its tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scope {
    Build,
    Tests,
}

/// The names of the tables that list a crate's dependencies, with the scope of each. Cargo
/// still accepts the old spellings with an underscore, so they are read too.
const DEPENDENCY_TABLES: &[(&str, Scope)] = &[
    ("dependencies", Scope::Build),
    ("build-dependencies", Scope::Build),
    ("build_dependencies", Scope::Build),
    ("dev-dependencies", Scope::Tests),
    ("dev_dependencies", Scope::Tests),
];

/// Where a whole key path, table header and key together, sits as far as the parts test
/// cares.
enum Place<'path> {
    /// Inside a dependency table, with the used crate if the path reaches that far.
    Dependency(Scope, Option<&'path str>),
    /// Names a dependency table at a place this reader does not read.
    Unread,
    /// Anywhere else.
    Elsewhere,
}

/// What one pass over a manifest found.
struct Reading {
    manifest: Manifest,
    /// Each line that was not followed, as written.
    unread: Vec<String>,
}

/// Reads a manifest's name, what it uses, and whether it takes the shared lint list.
///
/// A crate is read as used from each of these tables, where `dependencies` may also be
/// `dev-dependencies` (used by the tests only) or `build-dependencies` (used by the crate):
/// `[dependencies]` with one key per crate, in any key form (`name = "1"`,
/// `name = { .. }`, `name.workspace = true`); `[dependencies.name]`; and each of these under
/// `[target.<platform>.dependencies]`, where the platform is bare (`x86_64-pc-windows-msvc`)
/// or quoted (`'cfg(windows)'`, `"cfg(unix)"`). Dotted keys that reach a dependency table
/// from a higher table are read the same way. A crate listed twice in one scope is kept
/// once. The name is `name` in `[package]`, and the lint list is taken by
/// `workspace = true` in `[lints]`.
///
/// It skips every line it cannot follow; `unread_lines` names them, and the gate calls both.
///
/// Used by: `gate.rs`, and the test cases in `tests/cases.rs`.
pub fn read_manifest(text: &str) -> Manifest {
    read(text).manifest
}

/// The lines of the manifest at `path` that `read_manifest` could not follow, each as a
/// `Violation::UnreadManifest` naming the manifest and the line as written, in file order.
///
/// A line is not followed when it is: a table header that cannot be parsed; an array table
/// (`[[...]]`) that names a dependency table; a header or key that names a dependency
/// table anywhere but at the top or under `target.<platform>`, such as
/// `[workspace.dependencies]`; a whole dependency table given as one value, such as
/// `dependencies = { .. }`; a key that cannot be parsed; or any line holding a multi-line
/// string, which could hide a table header. Lines under an unparsed or unread header are
/// not judged again. An empty list means every line was followed.
///
/// Used by: `gate.rs`.
pub fn unread_lines(path: &str, text: &str) -> Vec<Violation> {
    read(text)
        .unread
        .into_iter()
        .map(|line| Violation::UnreadManifest {
            manifest: path.to_owned(),
            line,
        })
        .collect()
}

fn read(text: &str) -> Reading {
    let mut reading = Reading {
        manifest: Manifest {
            name: String::new(),
            uses: Vec::new(),
            test_uses: Vec::new(),
            inherits_lints: false,
        },
        unread: Vec::new(),
    };
    let mut table = Some(Vec::new());
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.contains("\"\"\"") || line.contains("'''") {
            reading.unread.push(line.to_owned());
        } else if line.starts_with('[') {
            table = read_header(line, &mut reading);
        } else if let Some(path) = &table {
            read_key_line(line, path, &mut reading);
        }
    }
    reading
}

/// Reads one table header and returns its key path, or `None` when the lines below it are
/// not to be read because the header was reported.
fn read_header(line: &str, reading: &mut Reading) -> Option<Vec<String>> {
    let Some((path, is_array)) = header_path(line) else {
        reading.unread.push(line.to_owned());
        return None;
    };
    match place(&path) {
        Place::Dependency(..) | Place::Unread if is_array => {
            reading.unread.push(line.to_owned());
            return None;
        }
        Place::Unread => {
            reading.unread.push(line.to_owned());
            return None;
        }
        Place::Dependency(scope, Some(krate)) => {
            if krate == "rustix" {
                reading.unread.push(line.to_owned());
            }
            reading.note_use(scope, krate);
        }
        Place::Dependency(_, None) | Place::Elsewhere => {}
    }
    Some(path)
}

/// Reads one `key = value` line under the table at `table`. A line with no `=` outside
/// quotes is a value running on from the line above and says nothing new.
fn read_key_line(line: &str, table: &[String], reading: &mut Reading) {
    let Some((key, value)) = split_unquoted(line, '=') else {
        return;
    };
    let Some(key) = key_path(key) else {
        reading.unread.push(line.to_owned());
        return;
    };
    let path = [table, key.as_slice()].concat();
    if let Place::Dependency(_, Some("rustix")) = place(&path)
        && !is_approved_rustix(&path, value)
    {
        reading.unread.push(line.to_owned());
    }
    match place(&path) {
        Place::Dependency(scope, Some(krate)) => reading.note_use(scope, krate),
        Place::Dependency(_, None) | Place::Unread => reading.unread.push(line.to_owned()),
        Place::Elsewhere => reading.note_fact(&path, value),
    }
}

/// H14 grants one pinned Linux dependency, never a workspace-wide or build-time use.
/// The parts table checks the consumer. Accept only the reviewed inline declaration.
fn is_approved_rustix(path: &[String], value: &str) -> bool {
    let declaration = split_unquoted(value, '#').map_or(value, |(before, _)| before);
    path == [
        "target",
        r#"cfg(target_os = "linux")"#,
        "dependencies",
        "rustix",
    ] && declaration.trim() == r#"{ version = "=1.1.6", features = ["fs"] }"#
}

impl Reading {
    fn note_use(&mut self, scope: Scope, krate: &str) {
        let list = match scope {
            Scope::Build => &mut self.manifest.uses,
            Scope::Tests => &mut self.manifest.test_uses,
        };
        if !list.iter().any(|known| known == krate) {
            list.push(krate.to_owned());
        }
    }

    fn note_fact(&mut self, path: &[String], value: &str) {
        let value = split_unquoted(value, '#')
            .map_or(value, |(before, _)| before)
            .trim();
        match path {
            [table, key] if table == "package" && key == "name" => {
                value.trim_matches('"').clone_into(&mut self.manifest.name);
            }
            [table, key] if table == "lints" && key == "workspace" => {
                self.manifest.inherits_lints = value == "true";
            }
            _ => {}
        }
    }
}

/// Where `path` sits. A dependency table is read at the top of the manifest and under
/// `target.<platform>`; one named anywhere else is unread.
fn place(path: &[String]) -> Place<'_> {
    let from_table = match path {
        [target, _, rest @ ..] if target == "target" => rest,
        _ => path,
    };
    if let [table, rest @ ..] = from_table
        && let Some(scope) = scope_of(table)
    {
        return Place::Dependency(scope, rest.first().map(String::as_str));
    }
    if path.iter().any(|key| scope_of(key).is_some()) {
        Place::Unread
    } else {
        Place::Elsewhere
    }
}

fn scope_of(key: &str) -> Option<Scope> {
    DEPENDENCY_TABLES
        .iter()
        .find(|(name, _)| *name == key)
        .map(|&(_, scope)| scope)
}

/// The key path of a header line and whether it is an array table, or `None` if the line
/// is not a well-formed header: no closing bracket, a bad key, or text after the bracket
/// that is not a comment.
fn header_path(line: &str) -> Option<(Vec<String>, bool)> {
    let (inner, is_array) = match line.strip_prefix("[[") {
        Some(inner) => (inner, true),
        None => (line.strip_prefix('[')?, false),
    };
    let (key, after) = split_unquoted(inner, ']')?;
    let after = if is_array {
        after.strip_prefix(']')?
    } else {
        after
    };
    let after = after.trim();
    let is_clean = after.is_empty() || after.starts_with('#');
    if is_clean {
        Some((key_path(key)?, is_array))
    } else {
        None
    }
}

/// Splits a dotted key such as `target.'cfg(unix)'.dependencies` into its keys, unquoted.
/// `None` if any key is empty, badly quoted, or holds a character a bare key may not.
fn key_path(text: &str) -> Option<Vec<String>> {
    let mut path = Vec::new();
    let mut rest = text;
    while let Some((key, after)) = split_unquoted(rest, '.') {
        path.push(one_key(key)?);
        rest = after;
    }
    path.push(one_key(rest)?);
    Some(path)
}

fn one_key(text: &str) -> Option<String> {
    let key = text.trim();
    for quote in ['"', '\''] {
        if let Some(inner) = key
            .strip_prefix(quote)
            .and_then(|key| key.strip_suffix(quote))
        {
            return Some(inner.to_owned());
        }
    }
    let is_bare = !key.is_empty()
        && key.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        });
    is_bare.then(|| key.to_owned())
}

/// Splits `text` around the first `wanted` that is outside quotes, or gives `None` if there
/// is none before an unquoted `#` or the end. A `"` string may hold `\"`; a `'` string holds
/// no escapes.
fn split_unquoted(text: &str, wanted: char) -> Option<(&str, &str)> {
    let mut quote = None;
    let mut escaped = false;
    for (at, character) in text.char_indices() {
        match quote {
            Some('"') if escaped => escaped = false,
            Some('"') if character == '\\' => escaped = true,
            Some(open) if character == open => quote = None,
            None if character == wanted => {
                let (before, rest) = text.split_at_checked(at)?;
                return Some((before, rest.strip_prefix(wanted)?));
            }
            None if character == '#' => return None,
            None if character == '"' || character == '\'' => quote = Some(character),
            Some(_) | None => {}
        }
    }
    None
}
