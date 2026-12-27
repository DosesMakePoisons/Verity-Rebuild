//! `may_improve`, the two fallbacks and charged tries under a scheme that is not Exact (addendum 4,
//! readings 33 to 38; X1, X2, X4), so the search is seen to ask its scheme and to assume nothing
//! of Exact's.
//!
//! The scheme here, `ManyTries`, is the case writer's test scheme with its tries, its fallback
//! and its answer to `may_improve` changed. A line costs its shortfall and its break's charge,
//! and 1,000 more on any try after the first, so a line's cost shows which try stands.

use verity_breaker::piece::{AfterWidths, BreakKind};
use verity_breaker::refusal::Refusal;
use verity_breaker::scheme::{
    Class, Cost, Declaration, FallbackRun, LineFacts, Memory, Scheme, Score, Settable, TieOrder,
    Try, WayOfBreaking,
};

use super::first_fit_reckoning::EndOfLine;
use super::request_text::{Written, length_of};
use super::seen::run;
use super::test_scheme::TestScheme;
use super::whole_paragraph::whole_parts;
use super::{expect, finish};

/// The method and fallback reason of an answer with nothing to report.
const FOUND: (&str, Option<&str>) = ("whole_paragraph", None);

/// Those of an answer of the search's in which a line carries a finding (reading 36).
const FLAGGED: (&str, Option<&str>) = ("whole_paragraph", Some("fell_back_no_legal_answer"));

/// The test scheme with its own tries, fallback and answer to `may_improve`.
struct ManyTries {
    scoring: TestScheme,
    made: Vec<Try>,
    fallback: FallbackRun,
    /// The worst score at which it asks for the next try, or nothing to leave the question at the
    /// answer the trait gives by default.
    improves_at: Option<i64>,
    /// The least cost it declares, added to every cost and every charge it gives.
    least_cost: i128,
}

/// The scheme with `tries` tries, each allowing spaces and typed hyphens and adding nothing.
fn tries_scheme(
    tries: usize,
    fallback: FallbackRun,
    improves_at: Option<i64>,
) -> Result<ManyTries, String> {
    let one_try = Try {
        allows: vec![BreakKind::Space, BreakKind::TypedHyphen],
        added: length_of(0)?,
        split_charge: None,
    };
    Ok(ManyTries {
        scoring: TestScheme::named("test")?,
        made: vec![one_try; tries],
        fallback,
        improves_at,
        least_cost: 0,
    })
}

impl Scheme for ManyTries {
    fn declaration(&self) -> Declaration {
        let mut declared = self.scoring.declaration();
        if self.least_cost != 0 {
            declared.costs.least = Cost(self.least_cost);
        }
        declared
    }

    fn tries(&self) -> &[Try] {
        &self.made
    }

    fn fallback(&self) -> FallbackRun {
        self.fallback
    }

    fn tie_order(&self) -> TieOrder {
        self.scoring.tie_order()
    }

    fn first_memory(&self) -> Memory {
        self.scoring.first_memory()
    }

    fn can_set(&self, line: &LineFacts) -> Settable {
        self.scoring.can_set(line)
    }

    fn score(&self, line: &LineFacts) -> Result<Score, Refusal> {
        self.scoring.score(line)
    }

    fn class(&self, line: &LineFacts, score: Score) -> Class {
        self.scoring.class(line, score)
    }

    fn cost(&self, line: &LineFacts, score: Score) -> Cost {
        let of_the_try = if line.attempt == 0 { 0 } else { 1_000 };
        let Cost(cost) = self.scoring.cost(line, score);
        Cost(
            cost.saturating_add(of_the_try)
                .saturating_add(self.least_cost),
        )
    }

    fn charges(&self, line: &LineFacts, class: Class) -> Cost {
        let Cost(charges) = self.scoring.charges(line, class);
        Cost(charges.saturating_add(self.least_cost))
    }

    fn remember(&self, line: &LineFacts, class: Class) -> Memory {
        self.scoring.remember(line, class)
    }

    fn is_set_at_natural_width(&self, line: &LineFacts) -> bool {
        self.scoring.is_set_at_natural_width(line)
    }

