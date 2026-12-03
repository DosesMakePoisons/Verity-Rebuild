//! Reading the few facts the gate needs out of a crate's `Cargo.toml`.
//!
//! This is not a full reader of the format. It understands the plain layout this
//! repository's own manifests use, and nothing else needs to pass through it.
//!
//! Used by: `gate.rs`.

use crate::parts::Manifest;

/// The table of the manifest a line belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Table {
    Package,
    Uses,
    TestUses,
    Lints,
    Other,
}

/// Reads a manifest's name, what it uses, and whether it takes the shared lint list.
pub fn read_manifest(text: &str) -> Manifest {
    let mut manifest = Manifest {
        name: String::new(),
        uses: Vec::new(),
        test_uses: Vec::new(),
        inherits_lints: false,
    };
    let mut table = Table::Other;
    for line in text.lines().map(str::trim) {
        if line.starts_with('#') {
            continue;
        }
        if let Some(header) = line.strip_prefix('[') {
            table = read_header(header, &mut manifest);
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            note(&mut manifest, table, key.trim(), value.trim());
        }
    }
    manifest
}

/// Reads a table header such as `dependencies]` or `dependencies.name]`. The second form
/// names a used crate in the header itself.
fn read_header(header: &str, manifest: &mut Manifest) -> Table {
    let header = header.trim_end_matches(']');
    let (table, named) = match header.split_once('.') {
        Some((table, named)) => (table, Some(named)),
        None => (header, None),
    };
    let kind = match table {
        "package" => Table::Package,
        "dependencies" | "build-dependencies" => Table::Uses,
        "dev-dependencies" => Table::TestUses,
        "lints" => Table::Lints,
        _ => Table::Other,
    };
    let Some(named) = named else {
        return kind;
    };
    match kind {
        Table::Uses => manifest.uses.push(named.to_owned()),
        Table::TestUses => manifest.test_uses.push(named.to_owned()),
        Table::Package | Table::Lints | Table::Other => {}
    }
    Table::Other
}

fn note(manifest: &mut Manifest, table: Table, key: &str, value: &str) {
    let crate_name = key.split('.').next().unwrap_or(key).to_owned();
    match table {
        Table::Package if key == "name" => value.trim_matches('"').clone_into(&mut manifest.name),
        Table::Uses => manifest.uses.push(crate_name),
        Table::TestUses => manifest.test_uses.push(crate_name),
        Table::Lints if key == "workspace" => manifest.inherits_lints = value == "true",
        Table::Package | Table::Lints | Table::Other => {}
    }
}
