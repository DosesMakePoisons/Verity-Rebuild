//! Creation of the initial roll and snapshot and exclusive publication beside the destination.
//! Used by: native first-save callers.
mod staging;
use crate::FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use crate::RecordRefusal;
use crate::digest::Fingerprint;
use crate::faults::{self, IoPoint};
use crate::grammar::{RecordKind, SnapshotReason};
use crate::refusal::LimitMet;
use crate::types::ProjectId;
use crate::types::{MAX_NUMBER, valid_name};
use crate::wire::{PartKind, append_part, header, to_count, whole};
use crate::{
    ActorKind, Created, FieldValue, FileFailure, FileRefusal, InTheWay, Report, SealedRecord,
    document_fields, inspect_first_file,
};
use staging::Temporary;
use std::{
    fs,
    io::{self, Write},
    path::Path,
};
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
) -> Result<Created, FileFailure> {
    let document = Document::new(start).map_err(|cause| FileFailure {
        refusal: FileRefusal {
            part: cause.part(),
            name: cause.name(),
            sentence: cause.sentence(),
            cause: InTheWay::Document(cause),
        },
        report: None,
    })?;
    if !valid_name(actor_name) {
        return Err(FileFailure::record(
            RecordRefusal::NameNotAllowed,
            InTheWay::None,
        ));
    }
    if time.is_some_and(|v| !(0..=MAX_NUMBER).contains(&v)) {
        return Err(FileFailure::record(
            RecordRefusal::TimeNotAllowed,
            InTheWay::Limit(LimitMet::Time.name()),
        ));
    }
    let (bytes, created) = FirstRecords { project, time }.file(actor_kind, actor_name, &document);
    publish(path, &bytes, &created)?;
    Ok(created)
}

fn recovery(path: &Path, intended: &Created, error: &io::Error) -> FileFailure {
    let report = match inspect_first_file(path) {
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
    FileFailure {
        refusal: FileFailure::record(
            RecordRefusal::WriteOutcomeUnknown,
            InTheWay::System(error.to_string()),
        )
        .refusal,
        report: Some(Box::new(report)),
    }
}
#[allow(
    clippy::needless_pass_by_value,
    reason = "Result::map_err transfers the operating system error to this adapter."
)]
fn disk(error: io::Error) -> FileFailure {
    FileFailure::record(
        RecordRefusal::DiskRefused,
        InTheWay::System(error.to_string()),
    )
}
fn publish(path: &Path, bytes: &[u8], created: &Created) -> Result<(), FileFailure> {
    if path.file_name().is_none() || path.as_os_str().as_encoded_bytes().contains(&0) {
        return Err(disk(io::ErrorKind::InvalidFilename.into()));
    }
    let mut temp = Temporary::new(path).map_err(disk)?;
    let file = &mut temp.file;
    let prepared = file
        .try_lock()
        .map_err(io::Error::from)
        .and_then(|()| faults::at(IoPoint::BeforeWrite))
        .and_then(|()| file.write_all(bytes))
        .and_then(|()| faults::at(IoPoint::FileFinish))
        .and_then(|()| file.sync_all());
    if let Err(error) = prepared {
        return Err(abandon(temp, path, created, error));
    }
    let linked = faults::at(IoPoint::Link).and_then(|()| temp.link(path));
    if let Err(error) = linked {
        return Err(failed_link(temp, path, created, error));
    }
    let published = faults::at(IoPoint::AfterLink);
    let finished = temp.finish(IoPoint::DirectoryFinish);
    published
        .and(finished)
        .map_err(|error| recovery(path, created, &error))
}

/// An invalid name or confirmed absence permits rollback. A failed lookup leaves it uncertain.
/// Used by: `publish`.
fn failed_link(temp: Temporary, path: &Path, created: &Created, error: io::Error) -> FileFailure {
    if error.kind() == io::ErrorKind::AlreadyExists {
        return collision(temp);
    }
    if error.kind() == io::ErrorKind::InvalidFilename {
        return abandon(temp, path, created, error);
    }
    let lookup = faults::at(IoPoint::TargetLookup).and_then(|()| fs::symlink_metadata(path));
    let failure = match lookup {
        Err(cause) if cause.kind() == io::ErrorKind::NotFound => {
            return abandon(temp, path, created, error);
        }
        Err(cause) => io::Error::other(format!("{error}; target lookup: {cause}")),
        Ok(_) => error,
    };
    // Inspection needs a fresh handle with no writer lock on the published bytes.
    drop(temp);
    recovery(path, created, &failure)
}

/// Confirm cleanup before reporting that no save reached the target.
/// Used by: `publish`, `failed_link`.
fn abandon(temp: Temporary, path: &Path, created: &Created, error: io::Error) -> FileFailure {
    match temp.finish(IoPoint::RollbackFinish) {
        Ok(()) => disk(error),
        Err(rollback) => recovery(
            path,
            created,
            &io::Error::other(format!("{error}; rollback: {rollback}")),
        ),
    }
}

fn collision(temp: Temporary) -> FileFailure {
    let mut failure = FileFailure::record(RecordRefusal::FileExists, InTheWay::None);
    if let Err(error) = temp.finish(IoPoint::CollisionCleanup) {
        failure.report = Some(Box::new(Report {
            warning: Some(format!(
                "Temporary file cleanup could not be confirmed. {error}"
            )),
            ..Report::default()
        }));
    }
    failure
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
