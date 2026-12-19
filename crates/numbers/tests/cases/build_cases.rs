//! The builder's own checks, written while building (task list, item C8). The expected
//! numbers are the brief's, or were worked apart with exact fractions.
//!
//! Each group names its rules and statements once (X4). Its fixture has one case per
//! line, with the request and expected answer separated by `=>`. A refusal uses its
//! fixed name. The 300-level chain is generated below.

use verity_numbers::angle::Angle;
use verity_numbers::child_steps::ChildSteps;
use verity_numbers::decimal::Decimal;
use verity_numbers::double;
use verity_numbers::length::Length;
use verity_numbers::measure;
use verity_numbers::quarter_turn::QuarterTurns;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::{Cause, Direction, Loss, Rounded, Rounding};
use verity_numbers::skew::Skew;
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

const UNITS: fn(Length) -> i64 = Length::count;
const CHILD: fn(ChildSteps) -> i64 = ChildSteps::count;

/// Runs one group and names every case whose text differs from the text expected (X2).
/// `give` turns what a case asks into text, or gives `None` if it cannot read the case.
fn failing(group: &str, cases: &str, give: fn(&str) -> Option<String>) -> Vec<String> {
    let mut failures = Vec::new();
    for case in cases.lines().map(str::trim) {
        let (asked, want) = case.split_once("=>").unwrap_or((case, ""));
        let got = give(asked).unwrap_or_else(|| "nothing, as it cannot be read".to_owned());
        if !case.is_empty() && got != want.trim() {
            failures.push(format!("{group}: {case}: got {got}"));
        }
    }
    failures
}

/// The whole numbers written in a case, in order, when there are exactly `N` of them.
fn numbers<const N: usize>(asked: &str) -> Option<[i64; N]> {
    let is_outside_number = |letter: char| !(letter.is_ascii_digit() || letter == '-');
    let found = asked.split(is_outside_number);
    let found: Vec<i64> = found.filter_map(|word| word.parse().ok()).collect();
    found.try_into().ok()
}

/// The ratio a word writes, such as `-2/3`. `A`, `B` and `Q` are three ratios of Chi 13.
fn by(word: &str) -> Option<Ratio> {
    let word = word.replace('A', "9223372036854775781/9223372036854775783");
    let word = word.replace('B', "9999999999999997/9999999999999999");
    let word = word.replace('Q', "7968000000000000001/8000000000000000001");
    numbers(&word).and_then(|[top, bottom]| Ratio::new(top, bottom).ok())
}

/// The measure a word names, or the ratio it writes.
fn measure(word: &str) -> Option<Ratio> {
    Some(match word {
        "units/point" => measure::UNITS_PER_POINT,
        "units/inch" => measure::UNITS_PER_INCH,
        "units/mm" => measure::UNITS_PER_MILLIMETRE,
        "child/point" => measure::CHILD_STEPS_PER_POINT,
        "child/inch" => measure::CHILD_STEPS_PER_INCH,
        "child/mm" => measure::CHILD_STEPS_PER_MILLIMETRE,
        "nanodegrees/degree" => measure::NANODEGREES_PER_DEGREE,
        _ => return by(word),
    })
}

/// The rounding a case names: nearest and `scale` where it names no other.
fn rounding(asked: &str) -> Rounding {
    let directions = [("down", Direction::Down), ("up", Direction::Up)];
    let causes = [Cause::Typed, Cause::ParentGrid, Cause::WorkingLimit];
    let is_named = |name: &str| asked.split_whitespace().any(|word| word == name);
    let direction = directions.into_iter().find(|(name, _)| is_named(name));
    let cause = causes.into_iter().find(|cause| is_named(cause.name()));
    Rounding {
        direction: direction.map_or(Direction::Nearest, |(_, direction)| direction),
        cause: cause.unwrap_or(Cause::Scale),
    }
}

/// A rounding as `2 lost 1/2`, then its cause where that is not `scale`; or its refusal.
fn rounded<T: Copy>(made: Result<Rounded<T>, Refusal>, count: fn(T) -> i64) -> String {
    named(made.map(|rounded| {
        let lost = match rounded.lost() {
            Loss::Exact(lost) => format!("{}/{}", lost.top(), lost.bottom()),
            Loss::Mark(mark) => mark.name().to_owned(),
        };
        let (count, cause) = (count(rounded.result()), rounded.cause().name());
        let text = format!("{count} lost {lost} {cause}");
        text.trim_end_matches(" scale").to_owned()
    }))
}

