//! Measuring a line as the walk moves forward from its start: its natural width, its stretch
//! by order, its shrink and the glue on it that takes room, with the glue at a taken break
//! dropped and the tab's stops worked (the task list, section 4.4; ruling A5; readings 5, 12,
//! 27 and 28).
//!
//! The totals run from the line's start, piece by piece. Glue waits until the next box or
//! tab shows that it does not stand at the end of the line; a run of glue just before an end
//! takes no room, and so neither does glue before the first box or tab of a line that starts
//! after a taken break. Glue at the paragraph's beginning takes room. Every sum is in 128
//! bits: each number is at most 2^37 and a paragraph holds fewer than 2^64 pieces, so no sum
//! passes 2^102.
//!
//! The builder's reading: a glue shrinks at most to nought (the brief, section 3), so its
//! shrink counts no more than its natural width. The proved stop rests on this.
//!
//! Used by: `search/first_fit.rs`, `search/walk.rs`, `search/whole_paragraph.rs`, `set.rs`.

use verity_numbers::length::Length;
use verity_numbers::refusal::Refusal as NumberRefusal;

use crate::piece::{Glue, Piece, Stretch};
use crate::refusal::Refusal;

/// The totals of a line, or of the glue waiting on one. The stretch is by order: finite,
/// then the three infinite orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Measure {
    /// The natural width.
    pub(crate) natural: i128,
    /// The stretch by order.
    pub(crate) stretch: [i128; 4],
    /// The shrink, each glue's counted at most to its natural width.
    pub(crate) shrink: i128,
    /// How many glue pieces take room.
    pub(crate) glue_pieces: usize,
}

/// No width, no give and no glue.
const NOTHING: Measure = Measure {
    natural: 0,
    stretch: [0; 4],
    shrink: 0,
    glue_pieces: 0,
};

impl Measure {
    /// Adds one glue's numbers, and counts it.
    fn add_glue(&mut self, glue: &Glue) {
        self.add_give(glue);
        self.glue_pieces = self.glue_pieces.saturating_add(1);
    }

    /// Adds a glue's natural width, stretch and shrink, without counting it as a piece.
    fn add_give(&mut self, glue: &Glue) {
        self.natural = self.natural.saturating_add(count(glue.natural));
        for (sum, order) in self.stretch.iter_mut().zip(stretch_of(glue)) {
            *sum = sum.saturating_add(order);
        }
        self.shrink = self.shrink.saturating_add(shrink_of(glue));
    }

    /// Adds another measure.
    fn add(&mut self, other: &Measure) {
        self.natural = self.natural.saturating_add(other.natural);
        for (sum, order) in self.stretch.iter_mut().zip(other.stretch) {
            *sum = sum.saturating_add(order);
        }
        self.shrink = self.shrink.saturating_add(other.shrink);
        self.glue_pieces = self.glue_pieces.saturating_add(other.glue_pieces);
    }

    /// The stretch as lengths.
    ///
    /// # Errors
    ///
    /// `length_range`, from Numbers, for an order past a length's limits.
    ///
    /// Used by: `search/walk.rs`.
    pub(crate) fn stretch_lengths(&self) -> Result<Stretch, Refusal> {
        let [finite, fil, fill, filll] = self.stretch;
        Ok(Stretch {
            finite: length_of(finite)?,
            fil: length_of(fil)?,
            fill: length_of(fill)?,
            filll: length_of(filll)?,
        })
    }
}

/// The running totals of a line, from its start up to the piece last taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Running {
    /// The totals up to the last box or tab, the glue before it included where it takes room.
    kept: Measure,
    /// The glue since the last box or tab, which takes room only if a box or tab follows.
    waiting: Measure,
    /// Whether glue before the line's first box or tab takes room: only on the first line.
    keeps_leading: bool,
    /// Whether a box or tab has been taken.
    has_solid: bool,
    /// Whether a tab has been taken.
    has_tab: bool,
    /// How far apart the tab stops stand.
    tab_every: i128,
}

impl Running {
    /// Nothing taken yet, for a line that starts at the paragraph's beginning or not.
    ///
    /// Used by: `search/walk.rs`.
    pub(crate) fn new(at_paragraph_start: bool, tab_every: Length) -> Self {
        Self {
            kept: NOTHING,
            waiting: NOTHING,
            keeps_leading: at_paragraph_start,
            has_solid: false,
            has_tab: false,
            tab_every: count(tab_every),
        }
    }

