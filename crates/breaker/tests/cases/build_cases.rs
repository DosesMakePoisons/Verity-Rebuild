// H9 reason: Each reader of the case words is read beside the checks that use it. Splitting
// them would make a row harder to compare with what its words mean.
//! The builder's own checks, written while building (the order, "Your own checks"). They go
//! through the public interface only. Each names the rule or reading it checks (X4), and each
//! test fails once, naming every failing case (X2). Edges are checked at the edge and one past
//! it; orders of checks are shown by requests that break two rules at once, with the broken
//! number last in its list, so that a check moved or a loop stopped early fails a case.
//!
//! A request is written as words, read by `request`: `b10` a box 10 wide; `B0,1,0` a box with
//! its letters' widening and narrowing; `g4,2,1` a glue of natural width 4, stretch 2 and
//! shrink 1, with three more numbers for the infinite orders; `s` a space break point, `s5`
//! one with a charge of 5; `y2` a typed hyphen adding 2, `a2` an added hyphen, a second number
//! being its charge; `r` a last-resort break point; `t` a tab; `w100` a slot 100 wide, with
//! three to six more numbers for its standing give; `tab48` the tab interval; `work5` the work
//! limit; `more` for no more room after the widths; `whole` for the whole-paragraph search.
//!
//! Used by: `build_whole_paragraph_cases.rs`, for the readers and the writers of a case.

use verity_breaker::answer::{Answer, Finding, LineEnd, Method, Place};
use verity_breaker::break_paragraph;
use verity_breaker::exact::{Exact, ExactFields, LastLine};
use verity_breaker::piece::{
    AfterWidths, BreakKind, BreakPoint, Charge, Glue, LetterGive, Piece, Request, RequestParts,
    Stretch, WayOfSearching, Width,
};
use verity_breaker::refusal::Refusal;
use verity_breaker::scheme::{
    Class, Cost, Declaration, DeclaredRange, EndKind, FallbackRun, InfiniteStretch, LineFacts,
    LineOrder, Memory, Scheme, Score, Settable, TieOrder, Try, WayOfBreaking, WidthsAhead,
};
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal as NumberRefusal;
use verity_numbers::rounding::Loss;

/// Fails once, naming every failing case (X2).
pub(crate) fn finish(failures: &[String]) {
    assert!(
        failures.is_empty(),
        "failing cases: {}",
        failures.join(" | ")
    );
}

/// Runs each case of a table, `asked => wanted` on each line, through `give`, and names every
/// case whose text differs from the text wanted.
pub(crate) fn table(group: &str, cases: &str, give: fn(&str) -> String) {
    let mut failures = Vec::new();
    if cases.trim().is_empty() {
        failures.push(format!("{group}: no rows"));
    }
    for case in cases.lines().map(str::trim).filter(|case| !case.is_empty()) {
        let (asked, want) = case.split_once("=>").unwrap_or((case, ""));
        let got = give(asked.trim());
        if got != want.trim() {
            failures.push(format!("{group}: {case}: got {got}"));
        }
    }
    finish(&failures);
}

/// The fixture holding every table of these checks.
const TABLES: &str = include_str!("../fixtures/build.cases");

/// The rows of the table `name` in this file's fixture.
fn rows(name: &str) -> String {
    rows_of(TABLES, name)
}

/// The rows of the table `name` in a fixture: the lines after `[name]` up to the next table,
/// leaving out comments.
pub(crate) fn rows_of(tables: &str, name: &str) -> String {
    let opening = format!("[{name}]");
    let lines = tables
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != opening)
        .skip(1);
    let rows = lines
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.starts_with('#'));
    rows.collect::<Vec<_>>().join("\n")
}

/// The whole numbers a word writes after its first letters, split at commas.
fn numbers(word: &str) -> Result<Vec<i64>, String> {
    let digits = word.trim_start_matches(|letter: char| letter.is_ascii_alphabetic());
    if digits.is_empty() {
        return Ok(Vec::new());
    }
    let read = digits.split(',').map(str::parse::<i64>);
    read.collect::<Result<_, _>>()
        .map_err(|_| format!("cannot read {word}"))
}

