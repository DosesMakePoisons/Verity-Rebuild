//! Exclusive same-handle append, tail ownership checks, durable rollback and fresh recovery.
//! Used by: `Disk::lock` for admission and `append::append_on` for commit and recovery.
use crate::RecordRefusal;
use crate::disk::Disk;
use crate::journal::WORKING;
use crate::refusal::LimitMet;
use crate::{
    AppendOutcome, AttemptedAppend, CheckedState, FieldValue, InTheWay, RecordError, Recovery,
    SealedRecord, StorageError, StorageOperation as Step,
};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};
use verity_document::Write as DocumentWrite;

#[cfg(windows)]
pub(crate) const FILE_SHARE_READ: u32 = 1;
const ERROR_SHARING_VIOLATION: i32 = 32;
const ERROR_LOCK_VIOLATION: i32 = 33;

type StepError = (Step, io::Error);

/// Admission and recovery recognise both Windows errors for a competing handle.
/// Used by: `open_locked`, `fresh_reader`.
fn is_lock_conflict(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION)
    )
}

/// Claim an existing file for read and write without waiting. Report a competing writer
/// separately from an open or lock error.
/// Used by: `Disk::lock`.
pub(crate) fn open_locked(path: &Path) -> Result<File, RecordError> {
    let mut options = OpenOptions::new();
    options.read(true).write(true);
    // Keep the opened name pinned while the original handle lives on Windows.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(FILE_SHARE_READ);
    }
    let file = options.open(path).map_err(|error| {
        if cfg!(windows) && is_lock_conflict(&error) {
            RecordError::record(RecordRefusal::OpenElsewhere, InTheWay::None)
        } else {
            RecordError::read(error)
        }
    })?;
    #[cfg(not(windows))]
    file.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => {
            RecordError::record(RecordRefusal::OpenElsewhere, InTheWay::None)
        }
        std::fs::TryLockError::Error(error) => RecordError::read(error),
    })?;
    Ok(file)
}

/// Keep the operation name beside the original system message so repeated failures remain
/// distinguishable.
/// Used by: `disk_error`, `report_uncertain_append`.
fn store_error((operation, error): StepError) -> StorageError {
    StorageError {
        operation,
        words: error.to_string(),
    }
}

/// Return the pre-append state and failed operation when no uncertain tail remains.
/// Used by: `commit`.
fn disk_error(state: Box<CheckedState>, step: StepError) -> RecordError {
    let error = store_error(step);
    let mut failure = RecordError::checked(
        RecordRefusal::DiskRefused,
        InTheWay::System(error.words.clone()),
        state,
    );
    failure.errors.push(error);
    failure
}

/// Keep the acknowledged byte count on failure so rollback can check the tail. Report a
/// failed write separately from a failed flush.
/// Used by: `commit`.
fn write_part(
    file: &mut File,
    bytes: &[u8],
    count: &mut usize,
    storage: &mut impl Disk,
) -> Result<(), StepError> {
    crate::disk::write_bytes(bytes, count, |part| storage.write(file, part))
        .map_err(|error| (Step::Write, error))?;
    storage.finish(file).map_err(|error| (Step::Finish, error))
}

/// Only truncate a tail whose length and bytes match this attempt. Report the exact step that
/// failed if verification, truncation or the final flush fails.
/// Used by: `commit`.
fn rollback(
    storage: &mut impl Disk,
    file: &mut File,
    start: u64,
    written: &[u8],
) -> Result<(), StepError> {
    let verify = |error| (Step::RollbackVerify, error);
    let expected = start
        .checked_add(crate::wire::to_count(written.len()))
        .ok_or_else(|| verify(io::Error::other("Extent overflow.")))?;
    if file.metadata().map_err(verify)?.len() != expected {
        return Err(verify(io::Error::other(
            "File length no longer identifies this attempt's tail.",
        )));
    }
    file.seek(SeekFrom::Start(start)).map_err(verify)?;
    let mut found = vec![0; written.len()];
    file.read_exact(&mut found).map_err(verify)?;
    if found != written {
        return Err(verify(io::Error::other(
            "The observed tail differs from the attempted bytes.",
        )));
    }
    storage
        .truncate(file, start)
        .map_err(|error| (Step::RollbackTruncate, error))?;
    storage
        .finish(file)
        .map_err(|error| (Step::RollbackFinish, error))
}

