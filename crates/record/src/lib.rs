//! Native alpha project creation, read-only inspection, Document snapshot transport, the
//! appending of one title change, and the read-only replay of saved changes.
//! Used by: the public file and field cases in `tests/cases.rs`.
#![forbid(unsafe_code)]
mod asset_stream;

mod append;
mod append_io;
mod append_probe;
mod append_types;
mod append_wire;
mod changes;
mod digest;
pub use append::append_title;
pub use append_types::{
    AppendFailure, AppendOutcome, AttemptedAppend, CheckedState, NotYetBuilt, SourceName,
    StorageError, TitleEdit,
};
mod faults;
/// Disk fault injection available only in instrumented test builds.
/// Used by: `tests/cases/storage_faults.rs`.
#[cfg(feature = "io-fault-tests")]
pub mod test_support {
    pub use crate::append_probe::{AppendProbe, with_append_probe};
    pub use crate::faults::{IoFault, IoPoint, with_io_faults};
}
mod export;
mod fields;
mod grammar;
mod inspect;
mod journal;
mod project;
mod refusal;
mod snapshot;
mod types;
mod wire;
mod write;

pub use changes::{ChangeInspection, inspect_changes};
pub use digest::fingerprint;
pub use export::document_fields;
pub use fields::{DocumentFields, FieldGroup, FieldValue, RecordError};
pub use inspect::{AssetBytes, Inspection, inspect_first_file};
pub use journal::{AppliedTitle, JournalInspection, UnsupportedRecord, inspect_journal};
pub use project::open_document;
pub use refusal::RecordRefusal;
pub use types::{
    Actor, ActorKind, Coverage, Created, FileFailure, FileFinding, FileRefusal, InTheWay, Position,
    Report, SealedRecord,
};
pub use write::create_new;
