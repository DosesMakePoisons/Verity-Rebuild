//! Review pagination on detached revisions. Commit only a settled group.
mod allocation;
/// Read-only decisions after frame release.
pub mod contraction;
mod destinations;
pub use destinations::{
    Destination, Destinations, Placements, Reading, confirm_destinations, confirm_reading,
    confirm_sequence,
};
mod flow;
pub use flow::flow;
mod output;
pub mod protection;
mod session;
mod settle;
pub use allocation::{
    Allocation, Demand, Fit, LinkedRun, allocate, allocate_contents, linked_flow,
    measured_fragments,
};
pub use output::{Side, output_plan};
pub use session::{Review, Session};
pub use settle::confirm_projection;
use std::collections::{BTreeMap, BTreeSet};
use verity_document::{Change, Document, Identity, Refusal, ReplayError};

/// Separate limits on feedback and on new pages in a proposed revision.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum measurement passes, including confirmation.
    pub passes: usize,
    /// Maximum page creations including the source edit and its consequences.
    pub pages: usize,
}

/// A reference follows a stable target even when its visible label is unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// Resolved page.
    pub page: Identity,
    /// Number including any implied blanks.
    pub folio: u64,
    /// Resolved text used for measurement.
    pub label: String,
}

/// One owner can have several consecutive fragments on a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fragment {
    /// Story, table or generated block.
    pub owner: Identity,
    /// Current host.
    pub page: Identity,
    /// Exclusive source boundary in the owner's units.
    pub end: usize,
}

/// Deterministic feedback supplied by the measuring features in reading order.
/// Document equality separately covers page order, membership and authored facts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    /// First occurrences supplied by the measuring features on this pass.
    pub placements: Placements,
    /// Resolved references keyed by destination.
    pub references: BTreeMap<Identity, Reference>,
    /// Ordered placements and line or part breaks.
    pub fragments: Vec<Fragment>,
    /// Generated page demand per owner.
    pub continuations: BTreeMap<Identity, usize>,
    /// Unplaced ranges for manual overflow by story and docket.
    pub unplaced: BTreeMap<(Identity, Identity), usize>,
    /// Exact first unplaced paragraph and byte for measured manual stories.
    pub remainders: BTreeMap<(Identity, Identity), verity_document::story::Position>,
    /// Dockets needing a blank before their opening page, in output order.
    pub blanks: Vec<Identity>,
}

/// Inputs to one measurement. The source stays fixed throughout the review.
pub struct Input<'a> {
    /// Budget remaining after the author commands, renewed for each proposal.
    pub limits: Limits,
    /// Revision immediately after the author's changes.
    pub source: &'a Document,
    /// Previous candidate to measure, initially the source.
    pub candidate: &'a Document,
    /// Dockets whose page count changed since the preceding candidate.
    pub page_count_changed: &'a BTreeSet<Identity>,
}

/// Measurements refer to the input candidate. Supply the complete dependent
/// proposal relative to the source each time, ordered by stable owner and part.
/// Repeated trials therefore do not accumulate pages or spend new identities.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pass {
    /// Results that can influence the next pass.
    pub layout: Layout,
    /// All dependent changes, excluding the original author edit.
    pub changes: Vec<Change>,
    /// Further work remains even if all measured inputs appear stable.
    pub pending: bool,
}

/// A refusal leaves both history stacks and the live revision intact.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Authored or generated change refused by Document.
    Refused(Refusal),
    /// A feature could not measure or satisfy its dependencies.
    Measurement(String),
    /// Repeating state and the changing destination, owner or docket.
    Cycle {
        /// A destination or owner if identifiable.
        target: Option<Identity>,
        /// Distinct values observed for the destination, when available.
        folios: Vec<u64>,
    },
    /// No confirmed fixed point within the pass budget.
    PassLimit,
    /// A candidate would create too many pages.
    PageLimit,
    /// The requested final focus does not identify a live page.
    Navigation(Identity),
    /// A target or owner is missing, or a placement names the wrong kind of row.
    InvalidPlacement(Identity),
    /// The target has no unambiguous placement in this output.
    MissingDestination(protection::Target),
    /// Session changed since the opening review.
    Stale,
    /// Recorded writes could not be replayed.
    Replay(ReplayError),
}

impl From<Refusal> for Error {
    fn from(value: Refusal) -> Self {
        Self::Refused(value)
    }
}

impl Error {
    /// Explain the failure using the host's destination names when available.
    pub fn message(&self, name: impl Fn(Identity) -> Option<String>) -> String {
        let label = |id: Identity| name(id).unwrap_or_else(|| format!("#{}", id.value()));
        match self {
            Self::Refused(r) => r.sentence().into(),
            Self::Measurement(reason) => reason.clone(),
            Self::Cycle { target, folios } => {
                let subject = target.map_or_else(|| "the publication".into(), label);
                cycle_message(&subject, folios)
            }
            Self::PassLimit => "Pagination reached the pass limit before settling.".into(),
            Self::PageLimit => "Pagination requires too many new pages.".into(),
            Self::Navigation(id) => format!("Cannot navigate to {}.", label(*id)),
            Self::InvalidPlacement(id) => format!("Invalid placement at {}.", label(*id)),
            Self::MissingDestination(target) => destinations::missing(target, label),
            Self::Stale => "The publication changed. Review the edit again.".into(),
            Self::Replay(_) => "The recorded pagination change no longer fits.".into(),
        }
    }
}

fn cycle_message(subject: &str, folios: &[u64]) -> String {
    let mut message = format!("Pagination repeats for {subject}.");
    if !folios.is_empty() {
        let numbers = folios.iter().map(u64::to_string).collect::<Vec<_>>();
        message.push_str(" Repeating folios ");
        message.push_str(&numbers.join(" / "));
        message.push('.');
    }
    message
}
