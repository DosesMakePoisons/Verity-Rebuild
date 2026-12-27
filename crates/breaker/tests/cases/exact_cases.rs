//! Exact read through the `Scheme` trait (task T13; the brief, section 4a; X1, X2, X4): its
//! declaration field by field, its one try, its fallback and tie order, its class numbers at
//! each class edge on the strain (reading 17), its memory (reading 18), and the neighbour charge
//! between classes. The lines asked are line facts the case writer makes, so no search is
//! involved; `exact_line_cases.rs` asks the rest of the questions. Each strain is made as a
//! shortfall over a give of 2,000,000, so "just inside" and "just outside" an edge are one step
//! of 1/2,000,000 away from it.

use verity_breaker::exact::Exact;
use verity_breaker::piece::{BreakKind, Charge, LetterGive, Stretch};
use verity_breaker::scheme::{
    Class, EndKind, FallbackRun, InfiniteStretch, LineFacts, LineOrder, Memory, Scheme, TieOrder,
    WidthsAhead,
};
use verity_numbers::length::Length;

use super::first_fit_reckoning::kind_number;
use super::request_text::{Written, fields, length_of};
use super::seen::published;
use super::{expect, finish};

/// The width every line asked here must fill: 10^9 units, inside 2^37.
const WIDTH: i64 = 1_000_000_000;

/// The give each class edge is asked against.
pub(crate) const GIVE: i64 = 2_000_000;

/// The neighbour charge at its starting value, 3,000, in ten-thousandths.
const NEIGHBOUR: i128 = 30_000_000;

/// Whether a line asked is its paragraph's first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Order {
    First,
    Later,
}

/// Where a line asked ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ending {
    Space,
    AddedHyphen,
    ParagraphEnd,
}

/// A line asked of a scheme through its trait: its shortfall and give, its glue pieces that take
/// room (addendum 1), its order, where it ends, and the charge of its break.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Asked {
    pub(crate) shortfall: i64,
    pub(crate) give: i64,
    pub(crate) glue_pieces: u32,
    pub(crate) order: Order,
    pub(crate) ending: Ending,
    pub(crate) charge: i64,
}

/// A later line of one glue piece, at the strain `shortfall` over `give`, ending at a space.
pub(crate) const fn later(shortfall: i64, give: i64) -> Asked {
    Asked {
        shortfall,
        give,
        glue_pieces: 1,
        order: Order::Later,
        ending: Ending::Space,
        charge: 0,
    }
}

/// Exact made from `settings` in the text form, as the window would make it.
pub(crate) fn exact_with(settings: &str) -> Result<Exact, String> {
    let written = Written {
        pieces: "none",
        widths: "none",
        settings,
    };
    Exact::new(fields(&written)?).map_err(|refusal| format!("refused: {}", published(refusal)))
}

/// The line facts of `asked`, with `memory` from the line before. The line is `WIDTH` wide; a
/// shortfall above nought takes the give as stretch, one below nought as shrink.
pub(crate) fn facts(asked: &Asked, memory: Memory) -> Result<LineFacts, String> {
    let natural = WIDTH
        .checked_sub(asked.shortfall)
        .ok_or("no natural width")?;
    let (stretch, shrink) = if asked.shortfall < 0 {
        (0, asked.give)
    } else {
        (asked.give, 0)
    };
    let end = match asked.ending {
        Ending::Space => EndKind::At(BreakKind::Space),
        Ending::AddedHyphen => EndKind::At(BreakKind::AddedHyphen),
        Ending::ParagraphEnd => EndKind::ParagraphEnd,
    };
    let order = match asked.order {
        Order::First => LineOrder::First,
        Order::Later => LineOrder::Later,
    };
    Ok(LineFacts {
        attempt: 0,
        line: 1,
        ahead: WidthsAhead::Same,
        width: length_of(WIDTH)?,
        natural: length_of(natural)?,
        stretch: Stretch {
            finite: length_of(stretch)?,
            fil: Length::ZERO,
            fill: Length::ZERO,
            filll: Length::ZERO,
        },
        shrink: length_of(shrink)?,
        letters: LetterGive {
            widen: Length::ZERO,
            narrow: Length::ZERO,
        },
        glue_pieces: asked.glue_pieces,
        added: Length::ZERO,
        end,
        charge: Charge(asked.charge),
        order,
        memory,
    })
}

