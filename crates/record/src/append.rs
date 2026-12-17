//! Admission for a locked append to a checked ordinary history.
//! Used by: `append_title` callers in `tests/cases/title_append.rs`.
mod grouped;
pub(crate) mod trial;
use crate::RecordRefusal;
use crate::journal::{Issue, MAX_GIVEN_BYTES, MAX_GIVEN_ITEMS, WORKING};
use crate::project::ThingKind;
use crate::refusal::LimitMet;
use crate::types::{MAX_NUMBER, is_valid_name};
use crate::{
    AppendOutcome, CheckedState, InTheWay, Inspection, NotYetBuilt, Position, RecordError,
    SourceName, TitleEdit, append_io, append_wire,
};
use std::{collections::BTreeSet, fs::File, path::Path};
use verity_document::{Change, Direction, Document, Identity, Outcome, Write};

const MAX_RECORD_BYTES: u64 = 1_073_741_824;
// Rec 8 reserves a target whole and a possible time for undo or redo.
const UNDO_RESERVE: u64 = 17;
const MIN_SNAPSHOT_INTERVAL_BYTES: u64 = 65_536;

/// Snp 4 counts the complete snapshot part, including its frame.
/// Used by: grouped admission and replay.
pub(crate) fn interval(size: u64) -> u64 {
    let part = size.saturating_add(crate::wire::to_count(crate::wire::PART_OVERHEAD));
    MIN_SNAPSHOT_INTERVAL_BYTES.max(part.saturating_mul(2))
}

/// Keep the open handle with the writer and move the checked revision and its evidence into a
/// state that can outlive the lock.
/// Used by: `append_on`, `append_io::rebuild`.
pub(crate) fn split(inspection: Inspection) -> (File, Box<CheckedState>) {
    (
        inspection.file,
        Box::new(CheckedState {
            project: inspection.project,
            document: inspection.document,
            roll: inspection.roll,
            starting_snapshot: inspection.starting_snapshot,
            snapshot_time: inspection.snapshot_time,
            report: inspection.report,
            unsupported: inspection.unsupported,
        }),
    )
}

/// Borrow the three starting identities and check the entire revision against fresh creation.
/// The reconstructed seal and extent authenticate both starting records and exclude extra parts.
/// Used by: `find_unsupported_start`.
fn ordinary_snapshot_bytes(state: &CheckedState) -> Option<u64> {
    let [first] = state.roll.as_slice() else {
        return None;
    };
    let (expected, size) =
        crate::write::ordinary_start(&state.document, state.project, state.snapshot_time, first)?;
    (state.report.last_joined == Some(expected.head)
        && expected.head == state.starting_snapshot
        && state.report.verified_end == expected.byte_len
        && state.report.captured_len == expected.byte_len)
        .then_some(size)
}

/// Identify history outside the title writer's scope. Leave damage requiring the author's word
/// for the command check, where an unchanged title can still do nothing.
/// Used by: `judge`.
fn find_unsupported_start(state: &CheckedState) -> Result<Option<u64>, NotYetBuilt> {
    if let Some(first) = &state.unsupported {
        return Err(NotYetBuilt::UnprovedHistory {
            first: Position {
                offset: first.offset,
                number: Some(first.head.number),
            },
        });
    }
    if state.report.word_needed() {
        return Ok(None);
    }
    ordinary_snapshot_bytes(state)
        .map(Some)
        .ok_or(NotYetBuilt::StartingFileRequired)
}

/// A thing must exist and a named list must belong to its kind. The whole document is always a
/// valid source.
/// Used by: `collect_source_names`.
fn is_valid_source(document: &Document, source: SourceName) -> bool {
    match source {
        SourceName::WholeDocument => true,
        SourceName::Thing(id) => document.row(id).is_some(),
        SourceName::List(id, list) => document
            .row(id)
            .is_some_and(|row| ThingKind::of(&row.own).has_list(i64::from(list.get()))),
    }
}

