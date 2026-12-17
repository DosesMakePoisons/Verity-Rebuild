//! Rec 5. Join consecutive compatible writes without changing their order.
//! Used by: grouped admission.
use std::{mem, rc::Rc};
use verity_document::{Identity, Own, ProjectFacts, Write};

type Fields = [Rc<str>; 3];

/// A language change repeats the entire title and author twice. Keep the
/// unchanged text shared until we know the record can fit.
/// Used by: plan.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Step {
    Project(Fields, Fields),
    Other(Box<Write>),
}

/// Reuse the last value of each unchanged field across intervening edits.
/// Used by: push.
fn share(old: Option<&Fields>, facts: ProjectFacts) -> Fields {
    let ProjectFacts {
        title,
        author,
        language,
    } = facts;
    let mut previous = old.into_iter().flatten();
    [title, author, language].map(|text| match previous.next() {
        Some(prior) if **prior == text => Rc::clone(prior),
        _ => Rc::from(text),
    })
}

impl Step {
    /// Only Document can supply these effects. The preceding project change
    /// supplies the exact opening facts of the next, even across other rows.
    /// Used by: plan.
    pub(super) fn capture(write: Write, last: &mut Option<Fields>) -> Self {
        let Write::Own {
            id: Identity::PROJECT,
            earlier: Own::Project(before),
            new: Own::Project(after),
        } = write
        else {
            return Self::Other(Box::new(write));
        };
        let prior = last.take().unwrap_or_else(|| share(None, before));
        let next = share(Some(&prior), after);
        *last = Some(next.clone());
        Self::Project(prior, next)
    }

    /// Used by: whole-group cancellation.
    pub(super) fn owner(&self) -> Identity {
        match self {
            Self::Project(..) => Identity::PROJECT,
            Self::Other(w) => crate::changes::owner(w),
        }
    }

    /// Expand just one write for the existing encoder.
    /// Used by: grouped encoding.
    pub(super) fn expand(self) -> Write {
        let project = |[title, author, language]: Fields| {
            Own::Project(ProjectFacts {
                title: title.to_string(),
                author: author.to_string(),
                language: language.to_string(),
            })
        };
        match self {
            Self::Project(before, after) => Write::Own {
                id: Identity::PROJECT,
                earlier: project(before),
                new: project(after),
            },
            Self::Other(write) => *write,
        }
    }
}

/// Input comes from successful consecutive Document operations. An edit can
/// bridge two previously separate runs, so retry after each successful join.
/// Used by: grouped admission.
pub(super) fn push(kept: &mut Vec<Step>, mut next: Step) {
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
fn redundant(step: &Step) -> bool {
    let write = match step {
        Step::Project(old, new) => return old == new,
        Step::Other(w) => w.as_ref(),
    };
    match write {
        Write::Own { earlier, new, .. } => earlier == new,
        Write::List { earlier, new, .. } => earlier == new,
        Write::Made(_) | Write::Removed(_) => false,
    }
}

/// Replace the left write only when it and the right write are joinable.
/// Used by: push.
fn join(left: &mut Step, right: &mut Step) -> bool {
    match (left, right) {
        (Step::Project(_, new), Step::Project(_, latest)) => {
            mem::swap(new, latest);
            true
        }
        (Step::Other(left), Step::Other(right)) => join_writes(left, right),
        _ => false,
    }
}

/// Used by: join.
fn join_writes(left: &mut Write, right: &mut Write) -> bool {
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