/// The class number Exact gives `asked` as a first line, scored first.
pub(crate) fn class_of(exact: &Exact, asked: &Asked) -> Result<u8, String> {
    let line = facts(asked, exact.first_memory())?;
    let score = exact
        .score(&line)
        .map_err(|refusal| published(refusal).to_owned())?;
    Ok(exact.class(&line, score).0)
}

/// Everything a declaration states, as plain numbers: its name, step, largest shortfall or give,
/// infinite stretch, charges, scores, costs and memory bound.
type DeclarationSeen = (
    &'static str,
    (i64, i64),
    i64,
    &'static str,
    (i64, i64),
    (i64, i64),
    (i128, i128),
    Option<i128>,
);

/// A scheme's declaration as plain numbers.
pub(crate) fn declaration_of(scheme: &dyn Scheme) -> DeclarationSeen {
    let declared = scheme.declaration();
    let infinite = match declared.infinite_stretch {
        InfiniteStretch::Refused => "refused",
        InfiniteStretch::Read => "read",
    };
    (
        declared.name,
        (declared.step.top(), declared.step.bottom()),
        declared.most_shortfall_or_give.count(),
        infinite,
        (declared.charges.least.0, declared.charges.most.0),
        (declared.scores.least.0, declared.scores.most.0),
        (declared.costs.least.0, declared.costs.most.0),
        declared.most_memory_difference.map(|bound| bound.0),
    )
}

/// What the order states Exact declares, the same for every Exact.
const DECLARED: DeclarationSeen = (
    "exact",
    (1, 1),
    137_438_953_472,
    "refused",
    (0, 1_000_000),
    (0, 1_000_000),
    (0, 1_220_000_000_000),
    None,
);

#[test]
fn exact_declaration_cases() {
    let mut failures = Vec::new();
    for settings in [
        "-",
        "loosest=1/2 line=1000 uneven=0 lone=10000000 last=judged",
    ] {
        let name = format!(
            "guide s2 declaration A2 Exact under `{settings}` declares its name, step and ranges, field by field"
        );
        let got = exact_with(settings).map(|exact| declaration_of(&exact));
        expect(&mut failures, &name, &got, &Ok(DECLARED));
    }
    finish(&failures);
}

/// Exact's tries, fallback and tie order, as plain values: the count of tries, the kinds the
/// first allows in order of kind, the give it adds, the fallback and the tie order.
type TriesSeen = (usize, Vec<u8>, Option<i64>, &'static str, &'static str);

/// Exact's tries, fallback and tie order.
fn tries_of(exact: &Exact) -> TriesSeen {
    let tries = exact.tries();
    let mut kinds: Vec<u8> = tries
        .first()
        .map(|first| first.allows.iter().copied().map(kind_number).collect())
        .unwrap_or_default();
    kinds.sort_unstable();
    let fallback = match exact.fallback() {
        FallbackRun::FirstFitFromStart => "first fit from the start",
        FallbackRun::FirstFitWhereStuck => "first fit where stuck",
    };
    let tie_order = match exact.tie_order() {
        TieOrder::Exact => "exact",
    };
    let added = tries.first().map(|first| first.added.count());
    (tries.len(), kinds, added, fallback, tie_order)
}

#[test]
fn exact_try_cases() {
    let mut failures = Vec::new();
    let want: TriesSeen = (1, vec![0, 1], Some(0), "first fit where stuck", "exact");
    expect(
        &mut failures,
        "A1 brief 4a questions 6 and 8 readings 31 and 34 Exact with no extra give makes one try, allowing spaces and typed hyphens and adding no give; it falls back to first fit where a start is stuck and ties by decision 29",
        &exact_with("-").map(|exact| tries_of(&exact)),
        &Ok(want),
    );
    finish(&failures);
}