/// A length of `count` units, or the name of Numbers' refusal.
fn units(count: i64) -> Result<Length, String> {
    Length::new(count).map_err(|refusal| refusal.name().to_owned())
}

/// The number at `at` in `found`, or nought when there is none.
fn at(found: &[i64], at: usize) -> i64 {
    found.get(at).copied().unwrap_or(0)
}

/// A glue from its numbers in field order, from `first` on in `found`: natural width,
/// finite stretch, shrink, then the three infinite orders; a missing number is nought.
fn glue_of(found: &[i64], first: usize) -> Result<Glue, String> {
    let number = |offset: usize| units(at(found, first.saturating_add(offset)));
    Ok(Glue {
        natural: number(0)?,
        stretch: Stretch {
            finite: number(1)?,
            fil: number(3)?,
            fill: number(4)?,
            filll: number(5)?,
        },
        shrink: number(2)?,
    })
}

/// A break point of `kind` whose charge is `found[charge_at]` and whose added width is
/// `found[adds_at]`, a missing number being nought.
fn point(
    kind: BreakKind,
    found: &[i64],
    charge_at: usize,
    adds_at: usize,
) -> Result<Piece, String> {
    Ok(Piece::BreakPoint(BreakPoint {
        kind,
        charge: Charge(at(found, charge_at)),
        adds: units(at(found, adds_at))?,
    }))
}

/// One word of a request's pieces, or `None` when the word is not a piece.
fn piece(word: &str, found: &[i64]) -> Result<Option<Piece>, String> {
    let made = match word.chars().next() {
        Some('b' | 'B') => Piece::Box {
            width: units(at(found, 0))?,
            letters: LetterGive {
                widen: units(at(found, 1))?,
                narrow: units(at(found, 2))?,
            },
        },
        Some('g') => Piece::Glue(glue_of(found, 0)?),
        Some('s') => point(BreakKind::Space, found, 0, 9)?,
        Some('y') => point(BreakKind::TypedHyphen, found, 1, 0)?,
        Some('a') => point(BreakKind::AddedHyphen, found, 1, 0)?,
        Some('r') => point(BreakKind::LastResort, found, 0, 9)?,
        Some('t') if word == "t" => Piece::Tab,
        _ => return Ok(None),
    };
    Ok(Some(made))
}

/// The parts of a request written as words, as the file's comment says. It counts in single
/// units, searches by first fit, has a tab interval and a work limit of nought, and repeats
/// its last width, unless its words say otherwise.
fn request(text: &str) -> Result<RequestParts, String> {
    let mut asked = RequestParts {
        step: Ratio::new(1, 1).map_err(|refusal| refusal.name().to_owned())?,
        pieces: Vec::new(),
        widths: Vec::new(),
        after: AfterWidths::LastRepeats,
        tab_every: Length::ZERO,
        way_of_searching: WayOfSearching::FirstFit,
        work_limit: 0,
    };
    for word in text.split_whitespace() {
        let found = numbers(word)?;
        if let Some(made) = piece(word, &found)? {
            asked.pieces.push(made);
            continue;
        }
        match word.trim_end_matches(|letter: char| !letter.is_ascii_alphabetic()) {
            "w" => asked.widths.push(Width {
                width: units(at(&found, 0))?,
                standing_give: glue_of(&found, 1)?,
            }),
            "tab" => asked.tab_every = units(at(&found, 0))?,
            "work" => {
                asked.work_limit = u64::try_from(at(&found, 0)).map_err(|_| word.to_owned())?;
            }
            "more" => asked.after = AfterWidths::NoMoreRoom,
            "whole" => asked.way_of_searching = WayOfSearching::WholeParagraph,
            _ => return Err(format!("cannot read {word}")),
        }
    }
    Ok(asked)
}

