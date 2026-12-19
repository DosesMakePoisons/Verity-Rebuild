//! Isolated numeric fragments. Identities belong to this draft only.
//! Used by: live Studio value trials and their comparison cases.
mod read;
use super::{
    Diagnostic,
    focus::{Edit, Focus},
    tokens::{bare, name as valid_name},
};
pub(super) use read::threshold;
use read::{Entry, Operand};
use std::{collections::BTreeMap, ops::Range};
use verity_document::{
    Identity, IdentityCounter,
    calculation::{Amount, Definition, Issue, Problem, Quantity, Step, Trial},
};

type Span = Range<usize>;
type Names = BTreeMap<String, Identity>;
type Fields = BTreeMap<Identity, Field>;

#[derive(Debug)]
struct Field {
    name: String,
    block: Span,
    scalar: Option<Span>,
    steps: Vec<Span>,
}

/// Ranges in the exact source of a checked declaration. Never reuse after a reread.
/// Used by: native Docket layout and editing.
pub struct Declaration<'a> {
    /// Scoped identity for trial and preview requests. Used by: asset controls.
    pub id: Identity,
    /// Handle with the original spelling. Used by: reserved placement fields.
    pub name: &'a str,
    /// Declaration bytes excluding surrounding trivia. Used by: row layout.
    pub block: Range<usize>,
    /// Input spelling including its sign, absent for formulas. Used by: numeric entry.
    pub scalar: Option<Range<usize>>,
}

/// One checked, privately owned source projection. A new read starts a new scope.
/// Used by: Studio value editing and preview hosts.
#[derive(Debug)]
pub struct Draft {
    source: String,
    names: Names,
    fields: Fields,
    trial: Trial,
    start: IdentityCounter,
    optional_names: bool,
}

/// A private result of one gesture, disposable on cancel.
/// Used by: visual controls and the Docket pane.
#[derive(Debug)]
pub struct Preview {
    /// Exact results, including computed consumers. Used by: visual controls.
    pub trial: Trial,
    /// Source and ranges when the Docket is exposed. Used by: the Docket pane.
    pub visible: Option<(String, Focus)>,
}

impl Draft {
    /// Read numeric declarations in a fresh scope above a copy of the project's counter.
    /// Used by: Studio fragment trials.
    /// # Errors
    /// Reports the first syntax, binding, graph or arithmetic error without spending IDs.
    pub fn read(source: &str, start: IdentityCounter) -> Result<Self, Diagnostic> {
        Self::read_names(source, start, false)
    }

    /// Allow bare names as well as @ references in the D14 trial only.
    /// Used by: trial formula fields and numeric reference suggestions.
    /// # Errors
    /// Reject invalid or duplicate names and invalid calculations.
    pub fn read_trial(source: &str, start: IdentityCounter) -> Result<Self, Diagnostic> {
        Self::read_names(source, start, true)
    }

    fn read_names(
        source: &str,
        start: IdentityCounter,
        optional_names: bool,
    ) -> Result<Self, Diagnostic> {
        let items = read::entries(source, optional_names)?;
        let names = collect(source, &items, start)?;
        let mut definitions = BTreeMap::new();
        let mut fields = Fields::new();
        for item in items {
            let id = lookup(source, &names, item.name.text, item.name.span.clone())?;
            definitions.insert(id, resolve(source, &names, &item)?);
            fields.insert(
                id,
                Field {
                    name: item.name.text.to_owned(),
                    block: item.block,
                    scalar: item.scalar.map(|(_, s)| s),
                    steps: item.steps.into_iter().map(|(_, span)| span).collect(),
                },
            );
        }
        let trial = Trial::new(definitions).map_err(|e| report(source, &fields, e))?;
        Ok(Self {
            source: source.into(),
            names,
            fields,
            trial,
            start,
            optional_names,
        })
    }

