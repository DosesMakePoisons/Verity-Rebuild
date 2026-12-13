//! Native alpha project creation, read-only inspection, Document snapshot transport, the
//! appending of one title change, and the read-only replay of saved changes.
//! Used by: the public file and field cases in `tests/cases.rs`.
#![forbid(unsafe_code)]
mod asset_stream;

mod append;
mod append_io;
mod append_types;
mod append_wire;
mod changes;
mod digest;
#[cfg_attr(
    not(feature = "io-fault-tests"),
    allow(
        unreachable_pub,
        reason = "Only integration tests need to provide a different disk."
    )
)]
mod disk;
pub use append::append_title;
pub use append_types::{
    AppendOutcome, AttemptedAppend, CheckedState, NotYetBuilt, SourceName, StorageError, TitleEdit,
};
mod faults;
/// Disk fault injection available only in instrumented test builds.
/// Used by: `tests/cases/storage_faults.rs`.
#[cfg(feature = "io-fault-tests")]
pub mod test_support {
    pub use crate::disk::{Disk, LocalDisk};
    pub use crate::faults::{IoFault, IoPoint, with_io_faults};

    /// Append using the supplied disk for this call.
    /// # Errors
    /// Returns the same evidence as `append_title`.
    /// Used by: `tests/cases/title_append.rs` and `tests/cases/append_recovery.rs`.
    pub fn append_on(
        disk: &mut impl Disk,
        path: &std::path::Path,
        edit: crate::TitleEdit,
    ) -> Result<crate::AppendOutcome, crate::RecordError> {
        crate::append::append_on(disk, path, edit)
    }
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

pub use digest::fingerprint;
pub use export::document_fields;
pub use fields::{DocumentFields, FieldGroup, FieldValue};
pub use inspect::{AssetBytes, Inspection, open_file};
pub use journal::{AppliedTitle, UnsupportedRecord};
pub use project::open_document;
pub use refusal::RecordRefusal;
pub use types::{
    Actor, ActorKind, Coverage, Created, FileFinding, FileRefusal, InTheWay, Position, RecordError,
    Report, SealedRecord,
};
pub use write::create_new;
