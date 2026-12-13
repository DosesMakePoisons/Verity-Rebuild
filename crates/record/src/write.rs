//! Creation of the initial roll and snapshot and exclusive publication beside the destination.
//! Used by: native first-save callers.
pub(crate) mod staging;
use crate::FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use crate::RecordRefusal;
use crate::digest::Fingerprint;
use crate::disk::{Disk, LocalDisk, write_bytes};
use crate::grammar::{RecordKind, SnapshotReason};
use crate::refusal::LimitMet;
use crate::types::ProjectId;
use crate::types::{MAX_NUMBER, is_valid_name};
use crate::wire::{PartKind, append_part, header, to_count, whole};
use crate::{
    ActorKind, FieldValue, FileRefusal, InTheWay, RecordError, Report, SealedRecord,
    document_fields,
};
use staging::Temporary;
use std::{io, path::Path};
use verity_document::{Document, ProjectStart};

/// Published initial save.
/// Used by: `write::create_on`, `write::recovery`.
#[derive(Debug)]
pub struct Created {
    /// Project identity.
    /// Used by: `write::recovery`.
    pub project: ProjectId,
    /// Total published size.
    /// Used by: `write::recovery`.
    pub byte_len: u64,
    /// Initial snapshot's revision.
    /// Used by: `write::recovery`.
    pub head: SealedRecord,
}
struct FirstRecords {
    project: ProjectId,
    time: Option<i64>,
}
impl FirstRecords {
    /// Seal a first-save record against its predecessor and return the seal for the following
    /// record.
    /// Used by: `FirstRecords::file`.
    fn append(
        &self,
        out: &mut Vec<u8>,
        previous: Fingerprint,
        record: (i64, RecordKind, FieldValue),
    ) -> Fingerprint {
        let (number, kind, content) = record;
        let fields = Group(vec![
            Whole(1),
            Bytes(self.project.to_vec()),
            Whole(number),
            Bytes(previous.to_vec()),
            Whole(i64::from(kind.saved_number())),
            Whole(1),
            self.time.map_or(Nothing, Whole),
            List(vec![]),
            List(vec![]),
            content,
        ]);
        append_part(out, PartKind::Record, &fields)
    }
    /// Build the header, roll and snapshot in memory. Return their bytes and the evidence
    /// needed to recognize a complete save. Return the snapshot offset for the size check.
    /// Used by: `create_on`, `initial_evidence`.
    fn file(
        self,
        actor_kind: ActorKind,
        name: &str,
        document: &Document,
    ) -> (Vec<u8>, Created, u64) {
        let mut bytes = Vec::new();
        let initial = append_part(&mut bytes, PartKind::Header, &header(&self.project));
        let actor = vec![Whole(1), Whole(actor_kind.number()), Text(name.to_owned())];
        let roll = Group(vec![
            Whole(1),
            Whole(actor_kind.number()),
            Nothing,
            Text(name.to_owned()),
        ]);
        let first = self.append(&mut bytes, initial, (1, RecordKind::Roll, roll));
        let fields = document_fields(document);
        let snapshot = Group(vec![
            Whole(SnapshotReason::First.saved_number()),
            List(vec![Group(actor)]),
            whole(fields.counter),
            List(fields.rows),
        ]);
        let start = bytes.len();
        let seal = self.append(&mut bytes, first, (2, RecordKind::Snapshot, snapshot));
        let created = Created {
            project: self.project,
            head: SealedRecord { number: 2, seal },
            byte_len: to_count(bytes.len()),
        };
        (bytes, created, to_count(start))
    }
}
/// Creates a caller-specified project at a fresh path and closes the published file.
/// # Errors
/// Preserves a Document creation refusal. Returns a Record refusal on invalid actor or time,
/// a publication collision, or an I/O failure with available recovery evidence.
/// Used by: `tests/native_file/publication.rs`, `tests/cases/title_append.rs`.
#[allow(
    clippy::too_many_arguments,
    reason = "The approved public interface specifies six explicit creation inputs."
)]
pub fn create_new(
    path: &Path,
    project: ProjectId,
    actor_kind: ActorKind,
    actor_name: &str,
    time: Option<i64>,
    start: ProjectStart,
) -> Result<Created, RecordError> {
    let input = NewProject {
        project,
        actor_kind,
        actor_name,
        time,
        start,
    };
    create_on(&mut LocalDisk, path, input)
}

