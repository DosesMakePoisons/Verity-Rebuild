//! Guards the tooling runs by itself before an action (agent roster, section 7).
//!
//! A guard does not depend on any agent behaving well. Each one reads what the tool is
//! about to do and either lets it pass or blocks it with a reason.
//!
//! Used by: `main.rs`, through `.claude/settings.json`.

use std::path::Path;

/// The file the gate holds while it runs. It lives in the build folder of the worktree
/// under test, so a gate in one worktree never locks another.
pub const GATE_LOCK: &str = "target/gate.lock";

/// Folders that hold the old code and the old notes. Only seers, the supervisor and the
/// owner read them (build guide A2), and no agent working in this repository is one.
const OLD_PLACES: &[&str] = &[
    "projects/verity-design/",
    "projects/verity-design-app/",
    "projects/verity-builds/",
    "projects/verity-typst-only/",
    "projects/verity-audit-reports/",
    "projects/pubspike/",
];

/// Finds the old place a tool request names, if any. The request is the tool's input as
/// the tooling hands it over, so a path may use either kind of slash, doubled or not.
pub fn names_old_place(request: &str) -> Option<&'static str> {
    let backslash = char::from(92_u8);
    let mut plain = request.to_lowercase().replace(backslash, "/");
    while plain.contains("//") {
        plain = plain.replace("//", "/");
    }
    OLD_PLACES
        .iter()
        .copied()
        .find(|place| plain.contains(place))
}

/// Says whether a gate is running in the worktree at `root`.
pub fn gate_is_running(root: &Path) -> bool {
    root.join(GATE_LOCK).exists()
}
