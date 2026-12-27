//! Which part may use which (build guide, section 9; rules H8 and H14).
//!
//! Used by: `gate.rs`, `manifest.rs`, `maps.rs`.

use std::fmt;

const NUMBERS: &str = "verity-numbers";
const DOCUMENT: &str = "verity-document";
const RECORD: &str = "verity-record";
const SHAPES: &str = "verity-shapes";
const TEXT_SEAM: &str = "verity-text-seam";
const BREAKER: &str = "verity-breaker";
const STAND_IN: &str = "verity-stand-in";
const PLACEMENT: &str = "verity-placement";
const DOOR: &str = "verity-door";
const SCRIPT_HOST: &str = "verity-script-host";
const WINDOW: &str = "verity-window";
const DESKTOP: &str = "verity-c11";

/// The program itself, which starts everything and may use every part.
pub const PROGRAM: &str = "verity";

/// The start of every outside item's crate name: importers, exporters and tools.
pub const OUTSIDE_PREFIX: &str = "verity-out-";

/// The start of every crate name that is ours. Anything else is outside code.
const OURS: &str = "verity";

/// What an outside item may use.
const OUTSIDE_MAY_USE: &[&str] = &[NUMBERS, DOCUMENT, SHAPES, DOOR];

/// Outside code allowed by H14. Record uses rustix 1.1.6 only for Linux publication.
/// The native application's own workspace pins its existing Windows and insert stack.
/// None of its entries permit a core crate to use these dependencies.
const APPROVED_OUTSIDE_CODE: &[(&str, &str)] = &[
    (RECORD, "rustix"),
    (DESKTOP, "ab_glyph"),
    (DESKTOP, "base64"),
    (DESKTOP, "image"),
    (DESKTOP, "rust_decimal"),
    (DESKTOP, "rustybuzz"),
    (DESKTOP, "serde"),
    (DESKTOP, "serde_json"),
    (DESKTOP, "softbuffer"),
    (DESKTOP, "time"),
    (DESKTOP, "typst"),
    (DESKTOP, "typst-kit"),
    (DESKTOP, "typst-layout"),
    (DESKTOP, "typst-render"),
    (DESKTOP, "winapi-util"),
    (DESKTOP, "winit"),
    (DESKTOP, "zip"),
];

/// Parts whose tests may use only what the part itself may use: not the stand-in engine and
/// not any other part (H8, H14; the Numbers brief, section 2, ruled 2026-12-10). The breaker
/// is here because the stand-in will come to use it (the breaker's task list, section 3).
const ALONE_IN_TESTS: &[&str] = &[NUMBERS, BREAKER];

/// One row of the parts table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartRule {
    /// The part's crate name.
    pub name: &'static str,
    /// Every part it may use.
    pub may_use: &'static [&'static str],
}

/// The parts table of the build guide's section 9, as data. The gate program is the last
/// row: it is a tool, not a part, and uses nothing.
pub const PARTS: &[PartRule] = &[
    PartRule {
        name: NUMBERS,
        may_use: &[],
    },
    PartRule {
        name: DOCUMENT,
        may_use: &[NUMBERS],
    },
    PartRule {
        name: RECORD,
        may_use: &[NUMBERS, DOCUMENT],
    },
    PartRule {
        name: SHAPES,
        may_use: &[NUMBERS, DOCUMENT],
    },
    PartRule {
        name: TEXT_SEAM,
        may_use: &[NUMBERS, DOCUMENT],
    },
    PartRule {
        name: BREAKER,
        may_use: &[NUMBERS],
    },
    PartRule {
        name: STAND_IN,
        may_use: &[NUMBERS, DOCUMENT, TEXT_SEAM],
    },
    PartRule {
        name: PLACEMENT,
        may_use: &[NUMBERS, DOCUMENT, SHAPES, TEXT_SEAM],
    },
    PartRule {
        name: DOOR,
        may_use: &[NUMBERS, DOCUMENT, RECORD, SHAPES, TEXT_SEAM, PLACEMENT],
    },
    PartRule {
        name: SCRIPT_HOST,
        may_use: &[NUMBERS, DOCUMENT, DOOR],
    },
    PartRule {
        name: "verity-studio",
        may_use: &[NUMBERS, DOCUMENT],
    },
    PartRule {
        name: WINDOW,
        may_use: &[NUMBERS, DOCUMENT, DOOR],
    },
    PartRule {
        name: "xtask",
        may_use: &[],
    },
];

