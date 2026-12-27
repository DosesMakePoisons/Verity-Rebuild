//! The Exact scheme: the first scheme, whose score is a line's badness worked exactly (the
//! brief, sections 4 and 4a; decisions 28, 41, 42, 51, 52, 57 to 59; rulings A1 and A3).
//!
//! Its settings are the resolved numbers of a preset, checked once by `Exact::new`. It
//! makes one try, spaces and typed hyphens allowed. When it is given an extra give it has two
//! more, each for a paragraph the try before left with a ruined line: one with that give added
//! to every line, and one that may also split a word too wide for only some lines (addendum
//! 4). It remembers only the last line's class. Its one rounding is
//! Numbers' `line_badness`, taken inside `line::badness`.
//!
//! Used by: the desktop host's comparison of lines, `desktop/src/font/pieces.rs`;
//! the builder's checks in `tests/cases/build_cases.rs`.

use verity_numbers::length::Length;
use verity_numbers::line;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal as NumberRefusal;

use crate::piece::{BreakKind, Charge};
use crate::refusal::Refusal;
use crate::scheme::{
    Class, Cost, Declaration, DeclaredRange, EndKind, FallbackRun, InfiniteStretch, LineFacts,
    Memory, Scheme, Score, Settable, TieOrder, Try, WayOfBreaking,
};

/// 2^37: the most a shortfall or a give may be in size (the brief, section 4), and the most
/// field 4's top and bottom may be, since Numbers scores no strain past it (reading 29).
const MOST_SIZE: i64 = 1 << 37;
/// The ceiling of a badness, 10,000.00, in hundredths.
const CEILING: Score = Score(1_000_000);
/// A line charge counts in whole badness, and a score in hundredths of one.
const HUNDREDTHS: i128 = 100;
/// A cost counts ten-thousandths, so a charge c adds 10,000 times c.
const TEN_THOUSANDTHS: i128 = 10_000;
/// The classes, in the brief's order (reading 17).
const TIGHT: Class = Class(0);
const NORMAL: Class = Class(1);
const LOOSE: Class = Class(2);
const VERY_LOOSE: Class = Class(3);
/// The first number of a memory that holds a class (reading 18).
const HOLDS_CLASS: u16 = 1;

/// Exact's settings, the fields of the line breaking settings it reads (the brief, section 5;
/// ruling A3).
///
/// Used by: `Exact::new`; the desktop host's comparison of lines;
/// the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactFields {
    /// Field 4: the loosest strain allowed, an exact fraction above nought, or none.
    pub loosest: Option<Ratio>,
    /// Field 9: the charge for each line, 0 to 1,000.
    pub line_charge: i64,
    /// Field 10: the charge for neighbours more than one class apart, 0 to 1,000,000.
    pub uneven_neighbours: i64,
    /// Field 11: the charge for a last line with no glue that takes room, 0 to 10,000,000.
    pub lone_last_word: i64,
    /// Field 12: how the paragraph's last line is judged.
    pub last_line: LastLine,
    /// The give the tries after the first add to every line, nought to 2^37 units; at nought
    /// there is only the first (readings 31 and 38). Badness stops rising at a strain of about
    /// 4.6, so past it the first try cannot tell a loose line from a far looser one, nor, where
    /// a long word is split, a full line of letters from one half empty. A fiftieth of the
    /// narrowest line's width is enough to tell them apart; a fiftieth of a far wider line
    /// hides a ruined line in the narrow ones.
    pub extra_give: Length,
}

/// How the paragraph's last line is judged, field 12.
///
/// Used by: `ExactFields`, `Exact`'s answers; the desktop host's comparison of lines;
/// the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastLine {
    /// Unscored for falling short; still classed, and still charged as a neighbour.
    Free,
    /// Judged like every other line.
    Judged,
}

/// The Exact scheme, made from checked settings, with its tries and its declaration.
///
/// Used by: the desktop host's comparison of lines, `desktop/src/font/pieces.rs`;
/// the builder's checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exact {
    fields: ExactFields,
    /// The worst score the settings allow: the ceiling, or the badness of the loosest strain.
    worst: Score,
    tries: Vec<Try>,
    declaration: Declaration,
}

