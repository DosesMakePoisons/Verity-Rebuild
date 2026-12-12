//! Exclusive same-handle append, tail ownership checks, durable rollback and fresh recovery.
//! Used by: `append_title` for writer admission, commit and recovery.
use crate::RecordRefusal;
use crate::append_probe::AppendProbe;
use crate::faults::{self, IoPoint};
use crate::journal::WORKING;
use crate::refusal::LimitMet;
use crate::{
    AppendFailure, AppendOutcome, AttemptedAppend, CheckedState, FieldValue, FileFailure, InTheWay,
    SealedRecord, StorageError,
};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};
use verity_document::Write as DocumentWrite;

#[cfg(windows)]
pub(crate) const FILE_SHARE_READ: u32 = 1;
const ERROR_SHARING_VIOLATION: i32 = 32;
const ERROR_LOCK_VIOLATION: i32 = 33;

type StepError = (&'static str, io::Error);

/// Admission and recovery recognise both Windows errors for a competing handle.
fn is_lock_conflict(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION)
    )
}

pub(crate) fn open_locked(path: &Path) -> Result<File, FileFailure> {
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
            FileFailure::record(RecordRefusal::OpenElsewhere, InTheWay::None)
        } else {
            FileFailure::read(error)
        }
    })?;
    #[cfg(not(windows))]
    file.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => {
            FileFailure::record(RecordRefusal::OpenElsewhere, InTheWay::None)
        }
        std::fs::TryLockError::Error(e) => FileFailure::read(e),
    })?;
    Ok(file)
}

fn store_error((operation, error): StepError) -> StorageError {
    StorageError {
        operation,
        words: error.to_string(),
    }
}

fn disk(state: Box<CheckedState>, step: StepError) -> AppendFailure {
    let error = store_error(step);
    let mut failure = AppendFailure::checked(
        RecordRefusal::DiskRefused,
        InTheWay::System(error.words.clone()),
        state,
    );
    failure.errors.push(error);
    failure
}

fn write_part(
    file: &mut File,
    bytes: &[u8],
    count: &mut usize,
    probe: &AppendProbe,
) -> Result<(), StepError> {
    faults::at(IoPoint::BeforeWrite).map_err(|e| ("write", e))?;
    write_bytes(file, bytes, count, probe)?;
    faults::at(IoPoint::FileFinish)
        .and_then(|()| file.sync_all())
        .map_err(|e| ("finish", e))
}

