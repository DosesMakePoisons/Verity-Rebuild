//! Resolve before layout. Only the drawing coordinates use approximate numbers.
use super::*;
use std::cell::OnceCell;
use verity_document::calculation::Series;
use verity_numbers::ratio::Ratio;

pub(in crate::book) struct Grid {
    cells: Vec<Vec<String>>,
    header: bool,
    series: Option<Series>,
    scale: OnceCell<R<Scale>>,
}

// A drawing projection only. Labels and comparisons retain the original quantities.
pub(in crate::book) struct Scale {
    pub(in crate::book) marks: Vec<f64>,
    low: f64,
    high: f64,
    span: f64,
}
impl Scale {
    pub(in crate::book) fn left_fraction(&self, n: f64) -> f64 {
        (n - self.low) / self.span
    }

    pub(super) fn top_fraction(&self, n: f64) -> f64 {
        (self.high - n) / self.span
    }

    pub(in crate::book) fn width_fraction(&self, n: f64) -> f64 {
        n.abs() / self.span
    }
}
impl Grid {
    pub(super) fn legacy(m: &Model) -> R<Self> {
        Ok(Self::plain(formula::resolve(&m.rows)?, m.header))
    }

    pub(in crate::book) fn plain(cells: Vec<Vec<String>>, header: bool) -> Self {
        Self {
            cells,
            header,
            series: None,
            scale: OnceCell::new(),
        }
    }

    pub(super) fn bound(series: Series) -> Self {
        let unit = series.unit().symbol();
        let title = if unit.is_empty() {
            "Value".into()
        } else {
            format!("Value ({unit})")
        };
        let mut cells = vec![vec!["Name".into(), title]];
        cells.extend(
            series
                .rows()
                .iter()
                .map(|r| vec![r.label.clone(), r.value.amount.spelling()]),
        );
        Self {
            cells,
            header: true,
            series: Some(series),
            scale: OnceCell::new(),
        }
    }

    pub(in crate::book) fn cells(&self) -> &[Vec<String>] {
        &self.cells
    }

    pub(in crate::book) fn header(&self) -> bool {
        self.header
    }

    pub(in crate::book) fn series(&self) -> Option<&Series> {
        self.series.as_ref()
    }

    pub(in crate::book) fn data(&self) -> &[Vec<String>] {
        self.cells
            .get(usize::from(self.header)..)
            .unwrap_or_default()
    }

    // A table need not be plottable. Both renderers share this immutable grid's
    // first graph result, including the existing refusal for unsupported values.
    pub(in crate::book) fn scale(&self) -> R<&Scale> {
        self.scale
            .get_or_init(|| self.prepare_scale())
            .as_ref()
            .map_err(Clone::clone)
    }

    fn prepare_scale(&self) -> R<Scale> {
        let marks = self.marks()?;
        let low = marks.iter().copied().fold(0., f64::min);
        let high = marks.iter().copied().fold(0., f64::max);
        let range = high - low;
        // Keep the legacy floor. Bound series use their full nonzero range.
        let span = if self.series.is_some() && range > 0. {
            range
        } else {
            range.max(1e-15)
        };
        Ok(Scale {
            marks,
            low,
            high,
            span,
        })
    }

    fn marks(&self) -> R<Vec<f64>> {
        if !(1..=100).contains(&self.data().len()) {
            return Err("Plot 1 to 100 data rows".into());
        }
        if let Some(series) = &self.series {
            return series.rows().iter().map(mark).collect();
        }
        self.data()
            .iter()
            .map(|row| {
                row.get(1)
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|n| n.is_finite() && n.abs() < 1e12)
                    .ok_or_else(|| "Enter numeric values in column B".into())
            })
            .collect()
    }
}

fn mark(row: &verity_document::calculation::Sample) -> R<f64> {
    let limit = Ratio::new(1_000_000_000_000, 1).map_err(|_| "Invalid plot range")?;
    let n = row.magnitude;
    if n <= limit.negate() || n >= limit {
        return Err(format!("{} is outside the graph range", row.label));
    }
    Ok(n.top() as f64 / n.bottom() as f64)
}