/// The inputs to one initial save, before Document checks them.
pub(crate) struct NewProject<'a> {
    pub(crate) project: ProjectId,
    pub(crate) actor_kind: ActorKind,
    pub(crate) actor_name: &'a str,
    pub(crate) time: Option<i64>,
    pub(crate) start: ProjectStart,
}

/// Validate the document, actor and time before claiming a file. Preserve Document's own
/// refusal or return the publication error with any available recovery report.
/// Used by: `create_new`, `storage_faults::interrupted_create`.
pub(crate) fn create_on(
    storage: &mut impl Disk,
    path: &Path,
    NewProject {
        project,
        actor_kind,
        actor_name,
        time,
        start,
    }: NewProject<'_>,
) -> Result<Created, RecordError> {
    let document =
        Document::new(start).map_err(|cause| RecordError::new(FileRefusal::document(cause)))?;
    if !is_valid_name(actor_name) {
        return Err(RecordError::record(
            RecordRefusal::NameNotAllowed,
            InTheWay::None,
        ));
    }
    if time.is_some_and(|timestamp| !(0..=MAX_NUMBER).contains(&timestamp)) {
        return Err(RecordError::record(
            RecordRefusal::TimeNotAllowed,
            InTheWay::Limit(LimitMet::Time.name()),
        ));
    }
    let (bytes, created, _) =
        FirstRecords { project, time }.file(actor_kind, actor_name, &document);
    Publication {
        storage,
        path,
        created: &created,
    }
    .publish(&bytes)?;
    Ok(created)
}

/// Reopen an uncertain publication and compare the complete verified extent, project and head
/// with the intended save. Even a match leaves durability uncertain.
/// Used by: `Publication::publish`, `Publication::failed_link`, `Publication::abandon`.
fn recovery(
    storage: &mut impl Disk,
    path: &Path,
    intended: &Created,
    error: &io::Error,
) -> RecordError {
    let report = match crate::inspect::open_on(storage, path) {
        Ok(inspection) => {
            // Wri 6 verifies the entire intended save. Even informational findings matter here.
            let agrees = inspection.report.findings.is_empty()
                && inspection.project == intended.project
                && inspection.report.state_at == Some(intended.head)
                && inspection.report.captured_len == intended.byte_len
                && inspection.report.verified_end == intended.byte_len;
            let mut report = inspection.report;
            let result = if agrees {
                "The complete intended save was verified."
            } else {
                "The target does not verify as the intended save."
            };
            let evidence = report
                .warning
                .take()
                .map_or_else(String::new, |note| format!(" {note}"));
            report.warning = Some(format!(
                "{error}. {result} Publication durability is uncertain.{evidence}"
            ));
            report
        }
        Err(failure) => {
            let mut report = failure
                .report
                .map_or_else(Report::default, |report| *report);
            report.warning = Some(format!(
                "{error}. The intended save could not be verified: {:?}",
                failure.refusal
            ));
            report
        }
    };
    let mut failure = RecordError::record(
        RecordRefusal::WriteOutcomeUnknown,
        InTheWay::System(error.to_string()),
    );
    failure.report = Some(Box::new(report));
    failure
}
/// Preserve the system message when publication failed with no unresolved output.
/// Used by: `Publication::publish`, `Publication::abandon`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Result::map_err transfers the operating system error to this adapter."
)]
fn disk_error(error: io::Error) -> RecordError {
    RecordError::record(
        RecordRefusal::DiskRefused,
        InTheWay::System(error.to_string()),
    )
}
/// One destination and its intended state stay together through failure and recovery.
struct Publication<'a, D> {
    storage: &'a mut D,
    path: &'a Path,
    created: &'a Created,
}