    /// Visit declarations in source order. The counter allocates ascending identities.
    /// Used by: native Docket rows and comparison cases.
    pub fn declarations(&self) -> impl Iterator<Item = Declaration<'_>> {
        self.fields.iter().map(|(&id, field)| Declaration {
            id,
            name: &field.name,
            block: field.block.clone(),
            scalar: field.scalar.clone(),
        })
    }

    /// Look up a handle. Only D14 accepts a bare name.
    /// Used by: the initial selection in a visual control.
    pub fn id(&self, handle: &str) -> Option<Identity> {
        if !valid_name(handle) || !self.optional_names && !handle.starts_with('@') {
            return None;
        }
        self.names.get(bare(handle)).copied()
    }

    /// The original checked answers. Used by: unchanged and cancelled previews.
    pub fn trial(&self) -> &Trial {
        &self.trial
    }

    /// Original source with all trivia. Used by: cancellation and range readers.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Try one numeric spelling by identity. A hidden pane needs no source copy.
    /// Used by: numeric fields and continuous control gestures.
    /// # Errors
    /// Reject invalid replacements, computed targets and invalid dependent answers.
    /// Diagnostics point into the proposed text. The original draft always survives.
    pub fn preview(&self, id: Identity, text: &str, exposed: bool) -> Result<Preview, Diagnostic> {
        let edit = self.edit(id, text)?;
        let amount = read::replacement(text).map_err(|e| {
            let at = edit.range.start;
            Diagnostic::at(
                &edit.source(),
                at.saturating_add(e.span.start)..at.saturating_add(e.span.end),
                e.reason,
            )
        })?;
        let trial = self
            .trial
            .replace(id, Amount::Fixed(amount))
            .map_err(|issue| {
                let (span, reason) = describe(&self.fields, issue);
                Diagnostic::at(
                    &edit.source(),
                    edit.shift(span.start)..edit.shift(span.end),
                    reason,
                )
            })?;
        Ok(Preview {
            trial,
            visible: exposed.then(|| edit.project()),
        })
    }

    /// Project the active field even during an incomplete edit. Never evaluates the text.
    /// Used by: Studio comparisons of incomplete input and mapped ranges.
    /// # Errors
    /// Reject a missing or computed target and out-of-bounds input.
    pub fn highlight(&self, id: Identity, text: &str) -> Result<(String, Focus), Diagnostic> {
        let edit = self.edit(id, text)?;
        Ok(edit.project())
    }

    /// Append one new input without changing existing bindings or the original draft.
    /// Used by: Studio comparisons of creation and duplicate names.
    /// # Errors
    /// Reject anything except a single new value with a distinct handle.
    pub fn create(&self, entry: &str) -> Result<(Self, Identity), Diagnostic> {
        let items = read::entries(entry, self.optional_names)?;
        let [item] = items.as_slice() else {
            return Err(Diagnostic::at(
                entry,
                0..entry.len(),
                "Create one value at a time.",
            ));
        };
        if item.scalar.is_none() {
            return Err(Diagnostic::at(
                entry,
                item.block.clone(),
                "Start a new input with ‘value’.",
            ));
        }
        // The old declarations and their order are immutable here. Appending one
        // item above the same counter reproduces every existing draft identity.
        let next = Self::read_names(
            &format!("{}\n{entry}", self.source),
            self.start,
            self.optional_names,
        )?;
        let id = lookup(entry, &next.names, item.name.text, item.name.span.clone())?;
        Ok((next, id))
    }

    fn edit<'a>(&'a self, id: Identity, text: &'a str) -> Result<Edit<'a>, Diagnostic> {
        let field = self.fields.get(&id).ok_or_else(|| {
            report(
                &self.source,
                &self.fields,
                Issue {
                    id,
                    step: None,
                    problem: Problem::Missing,
                },
            )
        })?;
        let range = field.scalar.clone().ok_or_else(|| {
            report(
                &self.source,
                &self.fields,
                Issue {
                    id,
                    step: None,
                    problem: Problem::Computed,
                },
            )
        })?;
        if text.len() > 128
            || text.contains(['\r', '\n'])
            || self
                .source
                .len()
                .saturating_sub(range.len())
                .saturating_add(text.len())
                > 65536
        {
            return Err(Diagnostic::at(
                &self.source,
                range,
                "Use a shorter number on one line.",
            ));
        }
        Edit::new(&self.source, field.block.clone(), range, text)
    }
}

fn collect(
    source: &str,
    items: &[Entry<'_>],
    mut counter: IdentityCounter,
) -> Result<Names, Diagnostic> {
    let mut names = Names::new();
    for item in items {
        let name = &item.name;
        let limit = || {
            Diagnostic::at(
                source,
                name.span.clone(),
                "There are no more value identities available.",
            )
        };
        counter = counter.reserve(1).map_err(|_| limit())?;
        let id = Identity::new(counter.value()).ok_or_else(limit)?;
        if names.insert(bare(name.text).to_owned(), id).is_some() {
            return Err(Diagnostic::at(
                source,
                name.span.clone(),
                format!(
                    "{} already has a value. Choose a different name.",
                    name.text
                ),
            ));
        }
    }
    Ok(names)
}

fn lookup(source: &str, names: &Names, name: &str, span: Span) -> Result<Identity, Diagnostic> {
    names.get(bare(name)).copied().ok_or_else(|| {
        Diagnostic::at(
            source,
            span,
            format!("I can’t find {name}. Check its spelling or add a value with that name."),
        )
    })
}

fn resolve(source: &str, names: &Names, item: &Entry<'_>) -> Result<Definition, Diagnostic> {
    if let Some((amount, _)) = item.scalar {
        return Ok(Definition::Input(Quantity {
            amount: Amount::Fixed(amount),
            unit: item.unit.unwrap_or_default(),
        }));
    }
    let mut steps = Vec::new();
    for (op, span) in &item.steps {
        steps.push(match op {
            Operand::Ready(step) => *step,
            Operand::Name(name) => Step::Read(lookup(source, names, name, span.clone())?),
        });
    }
    Ok(Definition::Formula(steps, item.unit))
}

fn report(source: &str, fields: &Fields, issue: Issue) -> Diagnostic {
    let (span, reason) = describe(fields, issue);
    Diagnostic::at(source, span, reason)
}

fn describe(fields: &Fields, issue: Issue) -> (Span, String) {
    let field = fields.get(&issue.id);
    let span = field.map_or(0..0, |f| {
        issue
            .step
            .and_then(|i| f.steps.get(i))
            .unwrap_or(&f.block)
            .clone()
    });
    let reason = match issue.problem {
        Problem::Missing => "Select a value in this draft.".into(),
        Problem::Computed => "Change a value the formula uses.".into(),
        Problem::Unit => "The units don’t match. Check the formula and its result unit.".into(),
        Problem::Conversion => {
            "Use ratio() around a decimal before dividing or mixing it with a fraction.".into()
        }
        Problem::Zero => "The divisor is zero. Choose a different value.".into(),
        Problem::Range => "The exact answer is too large or has too many decimal places.".into(),
        Problem::Operands => "Check the numbers on both sides of this operation.".into(),
        Problem::Cycle(ids) => {
            let path = ids
                .iter()
                .filter_map(|id| fields.get(id))
                .map(|f| f.name.as_str())
                .collect::<Vec<_>>()
                .join(" → ");
            format!("These formulas depend on each other. Break the loop {path}.")
        }
    };
    (span, reason)
}
