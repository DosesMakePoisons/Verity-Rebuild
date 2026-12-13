//! Admission for the single locked title append from an ordinary first save.
//! Used by: `append_title` callers in `tests/cases/title_append.rs`.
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
use verity_document::{Change, Direction, Document, Identity, Outcome, Own, ProjectStart, Write};

const MAX_RECORD_BYTES: u64 = 1_073_741_824;
// Rec 8 reserves a target whole and a possible time for undo or redo.
const UNDO_RESERVE: u64 = 17;
const MIN_SNAPSHOT_INTERVAL_BYTES: u64 = 65_536;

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

/// Require the three original rows, one actor, and the exact head and length that creation
/// would have produced. Extra parts rule out this first append.
/// Used by: `find_unsupported_start`.
fn is_ordinary_first_save(state: &CheckedState) -> bool {
    let snapshot = state.document.snapshot();
    let [project_row, docket_row, style_row] = snapshot.rows.as_slice() else {
        return false;
    };
    let (Own::Project(project), Own::Docket(docket), Own::Style(style)) =
        (&project_row.own, &docket_row.own, &style_row.own)
    else {
        return false;
    };
    let Ok(created) = Document::new(ProjectStart {
        project: project.clone(),
        docket: docket.clone(),
        style: style.clone(),
    }) else {
        return false;
    };
    if created.snapshot() != snapshot {
        return false;
    }
    let [first] = state.roll.as_slice() else {
        return false;
    };
    // Recreate the authentic ordinary image. Equality of its head checks both origin records
    // and their header link. Exact total length excludes extra sound parts anywhere.
    let expected =
        crate::write::initial_evidence(state.project, state.snapshot_time, first, &created);
    state.report.last_joined == Some(expected.head)
        && expected.head == state.starting_snapshot
        && state.report.verified_end == expected.byte_len
        && state.report.captured_len == expected.byte_len
}

/// Identify history outside the title writer's scope. Leave damage requiring the author's word
/// for the command check, where an unchanged title can still do nothing.
/// Used by: `judge`.
fn find_unsupported_start(state: &CheckedState) -> Option<NotYetBuilt> {
    if let Some(first) = &state.unsupported {
        return Some(NotYetBuilt::UnprovedHistory {
            first: Position {
                offset: first.offset,
                number: Some(first.head.number),
            },
        });
    }
    if !state.report.word_needed() && !is_ordinary_first_save(state) {
        return Some(NotYetBuilt::StartingFileRequired);
    }
    None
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
    state: &CheckedState,
    explicit: Vec<SourceName>,
    reads: Vec<Identity>,
) -> Result<Vec<SourceName>, Issue> {
    // A SetTitle Own changes no identities or list slots, so before and after have identical names.
    if let Some(bad) = explicit
        .iter()
        .find(|name| !is_valid_source(&state.document, **name))
    {
        return Err((RecordRefusal::NameNotFound, InTheWay::Source(*bad)));
    }
    if explicit.contains(&SourceName::WholeDocument) {
        return Ok(vec![SourceName::WholeDocument]);
    }
    let names: BTreeSet<_> = explicit
        .into_iter()
        .chain(reads.into_iter().map(SourceName::Thing))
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

/// Decide whether a title command needs a write, inspection only, or no action. Before
/// admitting a write, check its reversal and both snapshot sizes. Return the first refusal in
/// command order without changing the file.
/// Used by: `append_on`.
#[allow(
    clippy::too_many_lines,
    reason = "Keep the contract's refusal order visible in one linear operation."
)]
fn judge(state: &CheckedState, edit: TitleEdit) -> Result<Judgment, Issue> {
    if let Some(reason) = find_unsupported_start(state) {
        return Ok(Judgment::Inspect(reason));
    }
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
    if state.report.word_needed() {
        return Err((RecordRefusal::WordNeeded, InTheWay::None));
    }
    if !state.roll.iter().any(|actor| actor.identity == edit.actor) {
        return Err((RecordRefusal::UnknownActor, InTheWay::Actor(edit.actor)));
    }
    if edit
        .time
        .is_some_and(|time| !(0..=MAX_NUMBER).contains(&time))
    {
        return Err((
            RecordRefusal::TimeNotAllowed,
            InTheWay::Limit(LimitMet::Time.name()),
        ));
    }
    check_given(&edit.given)?;
    let names = collect_source_names(state, edit.worked_from, reads)?;
    let readable = edit.given.is_empty() && names == [SourceName::Thing(Identity::PROJECT)];
    let body = append_wire::change(state, edit.actor, edit.time, &writes, edit.given, names)
        .ok_or(WORKING)?;
    let bytes = change_size(append_wire::encoded_size(&body))?;
    let prior = next
        .replay(&writes, Direction::Backward)
        .map_err(|_| WORKING)?;
    if prior.snapshot() != state.document.snapshot() {
        return Err(WORKING);
    }
    for document in [&next, &prior] {
        check_snapshot(append_wire::snapshot_size(state, document))?;
    }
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
/// Returns the complete originating refusal, opening evidence and any unresolved storage evidence.
/// Used by: `title_append::process_entry`.
pub fn append_title(path: &Path, edit: TitleEdit) -> Result<AppendOutcome, RecordError> {
    append_on(&mut crate::disk::LocalDisk, path, edit)
}

/// Keep the same disk and claimed handle through inspection and commit.
/// Used by: `append_title`.
pub(crate) fn append_on(
    disk: &mut impl crate::disk::Disk,
    path: &Path,
    edit: TitleEdit,
) -> Result<AppendOutcome, RecordError> {
    let file = disk.lock(path)?;
    let (file, state) = split(crate::inspect::inspect_handle(disk, file)?);
    match judge(&state, edit) {
        Err((name, cause)) => Err(RecordError::checked(name, cause, state)),
        Ok(Judgment::Nothing) => Ok(AppendOutcome::NothingToAdd {
            head: state
                .report
                .state_at
                .ok_or_else(|| RecordError::record(WORKING.0, WORKING.1).reported(&state.report))?,
        }),
        Ok(Judgment::Inspect(reason)) => Ok(AppendOutcome::InspectionOnly { reason, state }),
        Ok(Judgment::Append { body, writes }) => {
            append_io::commit(path, file, state, &body, writes, disk)
        }
    }
}

#[cfg(test)]
mod tests;
