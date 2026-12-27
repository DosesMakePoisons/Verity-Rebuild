//! Task T14, its first part: a second `Scheme`, the case writer's own, so the search is seen to
//! assume nothing that only Exact makes true (decision 63; the brief, section 4a; the task list,
//! section 4.3). It differs from Exact on purpose:
//!
//! - **Signed charges.** It declares charges from -1,000,000 to 1,000,000, and a line's cost is
//!   its score plus its break's charge, unsquared, so a total may fall below nought.
//! - **Its own memory:** the count of lines in a row that end in a hyphen, with a limit of two;
//!   a third such line cannot be set.
//! - **"Stop considering this start"** for a line too long to shrink, as TeX does.
//! - **Infinite orders read** (`InfiniteStretch::Read`).
//! - **A step of its own.** One variant declares a step of 1,000 units, and its score assumes it:
//!   the score is the shortfall in units, its count of steps times 1,000.
//! - **Its own setting:** it sets every line but the last at its natural width, and shares the
//!   last line's shortfall (addendum 1).
//!
//! Its score is the line's shortfall, in units; its class is 0 for a line that falls short or
//! fits and 1 for one that must be squeezed. In this order it is run only through first fit,
//! which asks only the questions that judge and set a chosen line. The named variants change
//! one thing each; `variant` lists them.

use verity_breaker::piece::{BreakKind, Charge};
use verity_breaker::refusal::Refusal;
use verity_breaker::scheme::{
    Class, Cost, Declaration, DeclaredRange, EndKind, FallbackRun, InfiniteStretch, LineFacts,
    Memory, Scheme, Score, Settable, TieOrder, Try, WayOfBreaking,
};
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;

use super::request_text::{length_of, ratio_of};

/// 2^37, the plain variant's largest shortfall or give.
const MOST: i64 = 137_438_953_472;

/// (2^127 - 1) / 200,000, rounded down: the widest costs range a declaration may state
/// (reading 22).
pub(crate) const COSTS_EDGE: i128 = 850_705_917_302_346_158_658_436_518_579_420;

/// What a variant of the test scheme declares and how it counts, as plain numbers.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Declared {
    pub(crate) step: (i64, i64),
    pub(crate) most: i64,
    pub(crate) reads_infinite: bool,
    pub(crate) charges: (i64, i64),
    pub(crate) scores: (i64, i64),
    pub(crate) costs: (i128, i128),
    pub(crate) bound: Option<i128>,
    /// Units in one of its steps, which its score assumes.
    pub(crate) units_per_step: i64,
    /// Whether it makes its one try, or none (reading 19).
    pub(crate) makes_a_try: bool,
    /// Whether a line's cost spells out its letters' give: 1,000 times how far they may widen,
    /// plus how far they may narrow.
    pub(crate) costs_letters: bool,
}

/// The plain variant: one unit, every range wide, infinite orders read.
pub(crate) const PLAIN: Declared = Declared {
    step: (1, 1),
    most: MOST,
    reads_infinite: true,
    charges: (-1_000_000, 1_000_000),
    scores: (-1_000_000_000_000_000, 1_000_000_000_000_000),
    costs: (-100_000_000_000_000_000_000, 100_000_000_000_000_000_000),
    bound: None,
    units_per_step: 1,
    makes_a_try: true,
    costs_letters: false,
};

/// Exact's own ranges for charges, with infinite orders refused, as the order checks use.
const REFUSING: Declared = Declared {
    reads_infinite: false,
    charges: (0, 10),
    ..PLAIN
};

/// One more than `COSTS_EDGE`: a costs range one past the widest, at either end.
const COSTS_PAST: i128 = 850_705_917_302_346_158_658_436_518_579_421;

/// Every variant, by the name the tables write; each changes one thing of `PLAIN` or of
/// `REFUSING`.
const VARIANTS: [(&str, Declared); 24] = [
    ("test", PLAIN),
    (
        "test-thousand",
        Declared {
            step: (1_000, 1),
            most: 50,
            units_per_step: 1_000,
            ..PLAIN
        },
    ),
    (
        "test-unit-most",
        Declared {
            most: 50_000,
            ..PLAIN
        },
    ),
    (
        "test-no-tries",
        Declared {
            makes_a_try: false,
            ..PLAIN
        },
    ),
    ("test-refusing", REFUSING),
    (
        "test-bound-refusing",
        Declared {
            bound: Some(-1),
            ..REFUSING
        },
    ),
    (
        "test-step-zero",
        Declared {
            step: (0, 1),
            ..PLAIN
        },
    ),
    (
        "test-step-negative",
        Declared {
            step: (-1, 1),
            ..PLAIN
        },
    ),
    (
        "test-step-thousandth",
        Declared {
            step: (1, 1_000),
            ..PLAIN
        },
    ),
    (
        "test-bound-negative",
        Declared {
            bound: Some(-1),
            ..PLAIN
        },
    ),
    (
        "test-bound-zero",
        Declared {
            bound: Some(0),
            ..PLAIN
        },
    ),
    (
        "test-charges-equal",
        Declared {
            charges: (0, 0),
            ..PLAIN
        },
    ),
    (
        "test-charges-crossed",
        Declared {
            charges: (1, 0),
            ..PLAIN
        },
    ),
    (
        "test-scores-crossed",
        Declared {
            scores: (1, 0),
            ..PLAIN
        },
    ),
    (
        "test-costs-crossed",
        Declared {
            costs: (1, 0),
            ..PLAIN
        },
    ),
    ("test-most-zero", Declared { most: 0, ..PLAIN }),
    ("test-most-negative", Declared { most: -1, ..PLAIN }),
    (
        "test-costs-edge",
        Declared {
            costs: (-COSTS_EDGE, COSTS_EDGE),
            ..PLAIN
        },
    ),
    (
        "test-costs-past-top",
        Declared {
            costs: (0, COSTS_PAST),
            ..PLAIN
        },
    ),
    (
        "test-costs-past-bottom",
        Declared {
            costs: (-COSTS_PAST, 0),
            ..PLAIN
        },
    ),
    (
        "test-charges-wide",
        Declared {
            charges: (-2_000_000, 2_000_000),
            ..PLAIN
        },
    ),
    (
        "test-narrow-scores",
        Declared {
            scores: (0, 5),
            ..PLAIN
        },
    ),
    (
        "test-narrow-costs",
        Declared {
            costs: (0, 5),
            ..PLAIN
        },
    ),
    (
        "test-letters",
        Declared {
            costs_letters: true,
            ..PLAIN
        },
    ),
];