/// Reject an unknown explicit source before reducing the list. Merge the command's reads in
/// saved order, dropping duplicates and names covered by a wider source.
/// Used by: `judge`.
fn collect_source_names(
    before: &Document,
    after: &Document,
    explicit: Vec<SourceName>,
    reads: Vec<Identity>,
) -> Result<Vec<SourceName>, Issue> {
    // Validate against either boundary before omitting creations and removals.
    if let Some(bad) = explicit
        .iter()
        .find(|name| !is_valid_source(before, **name) && !is_valid_source(after, **name))
    {
        return Err((RecordRefusal::NameNotFound, InTheWay::Source(*bad)));
    }
    if explicit.contains(&SourceName::WholeDocument) {
        return Ok(vec![SourceName::WholeDocument]);
    }
    let names: BTreeSet<_> = explicit
        .into_iter()
        .chain(reads.into_iter().map(SourceName::Thing))
        .filter(|name| is_valid_source(before, *name) && is_valid_source(after, *name))
        .collect();
    let mut kept: Vec<_> = names.iter().copied().filter(|name|
        !matches!(name, SourceName::List(id, _) if names.contains(&SourceName::Thing(*id)))).collect();
    kept.sort_by_key(|name| match name {
        SourceName::Thing(id) => (id.value(), 0),
        SourceName::List(id, list) => (id.value(), list.get()),
        SourceName::WholeDocument => (0, 0),
    });
    Ok(kept)
}

/// Refuse too many inputs first. For each input, check its byte limit before checking the
/// spelling and uniqueness of its label.
/// Used by: `judge`.
fn check_given(items: &[(String, Vec<u8>)]) -> Result<(), Issue> {
    let fail = |limit| (RecordRefusal::GivenNotAllowed, InTheWay::Limit(limit));
    if items.len() > MAX_GIVEN_ITEMS {
        return Err(fail(LimitMet::GivenItems.name()));
    }
    let mut labels = BTreeSet::new();
    for (label, bytes) in items {
        if bytes.len() > MAX_GIVEN_BYTES {
            return Err(fail(LimitMet::GivenBytes.name()));
        }
        if !is_valid_name(label) || !labels.insert(label) {
            return Err(fail(LimitMet::Label.name()));
        }
    }
    Ok(())
}

/// Rec 8 reserves space for undo. Refuse an oversized or unmeasurable change before any file
/// write.
/// Used by: `judge`.
fn change_size(size: Option<u64>) -> Result<u64, Issue> {
    size.filter(|&bytes| bytes <= MAX_RECORD_BYTES - UNDO_RESERVE)
        .ok_or((
            RecordRefusal::RecordTooLarge,
            InTheWay::Limit(LimitMet::RecordBytes.name()),
        ))
}

/// A snapshot can use the whole record allowance. Refuse a size overflow as well as a measured
/// excess.
/// Used by: `judge`.
fn check_snapshot(size: Option<u64>) -> Result<(), Issue> {
    if size.is_none_or(|bytes| bytes > MAX_RECORD_BYTES) {
        return Err((
            RecordRefusal::StateTooLarge,
            InTheWay::Limit(LimitMet::RecordBytes.name()),
        ));
    }
    Ok(())
}

enum Judgment {
    Nothing,
    Inspect(NotYetBuilt),
    Append {
        body: crate::FieldValue,
        writes: Vec<Write>,
    },
}

/// Both forms share revision checks and the same publication path.
/// Used by: admission and writer locking.
enum Request {
    Title(TitleEdit),
    Group(crate::GroupEdit),
}

impl Request {
    /// The exact seal the caller reviewed.
    /// Used by: admission and unchanged answers.
    fn expected(&self) -> crate::SealedRecord {
        match self {
            Self::Title(edit) => edit.expected,
            Self::Group(edit) => edit.expected,
        }
    }
}

