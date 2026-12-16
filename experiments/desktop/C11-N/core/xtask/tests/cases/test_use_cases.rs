//! Named cases for what a part's tests may use (build guide H8, H14). Every part's tests may
//! use what the part may use and also the stand-in engine, except Numbers, whose tests may use
//! nothing but Numbers itself (the Numbers brief, section 2). Each case reads a whole manifest,
//! so the dev-dependencies are taken as the gate takes them.

use xtask::manifest::read_manifest;
use xtask::parts::{self, Violation};

use super::{expect, finish, forbidden};

/// A manifest for the crate `name` that takes the shared lints, with `dependencies` and
/// `dev_dependencies` written as the lines of those two tables.
fn manifest(name: &str, dependencies: &str, dev_dependencies: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\n\n[dependencies]\n{dependencies}\n[dev-dependencies]\n{dev_dependencies}\n[lints]\nworkspace = true\n"
    )
}

#[test]
fn test_use_cases() {
    let stand_in = "verity-stand-in = { path = \"../stand-in\" }\n";
    let cases: Vec<(&str, String, Vec<Violation>)> = vec![
        (
            "H8 numbers' tests may not use the stand-in engine",
            manifest("verity-numbers", "", stand_in),
            forbidden("verity-numbers", "verity-stand-in"),
        ),
        (
            "H8 numbers' tests may not use another part",
            manifest(
                "verity-numbers",
                "",
                "verity-document = { path = \"../document\" }\n",
            ),
            forbidden("verity-numbers", "verity-document"),
        ),
        (
            "H8 numbers' tests using nothing pass",
            manifest("verity-numbers", "", ""),
            vec![],
        ),
        (
            "H8 document's tests may still use the stand-in engine",
            manifest(
                "verity-document",
                "verity-numbers = { path = \"../numbers\" }\n",
                stand_in,
            ),
            vec![],
        ),
        (
            "H14 numbers' tests may not use outside code",
            manifest("verity-numbers", "", "example = \"1\"\n"),
            vec![Violation::UnapprovedOutsideCode {
                krate: "verity-numbers".to_owned(),
                uses: "example".to_owned(),
            }],
        ),
    ];
    let mut failures = Vec::new();
    for (case, text, want) in &cases {
        expect(
            &mut failures,
            case,
            &parts::check(&read_manifest(text)),
            want,
        );
    }
    finish(&failures);
}