/// What one crate's manifest says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// The crate's name.
    pub name: String,
    /// The crates it uses when built.
    pub uses: Vec<String>,
    /// The crates only its tests use.
    pub test_uses: Vec<String>,
    /// Whether it takes the workspace's shared lint list.
    pub inherits_lints: bool,
}

/// One way a crate breaks the parts table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    /// The crate is not in the parts table.
    UnknownPart {
        /// The crate.
        krate: String,
    },
    /// The crate uses a part the table does not allow it.
    ForbiddenUse {
        /// The crate.
        krate: String,
        /// The part it may not use.
        uses: String,
    },
    /// The crate uses outside code that no ruling has allowed.
    UnapprovedOutsideCode {
        /// The crate.
        krate: String,
        /// The outside crate.
        uses: String,
    },
    /// The crate does not take the shared lint list.
    LintsNotInherited {
        /// The crate.
        krate: String,
    },
    /// A line of a crate's manifest that the manifest reader could not follow, so what the
    /// crate uses cannot be judged.
    UnreadManifest {
        /// The manifest's path from the repository's top folder.
        manifest: String,
        /// The line, as written.
        line: String,
    },
}

impl fmt::Display for Violation {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPart { krate } => write!(out, "{krate}: not in the parts table (H8)"),
            Self::ForbiddenUse { krate, uses } => write!(out, "{krate}: may not use {uses} (H8)"),
            Self::UnapprovedOutsideCode { krate, uses } => {
                write!(out, "{krate}: outside code {uses} has no ruling (H14)")
            }
            Self::LintsNotInherited { krate } => {
                write!(out, "{krate}: does not take the shared lint list")
            }
            Self::UnreadManifest { manifest, line } => {
                write!(
                    out,
                    "{manifest}: cannot read `{line}`, so its uses cannot be judged (H8)"
                )
            }
        }
    }
}

/// Lists every part `krate` may use, or `None` if it is not in the parts table.
pub fn allowed_for(krate: &str) -> Option<Vec<&'static str>> {
    // Like PROGRAM, the native host is a consumer, never a library for other parts.
    if krate == DESKTOP {
        return Some(vec![
            NUMBERS,
            DOCUMENT,
            RECORD,
            DOOR,
            WINDOW,
            BREAKER,
            "verity-studio",
            "verity-out-package",
        ]);
    }
    if krate == PROGRAM {
        return Some(PARTS.iter().map(|rule| rule.name).collect());
    }
    if krate.starts_with(OUTSIDE_PREFIX) {
        return Some(OUTSIDE_MAY_USE.to_vec());
    }
    let rule = PARTS.iter().find(|rule| rule.name == krate)?;
    Some(rule.may_use.to_vec())
}

/// Checks one crate against the parts table. A crate's tests may use what the crate may use,
/// and also the stand-in engine, except a part listed in `ALONE_IN_TESTS`, whose tests may
/// use only what the part itself may use.
pub fn check(manifest: &Manifest) -> Vec<Violation> {
    let krate = manifest.name.as_str();
    let mut found = Vec::new();
    if !manifest.inherits_lints {
        found.push(Violation::LintsNotInherited {
            krate: krate.to_owned(),
        });
    }
    let Some(allowed) = allowed_for(krate) else {
        found.push(Violation::UnknownPart {
            krate: krate.to_owned(),
        });
        return found;
    };
    let mut in_tests = allowed.clone();
    if !ALONE_IN_TESTS.contains(&krate) {
        in_tests.push(STAND_IN);
    }
    found.extend(
        manifest
            .uses
            .iter()
            .filter_map(|used| judge(krate, used, &allowed)),
    );
    found.extend(
        manifest
            .test_uses
            .iter()
            .filter_map(|used| judge(krate, used, &in_tests)),
    );
    found
}

fn judge(krate: &str, used: &str, allowed: &[&str]) -> Option<Violation> {
    let owner = krate.to_owned();
    let named = used.to_owned();
    if !used.starts_with(OURS) {
        let approved = APPROVED_OUTSIDE_CODE.contains(&(krate, used));
        return (!approved).then_some(Violation::UnapprovedOutsideCode {
            krate: owner,
            uses: named,
        });
    }
    let permitted = allowed.contains(&used);
    (!permitted).then_some(Violation::ForbiddenUse {
        krate: owner,
        uses: named,
    })
}