/// The name of the refusal `Request::new` gives, or `made` when it makes the request.
fn made(text: &str) -> String {
    match request(text) {
        Ok(asked) => Request::new(asked)
            .map_or_else(|refusal| refusal.name(), |_| "made")
            .to_owned(),
        Err(unread) => unread,
    }
}

// The published names of the refusals (the brief, section 6; ruled 2026-12-20).
#[test]
fn refusal_names() {
    let mut failures = Vec::new();
    let names = [
        (Refusal::WidthRange, "width_range"),
        (Refusal::PieceRange, "piece_range"),
        (Refusal::NoWidths, "no_widths"),
        (Refusal::SettingRange, "setting_range"),
        (Refusal::SchemeRange, "scheme_range"),
        (Refusal::StepDiffers, "step_differs"),
        (Refusal::from(NumberRefusal::StrainRange), "strain_range"),
    ];
    for (refusal, name) in names {
        if refusal.name() != name {
            failures.push(format!("{name}: got {}", refusal.name()));
        }
    }
    finish(&failures);
}

#[test]
fn request_ranges() {
    table("request ranges", &rows("request_ranges"), made);
}

#[test]
fn request_check_order() {
    table("request check order", &rows("request_check_order"), made);
}

/// Exact's fields from words, and the line facts from the rest, as `judge` reads them.
/// Fields: `loosest3,2` field 4; `judged` field 12; `lc5`, `un5` and `lone5` fields 9, 10 and
/// 11. They start at the body preset's: none, 10, 3,000, 2,500 and free. Line facts: `w20`
/// the width; `n10` the natural width; `st20` the finite stretch; `fil1` an infinite one;
/// `sh5` the shrink; `glue1` the glue that takes room; `add5` the try's give; `last` for the
/// paragraph's end, `y` for a typed hyphen; `c5` the charge; `m1,3` the memory.
fn exact_and_facts(text: &str) -> Result<(ExactFields, LineFacts), String> {
    let mut fields = ExactFields {
        loosest: None,
        line_charge: 10,
        uneven_neighbours: 3_000,
        lone_last_word: 2_500,
        last_line: LastLine::Free,
        extra_give: Length::ZERO,
    };
    let mut line = LineFacts {
        attempt: 0,
        line: 1,
        ahead: WidthsAhead::Same,
        width: Length::ZERO,
        natural: Length::ZERO,
        stretch: Stretch {
            finite: Length::ZERO,
            fil: Length::ZERO,
            fill: Length::ZERO,
            filll: Length::ZERO,
        },
        shrink: Length::ZERO,
        letters: LetterGive {
            widen: Length::ZERO,
            narrow: Length::ZERO,
        },
        glue_pieces: 0,
        added: Length::ZERO,
        end: EndKind::At(BreakKind::Space),
        charge: Charge(0),
        order: LineOrder::Later,
        memory: Memory([0, 0, 0, 0]),
    };
    for word in text.split_whitespace() {
        let found = numbers(word)?;
        let first = at(&found, 0);
        match word.trim_end_matches(|letter: char| !letter.is_ascii_alphabetic()) {
            "loosest" => {
                fields.loosest =
                    Some(Ratio::new(first, at(&found, 1)).map_err(NumberRefusal::name)?);
            }
            "judged" => fields.last_line = LastLine::Judged,
            "lc" => fields.line_charge = first,
            "un" => fields.uneven_neighbours = first,
            "lone" => fields.lone_last_word = first,
            "w" => line.width = units(first)?,
            "n" => line.natural = units(first)?,
            "st" => line.stretch.finite = units(first)?,
            "fil" => line.stretch.fil = units(first)?,
            "sh" => line.shrink = units(first)?,
            "glue" => line.glue_pieces = u32::try_from(first).map_err(|_| word.to_owned())?,
            "add" => line.added = units(first)?,
            "last" => line.end = EndKind::ParagraphEnd,
            "y" => line.end = EndKind::At(BreakKind::TypedHyphen),
            "c" => line.charge = Charge(first),
            "m" => line.memory = Memory([held(&found, 0)?, held(&found, 1)?, 0, 0]),
            _ => return Err(format!("cannot read {word}")),
        }
    }
    Ok((fields, line))
}