/// Reopen while the writer still holds the original file. Compare device and inode on Unix. On
/// Windows require the sharing conflict and read through a duplicate of the pinned handle.
/// Refuse recovery when identity cannot be established.
/// Used by: `rebuild`.
fn fresh_reader(storage: &mut impl Disk, path: &Path, original: &File) -> Result<File, StepError> {
    #[cfg(any(windows, unix))]
    let named = storage
        .open_read(path)
        .map_err(|error| (Step::RecoveryOpen, error))?;
    #[cfg(windows)]
    {
        // Keep the named reader alive during the sharing check. If an ancestor was redirected,
        // even a sharing conflict cannot prove identity, so read from the original file object.
        let _named_reader = named;
        match OpenOptions::new().write(true).open(path) {
            Err(error) if is_lock_conflict(&error) => original
                .try_clone()
                .map_err(|error| (Step::RecoveryOpen, error)),
            Ok(_) => Err((
                Step::RecoveryIdentity,
                io::Error::other(
                    "The path accepts another writer and cannot be the pinned target.",
                ),
            )),
            Err(error) => Err((Step::RecoveryIdentity, error)),
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let original_id = original
            .metadata()
            .map_err(|error| (Step::RecoveryIdentity, error))?;
        let named_id = named
            .metadata()
            .map_err(|error| (Step::RecoveryIdentity, error))?;
        verify_file_identity(
            (original_id.dev(), original_id.ino()),
            (named_id.dev(), named_id.ino()),
        )?;
        // The exclusive advisory lock on the original handle remains live through the scan.
        Ok(named)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (storage, path, original);
        Err((
            Step::RecoveryIdentity,
            io::Error::other("Cannot establish the original file identity on this target."),
        ))
    }
}

/// Reject a reopened name if either the device or the inode changed.
/// Used by: `fresh_reader`.
#[cfg(any(unix, test))]
fn verify_file_identity(original: (u64, u64), named: (u64, u64)) -> Result<(), StepError> {
    if original == named {
        Ok(())
    } else {
        Err((
            Step::RecoveryIdentity,
            io::Error::other("The path now names another file."),
        ))
    }
}

/// Preserve the difference between an inaccessible handle and a refused inspection.
/// Used by: `rebuild`, `report_uncertain_append`.
#[derive(Debug)]
enum RecoveryFailure {
    Disk(StepError),
    Read(RecordError),
}

/// Inspect the file again under the original lock. Reject a different project or starting
/// snapshot, keeping any read failure separate from the failed write.
/// Used by: `commit`.
fn rebuild(
    storage: &mut impl Disk,
    path: &Path,
    original: &File,
    state: &CheckedState,
) -> Result<Box<CheckedState>, RecoveryFailure> {
    let fresh = fresh_reader(storage, path, original).map_err(RecoveryFailure::Disk)?;
    let view = crate::inspect::inspect_handle(storage, fresh).map_err(RecoveryFailure::Read)?;
    let (_, observed) = crate::append::split(view);
    if observed.project != state.project || observed.starting_snapshot != state.starting_snapshot {
        return Err(RecoveryFailure::Disk((
            Step::RecoveryIdentity,
            io::Error::other("The reopened project or its starting snapshot changed."),
        )));
    }
    Ok(observed)
}

impl RecoveryFailure {
    /// Preserve the failure as typed evidence as well as an ordered diagnostic.
    /// Used by: `report_uncertain_append`.
    fn record(self, errors: &mut Vec<StorageError>) -> Recovery {
        let failure = match self {
            Self::Disk(step) => {
                errors.push(store_error(step));
                return Recovery::NotObserved;
            }
            Self::Read(failure) => failure,
        };
        let refusal = failure.refusal;
        let words = if let InTheWay::System(message) = &refusal.cause {
            message.clone()
        } else {
            format!("{}: {}", refusal.name, refusal.sentence)
        };
        errors.push(StorageError {
            operation: Step::RecoveryRead,
            words,
        });
        Recovery::InspectionFailed {
            refusal,
            report: failure.report,
        }
    }
}

/// Keep the entire intended append and all failed steps in order. Show the fresh observation
/// when available and otherwise the last checked state. Visibility alone cannot prove
/// durability.
/// Used by: `commit`.
fn report_uncertain_append(
    recovery: Result<Box<CheckedState>, RecoveryFailure>,
    mut state: Box<CheckedState>,
    attempt: AttemptedAppend,
    failures: [StepError; 2],
) -> RecordError {
    let mut errors = Vec::from(failures.map(store_error));
    let (evidence, observation) = match recovery {
        Ok(recovered) => {
            let prior = recovered.report == state.report;
            state = recovered;
            if state.report.state_at == Some(attempt.head) {
                (Recovery::AttemptVisible, "The attempted change is visible.")
            } else if prior && state.report.captured_len == attempt.start {
                (
                    Recovery::PriorVisible,
                    "The prior state is visible and no attempted tail was found.",
                )
            } else {
                (
                    Recovery::UnverifiedTail,
                    "The attempted change could not be verified in the reopened file.",
                )
            }
        }
        Err(cause) => {
            let evidence = cause.record(&mut errors);
            (
                evidence,
                "Fresh recovery failed. Showing the last checked state.",
            )
        }
    };
    let words = errors
        .iter()
        .map(|error| format!("{}: {}", error.operation.name(), error.words))
        .collect::<Vec<_>>()
        .join(". ");
    let damage = state.report.warning.take().unwrap_or_default();
    state.report.warning = Some(format!("{words}. {observation} Showing record {}. Verified through byte {}. The attempted change's durability is uncertain. {damage}",
        state.report.state_at.map_or(0,|head|head.number), state.report.verified_end).trim_end().to_owned());
    let mut failure = RecordError::checked(
        RecordRefusal::WriteOutcomeUnknown,
        InTheWay::System(words),
        state,
    );
    failure.recovery = Some(Box::new(evidence));
    failure.attempted = Some(attempt);
    failure.errors = errors;
    failure
}

/// Recheck the locked file's length before appending the next record. Return its head only after the
/// write finishes. On failure, try to undo just this attempt and report fresh evidence if
/// rollback fails.
/// Used by: `append::append_on`.
#[allow(
    clippy::too_many_arguments,
    reason = "The one-shot commit owns the checked opening and returns the specified evidence-bearing public refusal."
)]
pub(crate) fn commit(
    path: &Path,
    mut file: File,
    state: Box<CheckedState>,
    body: &FieldValue,
    writes: Vec<DocumentWrite>,
    storage: &mut impl Disk,
) -> Result<AppendOutcome, RecordError> {
    let mut bytes = Vec::new();
    let Some(number) = crate::append_wire::next_number(&state) else {
        return Err(RecordError::checked(WORKING.0, WORKING.1, state));
    };
    let head = SealedRecord {
        number,
        seal: crate::wire::append_part(&mut bytes, crate::wire::PartKind::Record, body),
    };
    let start = state.report.captured_len;
    let Some(end) = start.checked_add(crate::wire::to_count(bytes.len())) else {
        return Err(RecordError::checked(
            RecordRefusal::RecordTooLarge,
            InTheWay::Limit(LimitMet::RecordBytes.name()),
            state,
        ));
    };
    match storage.length(&mut file) {
        Ok(length) if length != start => {
            return Err(RecordError::checked(
                RecordRefusal::ChangedElsewhere,
                InTheWay::None,
                state,
            ));
        }
        Ok(_) => (),
        Err(error) => return Err(disk_error(state, (Step::Length, error))),
    }
    if let Err(error) = file.seek(SeekFrom::Start(start)) {
        return Err(disk_error(state, (Step::Seek, error)));
    }
    let mut count = 0;
    if let Err(initial) = write_part(&mut file, &bytes, &mut count, storage) {
        let Some(written) = bytes.get(..count) else {
            return Err(RecordError::checked(WORKING.0, WORKING.1, state));
        };
        return match rollback(storage, &mut file, start, written) {
            Ok(()) => Err(disk_error(state, initial)),
            Err(rollback) => Err(report_uncertain_append(
                rebuild(storage, path, &file, &state),
                state,
                AttemptedAppend { head, start, end },
                [initial, rollback],
            )),
        };
    }
    Ok(AppendOutcome::Accepted {
        project: state.project,
        change: head,
        byte_len: end,
        writes,
    })
}

