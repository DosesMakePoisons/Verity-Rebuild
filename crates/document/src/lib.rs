//! Project creation, stable identities and ordered peer dockets for Document.
//!
//! Used by: the Document cases and the Record snapshot boundary.

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

mod attachment;
/// Exact expressions in a private value trial.
/// Used by: Studio's Docket reader and live previews.
pub mod calculation;
mod change;
mod counts;
mod document;
mod findings;
mod formats;
mod identity;
mod links;
mod model;
mod order;
mod pagination;
pub use pagination::{
    Contraction, DocketPagination, NumberStyle, Numbering, Opening, Overflow, Visibility,
};
pub mod publication;
mod refusal;
mod replay;
mod rows;
mod spreads;
/// In-memory text editing trials bound to one checked revision.
/// Used by: composition and editing callers before native publication.
pub mod story;
mod validation;
mod values;

/// Author changes and successful outcomes for command callers.
/// Used by: consumers of the crate-root foundation interface.
pub use change::{Change, Outcome, PagePlace};
/// The checked revision used by editing and recovery callers.
/// Used by: consumers of the crate-root foundation interface.
pub use document::Document;
/// Stored-state diagnostics for recovery callers.
/// Used by: consumers of the crate-root foundation interface.
pub use findings::{Broken, Finding};
/// Checked identities and spent counters for authoring and recovery.
/// Used by: consumers of the crate-root foundation interface.
pub use identity::{Identity, IdentityCounter};
/// Optional reverse reads and the full path to an imported page format.
/// Used by: page consumers and the Document cases.
pub use links::{PageLinks, PageSource};
/// Transport rows and explicit input facts for project creation and Record.
/// Used by: consumers of the crate-root foundation interface.
pub use model::{
    Alignment, BaseStyle, DocketFacts, Facing, Formats, Own, PageFacts, PageFormat, PageRole,
    PageSize, ProjectFacts, ProjectStart, Row, Slant, Snapshot,
};
/// The named failure returned to command callers.
/// Used by: consumers of the crate-root foundation interface.
pub use refusal::Refusal;
/// The reversible write interface for Record.
/// Used by: consumers of the crate-root foundation interface.
pub use replay::{Direction, ReplayError, Write};
/// Borrowed row access for order and own-value readers.
/// Used by: consumers of the crate-root foundation interface.
pub use rows::LiveRow;

#[cfg(feature = "test-fixtures")]
pub mod fixtures;