    fn succeeded(&self, attempt: &Try, ways: &[WayOfBreaking<'_>]) -> bool {
        self.scoring.succeeded(attempt, ways)
    }

    fn may_improve(&self, attempt: &Try, winner: &WayOfBreaking<'_>) -> bool {
        match self.improves_at {
            Some(worst) => winner.worst == Score(worst),
            // The test scheme does not answer this question, so this is the trait's own answer.
            None => self.scoring.may_improve(attempt, winner),
        }
    }
}

/// What a case compares: each line's end and cost, and the method and fallback reason.
type Run = (Vec<(EndOfLine, i128)>, (&'static str, Option<&'static str>));

/// The whole-paragraph answer to `pieces` in `widths` under `scheme`.
fn run_under(
    scheme: Result<ManyTries, String>,
    (pieces, widths): (&str, &str),
) -> Result<Run, String> {
    let written = Written {
        pieces,
        widths,
        settings: "-",
    };
    let asked = whole_parts(&written, AfterWidths::LastRepeats)?;
    let answer = run(asked, &scheme?).map_err(|refusal| format!("refused as {refusal:?}"))?;
    let lines = answer.lines.iter().map(|line| (line.end, line.cost));
    Ok((lines.collect(), (answer.method, answer.fallback)))
}

/// A line ending at the break point at `at`, costing `cost`.
const fn at(at: usize, cost: i128) -> (EndOfLine, i128) {
    (EndOfLine::Break(at), cost)
}

/// The last line, costing `cost`.
const fn last(cost: i128) -> (EndOfLine, i128) {
    (EndOfLine::ParagraphEnd, cost)
}

/// A case of `may_improve`: its statement, the pieces and widths, the count of tries, the worst
/// score the scheme asks for the next try at, the lines, and the method and reason. The scheme's
/// fallback is first fit where stuck.
type Improving = (
    &'static str,
    (&'static str, &'static str),
    usize,
    Option<i64>,
    &'static [(EndOfLine, i128)],
    (&'static str, Option<&'static str>),
);

const IMPROVING: [Improving; 11] = [
    (
        "the default answer is no: a scheme of two tries stops at the first that succeeds",
        ("b10 s b6", "10"),
        2,
        None,
        &[at(1, 0), last(4)],
        FOUND,
    ),
    (
        "asked for at the winner's highest score, 4, the second try stands",
        ("b10 s b6", "10"),
        2,
        Some(4),
        &[at(1, 1_000), last(1_004)],
        FOUND,
    ),
    (
        "the winner's highest score is not its lowest, 0",
        ("b10 s b6", "10"),
        2,
        Some(0),
        &[at(1, 0), last(4)],
        FOUND,
    ),
    (
        "with no later try left, nothing more is tried",
        ("b10 s b6", "10"),
        1,
        Some(4),
        &[at(1, 0), last(4)],
        FOUND,
    ),
    (
        "of three tries the second's winner is asked about too, so the third stands",
        ("b10 s b6", "10"),
        3,
        Some(4),
        &[at(1, 1_000), last(1_004)],
        FOUND,
    ),
    (
        "a line kept at a last-resort break, scoring 4, is left out: the worst is 1",
        ("b1 r b9", "5,10"),
        2,
        Some(1),
        &[at(1, 1_004), last(1_001)],
        FLAGGED,
    ),
    (
        "so a scheme that asks at 4 makes no second try there",
        ("b1 r b9", "5,10"),
        2,
        Some(4),
        &[at(1, 4), last(1)],
        FLAGGED,
    ),
    (
        "with every line kept the worst is nought, not the overrun's -2",
        ("b12", "10"),
        2,
        Some(0),
        &[last(998)],
        FLAGGED,
    ),
    (
        "so a scheme that asks at -2 makes no second try there",
        ("b12", "10"),
        2,
        Some(-2),
        &[last(-2)],
        FLAGGED,
    ),
    (
        "reading 37 a line that splits a word too wide for every line does count: the worst is 7",
        ("b3 r b9", "10"),
        2,
        Some(7),
        &[at(1, 1_007), last(1_001)],
        FLAGGED,
    ),
    (
        "reading 37 so a scheme that asks at 1 makes no second try there",
        ("b3 r b9", "10"),
        2,
        Some(1),
        &[at(1, 7), last(1)],
        FLAGGED,
    ),
];

#[test]
fn may_improve_cases() {
    let mut failures = Vec::new();
    for (case, paragraph, tries, improves_at, lines, outcome) in IMPROVING {
        let scheme = tries_scheme(tries, FallbackRun::FirstFitWhereStuck, improves_at);
        expect(
            &mut failures,
            &format!("reading 33 {case}"),
            &run_under(scheme, paragraph),
            &Ok((lines.to_vec(), outcome)),
        );
    }
    finish(&failures);
}

#[test]
fn fallback_run_cases() {
    // The break after b4 is a reward of 50, which the search takes and first fit passes over.
    let kept = ("b4 s/-50/0 b5 s b30 s b6", "10");
    // A word of 12 in lines of 10, reached partway along line one by the search alone.
    let split = ("b4 s b6 r b6", "10");
    let no_legal = ("first_fit", Some("fell_back_no_legal_answer"));
    let cases = [
        (
            "readings 34 36 first fit where stuck keeps the search's lines before the overrun",
            FallbackRun::FirstFitWhereStuck,
            kept,
            (vec![at(1, -44), at(3, 5), at(5, -20), last(4)], FLAGGED),
        ),
        (
            "reading 36 first fit from the start keeps its meaning: the whole paragraph is first fit's",
            FallbackRun::FirstFitFromStart,
            kept,
            (vec![at(3, 1), at(5, -20), last(4)], no_legal),
        ),
        (
            "reading 37 under first fit where stuck line one splits the word it reaches",
            FallbackRun::FirstFitWhereStuck,
            split,
            (vec![at(3, 0), last(4)], FLAGGED),
        ),
        (
            "reading 37 is not used under first fit from the start: the word starts a line",
            FallbackRun::FirstFitFromStart,
            split,
            (vec![at(1, 6), at(3, 4), last(4)], no_legal),
        ),
    ];
    let mut failures = Vec::new();
    for (case, fallback, paragraph, want) in cases {
        let got = run_under(tries_scheme(1, fallback, None), paragraph);
        expect(&mut failures, case, &got, &Ok(want));
    }
    finish(&failures);
}

/// The scheme with a try for each of `charges`, alike but for what each charges for a split.
fn charged_scheme(
    charges: &[Option<i128>],
    fallback: FallbackRun,
    improves_at: Option<i64>,
) -> Result<ManyTries, String> {
    let mut scheme = tries_scheme(charges.len(), fallback, improves_at)?;
    for (one_try, charge) in scheme.made.iter_mut().zip(charges) {
        one_try.split_charge = charge.map(Cost);
    }
    Ok(scheme)
}

/// A case of charged tries: its statement, the pieces and widths, what each try charges, the worst
/// score the scheme asks for the next try at, the lines, and the method and reason. The scheme's
/// fallback is first fit where stuck.
type Charged = (
    &'static str,
    (&'static str, &'static str),
    &'static [Option<i128>],
    Option<i64>,
    &'static [(EndOfLine, i128)],
    (&'static str, Option<&'static str>),
);

/// A word of 4 + 8 = 12 too wide for the first two lines and not for the third. Unsplit, the word
/// of 3 stands alone, short by 7; the 4 is kept in 11, short by 7; and the 8 in 20 is short by 12,
/// the highest score of a line not kept. Split, line one is short by 3 and pays, and the 8 in 11
/// is short by 3.
const OPENS: (&str, &str) = ("b3 s b4 r b8", "10,11,20");

/// A paragraph with no word too wide for any line, whose last line is short by 4.
const PLAIN: (&str, &str) = ("b10 s b6", "10");

const CHARGED: [Charged; 10] = [
    (
        "a scheme's own second try charges 7 for a split",
        OPENS,
        &[None, Some(7)],
        Some(12),
        &[at(3, 1_010), last(1_003)],
        FLAGGED,
    ),
    (
        "with no charge named the second try splits nothing",
        OPENS,
        &[None, None],
        Some(12),
        &[at(1, 1_007), at(3, 1_007), last(1_012)],
        FLAGGED,
    ),
    (
        "a charge of nought is a charge",
        OPENS,
        &[None, Some(0)],
        Some(12),
        &[at(3, 1_003), last(1_003)],
        FLAGGED,
    ),
    (
        "a first try may charge",
        OPENS,
        &[Some(7)],
        None,
        &[at(3, 10), last(3)],
        FLAGGED,
    ),
    (
        "a first try that charges is made though no word needs it, there being no try before it",
        PLAIN,
        &[Some(7)],
        None,
        &[at(1, 0), last(4)],
        FOUND,
    ),
    (
        "a second try that differs by its charge alone is not made when no word needs it",
        PLAIN,
        &[None, Some(7)],
        Some(4),
        &[at(1, 0), last(4)],
        FOUND,
    ),
    (
        "a later try alike but with no charge is still made",
        PLAIN,
        &[Some(7), None],
        Some(4),
        &[at(1, 1_000), last(1_004)],
        FOUND,
    ),
    (
        "a later try with no charge is made after one that split, and its own answer is used",
        OPENS,
        &[Some(7), None],
        Some(3),
        &[at(1, 1_007), at(3, 1_007), last(1_012)],
        FLAGGED,
    ),
    (
        "as read here, a try whose charge differs from the charge before it is made",
        PLAIN,
        &[Some(7), Some(9)],
        Some(4),
        &[at(1, 1_000), last(1_004)],
        FOUND,
    ),
    (
        "a try that is not made does not end the tries: the third, with no charge, is made",
        PLAIN,
        &[None, Some(7), None],
        Some(4),
        &[at(1, 1_000), last(1_004)],
        FOUND,
    ),
];

#[test]
fn charged_try_cases() {
    let mut failures = Vec::new();
    for (case, paragraph, charges, improves_at, lines, outcome) in CHARGED {
        let scheme = charged_scheme(charges, FallbackRun::FirstFitWhereStuck, improves_at);
        expect(
            &mut failures,
            &format!("reading 38 {case}"),
            &run_under(scheme, paragraph),
            &Ok((lines.to_vec(), outcome)),
        );
    }
    finish(&failures);
}

/// The scheme declaring first fit from the start, whose later tries are as they were before reading
/// 38.
fn from_start(charges: &[Option<i128>], improves_at: Option<i64>) -> Result<ManyTries, String> {
    charged_scheme(charges, FallbackRun::FirstFitFromStart, improves_at)
}

#[test]
fn charge_not_read_by_first_fit_from_the_start_case() {
    let no_legal = ("first_fit", Some("fell_back_no_legal_answer"));
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "reading 38 a charge is read only under first fit where stuck: no line splits the word for it, and first fit's own split pays nothing",
        &run_under(from_start(&[Some(7)], None), OPENS),
        &Ok((vec![at(1, 7), at(3, 7), last(12)], no_legal)),
    );
    finish(&failures);
}