/// The cases Exact tells apart in judging a line. Every question but question 7 starts
/// from them.
enum Spacing {
    /// The paragraph's last line under a free last line, falling short (readings 8, 26).
    FreeLastLine,
    /// A shortfall of nought: a perfect line, whatever its give.
    Perfect,
    /// A line that falls short, with no give: a lone word, words before a tab, or words
    /// joined by glue that cannot stretch (readings 6 and 30).
    NoGive,
    /// A line too wide, with no shrink (reading 25).
    NothingToShrink,
    /// Any other line: its shortfall and its give, the give above nought.
    Strained { shortfall: i128, give: i128 },
}

impl Exact {
    /// Makes the scheme from its settings, checked in field order.
    ///
    /// # Errors
    ///
    /// `setting_range` for the first field outside its range (reading 3): a loosest strain
    /// not above nought, or whose top or bottom is past 2^37 (reading 29); a line charge
    /// outside 0 to 1,000; an uneven-neighbours charge outside 0 to 1,000,000; a
    /// lone-last-word charge outside 0 to 10,000,000; an extra give outside 0 to 2^37.
    /// `working_fault`, from Numbers, for no input: the step and the bound it declares are
    /// always a ratio and a length.
    ///
    /// Used by: the desktop host's comparison of lines;
    /// the builder's checks.
    pub fn new(fields: ExactFields) -> Result<Self, Refusal> {
        let in_range =
            |strain: Ratio| strain.top() > 0 && strain.top().max(strain.bottom()) <= MOST_SIZE;
        if !fields.loosest.is_none_or(in_range) {
            return Err(Refusal::SettingRange);
        }
        let ranges = [
            (fields.line_charge, 1_000),
            (fields.uneven_neighbours, 1_000_000),
            (fields.lone_last_word, 10_000_000),
            (fields.extra_give.count(), MOST_SIZE),
        ];
        if ranges
            .iter()
            .any(|&(field, most)| !(0..=most).contains(&field))
        {
            return Err(Refusal::SettingRange);
        }
        let fault = |_| Refusal::Number(NumberRefusal::WorkingFault);
        let declaration = Declaration {
            name: "exact",
            step: Ratio::new(1, 1).map_err(fault)?,
            most_shortfall_or_give: Length::new(MOST_SIZE).map_err(fault)?,
            infinite_stretch: InfiniteStretch::Refused,
            charges: DeclaredRange {
                least: Charge(0),
                most: Charge(1_000_000),
            },
            scores: DeclaredRange {
                least: Score(0),
                most: CEILING,
            },
            // (100 x 1,000 + 1,000,000) squared, plus 10,000 x 1,000,000 for a break's charge.
            costs: DeclaredRange {
                least: Cost(0),
                most: Cost(1_220_000_000_000),
            },
            most_memory_difference: None,
        };
        let worst = fields.loosest.map_or(Ok(CEILING), badness)?;
        let with = |added, split_charge| Try {
            allows: vec![BreakKind::Space, BreakKind::TypedHyphen],
            added,
            split_charge,
        };
        let mut tries = vec![with(Length::ZERO, None)];
        if fields.extra_give > Length::ZERO {
            let ruined = squared(fields.line_charge, worst);
            tries.push(with(fields.extra_give, None));
            tries.push(with(fields.extra_give, Some(Cost(ruined.div_euclid(2)))));
        }
        Ok(Self {
            fields,
            worst,
            tries,
            declaration,
        })
    }

    /// Sorts a line into the cases Exact tells apart. The give is the one the shortfall
    /// selects: the stretch, with the try's and the letters', when it is above nought; the
    /// shrink, with the letters', when below (the brief, section 4). A shortfall past all the
    /// stretch leaves the letters at their limit, so both sides lose what they took (reading
    /// 41). Only the finite order of stretch is read: Exact refuses any other before work.
    fn spacing(&self, line: &LineFacts) -> Spacing {
        let count = |length: Length| i128::from(length.count());
        // Each length is below 2^53 in size, so no sum or difference here passes 2^56.
        let shortfall = count(line.width).saturating_sub(count(line.natural));
        let stretch = count(line.stretch.finite).saturating_add(count(line.added));
        let widen = count(line.letters.widen);
        let (shortfall, give) = match shortfall.signum() {
            1 if shortfall > stretch.saturating_add(widen) => {
                (shortfall.saturating_sub(widen), stretch)
            }
            1 => (shortfall, stretch.saturating_add(widen)),
            -1 => {
                let narrow = count(line.letters.narrow);
                (shortfall, count(line.shrink).saturating_add(narrow))
            }
            _ => (shortfall, 0),
        };
        let is_last = line.end == EndKind::ParagraphEnd;
        if is_last && self.fields.last_line == LastLine::Free && shortfall > 0 {
            return Spacing::FreeLastLine;
        }
        match (shortfall.signum(), give) {
            (0, _) => Spacing::Perfect,
            (1, 0) => Spacing::NoGive,
            (_, 0) => Spacing::NothingToShrink,
            _ => Spacing::Strained { shortfall, give },
        }
    }
}

