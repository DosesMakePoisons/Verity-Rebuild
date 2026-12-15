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
    writes: Vec<Write>,
    reads: Vec<Identity>,
}

/// Apply in caller order including no-ops in the numbering. Drop the entire private
/// result when all touched rows have their original values, even after allocations.
/// Used by: grouped admission.
fn plan(before: &Document, commands: Vec<Change>) -> Result<Option<Plan>, Issue> {
    let mut next = before.clone();
    let mut writes = Vec::new();
    let mut reads = Vec::new();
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
            continue;
        };
        next = document;
        reads.extend(sources);
        for effect in effects {
            normal::push(&mut writes, effect);
        }
    }
    let changed = writes
        .iter()
        .map(crate::changes::owner)
        .any(|id| before.row(id) != next.row(id));
    Ok(changed.then_some(Plan {
        next,
        writes,
        reads,
    }))
}