fn write_bytes(
    output: &mut impl Write,
    bytes: &[u8],
    count: &mut usize,
    probe: &AppendProbe,
) -> Result<(), StepError> {
    loop {
        if probe.fail_write_after == Some(*count) {
            return Err(("write", io::Error::other("Injected append write failure.")));
        }
        let remaining = bytes
            .get(*count..)
            .ok_or_else(|| ("write", io::Error::other("Invalid append offset.")))?;
        if remaining.is_empty() {
            break;
        }
        let room = probe
            .fail_write_after
            .map_or(usize::MAX, |n| n.saturating_sub(*count));
        let n = remaining
            .len()
            .min(probe.write_chunk.unwrap_or(usize::MAX))
            .min(room);
        match output.write(
            remaining
                .get(..n)
                .ok_or_else(|| ("write", io::Error::other("Invalid append chunk.")))?,
        ) {
            Ok(0) => return Err(("write", io::ErrorKind::WriteZero.into())),
            Ok(written) => {
                *count = count
                    .checked_add(written)
                    .ok_or_else(|| ("write", io::Error::other("Invalid append count.")))?;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => (),
            Err(e) => return Err(("write", e)),
        }
    }
    Ok(())
}

fn rollback(file: &mut File, start: u64, written: &[u8]) -> Result<(), StepError> {
    let verify = |e| ("rollback_verify", e);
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
    faults::at(IoPoint::RollbackTruncate)
        .and_then(|()| file.set_len(start))
        .map_err(|e| ("rollback_truncate", e))?;
    faults::at(IoPoint::RollbackFinish)
        .and_then(|()| file.sync_all())
        .map_err(|e| ("rollback_finish", e))
}

fn fresh_reader(path: &Path, original: &File) -> Result<File, StepError> {
    #[cfg(any(windows, unix))]
    let named = File::open(path).map_err(|e| ("recovery_open", e))?;
    #[cfg(windows)]
    {
        // Keep the named reader alive during the sharing check. If an ancestor was redirected,
        // even a sharing conflict cannot prove identity, so read from the original file object.
        let _named_reader = named;
        match OpenOptions::new().write(true).open(path) {
            Err(error) if is_lock_conflict(&error) => {
                original.try_clone().map_err(|e| ("recovery_open", e))
            }
            Ok(_) => Err((
                "recovery_identity",
                io::Error::other(
                    "The path accepts another writer and cannot be the pinned target.",
                ),
            )),
            Err(error) => Err(("recovery_identity", error)),
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let original_id = original.metadata().map_err(|e| ("recovery_identity", e))?;
        let named_id = named.metadata().map_err(|e| ("recovery_identity", e))?;
        verify_file_identity(
            (original_id.dev(), original_id.ino()),
            (named_id.dev(), named_id.ino()),
        )?;
        // The exclusive advisory lock on the original handle remains live through the scan.
        Ok(named)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (path, original);
        Err((
            "recovery_identity",
            io::Error::other("Cannot establish the original file identity on this target."),
        ))
    }
}

#[cfg(any(unix, test))]
fn verify_file_identity(original: (u64, u64), named: (u64, u64)) -> Result<(), StepError> {
    if original == named {
        Ok(())
    } else {
        Err((
            "recovery_identity",
            io::Error::other("The path now names another file."),
        ))
    }
}

fn rebuild(
    path: &Path,
    original: &File,
    state: &CheckedState,
) -> Result<Box<CheckedState>, StepError> {
    faults::at(IoPoint::RecoveryOpen).map_err(|e| ("recovery_open", e))?;
    let fresh = fresh_reader(path, original)?;
    let view = crate::journal::inspect_handle(fresh).map_err(|e| {
        let words = if let InTheWay::System(words) = e.refusal.cause {
            words
        } else {
            format!("{}: {}", e.refusal.name, e.refusal.sentence)
        };
        ("recovery_read", io::Error::other(words))
    })?;
    let (_, observed) = crate::append::split(view);
    if observed.project != state.project || observed.starting_snapshot != state.starting_snapshot {
        return Err((
            "recovery_identity",
            io::Error::other("The reopened project or its starting snapshot changed."),
        ));
    }
    Ok(observed)
}

#[allow(
    clippy::too_many_arguments,
    reason = "Recovery binds the path, locked handle, prior state, candidate and distinct failed steps."
)]
fn uncertain(
    path: &Path,
    file: &File,
    mut state: Box<CheckedState>,
    attempt: AttemptedAppend,
    initial: StepError,
    rollback: StepError,
) -> AppendFailure {
    let mut errors = vec![store_error(initial), store_error(rollback)];
    let observation = match rebuild(path, file, &state) {
        Ok(recovered) => {
            state = recovered;
            if state.report.state_at == Some(attempt.head) {
                "The attempted title change is visible."
            } else if state.report.captured_len == attempt.start
                && state.report.state_at == Some(state.starting_snapshot)
            {
                "The prior state is visible and no attempted tail was found."
            } else {
                "The attempted change could not be verified in the reopened file."
            }
        }
        Err(step) => {
            errors.push(store_error(step));
            "Fresh recovery failed. Showing the last checked state."
        }
    };
    let words = errors
        .iter()
        .map(|e| format!("{}: {}", e.operation, e.words))
        .collect::<Vec<_>>()
        .join(". ");
    let damage = state.report.warning.take().unwrap_or_default();
    state.report.warning = Some(format!("{words}. {observation} Showing record {}. Verified through byte {}. The attempted change's durability is uncertain. {damage}",
        state.report.state_at.map_or(0,|h|h.number), state.report.verified_end).trim_end().to_owned());
    let mut failure = AppendFailure::checked(
        RecordRefusal::WriteOutcomeUnknown,
        InTheWay::System(words),
        state,
    );
    failure.attempted = Some(attempt);
    failure.errors = errors;
    failure
}

#[allow(
    clippy::too_many_arguments,
    clippy::result_large_err,
    reason = "The one-shot commit owns the checked opening and returns the specified evidence-bearing public refusal."
)]
pub(crate) fn commit(
    path: &Path,
    mut file: File,
    state: Box<CheckedState>,
    body: &FieldValue,
    writes: Vec<DocumentWrite>,
    probe: &AppendProbe,
) -> Result<AppendOutcome, AppendFailure> {
    let mut bytes = Vec::new();
    let head = SealedRecord {
        number: 3,
        seal: crate::wire::append_part(&mut bytes, crate::wire::PartKind::Record, body),
    };
    let start = state.report.captured_len;
    let Some(end) = start.checked_add(crate::wire::to_count(bytes.len())) else {
        return Err(AppendFailure::checked(
            RecordRefusal::RecordTooLarge,
            InTheWay::Limit(LimitMet::RecordBytes.name()),
            state,
        ));
    };
    #[cfg(feature = "io-fault-tests")]
    if !probe.intervening_bytes.is_empty()
        && let Err(e) = file
            .seek(SeekFrom::End(0))
            .and_then(|_| file.write_all(&probe.intervening_bytes))
            .and_then(|()| file.sync_all())
    {
        return Err(disk(state, ("intervening_write", e)));
    }
    match file.metadata() {
        Ok(info) if info.len() != start => {
            return Err(AppendFailure::checked(
                RecordRefusal::ChangedElsewhere,
                InTheWay::None,
                state,
            ));
        }
        Ok(_) => (),
        Err(e) => return Err(disk(state, ("length", e))),
    }
    if let Err(e) = file.seek(SeekFrom::Start(start)) {
        return Err(disk(state, ("seek", e)));
    }
    let mut count = 0;
    if let Err(initial) = write_part(&mut file, &bytes, &mut count, probe) {
        let Some(written) = bytes.get(..count) else {
            return Err(AppendFailure::checked(WORKING.0, WORKING.1, state));
        };
        return match rollback(&mut file, start, written) {
            Ok(()) => Err(disk(state, initial)),
            Err(rollback) => Err(uncertain(
                path,
                &file,
                state,
                AttemptedAppend { head, start, end },
                initial,
                rollback,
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

#[cfg(test)]
mod tests;
