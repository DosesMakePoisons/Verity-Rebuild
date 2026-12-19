//! Center the complete motifs without stretching the art or changing the gap.
//! A full border reserves each corner before fitting the intervening marks.
//! Used by: read-only D14 repeat counts and per-mark drawing requests.
use super::{Boolean, Border, Cell, Length, RANGE, Region, ResultOf, Side};
use verity_document::{Identity, PageSize};

/// Maximum number of marks enumerated by one preview. Used by: drawing and warnings.
pub const PREVIEW_LIMIT: u64 = 4096;

/// A run measured left to right or top to bottom. Used by: edge fit readouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeRun {
    /// Page edge measured.
    pub side: Side,
    /// Whole repeats between the reserved corners, or on the entire single edge.
    pub count: u64,
    /// Length available to fill after corner and gap allowances.
    pub available: Length,
    /// Unused space before the first whole mark.
    pub leading: Length,
    /// Unused space after the last mark. Gets the odd step on an indivisible grid.
    pub trailing: Length,
    first: (i64, i64),
    pitch: i64,
}

/// A decorative occurrence. Used by: preview drawing and selecting the original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    /// One-based reference within this layout only.
    pub number: u64,
    /// All marks share the same original.
    pub source: Identity,
    /// None indicates a shared corner.
    pub side: Option<Side>,
    /// Page position and clipping rectangle.
    pub bounds: Cell,
}

/// Compact layout. Used by: page decoration and inspector summaries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BorderLayout {
    source: Identity,
    art: Region,
    frame: Option<Cell>,
    runs: Vec<EdgeRun>,
    corners: Vec<Cell>,
    count: u64,
    warning: Option<&'static str>,
}

const EMPTY: &str = "There is no visible area in the repeat artwork.";
const SMALL: &str = "No whole motif fits. Try a smaller motif or inset.";
const FEW: &str =
    "There is not enough space for opposite sides. Choose one edge or a smaller motif.";
const MANY: &str = "Only the first 4096 marks are shown. The count includes the entire border.";

impl BorderLayout {
    pub(super) fn fit(rule: Border, page: PageSize, art: Region) -> ResultOf<Self> {
        let frame = art.artwork_bounds()?;
        let mut layout = Self {
            source: rule.repeat,
            art,
            frame,
            runs: Vec::new(),
            corners: Vec::new(),
            count: 0,
            warning: None,
        };
        let Some(source) = frame else {
            layout.warning = Some(EMPTY);
            return Ok(layout);
        };
        let fit = Fit::new(rule, page, source)?;
        if !fit.fits() {
            layout.warning = Some(SMALL);
        } else if let Some(side) = rule.edge {
            layout.add(fit.run(side, false)?);
        } else if !fit.fits_pair(rule.corners) {
            layout.warning = Some(FEW);
        } else {
            layout.around(&fit, rule.corners)?;
        }
        if layout.count > PREVIEW_LIMIT {
            layout.warning = Some(MANY);
        } else if layout.count == 0 && layout.warning.is_none() {
            layout.warning = Some(SMALL);
        }
        Ok(layout)
    }

    fn around(&mut self, fit: &Fit, corners: bool) -> ResultOf<()> {
        if corners {
            self.corners = fit.corners()?;
            self.count = 4;
        }
        for side in [Side::Top, Side::Right, Side::Bottom, Side::Left] {
            self.add(fit.run(side, true)?);
        }
        Ok(())
    }

    fn add(&mut self, run: EdgeRun) {
        self.count = self.count.saturating_add(run.count);
        self.runs.push(run);
    }

    /// Total marks including the shared corners. Used by: the full count readout.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// One run for each measured side. Used by: remaining-space readouts.
    pub fn runs(&self) -> &[EdgeRun] {
        &self.runs
    }

    /// When present, the reason the preview is empty or limited. Used by: fit warnings.
    pub fn warning(&self) -> Option<&'static str> {
        self.warning
    }

    /// True for sampled artwork bounds. Used by: the approximation indicator.
    pub fn estimated(&self) -> bool {
        self.art.measurements_are_estimates()
    }

    /// Draw at most the preview limit. Used by: the page decoration layer.
    pub fn marks(&self) -> impl Iterator<Item = Mark> + '_ {
        (1..=self.count.min(PREVIEW_LIMIT)).filter_map(|n| self.mark(n))
    }

    /// Look up even a distant occurrence directly in at most four runs.
    /// Corners come first, clockwise from top left. Used by: focus and navigation.
    pub fn mark(&self, number: u64) -> Option<Mark> {
        if number == 0 || number > self.count {
            return None;
        }
        let mut index = number.checked_sub(1)?;
        let source = self.source;
        if let Some(&bounds) = self.corners.get(usize::try_from(index).ok()?) {
            return Some(Mark {
                number,
                source,
                side: None,
                bounds,
            });
        }
        index = index.checked_sub(u64::try_from(self.corners.len()).ok()?)?;
        let (run, index) = locate(&self.runs, index)?;
        let bounds = run.at(index, self.frame?)?;
        Some(Mark {
            number,
            source,
            side: Some(run.side),
            bounds,
        })
    }

    /// Resolve just one clipped outline. Pictures use their visible crop box.
    /// Used by: inspection of a repeated shape, its holes and curved edges.
    /// # Errors
    /// Reject unknown occurrences or a translation outside the grid.
    pub fn region(&self, number: u64) -> ResultOf<Region> {
        let target = self
            .mark(number)
            .ok_or("Choose a mark in this border.")?
            .bounds;
        let source = self.frame.ok_or(EMPTY)?;
        let dx = target.left.minus(source.left).map_err(|_| RANGE)?;
        let dy = target.top.minus(source.top).map_err(|_| RANGE)?;
        let mut copy = self.art.clone();
        copy.translate(dx, dy)?;
        copy.combine(Boolean::Intersect, &Region::from_cell(target))
    }
}

