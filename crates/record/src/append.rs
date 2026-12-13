//! Admission for the single locked title append from an ordinary first save.
//! Used by: `append_title` callers in `tests/cases/title_append.rs`.
use crate::RecordRefusal;
use crate::journal::{Issue, MAX_GIVEN_BYTES, MAX_GIVEN_ITEMS, WORKING};
use crate::refusal::LimitMet;
use crate::types::{MAX_NUMBER, valid_name};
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

fn ordinary(state: &CheckedState) -> bool {
    let snapshot = state.document.snapshot();
    let [p, d, s] = snapshot.rows.as_slice() else {
        return false;
    };
    let (Own::Project(project), Own::Docket(docket), Own::Style(style)) = (&p.own, &d.own, &s.own)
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

fn boundary(state: &CheckedState) -> Option<NotYetBuilt> {
    if let Some(first) = &state.unsupported {
        return Some(NotYetBuilt::UnprovedHistory {
            first: Position {
                offset: first.offset,
                number: Some(first.head.number),
            },
        });
    }
    if state.report.findings.is_empty() && !ordinary(state) {
        return Some(NotYetBuilt::StartingFileRequired);
    }
    None
}

fn valid_source(doc: &Document, source: SourceName) -> bool {
    match source {
        SourceName::WholeDocument => true,
        SourceName::Thing(id) => doc.row(id).is_some(),
        SourceName::List(id, list) => doc.row(id).is_some_and(|row| match list.get() {
            1 => matches!(row.own, Own::Project(_) | Own::Docket(_) | Own::Page(_)),
            2 => matches!(row.own, Own::Docket(_)),
            _ => false,
        }),
    }
}

fn names(
    state: &CheckedState,
    explicit: Vec<SourceName>,
    reads: Vec<Identity>,
) -> Result<Vec<SourceName>, Issue> {
    // A SetTitle Own changes no identities or list slots, so before and after have identical names.
    if let Some(bad) = explicit
        .iter()
        .find(|name| !valid_source(&state.document, **name))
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
        if !valid_name(label) || !labels.insert(label) {
            return Err(fail(LimitMet::Label.name()));
        }
    }
    Ok(())
}

fn change_size(size: Option<u64>) -> Result<u64, Issue> {
    size.filter(|&n| n <= MAX_RECORD_BYTES - UNDO_RESERVE)
        .ok_or((
            RecordRefusal::RecordTooLarge,
            InTheWay::Limit(LimitMet::RecordBytes.name()),
        ))
}

fn check_snapshot(size: Option<u64>) -> Result<(), Issue> {
    if size.is_none_or(|n| n > MAX_RECORD_BYTES) {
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

#[allow(
    clippy::too_many_lines,
    reason = "Keep the contract's refusal order visible in one linear operation."
)]
fn judge(state: &CheckedState, edit: TitleEdit) -> Result<Judgment, Issue> {
    if let Some(reason) = boundary(state) {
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
    if !state.report.findings.is_empty() {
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
    let names = names(state, edit.worked_from, reads)?;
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
    for doc in [&next, &prior] {
        check_snapshot(append_wire::snapshot_size(state, doc))?;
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

/// Append using the supplied disk for this call.
/// # Errors
/// Returns the same evidence as `append_title`.
/// Used by: `tests/cases/title_append.rs` and `tests/cases/append_recovery.rs.`
#[cfg_attr(
    not(feature = "io-fault-tests"),
    allow(
        unreachable_pub,
        reason = "Only the test support module exports this entry point."
    )
)]
pub fn append_on(
    disk: &mut impl crate::disk::Disk,
    path: &Path,
    edit: TitleEdit,
) -> Result<AppendOutcome, RecordError> {
    let file = disk.lock(path)?;
    let (file, state) = split(crate::inspect::inspect_handle(file)?);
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
