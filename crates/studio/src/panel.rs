//! Dock commands in reading order. Desktop supplies labels and typed actions.
const TOP: i64 = 48;
const PITCH: u16 = 30;
/// Width of one command column before the desktop clips narrow docks.
pub const COLUMN: u16 = 244;
const CELL_HEIGHT: i64 = 26;
/// Space reserved for the dock tabs above scrollable rows.
pub const TABS: i64 = 40;

/// A list of headings and commands laid out for one dock viewport.
/// Used by desktop dock painting, pointer input and wheel handling.
pub struct PanelRows<A> {
    rows: Vec<(String, Option<A>)>,
    columns: usize,
    height: i64,
    scroll: i64,
}

impl<A> PanelRows<A> {
    /// Lay out the current entries and clamp any saved scroll position.
    pub fn new(rows: Vec<(String, Option<A>)>, width: i64, height: i64, scroll: i64) -> Self {
        let columns = usize::try_from(width.div_euclid(i64::from(COLUMN)))
            .unwrap_or(1)
            .max(1);
        let mut panel = Self {
            rows,
            columns,
            height,
            scroll: 0,
        };
        panel.scroll = scroll.clamp(0, panel.max_scroll());
        panel
    }

    /// Full content height including the tab strip and bottom padding.
    pub fn content_height(&self) -> i64 {
        let lines = i64::try_from(self.rows.len().div_ceil(self.columns)).unwrap_or(i64::MAX);
        TOP.saturating_add(lines.saturating_mul(i64::from(PITCH)))
    }

    /// Last scroll position that keeps the final line in view.
    pub fn max_scroll(&self) -> i64 {
        self.content_height().saturating_sub(self.height).max(0)
    }

    /// Current offset after layout changes.
    pub fn scroll(&self) -> i64 {
        self.scroll
    }

    /// Yield visible entries with half-open bounds in panel coordinates.
    /// The host clips the first and last partially visible lines.
    pub fn visible(&self) -> impl Iterator<Item = ([i64; 4], &str, Option<&A>)> {
        let pitch = i64::from(PITCH);
        let hidden = self
            .scroll
            .saturating_sub(TOP - TABS)
            .max(0)
            .div_euclid(pitch);
        let top = TOP.saturating_sub(self.scroll.saturating_sub(hidden.saturating_mul(pitch)));
        self.rows
            .chunks(self.columns)
            .skip(usize::try_from(hidden).unwrap_or(usize::MAX))
            .zip((top..self.height).step_by(usize::from(PITCH)))
            .flat_map(|(line, y)| cells(line, y))
            .filter(|([_, _, _, b], _, _)| *b > TABS)
    }

    /// Resolve a click using the same rectangles as the renderer.
    pub fn hit(&self, (x, y): (i64, i64)) -> Option<&A> {
        if !(TABS..self.height).contains(&y) {
            return None;
        }
        self.visible()
            .find(|(rect, _, _)| contains(*rect, (x, y)))?
            .2
    }
}

fn cells<A>(
    line: &[(String, Option<A>)],
    y: i64,
) -> impl Iterator<Item = ([i64; 4], &str, Option<&A>)> {
    line.iter()
        .zip((18_i64..).step_by(usize::from(COLUMN)))
        .map(move |((label, action), x)| {
            (
                [x, y, x.saturating_add(208), y.saturating_add(CELL_HEIGHT)],
                label.as_str(),
                action.as_ref(),
            )
        })
}

/// Test a panel rectangle with exclusive right and bottom edges.
/// Used for dock entries, image controls and tabs.
pub fn contains([left, top, right, bottom]: [i64; 4], (x, y): (i64, i64)) -> bool {
    (left..right).contains(&x) && (top..bottom).contains(&y)
}
