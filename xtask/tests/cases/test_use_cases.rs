//! Named cases for what a part's tests may use (build guide H8, H14). Every part's tests may
//! use what the part may use and also the stand-in engine, except Numbers, whose tests may use
//! nothing but Numbers itself (the Numbers brief, section 2), and the breaker, whose tests may
//! use nothing but the breaker and Numbers (the breaker's task list, section 3). Each case
//! reads a whole manifest, so the dev-dependencies are taken as the gate takes them.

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
            "H8 the breaker's tests may not use the stand-in engine",
            manifest(
                "verity-breaker",
                "verity-numbers = { path = \"../numbers\" }\n",
                stand_in,
            ),
            forbidden("verity-breaker", "verity-stand-in"),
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

// H8/H14. A Windows dependency must never become a general core dependency.
#[test]
fn desktop_dependencies_are_scoped_to_the_native_host() {
    let reader = |name: &str, deps: &str| parts::check(&read_manifest(&manifest(name, deps, "")));
    let insert = "typst = \"=0.15.1\"";
    assert!(reader("verity-c11", insert).is_empty());
    assert!(matches!(
        reader("verity-studio", insert).as_slice(),
        [Violation::UnapprovedOutsideCode { .. }]
    ));
    assert!(matches!(
        reader("verity-c11", "extra = \"=1.0.0\"").as_slice(),
        [Violation::UnapprovedOutsideCode { .. }]
    ));
    assert!(reader("verity-c11", "verity-breaker = \"=0.0.0\"").is_empty());
    for (consumer, dependency) in [
        ("verity-c11", "verity-placement"),
        ("verity-door", "verity-breaker"),
        ("verity", "verity-c11"),
        ("verity-door", "verity-c11"),
    ] {
        assert_eq!(
            reader(consumer, &format!("{dependency} = \"=0.0.0\"")),
            forbidden(consumer, dependency)
        );
    }
    let host = read_manifest(include_str!("../../../desktop/Cargo.toml"));
    assert_eq!(host.name, "verity-c11");
    assert!(host.inherits_lints);
    assert!(parts::check(&host).is_empty());
}

// H14. The Windows host pins winapi-util for its file identity checks. No core part may use it.
#[test]
fn winapi_util_is_pinned_for_the_native_host_only() {
    let text = include_str!("../../../desktop/Cargo.toml");
    assert!(
        text.lines()
            .any(|line| line.trim() == "winapi-util = \"=0.1.11\"")
    );
    let host = read_manifest(text);
    assert_eq!(host.name, "verity-c11");
    assert!(host.uses.iter().any(|used| used == "winapi-util"));
    let unruled = Violation::UnapprovedOutsideCode {
        krate: "verity-c11".to_owned(),
        uses: "winapi-util".to_owned(),
    };
    assert!(!parts::check(&host).contains(&unruled));
    for (name, dependency) in [
        ("verity-record", "winapi-util"),
        ("verity-door", "winapi-util"),
        ("verity-c11", "winapi"),
    ] {
        let dependencies = format!("{dependency} = \"=0.1.11\"\n");
        let want = vec![Violation::UnapprovedOutsideCode {
            krate: name.to_owned(),
            uses: dependency.to_owned(),
        }];
        assert_eq!(
            parts::check(&read_manifest(&manifest(name, &dependencies, ""))),
            want
        );
    }
}