/// The class edges, each at the edge, just inside and just outside: a shortfall over `GIVE`
/// and the class number reading 17 gives it.
const CLASS_EDGES: [(&str, i64, u8); 14] = [
    ("a strain of 0 is normal", 0, 1),
    (
        "a strain of exactly 1/2 is normal, the edge included",
        1_000_000,
        1,
    ),
    ("a strain just below 1/2 is normal", 999_999, 1),
    ("a strain just above 1/2 is loose", 1_000_001, 2),
    (
        "a strain of exactly -1/2 is normal, the edge included",
        -1_000_000,
        1,
    ),
    ("a strain just above -1/2 is normal", -999_999, 1),
    ("a strain just below -1/2 is tight", -1_000_001, 0),
    ("a strain of exactly 1 is loose", 2_000_000, 2),
    ("a strain just below 1 is loose", 1_999_999, 2),
    ("a strain just above 1 is very loose", 2_000_001, 3),
    ("a strain of 2 is very loose", 4_000_000, 3),
    ("a strain of 3/4 is loose", 1_500_000, 2),
    ("a strain of exactly -1 is tight", -2_000_000, 0),
    (
        "a strain just past -1, which cannot be set, is classed the same way: tight",
        -2_000_001,
        0,
    ),
];

#[test]
fn exact_class_edge_cases() {
    let mut failures = Vec::new();
    let Ok(exact) = exact_with("-") else {
        failures.push("Exact cannot be made at its starting values".to_owned());
        return finish(&failures);
    };
    for (case, shortfall, want) in CLASS_EDGES {
        let name = format!("merged 7 brief 4a reading 17 {case}");
        let got = class_of(&exact, &later(shortfall, GIVE));
        expect(&mut failures, &name, &got, &Ok(want));
    }
    finish(&failures);
}

#[test]
fn exact_memory_cases() {
    let mut failures = Vec::new();
    let Ok(exact) = exact_with("-") else {
        failures.push("Exact cannot be made at its starting values".to_owned());
        return finish(&failures);
    };
    expect(
        &mut failures,
        "decision 57 reading 18 before line one Exact remembers no class: [0, 0, 0, 0]",
        &exact.first_memory().0,
        &[0, 0, 0, 0],
    );
    for class in 0..=3_u8 {
        let got = facts(&later(0, GIVE), exact.first_memory())
            .map(|line| exact.remember(&line, Class(class)).0);
        let name =
            format!("reading 18 after a line of class {class} Exact remembers [1, {class}, 0, 0]");
        expect(&mut failures, &name, &got, &Ok([1, u16::from(class), 0, 0]));
    }
    finish(&failures);
}

/// The neighbour charge Exact puts on a line of `second` after a line of `first`, each scored
/// and classed by Exact itself (question 5).
fn neighbour_charge(exact: &Exact, first: &Asked, second: &Asked) -> Result<i128, String> {
    let before = facts(first, exact.first_memory())?;
    let score = exact
        .score(&before)
        .map_err(|refusal| published(refusal).to_owned())?;
    let memory = exact.remember(&before, exact.class(&before, score));
    let line = facts(second, memory)?;
    let score = exact
        .score(&line)
        .map_err(|refusal| published(refusal).to_owned())?;
    Ok(exact.charges(&line, exact.class(&line, score)).0)
}