fn named(made: Result<String, Refusal>) -> String {
    made.unwrap_or_else(|refusal| refusal.name().to_owned())
}
fn plain<T>(made: Result<T, Refusal>, count: fn(T) -> i64) -> String {
    named(made.map(|made| count(made).to_string()))
}
fn ratio(made: Ratio) -> String {
    format!("{}/{}", made.top(), made.bottom())
}

const RATIOS: &str = include_str!("../fixtures/ratios.cases");

fn ratio_case(asked: &str) -> Option<String> {
    let made = |word: &str| numbers(word).map(|[top, bottom]| Ratio::new(top, bottom));
    let words: Vec<&str> = asked.split_whitespace().collect();
    Some(match words.as_slice() {
        [one] => named(made(one)?.map(ratio)),
        [one, "turned"] => named(made(one)?.and_then(Ratio::turn_over).map(ratio)),
        [one, "negated"] => named(made(one)?.map(|made| ratio(made.negate()))),
        [one, "times", other] => named(by(one)?.multiply(by(other)?).map(ratio)),
        [one, "plus", other] => named(by(one)?.plus(by(other)?).map(ratio)),
        [one, "minus", other] => named(by(one)?.minus(by(other)?).map(ratio)),
        [one, "against", other] => format!("{:?}", by(one)?.cmp(&by(other)?)),
        _ => return None,
    })
}

const COUNTS: &str = include_str!("../fixtures/counts.cases");

fn count_case(asked: &str) -> Option<String> {
    let (near, is_crossing) = (rounding(asked), asked.contains(" to "));
    let is_units = asked.split_whitespace().nth(1) == Some("units");
    if let Some([first, second]) = numbers(asked) {
        let (first, second) = (Length::new(first).ok()?, Length::new(second).ok()?);
        let is_sum = asked.contains("plus");
        let join: fn(_, _) -> _ = if is_sum { Length::plus } else { Length::minus };
        return Some(plain(join(first, second), UNITS));
    }
    let Some([count, top, bottom]) = numbers(asked) else {
        let [count] = numbers(asked)?;
        let (length, steps) = (Length::new(count), ChildSteps::new(count));
        return Some(match (is_units, is_crossing) {
            (true, false) => plain(length, UNITS),
            (true, true) => plain(length.and_then(Length::to_child_steps), CHILD),
            (false, false) => plain(steps, CHILD),
            (false, true) => rounded(steps.and_then(|steps| steps.to_length(near)), UNITS),
        });
    };
    let (length, steps) = (Length::new(count).ok()?, ChildSteps::new(count).ok()?);
    let by = Ratio::new(top, bottom).ok()?;
    Some(match (is_units, is_crossing) {
        (true, false) => rounded(length.scale(by, near), UNITS),
        (true, true) => rounded(length.scale_to_child_steps(by, near), CHILD),
        (false, false) => rounded(steps.scale(by, near), CHILD),
        (false, true) => rounded(steps.scale_to_length(by, near), UNITS),
    })
}

const ANGLES: &str = include_str!("../fixtures/angles.cases");

fn angle_case(asked: &str) -> Option<String> {
    let words: Vec<&str> = asked.split_whitespace().collect();
    let turns = |word: &str| word.parse().ok().map(Angle::new_by_whole_turns);
    let skew = |word: &str| word.parse().ok().map(Skew::new);
    Some(match words.as_slice() {
        ["angle", count] => plain(Angle::new(count.parse().ok()?), Angle::count),
        ["turns", count] => turns(count)?.count().to_string(),
        [one, "plus", other] => turns(one)?.plus(turns(other)?).count().to_string(),
        [one, "minus", other] => turns(one)?.minus(turns(other)?).count().to_string(),
        ["negated", count] => turns(count)?.negate().count().to_string(),
        ["quarters", count] => format!("{:?}", turns(count)?.quarter_turns()),
        ["skew", count] => plain(skew(count)?, Skew::count),
        ["unskew", count] => plain(skew(count)?.map(Skew::negate), Skew::count),
        ["fault", "name"] => Refusal::WorkingFault.name().to_owned(),
        _ => return None,
    })
}

const QUARTER_TURNS: &str = include_str!("../fixtures/quarter_turns.cases");

