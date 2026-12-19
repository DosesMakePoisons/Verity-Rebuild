//! An author can make protection depend on a reader's number. Only a lock changes.
//! Keep both checked states so a reader can cross the boundary in either direction
//! without editing the author's declaration or running commands.
//! Used by: isolated numeric control and Docket relationship previews.
use super::{Check, Diagnostic, Draft, Link, LinkAction, Preview};
use crate::code::{bindings, tokens::Reader};
use std::cmp::Ordering;
use verity_document::{
    Identity,
    calculation::{Amount, Quantity, Trial},
};
use verity_numbers::ratio::Ratio;

/// One comparison between quantities of the same kind. Used by: condition controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    /// Strictly below.
    Less,
    /// At or below.
    AtMost,
    /// The same amount, regardless of spelling.
    Equal,
    /// A different amount.
    Different,
    /// At or above.
    AtLeast,
    /// Strictly above.
    Greater,
}

impl Comparison {
    fn read(input: &mut Reader<'_>) -> Check<Self> {
        let sign = input.next.text;
        let result = match sign {
            "<" => (Self::Less, Self::AtMost),
            ">" => (Self::Greater, Self::AtLeast),
            "=" => {
                input.take();
                return Ok(Self::Equal);
            }
            "!" => {
                input.take();
                input.need("=")?;
                return Ok(Self::Different);
            }
            _ => return Err(input.error("Choose <, <=, =, !=, >= or >.")),
        };
        input.take();
        Ok(if input.eat("=") { result.1 } else { result.0 })
    }

    fn matches(self, order: Ordering) -> bool {
        match self {
            Self::Less => order.is_lt(),
            Self::AtMost => order.is_le(),
            Self::Equal => order.is_eq(),
            Self::Different => order.is_ne(),
            Self::AtLeast => order.is_ge(),
            Self::Greater => order.is_gt(),
        }
    }
}

/// Test an input or a formula against one constant. Used by: the visual and text trials.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Condition {
    /// Resolved in the numeric draft, separately from picture handles.
    pub value: Identity,
    /// The selected comparison.
    pub comparison: Comparison,
    /// An exact amount and its unit.
    pub threshold: Quantity,
}

fn exact(amount: Amount) -> Check<Ratio> {
    match amount {
        Amount::Fraction(ratio) => Ok(ratio),
        Amount::Fixed(decimal) => decimal
            .to_ratio()
            .map_err(|_| Diagnostic::at("", 0..0, "Choose a smaller threshold.")),
    }
}

impl Condition {
    fn check(self, trial: &Trial) -> Check<(Quantity, bool)> {
        let quantity = trial
            .get(self.value)
            .ok_or_else(|| Diagnostic::at("", 0..0, "Choose a value or formula in this draft."))?;
        if quantity.unit != self.threshold.unit {
            return Err(Diagnostic::at(
                "",
                0..0,
                "Use the same units on both sides of the comparison.",
            ));
        }
        let order = exact(quantity.amount)?.cmp(&exact(self.threshold.amount)?);
        Ok((quantity, self.comparison.matches(order)))
    }
}

/// Bound to one opening picture draft and one set of named numbers.
/// Used by: repeated previews while a reader changes an input.
pub struct LockRule<'a> {
    opening: &'a Draft,
    values: &'a bindings::Draft,
    when: Condition,
    matched: Preview,
}

/// A read-only choice between checked states. Used by: the inspector and comparison tests.
#[derive(Debug, PartialEq, Eq)]
pub struct LockReading<'a> {
    /// The unrounded quantity, including a computed result if selected.
    pub observed: Quantity,
    /// Whether the condition applies. An active Unlock removes protection.
    pub active: bool,
    /// The opening pictures with only the applicable protection change.
    pub draft: &'a Draft,
}

impl Draft {
    /// Bind a Lock or Unlock to an existing input or formula. Used by: condition controls.
    /// # Errors
    /// Reject a missing relation, an incompatible quantity or an action that changes the link.
    pub fn lock_rule<'a>(
        &'a self,
        values: &'a bindings::Draft,
        request: &Link,
        when: Condition,
    ) -> Check<LockRule<'a>> {
        if !matches!(
            request.action,
            LinkAction::Lock
                | LinkAction::Unlock
                | LinkAction::LockAxis(_)
                | LinkAction::UnlockAxis(_)
        ) {
            return Err(Diagnostic::at(
                "",
                0..0,
                "Choose Lock or Unlock. This rule changes only protection.",
            ));
        }
        when.check(values.trial())?;
        let matched = self.link(request)?;
        Ok(LockRule {
            opening: self,
            values,
            when,
            matched,
        })
    }

    /// Try a rule such as `Unlock.Color: @a & @b if @quantity >= 123`.
    /// Used by: the private Docket relationship reader.
    /// # Errors
    /// Point to an unknown name, malformed condition or invalid protection request.
    pub fn read_lock_rule<'a>(
        &'a self,
        values: &'a bindings::Draft,
        source: &str,
    ) -> Check<LockRule<'a>> {
        let mut input = Reader::new(source);
        let (request, pair) = self.read_pair(&mut input)?;
        input.need("if")?;
        input.extend_name();
        let value = values
            .id(input.next.text)
            .or_else(|| values.id(&format!("@{}", input.next.text)))
            .ok_or_else(|| input.error("Choose a named value or formula, such as @quantity."))?;
        input.take();
        let comparison = Comparison::read(&mut input)?;
        let start = input.next.span.start;
        let threshold = bindings::threshold(&mut input)?;
        if !input.next.text.is_empty() {
            return Err(input.error("Use one comparison for this lock."));
        }
        let when = Condition {
            value,
            comparison,
            threshold,
        };
        when.check(values.trial())
            .map_err(|e| Diagnostic::at(source, start..input.end, e.reason))?;
        self.lock_rule(values, &request, when)
            .map_err(|e| Diagnostic::at(source, pair, e.reason))
    }
}

impl LockRule<'_> {
    /// Inspect the author's original values. Used by: opening and cancelling a reader preview.
    /// # Errors
    /// Report a missing or incompatible quantity.
    pub fn current(&self) -> Check<LockReading<'_>> {
        self.reading(self.values.trial())
    }

    /// Preview a numeric control from the opening state. Used by: reader interaction trials.
    /// # Errors
    /// Reject invalid numbers, attempts to change formulas and calculation failures.
    pub fn preview(&self, input: Identity, number: &str) -> Check<LockReading<'_>> {
        let proposed = self.values.preview(input, number, false)?;
        self.reading(&proposed.trial)
    }

    fn reading(&self, trial: &Trial) -> Check<LockReading<'_>> {
        let (observed, active) = self.when.check(trial)?;
        let draft = if active {
            &self.matched.draft
        } else {
            self.opening
        };
        Ok(LockReading {
            observed,
            active,
            draft,
        })
    }
}
