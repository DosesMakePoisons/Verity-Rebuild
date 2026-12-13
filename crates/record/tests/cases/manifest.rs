//! Check the frozen Record inputs against their independently computed SHA-256 values.
//! Used by the Record file cases.
use super::{fingerprint, hex};
use std::{collections::BTreeSet, fs, path::Path};

/// X2, X7, X8. Report every missing, added or changed input and reject duplicate bytes.
#[test]
fn each_frozen_input_matches_the_manifest_once() {
    let manifest = include_str!("../FIXTURES.sha256");
    let expected: BTreeSet<_> = manifest.lines().map(str::to_owned).collect();
    assert_eq!(
        expected.len(),
        manifest.lines().count(),
        "duplicate manifest row"
    );
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut actual = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut duplicates = Vec::new();
    for entry in fs::read_dir(folder).expect("frozen inputs") {
        let entry = entry.expect("fixture entry");
        let name = entry.file_name().into_string().expect("fixture name");
        let bytes = fs::read(entry.path()).expect(&name);
        let digest = fingerprint(&bytes);
        if !seen.insert(digest) {
            duplicates.push(name.clone());
        }
        actual.insert(format!("{}  fixtures/{name}", hex(&digest)));
    }
    let missing: Vec<_> = expected.difference(&actual).collect();
    let added: Vec<_> = actual.difference(&expected).collect();
    assert!(
        missing.is_empty() && added.is_empty() && duplicates.is_empty(),
        "missing or changed {missing:?}, new or changed {added:?}, duplicate bytes {duplicates:?}"
    );
}
