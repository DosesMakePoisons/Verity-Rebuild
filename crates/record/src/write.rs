//! Creation of the initial roll and snapshot and exclusive publication beside the destination.
//! Used by: native first-save callers.
pub(crate) mod staging;
use crate::FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use crate::RecordRefusal;
use crate::digest::Fingerprint;
use crate::disk::{Disk, LocalDisk, write_bytes};
use crate::faults::{self, IoPoint};
use crate::grammar::{RecordKind, SnapshotReason};
use crate::refusal::LimitMet;
use crate::types::ProjectId;
use crate::types::{MAX_NUMBER, valid_name};
use crate::wire::{PartKind, append_part, header, to_count, whole};
use crate::{
    ActorKind, Created, FieldValue, FileRefusal, InTheWay, RecordError, Report, SealedRecord,
    document_fields,
};
use staging::Temporary;
use std::{io, path::Path};
use verity_document::{Document, ProjectStart};

struct FirstRecords {
    project: ProjectId,
    time: Option<i64>,
}
impl FirstRecords {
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
    fn file(self, actor_kind: ActorKind, name: &str, document: &Document) -> (Vec<u8>, Created) {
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
        let doc = document_fields(document);
        let snapshot = Group(vec![
            Whole(SnapshotReason::First.saved_number()),
            List(vec![Group(actor)]),
            whole(doc.counter),
            List(doc.rows),
        ]);
        let seal = self.append(&mut bytes, first, (2, RecordKind::Snapshot, snapshot));
        let created = Created {
            project: self.project,
            head: SealedRecord { number: 2, seal },
            byte_len: to_count(bytes.len()),
        };
        (bytes, created)
    }
}
/// Creates a caller-specified project at a fresh path and closes the published file.
/// # Errors
/// Preserves a Document creation refusal. Returns a Record refusal on invalid actor or time,
/// a publication collision, or an I/O failure with available recovery evidence.
/// Used by: `tests/native_file/publication.rs`, `storage_faults::interrupted_create`.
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

/// Validate everything before claiming a staging file.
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
    let document = Document::new(start).map_err(|cause| {
        RecordError::new(FileRefusal {
            part: cause.part(),
            name: cause.name(),
            sentence: cause.sentence(),
            cause: InTheWay::Document(cause),
        })
    })?;
    if !valid_name(actor_name) {
        return Err(RecordError::record(
            RecordRefusal::NameNotAllowed,
            InTheWay::None,
        ));
    }
    if time.is_some_and(|v| !(0..=MAX_NUMBER).contains(&v)) {
        return Err(RecordError::record(
            RecordRefusal::TimeNotAllowed,
            InTheWay::Limit(LimitMet::Time.name()),
        ));
    }
    let (bytes, created) = FirstRecords { project, time }.file(actor_kind, actor_name, &document);
    Publication {
        storage,
        path,
        created: &created,
    }
    .publish(&bytes)?;
    Ok(created)
}

fn recovery(
    storage: &mut impl Disk,
    path: &Path,
    intended: &Created,
    error: &io::Error,
) -> RecordError {
    let report = match crate::inspect::open_on(storage, path) {
        Ok(inspection) => {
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
#[allow(
    clippy::needless_pass_by_value,
    reason = "Result::map_err transfers the operating system error to this adapter."
)]
fn disk(error: io::Error) -> RecordError {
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
    fn publish(&mut self, bytes: &[u8]) -> Result<(), RecordError> {
        let path = self.path;
        if path.file_name().is_none() || path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(disk(io::ErrorKind::InvalidFilename.into()));
        }
        let mut temp = self.storage.stage(path).map_err(disk)?;
        let file = &mut temp.file;
        let prepared = file
            .try_lock()
            .map_err(io::Error::from)
            .and_then(|()| faults::at(IoPoint::BeforeWrite))
            .and_then(|()| write_bytes(bytes, &mut 0, |part| self.storage.write(file, part)))
            .and_then(|()| faults::at(IoPoint::FileFinish))
            .and_then(|()| self.storage.finish(file));
        if let Err(error) = prepared {
            return Err(self.abandon(temp, error));
        }
        let linked = faults::at(IoPoint::Link).and_then(|()| self.storage.link(&temp, path));
        if let Err(error) = linked {
            return Err(self.failed_link(temp, error));
        }
        let published = faults::at(IoPoint::AfterLink);
        let finished = temp.finish(self.storage, IoPoint::DirectoryFinish);
        published
            .and(finished)
            .map_err(|error| recovery(self.storage, self.path, self.created, &error))
    }

    /// An invalid name or confirmed absence permits rollback. A failed lookup leaves it uncertain.
    /// Used by: `publish`.
    fn failed_link(&mut self, temp: Temporary, error: io::Error) -> RecordError {
        if error.kind() == io::ErrorKind::AlreadyExists {
            return self.collision(temp);
        }
        if error.kind() == io::ErrorKind::InvalidFilename {
            return self.abandon(temp, error);
        }
        let lookup =
            faults::at(IoPoint::TargetLookup).and_then(|()| self.storage.lookup(self.path));
        let failure = match lookup {
            Err(cause) if cause.kind() == io::ErrorKind::NotFound => {
                return self.abandon(temp, error);
            }
            Err(cause) => io::Error::other(format!("{error}; target lookup: {cause}")),
            Ok(_) => error,
        };
        // Inspection needs a fresh handle with no writer lock on the published bytes.
        drop(temp);
        recovery(self.storage, self.path, self.created, &failure)
    }

    /// Confirm cleanup before reporting that no save reached the target.
    /// Used by: `publish`, `failed_link`.
    fn abandon(&mut self, temp: Temporary, error: io::Error) -> RecordError {
        match temp.finish(self.storage, IoPoint::RollbackFinish) {
            Ok(()) => disk(error),
            Err(rollback) => recovery(
                self.storage,
                self.path,
                self.created,
                &io::Error::other(format!("{error}; rollback: {rollback}")),
            ),
        }
    }

    /// Preserve the winner and report any uncertainty about the temporary name.
    fn collision(&mut self, temp: Temporary) -> RecordError {
        let mut failure = RecordError::record(RecordRefusal::FileExists, InTheWay::None);
        if let Err(error) = temp.finish(self.storage, IoPoint::CollisionCleanup) {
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
pub(crate) fn initial_evidence(
    project: ProjectId,
    time: Option<i64>,
    actor: &crate::Actor,
    document: &Document,
) -> Created {
    FirstRecords { project, time }
        .file(actor.kind, &actor.name, document)
        .1
}