/// A line at a class edge beside a line of a known class: tight is a strain of -1, normal 0,
/// loose 3/4 and very loose 2. Each is asked both ways round.
const NEIGHBOURS: [(&str, i64, i64, i128); 15] = [
    (
        "1/2 is normal (1): one class from tight (0), no charge",
        1_000_000,
        -2_000_000,
        0,
    ),
    (
        "just above 1/2 is loose (2): two classes from tight (0), the charge",
        1_000_001,
        -2_000_000,
        NEIGHBOUR,
    ),
    (
        "just below 1/2 is normal (1): one class from tight (0), no charge",
        999_999,
        -2_000_000,
        0,
    ),
    (
        "1/2 is normal (1): two classes from very loose (3), the charge",
        1_000_000,
        4_000_000,
        NEIGHBOUR,
    ),
    (
        "just above 1/2 is loose (2): one class from very loose (3), no charge",
        1_000_001,
        4_000_000,
        0,
    ),
    (
        "-1/2 is normal (1): one class from loose (2), no charge",
        -1_000_000,
        1_500_000,
        0,
    ),
    (
        "just below -1/2 is tight (0): two classes from loose (2), the charge",
        -1_000_001,
        1_500_000,
        NEIGHBOUR,
    ),
    (
        "just above -1/2 is normal (1): one class from loose (2), no charge",
        -999_999,
        1_500_000,
        0,
    ),
    (
        "1 is loose (2): one class from normal (1), no charge",
        2_000_000,
        0,
        0,
    ),
    (
        "just above 1 is very loose (3): two classes from normal (1), the charge",
        2_000_001,
        0,
        NEIGHBOUR,
    ),
    (
        "just below 1 is loose (2): one class from normal (1), no charge",
        1_999_999,
        0,
        0,
    ),
    (
        "-1 is tight (0): three classes from very loose (3), the charge",
        -2_000_000,
        4_000_000,
        NEIGHBOUR,
    ),
    (
        "loose (2) and very loose (3) are one class apart, no charge",
        1_500_000,
        4_000_000,
        0,
    ),
    (
        "tight (0) and normal (1) are one class apart, no charge",
        -2_000_000,
        0,
        0,
    ),
    (
        "two normal lines (1 and 1) are no class apart, no charge",
        0,
        1_000_000,
        0,
    ),
];

#[test]
fn exact_neighbour_cases() {
    let mut failures = Vec::new();
    let Ok(exact) = exact_with("-") else {
        failures.push("Exact cannot be made at its starting values".to_owned());
        return finish(&failures);
    };
    for (case, edge, other, want) in NEIGHBOURS {
        let (edge, other) = (later(edge, GIVE), later(other, GIVE));
        let name = format!("merged 7 A1 readings 17 and 18 field 10 {case}, the edge line first");
        expect(
            &mut failures,
            &name,
            &neighbour_charge(&exact, &edge, &other),
            &Ok(want),
        );
        let name = format!("merged 7 A1 readings 17 and 18 field 10 {case}, the edge line second");
        expect(
            &mut failures,
            &name,
            &neighbour_charge(&exact, &other, &edge),
            &Ok(want),
        );
    }
    finish(&failures);
}

/// The charges Exact puts on a first line of strain `shortfall` over `GIVE`.
fn first_line_charge(exact: &Exact, shortfall: i64) -> Result<i128, String> {
    let asked = Asked {
        order: Order::First,
        ..later(shortfall, GIVE)
    };
    let line = facts(&asked, exact.first_memory())?;
    let score = exact
        .score(&line)
        .map_err(|refusal| published(refusal).to_owned())?;
    Ok(exact.charges(&line, exact.class(&line, score)).0)
}

#[test]
fn exact_neighbour_field_cases() {
    let mut failures = Vec::new();
    let (tight, loose) = (later(-2_000_000, GIVE), later(1_500_000, GIVE));
    let cases = [
        (
            "field 10 at nought charges nothing between tight and loose",
            "uneven=0",
            0,
        ),
        (
            "field 10 at its cap, 1,000,000, charges 10,000,000,000 between tight and loose",
            "uneven=1000000",
            10_000_000_000,
        ),
    ];
    for (case, settings, want) in cases {
        let got = exact_with(settings).and_then(|exact| neighbour_charge(&exact, &tight, &loose));
        expect(&mut failures, case, &got, &Ok(want));
    }
    for (class, shortfall) in [
        ("very loose", 4_000_000),
        ("tight", -2_000_000),
        ("loose", 1_500_000),
    ] {
        let got = exact_with("-").and_then(|exact| first_line_charge(&exact, shortfall));
        let name =
            format!("decision 57 a {class} first line is charged nothing for a line before it");
        expect(&mut failures, &name, &got, &Ok(0));
    }
    finish(&failures);
}
