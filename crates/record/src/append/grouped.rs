//! Ordered Document evidence for a single grouped change.
//! Used by: grouped writer checks.
mod encoding;
mod normal;
#[cfg(test)]
mod tests;

use super::{InTheWay, Issue, RecordRefusal};
use verity_document::{Change, Document, Identity, Outcome, Write};

/// Complete effects before metadata checks. No intermediate state escapes on failure.
/// Used by: grouped admission.
struct Plan {
    next: Document,
    writes: Vec<normal::Step>,
    reads: Vec<Identity>,
}

/// Apply in caller order including no-ops in the numbering. Drop the entire private
/// result when all touched rows have their original values, even after allocations.
/// Used by: grouped admission.
fn plan(
    before: &Document,
    commands: Vec<Change>,
    mut observe: impl FnMut(&[Write], &[Identity]),
) -> Result<Option<Plan>, Issue> {
    let mut next = before.clone();
    let mut writes = Vec::new();
    let mut reads = Vec::new();
    let mut project = None;
    for (index, command) in commands.into_iter().enumerate() {
        let outcome = next.apply(command).map_err(|refusal| {
            (
                RecordRefusal::ChangeRefused,
                InTheWay::Change {
                    command: index.saturating_add(1),
                    refusal,
                },
            )
        })?;
        let Outcome::Done(document, effects, sources) = outcome else {
            observe(&[], &[]);
            continue;
        };
        observe(&effects, &sources);
        next = document;
        reads.extend(sources);
        for effect in effects {
            normal::push(&mut writes, normal::Step::capture(effect, &mut project));
        }
    }
    let changed = writes
        .iter()
        .map(normal::Step::owner)
        .any(|id| before.row(id) != next.row(id));
    Ok(changed.then_some(Plan {
        next,
        writes,
        reads,
    }))
}

/// Admit a first grouped change only when its exact effects pass the existing reader.
/// Used by: locked append and read-only trial.
pub(super) fn judge(
    state: &crate::CheckedState,
    edit: crate::GroupEdit,
    observe: impl FnMut(&[Write], &[Identity]),
) -> Result<super::Judgment, Issue> {
    use super::{Judgment, NotYetBuilt, append_wire};
    let original = match super::find_unsupported_start(state) {
        Ok(size) => size,
        Err(limit) => return Ok(Judgment::Inspect(limit)),
    };
    let Some(Plan {
        next,
        writes,
        reads,
    }) = plan(&state.document, edit.commands, observe)?
    else {
        return Ok(Judgment::Nothing);
    };
    let original = original.ok_or((RecordRefusal::WordNeeded, InTheWay::None))?;
    super::check_author(state, edit.actor, edit.time)?;
    let names = super::collect_source_names(&state.document, &next, edit.worked_from, reads)?;
    if writes
        .iter()
        .any(|step| matches!(step, normal::Step::Other(Write::Made(row)) if matches!(row.own, verity_document::Own::Asset { .. })))
    {
        return Ok(Judgment::Inspect(NotYetBuilt::AssetRegistration));
    }
    let Some((body, writes)) = encoding::prepare(state, (edit.actor, edit.time), names, writes)?
    else {
        return Ok(Judgment::Inspect(NotYetBuilt::CheckpointOutsidePilot));
    };
    encoding::verify(&state.document, &next, &writes, &body)?;
    // The pilot starts at the ordinary three-row snapshot. Count a time even
    // when the actual change is untimed, as for the previous reachable state.
    let actor = state.roll.first().ok_or(super::WORKING)?;
    let size =
        crate::write::initial_evidence(state.project, Some(0), actor, &next).map(|(_, size)| size);
    super::check_snapshot(size)?;
    super::check_snapshot(append_wire::timed_size(original, state.snapshot_time))?;
    Ok(Judgment::Append { body, writes })
}
