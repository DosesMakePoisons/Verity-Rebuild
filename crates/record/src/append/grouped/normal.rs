//! Rec 5. Join consecutive compatible writes without changing their order.
//! Used by: grouped admission.
use std::mem;
use verity_document::Write;

/// Input comes from successful consecutive Document operations. An edit can
/// bridge two previously separate runs, so retry after each successful join.
/// Used by: grouped admission.
pub(super) fn push(kept: &mut Vec<Write>, mut next: Write) {
    while !redundant(&next) {
        if !kept.last_mut().is_some_and(|last| join(last, &mut next)) {
            kept.push(next);
            return;
        }
        let Some(merged) = kept.pop() else { return };
        next = merged;
    }
}

/// Creation and removal must survive together if any other effect survives.
/// Used by: push.
fn redundant(write: &Write) -> bool {
    match write {
        Write::Own { earlier, new, .. } => earlier == new,
        Write::List { earlier, new, .. } => earlier == new,
        Write::Made(_) | Write::Removed(_) => false,
    }
}

/// Replace the left write only when it and the right write are joinable.
/// Used by: push.
fn join(left: &mut Write, right: &mut Write) -> bool {
    match (left, right) {
        (
            Write::Own { id, new, .. },
            Write::Own {
                id: other,
                new: latest,
                ..
            },
        ) if id == other => {
            mem::swap(new, latest);
            true
        }
        (
            Write::List {
                id,
                list,
                place,
                earlier,
                new,
            },
            Write::List {
                id: other,
                list: slot,
                place: at,
                earlier: removed,
                new: inserted,
            },
        ) if id == other && list == slot => {
            // The second splice is positioned in the output of the first.
            let prefix = place.saturating_sub(*at);
            let start = at.saturating_sub(*place);
            if prefix > removed.len() || start > new.len() {
                return false;
            }
            let overlap = removed
                .len()
                .saturating_sub(prefix)
                .min(new.len().saturating_sub(start));
            let end = start.saturating_add(overlap);
            new.splice(start..end, mem::take(inserted));
            // Keep only removals outside the first insertion. Reuse the
            // previous run when the second splice removes no outside items.
            if removed.len() != overlap {
                removed.splice(prefix..prefix.saturating_add(overlap), mem::take(earlier));
                mem::swap(earlier, removed);
            }
            *place = (*place).min(*at);
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests;