/// The line charge plus the score, squared, in ten-thousandths: a line's cost before any
/// break's charge.
fn squared(line_charge: i64, score: Score) -> i128 {
    // The score is an i64 and the line charge at most 1,000, so the sum is below 2^64 in size
    // and its square below 2^127 - 2^80.
    let base = i128::from(line_charge).saturating_mul(HUNDREDTHS);
    let judged = base.saturating_add(i128::from(score.0));
    judged.saturating_mul(judged)
}

/// The badness of a strain, in hundredths, rounded under `line_badness`.
fn badness(strain: Ratio) -> Result<Score, Refusal> {
    Ok(Score(line::badness(strain)?.result().digits()))
}

impl Scheme for Exact {
    /// The same for every Exact: the name `exact`, a step of one unit, shortfalls and gives
    /// up to 2^37, no infinite stretch, charges and scores from 0 to 1,000,000, costs from 0
    /// to 1,220,000,000,000, and no memory bound.
    fn declaration(&self) -> Declaration {
        self.declaration
    }

    /// Spaces and typed hyphens allowed, no give added (ruling A1); then, when the settings
    /// hold an extra give, the same with it added (reading 31); then that again, with half a
    /// ruined line's cost as the charge for splitting a word too wide for only some lines
    /// (reading 38).
    fn tries(&self) -> &[Try] {
        &self.tries
    }

    /// First fit for a line alone where the search is stuck, such as at a word wider than its
    /// line (reading 34).
    fn fallback(&self) -> FallbackRun {
        FallbackRun::FirstFitWhereStuck
    }

    /// Decision 29's order.
    fn tie_order(&self) -> TieOrder {
        TieOrder::Exact
    }

    /// No class before line one (decision 57; reading 18).
    fn first_memory(&self) -> Memory {
        Memory([0, 0, 0, 0])
    }

    /// Yes for a free last line that falls short, a perfect line and a line that falls short
    /// with no give (reading 30); no for one too wide with no shrink; otherwise yes when the
    /// strain is from minus one up to the loosest strain allowed, if one is set. Never "stop
    /// considering this start".
    fn can_set(&self, line: &LineFacts) -> Settable {
        let settable = match self.spacing(line) {
            Spacing::FreeLastLine | Spacing::Perfect | Spacing::NoGive => true,
            Spacing::NothingToShrink => false,
            Spacing::Strained { shortfall, give } if shortfall < 0 => {
                shortfall.unsigned_abs() <= give.unsigned_abs()
            }
            Spacing::Strained { shortfall, give } => self.fields.loosest.is_none_or(|loosest| {
                // Each side is below 2^56 times 2^37, far inside 128 bits.
                let strain_side = shortfall.saturating_mul(i128::from(loosest.bottom()));
                strain_side <= give.saturating_mul(i128::from(loosest.top()))
            }),
        };
        if settable {
            Settable::Yes
        } else {
            Settable::No
        }
    }

    /// The badness in hundredths: nought for a free last line that falls short and for a
    /// perfect line; for a line that falls short with no give the worst the settings allow,
    /// 10,000.00 or the badness of the loosest strain; 10,000.00 for one too wide with no
    /// shrink; otherwise the badness of the strain, by `line::badness`, which rounds under
    /// `line_badness`.
    ///
    /// # Errors
    ///
    /// `strain_range`, passed on from Numbers, for a strain whose top or bottom is past 2^37
    /// in lowest terms; `working_fault`, from Numbers, for no input.
    fn score(&self, line: &LineFacts) -> Result<Score, Refusal> {
        match self.spacing(line) {
            Spacing::FreeLastLine | Spacing::Perfect => Ok(Score(0)),
            Spacing::NothingToShrink => Ok(CEILING),
            Spacing::NoGive => Ok(self.worst),
            Spacing::Strained { shortfall, give } => {
                // A top or bottom past 64 bits is far past 2^37.
                let past = |_| Refusal::Number(NumberRefusal::StrainRange);
                let top = i64::try_from(shortfall).map_err(past)?;
                badness(Ratio::new(top, i64::try_from(give).map_err(past)?)?)
            }
        }
    }