/// Compare the author's revision before command validation. A reviewed request
/// also binds the project and opening evidence. The writer still holds its lock.
/// Used by: both the read-only trial and the actual append.
fn admit(
    (state, remaining): (&CheckedState, Option<u64>),
    edit: Request,
    basis: Option<trial::EditBasis<'_>>,
    observe: impl FnMut(&[Write], &[Identity]),
) -> Result<Judgment, Issue> {
    if state.report.state_at != Some(edit.expected())
        || basis.is_some_and(|base| base.project != state.project || base.report != &state.report)
    {
        return Err((RecordRefusal::ChangedElsewhere, InTheWay::None));
    }
    match edit {
        Request::Title(edit) => judge(state, edit),
        Request::Group(edit) => grouped::judge(state, edit, remaining, observe),
    }
}

/// Check actor and time after the no-op and damage decisions.
/// Used by: both writer forms.
fn check_author(state: &CheckedState, actor: u64, time: Option<i64>) -> Result<(), Issue> {
    if !state.roll.iter().any(|entry| entry.identity == actor) {
        return Err((RecordRefusal::UnknownActor, InTheWay::Actor(actor)));
    }
    if time.is_some_and(|time| !(0..=MAX_NUMBER).contains(&time)) {
        return Err((
            RecordRefusal::TimeNotAllowed,
            InTheWay::Limit(LimitMet::Time.name()),
        ));
    }
    Ok(())
}

/// Decide whether a title command needs a write, inspection only, or no action. Before
/// admitting a write, check its reversal and both snapshot sizes. Return the first refusal in
/// command order without changing the file.
/// Used by: `admit`.
#[allow(
    clippy::too_many_lines,
    reason = "Keep the contract's refusal order visible in one linear operation."
)]
fn judge(state: &CheckedState, edit: TitleEdit) -> Result<Judgment, Issue> {
    let original = match find_unsupported_start(state) {
        Ok(size) => size,
        Err(reason) => return Ok(Judgment::Inspect(reason)),
    };
    let result = state
        .document
        .apply(Change::SetTitle(edit.title))
        .map_err(|refusal| {
            (
                RecordRefusal::ChangeRefused,
                InTheWay::Change {
                    command: 1,
                    refusal,
                },
            )
        })?;
    let Outcome::Done(next, writes, reads) = result else {
        return Ok(Judgment::Nothing);
    };
    let original = original.ok_or((RecordRefusal::WordNeeded, InTheWay::None))?;
    check_author(state, edit.actor, edit.time)?;
    check_given(&edit.given)?;
    let names = collect_source_names(&state.document, &next, edit.worked_from, reads)?;
    let readable = edit.given.is_empty() && names == [SourceName::Thing(Identity::PROJECT)];
    let body = append_wire::change(state, edit.actor, edit.time, &writes, edit.given, names)
        .ok_or(WORKING)?;
    let bytes = change_size(append_wire::encoded_size(&body))?;
    let prior = next
        .replay(&writes, Direction::Backward)
        .map_err(|_| WORKING)?;
    if prior != state.document {
        return Err(WORKING);
    }
    let previous = append_wire::timed_size(original, state.snapshot_time);
    check_snapshot(append_wire::title_size(previous, &writes))?;
    check_snapshot(previous)?;
    let part_len = bytes
        .checked_add(crate::wire::to_count(crate::wire::PART_OVERHEAD))
        .ok_or(WORKING)?;
    if part_len >= MIN_SNAPSHOT_INTERVAL_BYTES {
        return Ok(Judgment::Inspect(NotYetBuilt::CheckpointOutsidePilot));
    }
    if !readable {
        return Ok(Judgment::Inspect(NotYetBuilt::MetadataOutsideReader));
    }
    Ok(Judgment::Append { body, writes })
}

/// Open the existing file under its exclusive OS lock, judge one title command, append and finish.
/// # Errors
/// Refuses a stale revision before judgment. Preserves opening evidence and any unresolved storage errors.
/// Used by: `title_append::process_entry`.
pub fn append_title(path: &Path, edit: TitleEdit) -> Result<AppendOutcome, RecordError> {
    append_on(&mut crate::disk::LocalDisk, path, edit)
}

