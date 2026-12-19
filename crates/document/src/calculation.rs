//! Private, bounded value trials. No journal writes or project allocations.
//! Used by: Studio's Docket fragment reader and live value editor.
mod number;
mod series;
use crate::Identity;
pub use number::{Amount, Quantity, Unit};
pub use series::{Sample, Series, SeriesError};
use std::collections::{BTreeMap, BTreeSet};

/// Exact binary arithmetic. Used by: Studio's expression reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    /// Sum of like units. Used by: formulas.
    Add,
    /// Difference of like units. Used by: formulas.
    Subtract,
    /// Product. Used by: formulas.
    Multiply,
    /// Exact quotient. Used by: formulas.
    Divide,
}

/// One instruction in evaluation order. References carry identity alone.
/// Used by: Studio's resolver and the private calculation plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Push an exact input. Used by: values and formulas.
    Literal(Quantity),
    /// Read an earlier result. Used by: resolved references.
    Read(Identity),
    /// Consume two operands. Used by: binary expressions.
    Pair(Operation),
    /// Change the sign. Used by: negative expressions.
    Negate,
    /// Exact conversion. Used by: ratio calls.
    Ratio,
    /// Multiply the operand by itself. Used by: pressure formulas.
    Square,
}

/// Definition keyed by its source identity in a trial.
/// Used by: Studio's resolver.
#[derive(Debug, Clone)]
pub enum Definition {
    /// Editable input. Used by: live fields.
    Input(Quantity),
    /// Pure expression with an optional unit check. Used by: computed fields.
    Formula(Vec<Step>, Option<Unit>),
}

/// Cause of a refused trial. Used by: Studio's source diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// No matching declaration. Used by: graph validation.
    Missing,
    /// Closed path, including the repeated end. Used by: cycle reports.
    Cycle(Vec<Identity>),
    /// Only inputs accept replacements. Used by: live fields.
    Computed,
    /// Incompatible dimensions. Used by: arithmetic and target checks.
    Unit,
    /// Explicit ratio conversion needed. Used by: fraction operations.
    Conversion,
    /// Zero divisor. Used by: quotient checks.
    Zero,
    /// Numeric or unit capacity exceeded. Used by: exact operations.
    Range,
    /// Invalid operand count. Used by: expression validation.
    Operands,
}

/// A failed expression and its instruction, if available.
/// Used by: Studio's source map.
#[derive(Debug)]
pub struct Issue {
    /// Affected declaration. Used by: draft diagnostics.
    pub id: Identity,
    /// Zero-based instruction offset. Used by: draft diagnostics.
    pub step: Option<usize>,
    /// Named cause. Used by: draft diagnostics.
    pub problem: Problem,
}

type Values = BTreeMap<Identity, Quantity>;
type Links = BTreeMap<Identity, BTreeSet<Identity>>;

/// One consistent set of definitions, links and answers.
/// Used by: Studio's private previews and comparison cases.
#[derive(Debug, Clone)]
pub struct Trial {
    scope: std::sync::Arc<()>,
    definitions: BTreeMap<Identity, Definition>,
    users: Links,
    order: Vec<Identity>,
    values: Values,
    evaluated: Vec<Identity>,
}

impl Trial {
    /// Check links and cycles before calculating in dependency order.
    /// Used by: Studio's initial and fresh comparison reads.
    /// # Errors
    /// Refuses missing inputs, cycles, ill-formed formulas and inexact operations.
    pub fn new(definitions: BTreeMap<Identity, Definition>) -> Result<Self, Issue> {
        let (pending, users) = links(&definitions);
        let order = schedule(pending, &users)?;
        let mut trial = Self {
            scope: std::sync::Arc::new(()),
            definitions,
            users,
            order,
            values: Values::new(),
            evaluated: Vec::new(),
        };
        evaluate(&mut trial)?;
        Ok(trial)
    }

    /// Preview one scalar replacement, retaining units and unrelated results.
    /// Used by: Studio's visual and numeric controls.
    /// # Errors
    /// Refuses missing or computed targets and any failed dependent. The base is unchanged.
    pub fn replace(&self, id: Identity, amount: Amount) -> Result<Self, Issue> {
        let mut next = self.clone();
        next.evaluated.clear();
        let field = next.definitions.get_mut(&id).ok_or_else(|| missing(id))?;
        let Definition::Input(input) = field else {
            return Err(Issue {
                id,
                step: None,
                problem: Problem::Computed,
            });
        };
        if input.amount == amount {
            return Ok(next);
        }
        input.amount = amount;
        next.values.insert(id, *input);
        update(self, &mut next, id)?;
        Ok(next)
    }

    /// Read a checked answer. Used by: linked displays.
    pub fn get(&self, id: Identity) -> Option<Quantity> {
        self.values.get(&id).copied()
    }

