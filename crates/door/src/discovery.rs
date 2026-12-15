//! Discover the reads offered through a particular handle, without issuing a grant.
//! Used by: native hosts and the command-line tool.

use super::{Capture, Scope};

/// Revision of the discovery vocabulary, independent of the answer-line version.
/// Used by: clients deciding whether they understand a listing.
pub const DISCOVERY_VERSION: u16 = 1;

/// A visible operation. Missing operations convey no authority or implementation detail.
/// Used by: adapters listing or describing one read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Operation {
    /// Stable spelling in this version.
    pub name: &'static str,
    /// Extent allowed by the handle. Subject checks still apply.
    pub scope: Scope,
    /// The operation can run at this capture, subject to valid arguments.
    pub available: bool,
    /// Canonical argument form for callers asking for details.
    pub syntax: &'static str,
}

/// Selection of returned facts. Counting never materializes the page list.
/// Used by: project format queries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    /// Each matching page in author order.
    Rows,
    /// The number of distinct matching pages.
    Count,
}

impl Operation {
    /// Describe only the scope the holder can use.
    /// Used by: project and restricted discovery.
    pub(super) fn users(scope: Scope, available: bool) -> Self {
        Self {
            name: super::written::KIND,
            scope,
            available,
            syntax: match scope {
                Scope::Project => "scope=project formats=[ID ...]",
                Scope::Docket(_) => "scope=DOCKET formats=[ID ...]",
            },
        }
    }
}

const INSPECT: &str = "inspect";

impl Capture {
    /// Accepted detail names for trusted project readers, before opening a file.
    /// Used by: hosts validating syntax. Availability still requires a capture.
    pub const PROJECT_READ_NAMES: [&'static str; 2] = [INSPECT, super::written::KIND];

    /// List the supported operations permitted to a project reader. A prefix can
    /// be inspected, but the project written query requires complete history.
    /// Used by: trusted adapters listing operations and looking up details.
    pub fn operations(&self) -> [Operation; 2] {
        [
            Operation {
                name: INSPECT,
                scope: Scope::Project,
                available: self.revision().is_some(),
                syntax: "",
            },
            Operation::users(
                Scope::Project,
                self.revision().is_some() && self.replay_complete(),
            ),
        ]
    }
}