/// Preserve the original seal-only entry point for existing callers.
/// Used by: `append_title`.
pub(crate) fn append_on(
    disk: &mut impl crate::disk::Disk,
    path: &Path,
    edit: TitleEdit,
) -> Result<AppendOutcome, RecordError> {
    append_checked(disk, path, Request::Title(edit), None)
}

/// Keep the claimed file through inspection, verification and commit.
/// Used by: ordinary append and append with reviewed opening evidence.
fn append_checked(
    disk: &mut impl crate::disk::Disk,
    path: &Path,
    edit: Request,
    basis: Option<trial::EditBasis<'_>>,
) -> Result<AppendOutcome, RecordError> {
    locked(disk, path, edit, basis)?.finish(disk)
}

/// Keep the opening, decision and original handle together until the last check.
/// Used by: the ordinary and reviewed append paths.
struct Locked<'a> {
    path: &'a Path,
    file: File,
    state: Box<CheckedState>,
    head: crate::SealedRecord,
    judgment: Judgment,
}

/// Admission always uses the current locked file. No caller code runs here.
/// Used by: the ordinary and reviewed append paths.
fn locked<'a>(
    disk: &mut impl crate::disk::Disk,
    path: &'a Path,
    edit: Request,
    basis: Option<trial::EditBasis<'_>>,
) -> Result<Locked<'a>, RecordError> {
    let file = disk.lock(path)?;
    let view = crate::inspect::inspect_handle(disk, file)?;
    let remaining = view.remaining;
    let (file, state) = split(view);
    let head = edit.expected();
    let judgment = match admit((&state, remaining), edit, basis, |_, _| {}) {
        Ok(decision) => decision,
        Err((name, cause)) => return Err(RecordError::checked(name, cause, state)),
    };
    Ok(Locked {
        path,
        file,
        state,
        head,
        judgment,
    })
}

impl Locked<'_> {
    /// Used by: the ordinary and reviewed append paths.
    fn finish(self, disk: &mut impl crate::disk::Disk) -> Result<AppendOutcome, RecordError> {
        let Self {
            path,
            file,
            state,
            head,
            judgment,
        } = self;
        match judgment {
            Judgment::Nothing => Ok(AppendOutcome::NothingToAdd { head, state }),
            Judgment::Inspect(reason) => Ok(AppendOutcome::InspectionOnly { reason, state }),
            Judgment::Append { body, writes } => {
                append_io::commit(path, file, state, &body, writes, disk)
            }
        }
    }
}

pub(crate) fn initial_remaining(state: &CheckedState) -> Option<u64> {
    ordinary_snapshot_bytes(state).map(interval)
}

pub(crate) enum SessionAdmission {
    Nothing,
    Inspect(NotYetBuilt),
    Append {
        body: crate::FieldValue,
        writes: Vec<Write>,
        next_document: Document,
    },
}

/// Admit a grouped edit against an already-locked in-memory `RecordSession` without re-opening.
pub(crate) fn admit_group_for_session(
    state: &CheckedState,
    remaining: Option<u64>,
    edit: crate::GroupEdit,
) -> Result<SessionAdmission, Issue> {
    let judgment = admit((state, remaining), Request::Group(edit), None, |_, _| {})?;
    match judgment {
        Judgment::Nothing => Ok(SessionAdmission::Nothing),
        Judgment::Inspect(reason) => Ok(SessionAdmission::Inspect(reason)),
        Judgment::Append { body, writes } => {
            let next_document = state
                .document
                .replay(&writes, Direction::Forward)
                .map_err(|_| WORKING)?;
            Ok(SessionAdmission::Append {
                body,
                writes,
                next_document,
            })
        }
    }
}

#[cfg(test)]
mod tests;