/// The number at `at` in `found`, as a memory's number.
fn held(found: &[i64], at_place: usize) -> Result<u16, String> {
    u16::try_from(at(found, at_place)).map_err(|_| "cannot read a memory".to_owned())
}

/// Exact's answers for one line: whether it can be set, its score, class, cost and charges,
/// and whether it is set at its natural width; or the name of a refusal.
fn judge(text: &str) -> String {
    let answer = |fields, line: LineFacts| -> Result<String, Refusal> {
        let exact = Exact::new(fields)?;
        let scheme: &dyn Scheme = &exact;
        let score = scheme.score(&line)?;
        let class = scheme.class(&line, score);
        Ok(format!(
            "{:?} {} {} {} {} {}",
            scheme.can_set(&line),
            score.0,
            class.0,
            scheme.cost(&line, score).0,
            scheme.charges(&line, class).0,
            if scheme.is_set_at_natural_width(&line) {
                "natural"
            } else {
                "shared"
            },
        ))
    };
    match exact_and_facts(text) {
        Ok((fields, line)) => {
            answer(fields, line).unwrap_or_else(|refusal| refusal.name().to_owned())
        }
        Err(unread) => unread,
    }
}

#[test]
fn exact_answers() {
    table("exact answers", &rows("exact_answers"), judge);
}

/// The name of the refusal `Exact::new` gives for fields written as words, or `made`.
fn exact_made(text: &str) -> String {
    match exact_and_facts(text) {
        Ok((fields, _)) => Exact::new(fields)
            .map_or_else(|refusal| refusal.name(), |_| "made")
            .to_owned(),
        Err(unread) => unread,
    }
}

#[test]
fn exact_fields() {
    table("exact fields", &rows("exact_fields"), exact_made);
}

// Exact's declaration, its one try and its memory (the order's interface; readings 17, 18).
#[test]
fn exact_declaration() -> Result<(), Refusal> {
    let (fields, line) = exact_and_facts("").map_err(|_| Refusal::SettingRange)?;
    let exact = Exact::new(fields)?;
    let scheme: &dyn Scheme = &exact;
    let remembered: Vec<Memory> = (0..4)
        .map(|class| scheme.remember(&line, Class(class)))
        .collect();
    let got = format!(
        "{:?} {:?} {:?} {:?} {:?} {remembered:?}",
        scheme.declaration(),
        scheme.tries(),
        scheme.fallback(),
        scheme.tie_order(),
        scheme.first_memory(),
    );
    let want = "Declaration { name: \"exact\", step: Ratio { top: 1, bottom: 1 }, \
        most_shortfall_or_give: Length { count: 137438953472 }, infinite_stretch: Refused, \
        charges: DeclaredRange { least: Charge(0), most: Charge(1000000) }, \
        scores: DeclaredRange { least: Score(0), most: Score(1000000) }, \
        costs: DeclaredRange { least: Cost(0), most: Cost(1220000000000) }, \
        most_memory_difference: None } \
        [Try { allows: [Space, TypedHyphen], added: Length { count: 0 }, split_charge: None }] \
        FirstFitWhereStuck Exact Memory([0, 0, 0, 0]) \
        [Memory([1, 0, 0, 0]), Memory([1, 1, 0, 0]), Memory([1, 2, 0, 0]), Memory([1, 3, 0, 0])]";
    finish(&if got == want {
        Vec::new()
    } else {
        vec![format!("got {got}")]
    });
    Ok(())
}