impl<D: Disk> Publication<'_, D> {
    /// Lock, write and finish the staging file before making the target visible.
    /// Used by: `create_on`.
    fn publish(&mut self, bytes: &[u8]) -> Result<(), RecordError> {
        let path = self.path;
        if path.file_name().is_none() || path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(disk_error(io::ErrorKind::InvalidFilename.into()));
        }
        let mut temporary = self.storage.stage(path).map_err(disk_error)?;
        let file = &mut temporary.file;
        let prepared = file
            .try_lock()
            .map_err(io::Error::from)
            .and_then(|()| write_bytes(bytes, &mut 0, |part| self.storage.write(file, part)))
            .and_then(|()| self.storage.finish(file));
        if let Err(error) = prepared {
            return Err(self.abandon(temporary, error));
        }
        if let Err(error) = self.storage.link(&temporary, path) {
            return Err(self.failed_link(temporary, error));
        }
        temporary
            .finish(self.storage)
            .map_err(|error| recovery(self.storage, self.path, self.created, &error))
    }

    /// An invalid name or confirmed absence permits rollback. A failed lookup leaves it uncertain.
    /// Used by: `Publication::publish`.
    fn failed_link(&mut self, temporary: Temporary, error: io::Error) -> RecordError {
        if error.kind() == io::ErrorKind::AlreadyExists {
            return self.collision(temporary);
        }
        if error.kind() == io::ErrorKind::InvalidFilename {
            return self.abandon(temporary, error);
        }
        let failure = match self.storage.lookup(self.path) {
            Err(cause) if cause.kind() == io::ErrorKind::NotFound => {
                return self.abandon(temporary, error);
            }
            Err(cause) => io::Error::other(format!("{error}; target lookup: {cause}")),
            Ok(_) => error,
        };
        // Inspection needs a fresh handle with no writer lock on the published bytes.
        drop(temporary);
        recovery(self.storage, self.path, self.created, &failure)
    }

    /// Confirm cleanup before reporting that no save reached the target.
    /// Used by: `Publication::publish`, `Publication::failed_link`.
    fn abandon(&mut self, temporary: Temporary, error: io::Error) -> RecordError {
        match temporary.finish(self.storage) {
            Ok(()) => disk_error(error),
            Err(rollback) => recovery(
                self.storage,
                self.path,
                self.created,
                &io::Error::other(format!("{error}; rollback: {rollback}")),
            ),
        }
    }

    /// Preserve the winner and report any uncertainty about the temporary name.
    /// Used by: `Publication::failed_link`.
    fn collision(&mut self, temporary: Temporary) -> RecordError {
        let mut failure = RecordError::record(RecordRefusal::FileExists, InTheWay::None);
        if let Err(error) = temporary.finish(self.storage) {
            failure.report = Some(Box::new(Report {
                warning: Some(format!(
                    "Temporary file cleanup could not be confirmed. {error}"
                )),
                ..Report::default()
            }));
        }
        failure
    }
}
/// Reconstruct the ordinary first save from checked inputs. Return the expected head and byte
/// count without touching the disk.
/// Used by: `append::ordinary_snapshot_bytes`.
pub(crate) fn initial_evidence(
    project: ProjectId,
    time: Option<i64>,
    actor: &crate::Actor,
    document: &Document,
) -> Option<(Created, u64)> {
    let (_, created, start) =
        FirstRecords { project, time }.file(actor.kind, &actor.name, document);
    let size = created
        .byte_len
        .checked_sub(start)?
        .checked_sub(to_count(crate::wire::PART_OVERHEAD))?;
    Some((created, size))
}
