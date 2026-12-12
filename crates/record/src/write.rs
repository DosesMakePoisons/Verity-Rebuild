//! Creation of the initial roll and snapshot and exclusive publication beside the destination.
//! Used by: native first-save callers.
use crate::FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use crate::faults::{self, IoPoint};
use crate::types::{MAX_NUMBER, valid_name};
use crate::wire::{append_part, header, size};
use crate::{
    ActorKind, Cause, Created, FieldValue, FileFailure, FileRefusal, Head, Report, document_fields,
    inspect_first_file,
};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};
use verity_document::{Document, ProjectStart};

struct FirstRecords {
    project: [u8; 32],
    time: Option<i64>,
}
impl FirstRecords {
    fn append(&self, out: &mut Vec<u8>, previous: [u8; 32], record: (i64, FieldValue)) -> [u8; 32] {
        let (number, content) = record;
        let fields = Group(vec![
            Whole(1),
            Bytes(self.project.to_vec()),
            Whole(number),
            Bytes(previous.to_vec()),
            Whole(number),
            Whole(1),
            self.time.map_or(Nothing, Whole),
            List(vec![]),
            List(vec![]),
            content,
        ]);
        append_part(out, 2, &fields)
    }
    fn file(self, actor_kind: ActorKind, name: &str, document: &Document) -> (Vec<u8>, Created) {
        let mut bytes = Vec::new();
        let initial = append_part(&mut bytes, 1, &header(&self.project));
        let actor = vec![Whole(1), Whole(actor_kind.number()), Text(name.to_owned())];
        let roll = Group(vec![
            Whole(1),
            Whole(actor_kind.number()),
            Nothing,
            Text(name.to_owned()),
        ]);
        let first = self.append(&mut bytes, initial, (1, roll));
        let doc = document_fields(document);
        let snapshot = Group(vec![
            Whole(1),
            List(vec![Group(actor)]),
            Whole(i64::from_be_bytes(doc.counter.to_be_bytes())),
            List(doc.rows),
        ]);
        let seal = self.append(&mut bytes, first, (2, snapshot));
        let created = Created {
            project: self.project,
            head: Head { number: 2, seal },
            byte_len: size(bytes.len()),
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
    project: [u8; 32],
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
            cause: Cause::Document(cause),
        },
        report: None,
    })?;
    if !valid_name(actor_name) {
        return Err(FileFailure::record("name_not_allowed", Cause::None));
    }
    if time.is_some_and(|v| !(0..=MAX_NUMBER).contains(&v)) {
        return Err(FileFailure::record(
            "time_not_allowed",
            Cause::Limit("time"),
        ));
    }
    let (bytes, created) = FirstRecords { project, time }.file(actor_kind, actor_name, &document);
    publish(path, &bytes, &created)?;
    Ok(created)
}
fn directory(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
fn temporary(target: &Path) -> io::Result<(PathBuf, File)> {
    let parent = directory(target);
    for attempt in 0..u64::MAX {
        let name = format!(".verity-{}-{attempt}.tmp", std::process::id());
        let path = parent.join(&name);
        if target.file_name().is_some_and(|n| {
            n.to_string_lossy()
                .trim_end_matches(['.', ' '])
                .eq_ignore_ascii_case(&name)
        }) {
            continue;
        }
        match OpenOptions::new()
            .create_new(true)
            .write(true)
            .read(true)
            .open(&path)
        {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("No unused temporary name is available."))
}
fn finish_directory(folder: &Path, point: IoPoint) -> io::Result<()> {
    faults::at(point)?;
    if cfg!(unix) {
        File::open(folder)?.sync_all()?;
    }
    Ok(())
}
fn recovery(path: &Path, intended: &Created, error: &io::Error) -> FileFailure {
    let report = match inspect_first_file(path) {
        Ok(inspection) => {
            let agrees = inspection.project == intended.project
                && inspection.report.state_at == Some(intended.head)
                && inspection.report.captured_len == intended.byte_len
                && inspection.report.verified_end == intended.byte_len;
            let mut report = inspection.report;
            let result = if agrees {
                "The complete intended save was verified."
            } else {
                "The target does not verify as the intended save."
            };
            report.warning = Some(format!(
                "{error}. {result} Publication durability is uncertain."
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
        refusal: FileFailure::record("write_outcome_unknown", Cause::System(error.to_string()))
            .refusal,
        report: Some(Box::new(report)),
    }
}
#[allow(
    clippy::needless_pass_by_value,
    reason = "Result::map_err transfers the operating system error to this adapter."
)]
fn disk(error: io::Error) -> FileFailure {
    FileFailure::record("disk_refused", Cause::System(error.to_string()))
}
fn publish(path: &Path, bytes: &[u8], created: &Created) -> Result<(), FileFailure> {
    let (temp, mut file) = temporary(path).map_err(disk)?;
    let prepared = file
        .try_lock()
        .map_err(io::Error::from)
        .and_then(|()| faults::at(IoPoint::BeforeWrite))
        .and_then(|()| file.write_all(bytes))
        .and_then(|()| faults::at(IoPoint::FileFinish))
        .and_then(|()| file.sync_all());
    if let Err(e) = prepared {
        drop(file);
        // Publication has not begun. Confirm durable removal before declaring rollback.
        return match fs::remove_file(&temp)
            .and_then(|()| finish_directory(directory(path), IoPoint::RollbackFinish))
        {
            Ok(()) => Err(disk(e)),
            Err(rollback) => Err(recovery(
                path,
                created,
                &io::Error::other(format!("{e}; rollback: {rollback}")),
            )),
        };
    }
    let linked = fs::hard_link(&temp, path);
    drop(file);
    if let Err(error) = linked {
        if error.kind() == io::ErrorKind::AlreadyExists {
            return Err(collision(&temp));
        }
        return Err(recovery(path, created, &error));
    }
    faults::at(IoPoint::AfterLink)
        .and_then(|()| fs::remove_file(&temp))
        .and_then(|()| finish_directory(directory(path), IoPoint::DirectoryFinish))
        .map_err(|error| recovery(path, created, &error))
}

fn collision(temp: &Path) -> FileFailure {
    let mut failure = FileFailure::record("file_exists", Cause::None);
    if let Err(error) = faults::at(IoPoint::CollisionCleanup).and_then(|()| fs::remove_file(temp)) {
        failure.report = Some(Box::new(Report {
            warning: Some(format!(
                "{}: {error}",
                crate::types::sentence("leftover_beside")
            )),
            ..Report::default()
        }));
    }
    failure
}
pub(crate) fn initial_evidence(
    project: [u8; 32],
    time: Option<i64>,
    actor: &crate::Actor,
    document: &Document,
) -> Created {
    FirstRecords { project, time }
        .file(actor.kind, &actor.name, document)
        .1
}