/// Whether a word sets one of Exact's fields, as `exact_and_facts` reads them.
fn is_field(word: &str) -> bool {
    let name = word.trim_end_matches(|letter: char| !letter.is_ascii_alphabetic());
    matches!(name, "loosest" | "judged" | "lc" | "un" | "lone")
}

/// The answer for a request written as words, under Exact with the fields its words set, as
/// one line of text: each line as `first-end`, `e` for the paragraph's end, with any finding
/// after `!`; then the total and the work, any fallback reason and where the text stopped.
/// Or the name of a refusal.
pub(crate) fn broken(text: &str) -> String {
    exact_answer(text).map_or_else(|unread| unread, |answer| written(&answer, false))
}

/// The answer for a request written as words, under Exact with the fields its words set, or
/// the name of a refusal.
pub(crate) fn exact_answer(text: &str) -> Result<Answer, String> {
    let fields: Vec<&str> = text
        .split_whitespace()
        .filter(|word| is_field(word))
        .collect();
    let pieces: Vec<&str> = text
        .split_whitespace()
        .filter(|word| !is_field(word))
        .collect();
    let (fields, _) = exact_and_facts(&fields.join(" "))?;
    let exact = Exact::new(fields).map_err(|refusal| refusal.name().to_owned())?;
    let asked =
        Request::new(request(&pieces.join(" "))?).map_err(|refusal| refusal.name().to_owned())?;
    break_paragraph(&asked, &exact).map_err(|refusal| refusal.name().to_owned())
}

/// An answer as one line of text, as `broken` says; with `costs`, each line's cost too.
fn written(answer: &Answer, costs: bool) -> String {
    let mut words: Vec<String> = Vec::new();
    for line in answer.lines() {
        let end = match line.end() {
            LineEnd::Break(at) => at.to_string(),
            LineEnd::ParagraphEnd => "e".to_owned(),
        };
        let findings: String = line.findings().iter().map(finding_word).collect();
        let cost = if costs {
            format!(":{}", line.cost().0)
        } else {
            String::new()
        };
        let word = format!("{}-{end}{findings}{cost}", line.first());
        words.push(word);
    }
    words.push(format!("total {} work {}", answer.total().0, answer.work()));
    if answer.method() != Method::FirstFit {
        words.push(answer.method().name().to_owned());
    }
    if let Some(reason) = answer.fallback_reason() {
        words.push(reason.name().to_owned());
    }
    if let Some(rest) = answer.rest() {
        words.push(format!("rest {rest}"));
    }
    words.join(" ")
}

/// A finding as `broken` writes it: `!` and its name, with an overrun's excess.
fn finding_word(finding: &Finding) -> String {
    match finding {
        Finding::Overrun { excess } => format!("!overrun({})", excess.count()),
        Finding::LastResortBreak => format!("!{}", finding.name()),
    }
}

#[test]
fn first_fit() {
    table("first fit", &rows("first_fit"), broken);
}

/// The places of each line of the answer for a request under Exact, written as in `broken`:
/// each place as its natural length, with its shared part after a sign when it has one, the
/// lines apart by `|`. A shared part whose loss is not nought is marked `~`.
pub(crate) fn placed(text: &str) -> String {
    exact_answer(text).map_or_else(|unread| unread, |answer| written_places(&answer))
}

/// The places of an answer's lines, written as `placed` says.
fn written_places(answer: &Answer) -> String {
    let place = |place: &Place| match place.shared {
        None => place.natural.count().to_string(),
        Some(shared) => {
            let lost = match shared.lost() {
                Loss::Exact(loss) if loss.top() == 0 => "",
                Loss::Exact(_) | Loss::Mark(_) => "~",
            };
            format!(
                "{}{:+}{lost}",
                place.natural.count(),
                shared.result().count()
            )
        }
    };
    let each = answer.lines().iter().map(|line| {
        line.places()
            .iter()
            .map(place)
            .collect::<Vec<_>>()
            .join(" ")
    });
    each.collect::<Vec<_>>().join(" | ")
}

#[test]
fn places() {
    table("places", &rows("places"), placed);
}