/// Turns a pair as lengths, child steps and both unrounded counts; all four must agree.
fn turn_case(asked: &str) -> Option<String> {
    use QuarterTurns::{One, Three, Two, Zero};
    let ([first, second], near) = (numbers(asked)?, rounding(asked));
    let mut turns = [Zero, One, Two, Three].into_iter();
    let turns = turns.find(|turns| asked.starts_with(&format!("{turns:?}")))?;
    let (no_length, no_steps) = (Length::ZERO, ChildSteps::ZERO);
    let units = |place: UnroundedLength| Some(place.round(no_length, near).ok()?.result());
    let child = |place: UnroundedChildSteps| Some(place.round(no_steps, near).ok()?.result());
    let (one, other) = (Length::new(first).ok()?, Length::new(second).ok()?);
    let exact = UnroundedLength::new;
    let lengths = turns.turn_lengths(one, other);
    let (one, other) = turns.turn_unrounded_lengths(exact(one), exact(other));
    let is_one_length = lengths == (units(one)?, units(other)?);
    let (one, other) = (ChildSteps::new(first).ok()?, ChildSteps::new(second).ok()?);
    let exact = UnroundedChildSteps::new;
    let steps = turns.turn_child_steps(one, other);
    let (one, other) = turns.turn_unrounded_child_steps(exact(one), exact(other));
    let is_one_count = steps == (child(one)?, child(other)?);
    let turned = format!("({}, {})", lengths.0.count(), lengths.1.count());
    let as_steps = format!("({}, {})", steps.0.count(), steps.1.count());
    (is_one_length && is_one_count && turned == as_steps).then_some(turned)
}

const DECIMALS: &str = include_str!("../fixtures/decimals.cases");

/// The decimal a word writes, such as `-1.20`, with as many places as it shows.
fn written(word: &str) -> Option<Decimal> {
    let (whole, fraction) = word.split_once('.').unwrap_or((word, ""));
    let digits = format!("{whole}{fraction}").parse().ok()?;
    Decimal::new(digits, u8::try_from(fraction.len()).ok()?).ok()
}

/// A case about exact decimals. A decimal is written as digits and places: 2.40 is `240e-2`.
fn decimal_case(asked: &str) -> Option<String> {
    let decimal = |made: Decimal| format!("{}e-{}", made.digits(), made.places());
    let words: Vec<&str> = asked.split_whitespace().collect();
    Some(match words.as_slice() {
        ["digits", count, "places", places] => {
            named(Decimal::new(count.parse().ok()?, places.parse().ok()?).map(decimal))
        }
        [one, "negated"] => decimal(written(one)?.negate()),
        [one, "ratio"] => named(written(one)?.to_ratio().map(ratio)),
        [one, "plus", other] => named(written(one)?.plus(written(other)?).map(decimal)),
        [one, "minus", other] => named(written(one)?.minus(written(other)?).map(decimal)),
        [one, "times", other] => named(written(one)?.multiply(written(other)?).map(decimal)),
        [one, "amount", other] => format!("{:?}", written(one)?.compare_amount(written(other)?)),
        [one, "ordered", other] => format!("{:?}", written(one)?.cmp(&written(other)?)),
        _ => return None,
    })
}

const ROUNDINGS: &str = include_str!("../fixtures/roundings.cases");

/// A case about a decimal rounding. A rounded decimal is written as its digits alone.
fn decimal_rounding_case(asked: &str) -> Option<String> {
    let words: Vec<&str> = asked.split_whitespace().collect();
    let (near, digits) = (rounding(asked), Decimal::digits);
    let one = written(words.first()?)?;
    Some(match words.get(1..)? {
        ["to", places, ..] => rounded(one.to_places(places.parse().ok()?, near), digits),
        ["times", other, "to", places, ..] => {
            let (other, places) = (written(other)?, places.parse().ok()?);
            rounded(one.multiply_to_places(other, places, near), digits)
        }
        ["over", other, "to", places, ..] => rounded(
            one.divide(written(other)?, places.parse().ok()?, near),
            digits,
        ),
        ["as", "units", by, ..] => rounded(one.to_length(measure(by)?, near), UNITS),
        ["as", "child", by, ..] => rounded(one.to_child_steps(measure(by)?, near), CHILD),
        ["as", "angle", by, ..] => rounded(one.to_angle(measure(by)?, near), Angle::count),
        ["as", "skew", by, ..] => rounded(one.to_skew(measure(by)?, near), Skew::count),
        _ => return None,
    })
}

const WALKS: &str = include_str!("../fixtures/walks.cases");

/// A place on a walk through levels: an unrounded count of one grid or of the other.
#[derive(Debug, Clone, Copy)]
enum Place {
    Units(UnroundedLength),
    Child(UnroundedChildSteps),
}