    /// Formulas recalculated by the last operation, in order.
    /// Used by: incremental replay comparisons.
    pub fn evaluated(&self) -> &[Identity] {
        &self.evaluated
    }
}

fn link(id: Identity, steps: &[Step], needs: &mut BTreeSet<Identity>, users: &mut Links) {
    for step in steps {
        if let Step::Read(other) = step {
            needs.insert(*other);
            users.entry(*other).or_default().insert(id);
        }
    }
}

fn missing(id: Identity) -> Issue {
    Issue {
        id,
        step: None,
        problem: Problem::Missing,
    }
}

fn schedule(mut pending: Links, users: &Links) -> Result<Vec<Identity>, Issue> {
    if let Some(&id) = users.keys().find(|k| !pending.contains_key(k)) {
        return Err(missing(id));
    }
    let mut ready: BTreeSet<_> = pending
        .iter()
        .filter(|(_, needs)| needs.is_empty())
        .map(|(&id, _)| id)
        .collect();
    let mut order = Vec::new();
    while let Some(key) = ready.pop_first() {
        pending.remove(&key);
        order.push(key);
        for user in users.get(&key).into_iter().flatten() {
            let needs = pending.get_mut(user).ok_or_else(|| missing(*user))?;
            needs.remove(&key);
            ready.extend(needs.is_empty().then_some(*user));
        }
    }
    if let Some(&start) = pending.keys().next() {
        return Err(cycle(start, &pending));
    }
    Ok(order)
}

fn cycle(mut id: Identity, pending: &Links) -> Issue {
    let mut at = BTreeMap::new();
    let mut path = Vec::new();
    loop {
        let seen = at.insert(id, path.len());
        path.push(id);
        if let Some(first) = seen {
            return Issue {
                id,
                step: None,
                problem: Problem::Cycle(path.split_off(first)),
            };
        }
        let Some(&next) = pending.get(&id).and_then(BTreeSet::first) else {
            return missing(id);
        };
        id = next;
    }
}

fn calculate(
    id: Identity,
    steps: &[Step],
    unit: Option<Unit>,
    values: &Values,
) -> Result<Quantity, Issue> {
    let mut stack = Vec::new();
    for (index, &step) in steps.iter().enumerate() {
        let answer = apply(step, &mut stack, values).map_err(|problem| Issue {
            id,
            step: Some(index),
            problem,
        })?;
        stack.push(answer);
    }
    let [result] = stack.as_slice() else {
        return Err(Issue {
            id,
            step: None,
            problem: Problem::Operands,
        });
    };
    if unit.is_some_and(|u| u != result.unit) {
        return Err(Issue {
            id,
            step: None,
            problem: Problem::Unit,
        });
    }
    Ok(*result)
}

fn apply(step: Step, stack: &mut Vec<Quantity>, values: &Values) -> Result<Quantity, Problem> {
    let mut pop = || stack.pop().ok_or(Problem::Operands);
    match step {
        Step::Literal(q) => Ok(q),
        Step::Read(id) => values.get(&id).copied().ok_or(Problem::Missing),
        Step::Negate => Ok(pop()?.negate()),
        Step::Ratio => pop()?.convert(),
        Step::Square => {
            let q = pop()?;
            q.pair(q, Operation::Multiply)
        }
        Step::Pair(op) => {
            let rhs = pop()?;
            pop()?.pair(rhs, op)
        }
    }
}

fn links(definitions: &BTreeMap<Identity, Definition>) -> (Links, Links) {
    let mut pending = Links::new();
    let mut users = Links::new();
    for (&id, definition) in definitions {
        let needs = pending.entry(id).or_default();
        if let Definition::Formula(steps, _) = definition {
            link(id, steps, needs, &mut users);
        }
    }
    (pending, users)
}
fn evaluate(trial: &mut Trial) -> Result<(), Issue> {
    for &id in &trial.order {
        let Some(definition) = trial.definitions.get(&id) else {
            return Err(missing(id));
        };
        let value = match definition {
            Definition::Input(q) => *q,
            Definition::Formula(steps, unit) => {
                trial.evaluated.push(id);
                calculate(id, steps, *unit, &trial.values)?
            }
        };
        trial.values.insert(id, value);
    }
    Ok(())
}
fn update(base: &Trial, next: &mut Trial, id: Identity) -> Result<(), Issue> {
    let mut dirty = base.users.get(&id).cloned().unwrap_or_default();
    for &key in &base.order {
        if !dirty.contains(&key) {
            continue;
        }
        let Some(Definition::Formula(steps, unit)) = base.definitions.get(&key) else {
            return Err(missing(key));
        };
        let value = calculate(key, steps, *unit, &next.values)?;
        next.evaluated.push(key);
        if next.values.insert(key, value) != Some(value)
            && let Some(more) = base.users.get(&key)
        {
            dirty.extend(more);
        }
    }
    Ok(())
}