    /// Takes the next piece onto the line. A break point not taken adds nothing. A tab
    /// moves the line on to its next stop, and the glue before it no longer stretches or
    /// shrinks (ruling A5).
    ///
    /// Used by: `search/walk.rs`.
    pub(crate) fn take(&mut self, piece: &Piece) {
        match piece {
            Piece::Glue(glue) => self.waiting.add_glue(glue),
            Piece::Box { width, .. } => {
                self.settle();
                self.kept.natural = self.kept.natural.saturating_add(count(*width));
            }
            Piece::Tab => {
                self.settle();
                self.kept.natural = next_stop(self.kept.natural, self.tab_every);
                self.kept.stretch = [0; 4];
                self.kept.shrink = 0;
                self.has_tab = true;
            }
            Piece::BreakPoint(_) => {}
        }
    }

    /// Whether the line holds a tab so far.
    ///
    /// Used by: `search/walk.rs`.
    pub(crate) fn has_tab(&self) -> bool {
        self.has_tab
    }

    /// The line's totals if it ended here: the glue waiting takes no room, and the break's
    /// own width and the standing give are added. The standing give stands after the last
    /// piece (reading 28) and is not counted as a glue piece.
    ///
    /// Used by: `search/walk.rs`.
    pub(crate) fn at_end(&self, adds: Length, standing: &Glue) -> Measure {
        let mut line = self.kept;
        line.natural = line.natural.saturating_add(count(adds));
        line.add_give(standing);
        line
    }

    /// The least width of what has been taken, squeezed as far as it goes, with `adds` after it.
    ///
    /// Used by: `search/walk.rs`.
    pub(crate) fn narrowest(&self, adds: Length) -> i128 {
        let least = self.kept.natural.saturating_sub(self.kept.shrink);
        least.saturating_add(count(adds))
    }

    /// A box or tab has come: the glue waiting takes room, unless it stands before the
    /// first box or tab of a line after a taken break.
    fn settle(&mut self) {
        if self.has_solid || self.keeps_leading {
            self.kept.add(&self.waiting);
        }
        self.waiting = NOTHING;
        self.has_solid = true;
    }
}

/// Whether a line's numbers lie within the scheme's declared ranges: the size of its
/// shortfall, and the give the shortfall selects (reading 27). Above nought that is the
/// finite stretch with the try's added give, and each infinite order alone; below nought the
/// shrink; at nought, none.
///
/// Used by: `search/walk.rs`.
pub(crate) fn is_within(line: &Measure, width: Length, added: Length, most: Length) -> bool {
    let most = count(most);
    let shortfall = count(width).saturating_sub(line.natural);
    if shortfall.unsigned_abs() > most.unsigned_abs() {
        return false;
    }
    let [finite, fil, fill, filll] = line.stretch;
    let gives = match shortfall.signum() {
        1 => vec![finite.saturating_add(count(added)), fil, fill, filll],
        -1 => vec![line.shrink],
        _ => Vec::new(),
    };
    gives.iter().all(|give| *give <= most)
}

/// The first tab stop strictly after `place`, the stops standing every `every` from the
/// line's start. An interval of nought moves nothing (reading 5).
///
/// Used by: `Running::take`, `set.rs`.
pub(crate) fn next_stop(place: i128, every: i128) -> i128 {
    match place.checked_div(every) {
        Some(stops) if every > 0 => stops.saturating_add(1).saturating_mul(every),
        _ => place,
    }
}

/// A glue's stretch by order.
///
/// Used by: `Measure::add_give`, `set.rs`.
pub(crate) fn stretch_of(glue: &Glue) -> [i128; 4] {
    let stretch = glue.stretch;
    [stretch.finite, stretch.fil, stretch.fill, stretch.filll].map(count)
}

/// A glue's shrink, counted at most to its natural width.
///
/// Used by: `Measure::add_give`, `search/walk.rs`, `set.rs`.
pub(crate) fn shrink_of(glue: &Glue) -> i128 {
    count(glue.shrink).min(count(glue.natural))
}

/// A length's count, in 128 bits.
///
/// Used by: this file, `search/first_fit.rs`, `search/walk.rs`, `set.rs`.
pub(crate) fn count(length: Length) -> i128 {
    i128::from(length.count())
}

/// A count of units as a length.
///
/// # Errors
///
/// `length_range`, from Numbers, for a count outside a length's limits.
///
/// Used by: `Measure::stretch_lengths`, `search/first_fit.rs`, `search/walk.rs`, `set.rs`.
pub(crate) fn length_of(units: i128) -> Result<Length, Refusal> {
    let units = i64::try_from(units).map_err(|_| NumberRefusal::LengthRange)?;
    Ok(Length::new(units)?)
}

/// A count of lines or of glue pieces, as the line facts hold it.
///
/// # Errors
///
/// `piece_range` for a count past 2^32 - 1, which needs a paragraph of more than four
/// thousand million pieces: the builder's reading, since no refusal is ruled for it.
///
/// Used by: `search/walk.rs`, `search/whole_paragraph.rs`.
pub(crate) fn count_of(pieces: usize) -> Result<u32, Refusal> {
    u32::try_from(pieces).map_err(|_| Refusal::PieceRange)
}