fn locate(runs: &[EdgeRun], mut index: u64) -> Option<(EdgeRun, u64)> {
    for &run in runs {
        if index < run.count {
            return Some((run, index));
        }
        index = index.checked_sub(run.count)?;
    }
    None
}

fn across(side: Side) -> bool {
    matches!(side, Side::Top | Side::Bottom)
}

fn length(n: i64) -> ResultOf<Length> {
    Length::new(n).map_err(|_| RANGE)
}

fn cell((x, y): (i64, i64), (w, h): (i64, i64)) -> ResultOf<Cell> {
    Ok(Cell {
        left: length(x)?,
        top: length(y)?,
        right: length(x.checked_add(w).ok_or(RANGE)?)?,
        bottom: length(y.checked_add(h).ok_or(RANGE)?)?,
    })
}

impl EdgeRun {
    fn at(self, index: u64, frame: Cell) -> Option<Cell> {
        let delta = i64::try_from(index).ok()?.checked_mul(self.pitch)?;
        let (mut x, mut y) = self.first;
        if across(self.side) {
            x = x.checked_add(delta)?;
        } else {
            y = y.checked_add(delta)?;
        }
        let (w, h) = frame.dimensions().ok()?;
        cell((x, y), (w.count(), h.count())).ok()
    }
}

// Work in whole steps. Even a pitch wider than the usable grid can place
// one copy, so convert only actual positions back into physical lengths.
struct Fit {
    width: i64,
    height: i64,
    size: (i64, i64),
    gap: i64,
    inset: i64,
}

impl Fit {
    fn new(rule: Border, page: PageSize, frame: Cell) -> ResultOf<Self> {
        let (w, h) = frame.dimensions()?;
        if w <= Length::ZERO || h <= Length::ZERO {
            return Err("Choose a motif with a positive width and height.");
        }
        let inset = rule.inset.count();
        let span = |n: Length| n.count().saturating_sub(inset.saturating_mul(2));
        Ok(Self {
            width: span(page.width),
            height: span(page.height),
            size: (w.count(), h.count()),
            gap: rule.gap.count(),
            inset,
        })
    }

    fn fits(&self) -> bool {
        self.width >= self.size.0 && self.height >= self.size.1
    }

    fn fits_pair(&self, corners: bool) -> bool {
        let gap = if corners { self.gap } else { 0 };
        let need = |n: i64| n.saturating_mul(2).saturating_add(gap);
        self.width >= need(self.size.0) && self.height >= need(self.size.1)
    }

    fn far(&self) -> (i64, i64) {
        (
            self.inset
                .saturating_add(self.width.saturating_sub(self.size.0)),
            self.inset
                .saturating_add(self.height.saturating_sub(self.size.1)),
        )
    }

    fn corners(&self) -> ResultOf<Vec<Cell>> {
        let (x, y) = self.far();
        let near = self.inset;
        [(near, near), (x, near), (x, y), (near, y)]
            .into_iter()
            .map(|origin| cell(origin, self.size))
            .collect()
    }

    fn run(&self, side: Side, reserve: bool) -> ResultOf<EdgeRun> {
        let (span, extent) = if across(side) {
            (self.width, self.size.0)
        } else {
            (self.height, self.size.1)
        };
        let pitch = extent
            .checked_add(self.gap)
            .filter(|&n| n > 0)
            .ok_or("Choose a positive repeat distance.")?;
        let margin = if reserve { pitch } else { 0 };
        let usable = span.saturating_sub(margin.saturating_mul(2)).max(0);
        let count = usable
            .saturating_add(self.gap)
            .checked_div(pitch)
            .ok_or(RANGE)?;
        let used = count.saturating_mul(pitch).saturating_sub(self.gap).max(0);
        let unused = usable.saturating_sub(used);
        let leading = unused.div_euclid(2);
        let along = self.inset.saturating_add(margin).saturating_add(leading);
        let (x, y) = self.far();
        let first = match side {
            Side::Top => (along, self.inset),
            Side::Right => (x, along),
            Side::Bottom => (along, y),
            Side::Left => (self.inset, along),
        };
        Ok(EdgeRun {
            side,
            count: u64::try_from(count).map_err(|_| RANGE)?,
            available: length(usable)?,
            leading: length(leading)?,
            trailing: length(unused.saturating_sub(leading))?,
            first,
            pitch,
        })
    }
}