#[test]
fn second_try_made_under_first_fit_from_the_start_cases() {
    // The word of 12 is too wide for line one's 10 and fits line two's 12, so even a scheme that
    // reads the charge would make the second try. Line one is short by 7, and each line of a second
    // try costs 1,000 more.
    let paragraph = ("b3 s b4 r b8", "10,12");
    let cases = [
        ("a second try alike in all is made", [None, None]),
        ("and so is one whose charge is not read", [None, Some(7)]),
    ];
    let mut failures = Vec::new();
    for (case, charges) in cases {
        expect(
            &mut failures,
            &format!("readings 33 38 under first fit from the start {case}"),
            &run_under(from_start(&charges, Some(7)), paragraph),
            &Ok((vec![at(1, 1_007), last(1_000)], FOUND)),
        );
    }
    finish(&failures);
}

/// The word of 12 is too wide for line one's 10 and fits line two's 12, and the best lines leave it
/// whole: line one is short by 7. Each line of a later try costs 1,000 more.
const WHOLE: (&str, &str) = ("b3 s b4 r b8", "10,12");

#[test]
fn charged_try_held_against_an_earlier_one_cases() {
    let where_stuck = |charges: &[Option<i128>]| {
        charged_scheme(charges, FallbackRun::FirstFitWhereStuck, Some(7))
    };
    let mut gives_more = where_stuck(&[None, Some(7)]);
    if let Ok(scheme) = &mut gives_more
        && let Some(second) = scheme.made.get_mut(1)
        && let Ok(added) = length_of(1)
    {
        second.added = added;
    }
    let first = (vec![at(1, 7), last(0)], FOUND);
    let later = (vec![at(1, 1_007), last(1_000)], FOUND);
    let cases = [
        (
            "a dearer try alike but for its charge does not stand",
            where_stuck(&[None, Some(7)]),
            first.clone(),
        ),
        (
            "nor does a third held against the first, with a try between that did not stand",
            where_stuck(&[None, Some(7), Some(7)]),
            first,
        ),
        ("a try that also adds a give stands", gives_more, later),
    ];
    let mut failures = Vec::new();
    for (case, scheme, want) in cases {
        let got = run_under(scheme, WHOLE);
        expect(
            &mut failures,
            &format!("reading 38 {case}"),
            &got,
            &Ok(want),
        );
    }
    finish(&failures);
}

#[test]
fn charge_and_the_declared_costs_cases() {
    let mut failures = Vec::new();
    let from_one = tries_scheme(1, FallbackRun::FirstFitWhereStuck, None);
    let from_one = from_one.map(|scheme| ManyTries {
        least_cost: 1,
        ..scheme
    });
    expect(
        &mut failures,
        "readings 13 38 a line that pays for no split is not refused when the declared costs leave out nought",
        &run_under(from_one, PLAIN),
        &Ok((vec![at(1, 2), last(6)], FOUND)),
    );
    let past = charged_scheme(&[Some(1 << 110)], FallbackRun::FirstFitWhereStuck, None);
    expect(
        &mut failures,
        "readings 13 38 a charge past the declared costs is refused when a line pays it",
        &run_under(past, OPENS),
        &Err(r#"refused as ("scheme_range", "scheme_range")"#.to_owned()),
    );
    finish(&failures);
}