/// The variant called `name`, as the tables write it.
pub(crate) fn variant(name: &str) -> Option<Declared> {
    VARIANTS
        .iter()
        .find(|(called, _)| *called == name)
        .map(|(_, declared)| *declared)
}

/// The test scheme: a variant, made into the numbers its answers hand back.
#[derive(Debug)]
pub(crate) struct TestScheme {
    declared: Declared,
    step: Ratio,
    most: Length,
    tries: Vec<Try>,
}

impl TestScheme {
    /// The test scheme of `declared`.
    pub(crate) fn new(declared: Declared) -> Result<TestScheme, String> {
        let tries = if declared.makes_a_try {
            vec![Try {
                allows: vec![BreakKind::Space, BreakKind::TypedHyphen],
                added: Length::ZERO,
                split_charge: None,
            }]
        } else {
            Vec::new()
        };
        Ok(TestScheme {
            declared,
            step: ratio_of(declared.step)?,
            most: length_of(declared.most)?,
            tries,
        })
    }

    /// The test scheme of the variant called `name`.
    pub(crate) fn named(name: &str) -> Result<TestScheme, String> {
        TestScheme::new(variant(name).ok_or_else(|| format!("no test scheme `{name}`"))?)
    }

    /// The line's shortfall in its steps.
    fn shortfall(line: &LineFacts) -> Option<i64> {
        line.width.count().checked_sub(line.natural.count())
    }

    /// The count of lines in a row ending in a hyphen, this line included.
    fn hyphens(line: &LineFacts) -> u16 {
        let before = line.memory.0.first().copied().unwrap_or(0);
        match line.end {
            EndKind::At(BreakKind::TypedHyphen | BreakKind::AddedHyphen) => {
                before.saturating_add(1)
            }
            EndKind::At(BreakKind::Space | BreakKind::LastResort) | EndKind::ParagraphEnd => 0,
        }
    }
}

impl Scheme for TestScheme {
    fn declaration(&self) -> Declaration {
        let declared = self.declared;
        let infinite_stretch = if declared.reads_infinite {
            InfiniteStretch::Read
        } else {
            InfiniteStretch::Refused
        };
        Declaration {
            name: "test",
            step: self.step,
            most_shortfall_or_give: self.most,
            infinite_stretch,
            charges: DeclaredRange {
                least: Charge(declared.charges.0),
                most: Charge(declared.charges.1),
            },
            scores: DeclaredRange {
                least: Score(declared.scores.0),
                most: Score(declared.scores.1),
            },
            costs: DeclaredRange {
                least: Cost(declared.costs.0),
                most: Cost(declared.costs.1),
            },
            most_memory_difference: declared.bound.map(Cost),
        }
    }

    fn tries(&self) -> &[Try] {
        &self.tries
    }

    fn fallback(&self) -> FallbackRun {
        FallbackRun::FirstFitFromStart
    }

    fn tie_order(&self) -> TieOrder {
        TieOrder::Exact
    }

    fn first_memory(&self) -> Memory {
        Memory([0, 0, 0, 0])
    }

    fn can_set(&self, line: &LineFacts) -> Settable {
        let shortfall = TestScheme::shortfall(line).unwrap_or(0);
        let too_long = shortfall < 0 && line.shrink.count() < shortfall.saturating_neg();
        if too_long {
            return Settable::StopThisStart;
        }
        if TestScheme::hyphens(line) > 2 {
            return Settable::No;
        }
        Settable::Yes
    }

    fn score(&self, line: &LineFacts) -> Result<Score, Refusal> {
        TestScheme::shortfall(line)
            .and_then(|shortfall| shortfall.checked_mul(self.declared.units_per_step))
            .map(Score)
            .ok_or(Refusal::SchemeRange)
    }

    fn class(&self, _line: &LineFacts, score: Score) -> Class {
        if score.0 < 0 { Class(1) } else { Class(0) }
    }

    fn cost(&self, line: &LineFacts, score: Score) -> Cost {
        if self.declared.costs_letters {
            let widen = i128::from(line.letters.widen.count()).saturating_mul(1_000);
            return Cost(widen.saturating_add(i128::from(line.letters.narrow.count())));
        }
        // The charge is read at the paragraph's end too, so a case shows the charge of nought
        // reading 20 hands it.
        Cost(i128::from(score.0).saturating_add(i128::from(line.charge.0)))
    }

    fn charges(&self, _line: &LineFacts, _class: Class) -> Cost {
        Cost(0)
    }

    fn remember(&self, line: &LineFacts, _class: Class) -> Memory {
        Memory([TestScheme::hyphens(line), 0, 0, 0])
    }

    fn is_set_at_natural_width(&self, line: &LineFacts) -> bool {
        matches!(line.end, EndKind::At(_))
    }

    fn succeeded(&self, _attempt: &Try, ways: &[WayOfBreaking<'_>]) -> bool {
        !ways.is_empty()
    }
}
