//! A series resolves ordered uses from one Docket revision, without spending project IDs.
//! Used by: native table, graph and reading previews.
use super::{Identity, Quantity, Trial, Unit};
use std::sync::Arc;
use verity_numbers::ratio::Ratio;

/// One use of a quantity. Its occurrence is local to this series, independent of order.
/// Used by: table rows, graph marks and reading data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
    /// Stable within an edited series. Used by: occurrence selection.
    pub occurrence: usize,
    /// The bound declaration. Used by: refreshing a preview.
    pub source: Identity,
    /// Display text, which may repeat. Used by: row and mark labels.
    pub label: String,
    /// Preserves authored decimal places. Used by: accessible value text.
    pub value: Quantity,
    /// The same magnitude reduced for exact comparison. Used by: graph axes.
    pub magnitude: Ratio,
}

/// One checked snapshot with a single measurement dimension.
/// Used by: native technical inserts and shared value tests.
#[derive(Debug, Clone)]
pub struct Series {
    scope: Arc<()>,
    rows: Vec<Sample>,
    unit: Unit,
}

/// A failed series request leaves the original snapshot intact.
/// Used by: numeric preview callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesError {
    /// No samples. Used by: graph and table validation.
    Empty,
    /// An independent read may have reused identity numbers. Used by: refresh.
    Scope,
    /// Unknown source. Used by: reference diagnostics.
    Missing(Identity),
    /// Quantities on one axis must have compatible dimensions. Used by: chart validation.
    Unit(Identity),
    /// Cannot represent an exact magnitude. Used by: axis validation.
    Range(Identity),
    /// No such row. Used by: rename and reorder.
    Row,
}

impl Trial {
    /// Bind in authored order. Each use of the same source gets a new occurrence.
    /// Used by: Docket series previews.
    /// # Errors
    /// Refuses empty input, missing targets, incompatible units and inexact comparisons.
    pub fn series(
        &self,
        rows: impl IntoIterator<Item = (Identity, String)>,
    ) -> Result<Series, SeriesError> {
        let mut samples = Vec::new();
        let mut unit = None;
        for (occurrence, (source, label)) in rows.into_iter().enumerate() {
            let (value, magnitude) = self.sample(source, unit)?;
            unit = Some(value.unit);
            samples.push(Sample {
                occurrence,
                source,
                label,
                value,
                magnitude,
            });
        }
        Ok(Series {
            scope: self.scope.clone(),
            rows: samples,
            unit: unit.ok_or(SeriesError::Empty)?,
        })
    }

    fn sample(
        &self,
        source: Identity,
        unit: Option<Unit>,
    ) -> Result<(Quantity, Ratio), SeriesError> {
        let value = self.get(source).ok_or(SeriesError::Missing(source))?;
        if unit.is_some_and(|u| u != value.unit) {
            return Err(SeriesError::Unit(source));
        }
        let magnitude = value
            .amount
            .fraction()
            .map_err(|_| SeriesError::Range(source))?;
        Ok((value, magnitude))
    }
}

impl Series {
    /// Reuse the same bindings for a scalar preview. No formula runs here.
    /// Used by: value editing and full comparison trials.
    /// # Errors
    /// Rejects an unrelated read, missing value, changed dimension or range error.
    pub fn refresh(&self, trial: &Trial) -> Result<Self, SeriesError> {
        if !Arc::ptr_eq(&self.scope, &trial.scope) {
            return Err(SeriesError::Scope);
        }
        let mut next = self.clone();
        for row in &mut next.rows {
            (row.value, row.magnitude) = trial.sample(row.source, Some(self.unit))?;
        }
        Ok(next)
    }

    /// All occurrences in display order. Used by: tables and plots.
    pub fn rows(&self) -> &[Sample] {
        &self.rows
    }

    /// Shared dimension. Used by: column headings.
    pub fn unit(&self) -> Unit {
        self.unit
    }

    /// Change a label without changing its binding. Used by: presentation controls.
    /// # Errors
    /// Refuses a missing zero-based row.
    pub fn rename(&mut self, index: usize, label: String) -> Result<(), SeriesError> {
        self.rows.get_mut(index).ok_or(SeriesError::Row)?.label = label;
        Ok(())
    }

    /// Move an occurrence to its new zero-based position. Used by: row ordering.
    /// # Errors
    /// Refuses either position outside the current table.
    pub fn move_row(&mut self, from: usize, to: usize) -> Result<(), SeriesError> {
        if from >= self.rows.len() || to >= self.rows.len() {
            return Err(SeriesError::Row);
        }
        let row = self.rows.remove(from);
        self.rows.insert(to, row);
        Ok(())
    }
}