/// A scheme for these checks alone. Its declaration and tries are set by the case. It can set
/// every line that fits when fully squeezed, gives the score it holds, and its cost spells
/// out the line facts it was handed: the line's number times 10^8, 10^7 when the widths are the same ahead, 10^6 for the first
/// line, 10^4 times its memory's first number, 100 times the glue that takes room, and the
/// charge. Its memory counts the lines. When `is_bare`, its cost is the charge alone; when
/// `stops`, it stops considering a start at the first line it cannot set.
struct TestScheme {
    declaration: Declaration,
    tries: Vec<Try>,
    score: Score,
    is_bare: bool,
    stops: bool,
}

impl Scheme for TestScheme {
    fn declaration(&self) -> Declaration {
        self.declaration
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
        Memory([7, 0, 0, 0])
    }
    fn can_set(&self, line: &LineFacts) -> Settable {
        let narrowest = line.natural.count().saturating_sub(line.shrink.count());
        match (narrowest <= line.width.count(), self.stops) {
            (true, _) => Settable::Yes,
            (false, true) => Settable::StopThisStart,
            (false, false) => Settable::No,
        }
    }
    fn score(&self, _line: &LineFacts) -> Result<Score, Refusal> {
        Ok(self.score)
    }
    fn class(&self, _line: &LineFacts, _score: Score) -> Class {
        Class(0)
    }
    fn cost(&self, line: &LineFacts, _score: Score) -> Cost {
        if self.is_bare {
            return Cost(line.charge.0.into());
        }
        let Memory([lines_before, ..]) = line.memory;
        let spelled = [
            (i128::from(line.line), 100_000_000),
            (i128::from(line.ahead == WidthsAhead::Same), 10_000_000),
            (i128::from(line.order == LineOrder::First), 1_000_000),
            (i128::from(lines_before), 10_000),
            (i128::from(line.glue_pieces), 100),
            (i128::from(line.charge.0), 1),
        ];
        Cost(
            spelled
                .iter()
                .map(|(number, place)| number.saturating_mul(*place))
                .fold(0, i128::saturating_add),
        )
    }
    fn charges(&self, _line: &LineFacts, _class: Class) -> Cost {
        Cost(0)
    }
    fn remember(&self, line: &LineFacts, _class: Class) -> Memory {
        Memory([line.memory.0[0].saturating_add(1), 0, 0, 0])
    }
    fn is_set_at_natural_width(&self, _line: &LineFacts) -> bool {
        false
    }
    fn succeeded(&self, _attempt: &Try, ways: &[WayOfBreaking<'_>]) -> bool {
        !ways.is_empty()
    }
}

/// The test scheme a case's leading words make, and the rest of the words. `step2,1` sets its
/// step; `bound-1` its memory bound; `charges1,0`, `scores1,0` and `costs1,0` its ranges;
/// `most-1` its largest shortfall or give; `refuse` refuses infinite stretch; `score11` the
/// score it gives; `notries` leaves it no try, `typed` lets its one try end at typed hyphens
/// too, `splits` at last-resort points, and `twotries` adds a second try that takes added
/// hyphens; `bare` and `stops` set those; `costspast`, `costsbelow` and `costsedge` set its costs at and past the bound of reading 22. By default its step is one unit, it takes
/// up to 2^37, reads infinite stretch, takes charges from -1,000,000 to 1,000,000, scores
/// from 0 to 10, costs from nought to 10^12, and makes one try allowing spaces.
fn test_scheme(text: &str) -> Result<(TestScheme, String), String> {
    let mut scheme = TestScheme {
        declaration: Declaration {
            name: "test",
            step: Ratio::new(1, 1).map_err(NumberRefusal::name)?,
            most_shortfall_or_give: units(1 << 37)?,
            infinite_stretch: InfiniteStretch::Read,
            charges: DeclaredRange {
                least: Charge(-1_000_000),
                most: Charge(1_000_000),
            },
            scores: DeclaredRange {
                least: Score(0),
                most: Score(10),
            },
            costs: DeclaredRange {
                least: Cost(0),
                most: Cost(1_000_000_000_000),
            },
            most_memory_difference: None,
        },
        tries: vec![Try {
            allows: vec![BreakKind::Space],
            added: Length::ZERO,
            split_charge: None,
        }],
        score: Score(0),
        is_bare: false,
        stops: false,
    };
    let mut rest = Vec::new();
    for word in text.split_whitespace() {
        if !declare(&mut scheme, word)? {
            rest.push(word);
        }
    }
    Ok((scheme, rest.join(" ")))
}

/// A try that allows spaces and one more kind of break point.
fn allowing(kind: BreakKind) -> Try {
    Try {
        allows: vec![BreakKind::Space, kind],
        added: Length::ZERO,
        split_charge: None,
    }
}

/// Sets what one word of a case says of the test scheme, as `test_scheme` lists them, and
/// says whether the word was one of them.
fn declare(scheme: &mut TestScheme, word: &str) -> Result<bool, String> {
    let most_cost: i128 = 850_705_917_302_346_158_658_436_518_579_420;
    let found = numbers(word)?;
    let (first, second) = (at(&found, 0), at(&found, 1));
    let declared = &mut scheme.declaration;
    match word.trim_end_matches(|letter: char| !letter.is_ascii_alphabetic()) {
        "step" => declared.step = Ratio::new(first, second).map_err(NumberRefusal::name)?,
        "bound" => declared.most_memory_difference = Some(Cost(first.into())),
        "charges" => {
            declared.charges = DeclaredRange {
                least: Charge(first),
                most: Charge(second),
            }
        }
        "scores" => {
            declared.scores = DeclaredRange {
                least: Score(first),
                most: Score(second),
            }
        }
        "costs" => {
            declared.costs = DeclaredRange {
                least: Cost(first.into()),
                most: Cost(second.into()),
            }
        }
        "costsedge" => {
            declared.costs = DeclaredRange {
                least: Cost(most_cost.saturating_neg()),
                most: Cost(most_cost),
            }
        }
        "costspast" => declared.costs.most = Cost(most_cost.saturating_add(1)),
        "costsbelow" => declared.costs.least = Cost(most_cost.saturating_add(1).saturating_neg()),
        "most" => declared.most_shortfall_or_give = units(first)?,
        "refuse" => declared.infinite_stretch = InfiniteStretch::Refused,
        "score" => scheme.score = Score(first),
        "notries" => scheme.tries.clear(),
        "typed" => scheme.tries = vec![allowing(BreakKind::TypedHyphen)],
        "splits" => scheme.tries = vec![allowing(BreakKind::LastResort)],
        "twotries" => scheme.tries.push(allowing(BreakKind::AddedHyphen)),
        "bare" => scheme.is_bare = true,
        "stops" => scheme.stops = true,
        _ => return Ok(false),
    }
    Ok(true)
}

/// The answer for a request under the test scheme, written as `broken` writes it with each
/// line's cost, or the name of a refusal.
pub(crate) fn tested(text: &str) -> String {
    test_answer(text).map_or_else(|unread| unread, |answer| written(&answer, true))
}

/// The places of the lines under the test scheme, written as `placed` says.
pub(crate) fn tested_places(text: &str) -> String {
    test_answer(text).map_or_else(|unread| unread, |answer| written_places(&answer))
}

/// The answer for a request under the test scheme, or the name of a refusal.
fn test_answer(text: &str) -> Result<Answer, String> {
    let (scheme, words) = test_scheme(text)?;
    let asked = Request::new(request(&words)?).map_err(|refusal| refusal.name().to_owned())?;
    break_paragraph(&asked, &scheme).map_err(|refusal| refusal.name().to_owned())
}

#[test]
fn test_scheme_cases() {
    table("test scheme", &rows("test_scheme"), tested);
}