/// Follows a walk by hand, two words at a time: a start (`child 7`), then exact steps
/// (`plus 5`, `to-units 1/3`), then perhaps `round` with an origin. Gives the rounding, the
/// first refusal, or `fits` where the walk ends unrounded.
fn walk_case(asked: &str) -> Option<String> {
    use Place::{Child, Units};
    let words: Vec<&str> = asked.split_whitespace().collect();
    let near = rounding(asked);
    let mut place = Units(UnroundedLength::new(Length::ZERO));
    for &[verb, number] in words.as_chunks().0 {
        let count: Option<i64> = number.parse().ok();
        let units = count.and_then(|count| Length::new(count).ok());
        let child = count.and_then(|count| ChildSteps::new(count).ok());
        let moved = match (verb, place) {
            ("units", _) => Ok(Units(UnroundedLength::new(units?))),
            ("child", _) => Ok(Child(UnroundedChildSteps::new(child?))),
            ("plus", Units(place)) => place.plus(units?).map(Units),
            ("plus", Child(place)) => place.plus(child?).map(Child),
            ("to-units", Units(place)) => place.scale(by(number)?).map(Units),
            ("to-units", Child(place)) => place.scale_to_length(by(number)?).map(Units),
            ("to-child", Units(place)) => place.scale_to_child_steps(by(number)?).map(Child),
            ("to-child", Child(place)) => place.scale(by(number)?).map(Child),
            ("round", Units(place)) => return Some(rounded(place.round(units?, near), UNITS)),
            ("round", Child(place)) => return Some(rounded(place.round(child?, near), CHILD)),
            _ => return None,
        };
        place = match moved {
            Ok(place) => place,
            Err(refusal) => return Some(refusal.name().to_owned()),
        };
    }
    Some("fits".to_owned())
}

const DOUBLES: &str = include_str!("../fixtures/doubles.cases");

/// A double's bits, written in base 16, times a measure, rounded to steps of one kind.
fn double_case(asked: &str) -> Option<String> {
    let words: Vec<&str> = asked.split_whitespace().collect();
    let &[bits, kind, measure, ..] = words.as_slice() else {
        return None;
    };
    let (bits, measure) = (u64::from_str_radix(bits, 16).ok()?, by(measure)?);
    let near = rounding(asked);
    Some(match kind {
        "units" => rounded(double::length_from_bits(bits, measure, near), UNITS),
        "child" => rounded(double::child_steps_from_bits(bits, measure, near), CHILD),
        "angle" => rounded(double::angle_from_bits(bits, measure, near), Angle::count),
        "skew" => rounded(double::skew_from_bits(bits, measure, near), Skew::count),
        _ => return None,
    })
}

#[test]
fn every_builder_table_keeps_its_cases() {
    for (name, data, count) in [
        ("ratios", RATIOS, 27),
        ("counts", COUNTS, 63),
        ("angles", ANGLES, 24),
        ("quarter turns", QUARTER_TURNS, 6),
        ("decimals", DECIMALS, 22),
        ("roundings", ROUNDINGS, 52),
        ("walks", WALKS, 30),
        ("doubles", DOUBLES, 50),
    ] {
        let cases = data.lines().filter(|line| !line.trim().is_empty());
        assert_eq!(cases.count(), count, "{name}");
    }
}

#[test]
fn build_cases() {
    let pair = " to-units 1/3 plus 5 to-child 3/1 plus -15000".repeat(150);
    let chain = format!("child 7{pair} round 0 => 7 lost 0/1");
    let failures = [
        failing("N4, C3: Rat 1 to Rat 6", RATIOS, ratio_case),
        failing("N1, N3, N7: Len, Rnd 3, Chi 3 to 7", COUNTS, count_case),
        failing("N5, N6: Ang 2 to 5, Skw 1", ANGLES, angle_case),
        failing("N6: Ang 6", QUARTER_TURNS, turn_case),
        failing("N8: Dec 1 to 4, Rat 7", DECIMALS, decimal_case),
        failing(
            "N8, N5: Dec 4 to 7, Rnd 4",
            ROUNDINGS,
            decimal_rounding_case,
        ),
        failing("N7: Chi 9 to Chi 13", WALKS, walk_case),
        failing("X10: a chain of 300 levels", &chain, walk_case),
        failing("G1, N3: Dbl 1 to Dbl 4", DOUBLES, double_case),
    ];
    let report = failures.concat().join(" | ");
    assert!(report.is_empty(), "failing cases: {report}");
}