    /// Drawn on the strain, with no rounding: normal within a strain of one half either way,
    /// edges included; loose above one half up to one; very loose above one; tight when
    /// squeezed by more than one half. A free last line that falls short and a perfect line
    /// are normal, a line that falls short with no give very loose, a line too wide with no
    /// shrink tight.
    fn class(&self, line: &LineFacts, _score: Score) -> Class {
        match self.spacing(line) {
            Spacing::FreeLastLine | Spacing::Perfect => NORMAL,
            Spacing::NoGive => VERY_LOOSE,
            Spacing::NothingToShrink => TIGHT,
            Spacing::Strained { shortfall, give } => {
                // Twice a size below 2^56 fits.
                let twice = shortfall.unsigned_abs().saturating_mul(2);
                let give = give.unsigned_abs();
                match (
                    shortfall > 0,
                    twice <= give,
                    shortfall.unsigned_abs() <= give,
                ) {
                    (_, true, _) => NORMAL,
                    (true, false, true) => LOOSE,
                    (true, false, false) => VERY_LOOSE,
                    (false, false, _) => TIGHT,
                }
            }
        }
    }

    /// The line charge plus the score, squared, then the break's own charge added once and
    /// not squared (decision 42), in ten-thousandths: (100 x line charge + score) squared,
    /// plus 10,000 x charge.
    fn cost(&self, line: &LineFacts, score: Score) -> Cost {
        // 10,000 times a charge is below 2^77, so it fits beside the square.
        let charge = i128::from(line.charge.0).saturating_mul(TEN_THOUSANDTHS);
        Cost(squared(self.fields.line_charge, score).saturating_add(charge))
    }

    /// The uneven-neighbours charge when the last line's class, if one is remembered, is
    /// more than one class from this line's; and the lone-last-word charge when this is the
    /// paragraph's last line and it holds no glue that takes room (reading 7), whether the
    /// last line is free or judged. Each is 10,000 times its field.
    fn charges(&self, line: &LineFacts, class: Class) -> Cost {
        let Memory([held, before, _, _]) = line.memory;
        let apart = i32::from(before).abs_diff(i32::from(class.0));
        let uneven = held == HOLDS_CLASS && apart > 1;
        let alone = line.end == EndKind::ParagraphEnd && line.glue_pieces == 0;
        // Each field is at most 10,000,000, so each charge is below 2^47 and the sum fits.
        let charge = |field: i64| i128::from(field).saturating_mul(TEN_THOUSANDTHS);
        let uneven = if uneven {
            charge(self.fields.uneven_neighbours)
        } else {
            0
        };
        let alone = if alone {
            charge(self.fields.lone_last_word)
        } else {
            0
        };
        Cost(uneven.saturating_add(alone))
    }

    /// This line's class, and that a class is held (reading 18).
    fn remember(&self, _line: &LineFacts, class: Class) -> Memory {
        Memory([HOLDS_CLASS, u16::from(class.0), 0, 0])
    }

    /// Yes exactly for the paragraph's last line, under a free last line, when it falls
    /// short (addendum 1).
    fn is_set_at_natural_width(&self, line: &LineFacts) -> bool {
        matches!(self.spacing(line), Spacing::FreeLastLine)
    }

    /// The builder's reading: a try succeeds when it found any way to the paragraph's end.
    fn succeeded(&self, _attempt: &Try, ways: &[WayOfBreaking<'_>]) -> bool {
        !ways.is_empty()
    }

    /// Yes when the winner has a ruined line, one with the worst score the settings allow
    /// (readings 32 and 38).
    fn may_improve(&self, _attempt: &Try, winner: &WayOfBreaking<'_>) -> bool {
        winner.worst >= self.worst
    }
}