/// Append one authenticated record part directly to a pinned, already-locked `RecordSession`
/// file handle without re-opening or re-hashing the prefix (CF-08 / CF-09).
pub(crate) fn commit_on_handle(
    file: &mut File,
    state: &CheckedState,
    body: &FieldValue,
    storage: &mut impl Disk,
) -> Result<(SealedRecord, u64), RecordError> {
    let mut bytes = Vec::new();
    let Some(number) = crate::append_wire::next_number(state) else {
        return Err(RecordError::checked(
            WORKING.0,
            WORKING.1,
            Box::new(state.clone()),
        ));
    };
    let head = SealedRecord {
        number,
        seal: crate::wire::append_part(&mut bytes, crate::wire::PartKind::Record, body),
    };
    let start = state.report.captured_len;
    let Some(end) = start.checked_add(crate::wire::to_count(bytes.len())) else {
        return Err(RecordError::checked(
            RecordRefusal::RecordTooLarge,
            InTheWay::Limit(LimitMet::RecordBytes.name()),
            Box::new(state.clone()),
        ));
    };
    match storage.length(file) {
        Ok(length) if length != start => {
            return Err(RecordError::checked(
                RecordRefusal::ChangedElsewhere,
                InTheWay::None,
                Box::new(state.clone()),
            ));
        }
        Ok(_) => (),
        Err(error) => return Err(disk_error(Box::new(state.clone()), (Step::Length, error))),
    }
    if let Err(error) = file.seek(SeekFrom::Start(start)) {
        return Err(disk_error(Box::new(state.clone()), (Step::Seek, error)));
    }
    let mut count = 0;
    if let Err(initial) = write_part(file, &bytes, &mut count, storage) {
        let Some(written) = bytes.get(..count) else {
            return Err(RecordError::checked(
                WORKING.0,
                WORKING.1,
                Box::new(state.clone()),
            ));
        };
        let _ = rollback(storage, file, start, written);
        return Err(disk_error(Box::new(state.clone()), initial));
    }
    Ok((head, end))
}

#[cfg(test)]
#[path = "../tests/cases/append_io.rs"]
mod tests;
