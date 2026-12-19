//! Native alpha project creation, read-only inspection, Document snapshot transport, the
//! appending of one title or grouped change, and the read-only replay of saved changes.
//! Used by: the public file and field cases in `tests/cases.rs`.
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
mod asset_stream;

mod append;
mod append_io;
mod append_types;
mod append_wire;
mod changes;
mod digest;
mod disk;
pub use append::append_title;
pub use append::trial::{EditBasis as TitleBasis, EditTrial as TitleTrial};
pub use append::trial::{EditBasis, EditTrial, TrialOutcome};
pub use append_types::{
    AppendOutcome, AttemptedAppend, CheckedState, GroupEdit, NotYetBuilt, PublicationCheck,
    Recovery, SourceName, StorageError, StorageOperation, TitleEdit,
};
mod export;
mod fields;
mod grammar;
mod inspect;
mod journal;
mod project;
pub mod publication;
mod refusal;
mod session;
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
pub use session::{RecordSession, magazine};
pub use types::{
    Actor, ActorKind, Coverage, FileFinding, FileRefusal, InTheWay, Position, RecordError,
    RefusalKind, Report, SealedRecord,
};
pub use write::{Created, create_new};

#[cfg(test)]
extern crate self as verity_record;

#[cfg(test)]
#[path = "../tests/cases.rs"]
mod cases;
