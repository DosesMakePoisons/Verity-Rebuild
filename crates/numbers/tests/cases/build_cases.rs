//! The builder's own checks, written while building (task list, item C8). The expected
//! numbers are the brief's, or were worked apart with exact fractions.
//!
//! A group names its rules and statements once (X4) and holds its cases as text, parted by
//! a line end or `;`. A case says what is asked, then `=>`, then the text expected; its
//! name is its group's name and its own text. A refusal is written as its fixed name.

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
    for case in cases.split([';', '\n']).map(str::trim) {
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

const RATIOS: &str = "
    4/-6 => -2/3; 0/7 => 0/1; 0/-7 => 0/1; 5/0 => zero_bottom; -9223372036854775808/0 => zero_bottom; -9223372036854775808/2 => -4611686018427387904/1; -9223372036854775808/1 => ratio_range; 1/-9223372036854775808 => ratio_range
    -9223372036854775808/-9223372036854775808 => 1/1; 0/1 turned => divide_by_zero; -2/3 turned => -3/2; -9223372036854775807/1 turned => -1/9223372036854775807; 2/3 negated => -2/3; 0/1 negated => 0/1
    9223372036854775807/1 negated => -9223372036854775807/1; 9223372036854775807/1 times 1/9223372036854775807 => 1/1; 9223372036854775807/1 times 2/1 => ratio_range; 1/9223372036854775807 times 1/2 => ratio_range
    2/3 times -3/4 => -1/2; 0/1 times 5/7 => 0/1; 1/2 minus 1/3 => 1/6; 1/6 plus 1/3 => 1/2; 1/4611686018427387904 plus 1/4611686018427387904 => 1/2305843009213693952
    1/9223372036854775807 plus 1/9223372036854775806 => ratio_range; -1/2 against 1/3 => Less; 2/4 against 1/2 => Equal; 9223372036854775807/9223372036854775806 against 9223372036854775806/9223372036854775805 => Less";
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

const COUNTS: &str = "
    9007199254740991 units => 9007199254740991; 9007199254740992 units => length_range; -9007199254740992 child => child_step_range; 9007199254740991 units plus 1 => length_range; -9007199254740991 units minus 1 => length_range
    5 units minus 7 => -2; 9007199254740991 units plus 9007199254740991 => length_range; 9007199254740991 units plus -9007199254740991 => 0; 9007199254740991 units minus -9007199254740991 => length_range
    -9223372036854775808 units => length_range; 3 units by 1/2 => 2 lost 1/2; 3 units by 1/2 down => 1 lost -1/2; 3 units by 1/2 up => 2 lost 1/2; 1 units by 1/2 => 1 lost 1/2; 1 units by 1/2 down => 0 lost -1/2
    1 units by 1/2 up => 1 lost 1/2; -1 units by 1/2 => -1 lost -1/2; -1 units by 1/2 down => -1 lost -1/2; -1 units by 1/2 up => 0 lost 1/2; -3 units by 1/2 => -2 lost -1/2; -3 units by 1/2 down => -2 lost -1/2
    -3 units by 1/2 up => -1 lost 1/2; -50800 units by 1/32 => -1588 lost -1/2; -50800 units by 1/32 down => -1588 lost -1/2; -50800 units by 1/32 up => -1587 lost 1/2; 1 units by 1/3 => 0 lost -1/3
    1 units by 1/3 down => 0 lost -1/3; 1 units by 1/3 up => 1 lost 2/3; -1 units by 1/3 => 0 lost 1/3; -1 units by 1/3 down => -1 lost -2/3; -1 units by 1/3 up => 0 lost 1/3; 144000000 units by 1/50 => 2880000 lost 0/1
    100 units by 1/3 => 33 lost -1/3; 33 units by 3/1 => 99 lost 0/1; 9 units by -1/1 => -9 lost 0/1; 1 units by -1/2 => -1 lost -1/2; 7 units by 0/1 up => 0 lost 0/1
    9007199254740991 units by 9223372036854775807/9223372036854775806 => 9007199254740991 lost -9007199254740991/9223372036854775806
    9007199254740991 units by 9223372036854775807/9223372036854775806 down => 9007199254740991 lost -9007199254740991/9223372036854775806; 9007199254740991 units by 9223372036854775807/9223372036854775806 up => length_range
    9007199254740991 units by 2/1 => length_range; 9007199254740 units to child => 9007199254740000; 9007199254741 units to child => child_step_range; -9007199254741 units to child => child_step_range
    1000 child to units => 1 lost 0/1; 125 child to units => 0 lost -1/8; 1500 child to units => 2 lost 1/2; 1500 child to units down => 1 lost -1/2; -500 child to units => -1 lost -1/2; -500 child to units up => 0 lost 1/2
    1 child to units => 0 lost -1/1000; 1 child to units up typed => 1 lost 999/1000 typed; 1331 child by 5/4 to units => 2 lost 269/800; 1 units by 5/4 => 1 lost -1/4; 1 child by 4000/1 to units => 4 lost 0/1
    1 units by 1/3 to child => 333 lost -1/3; 1 units by -1/3 to child down => -334 lost -2/3; 7 child by 1/3 => 2 lost -1/3; 7 child by 1/3 up => 3 lost 2/3; 9007199254740991 child by 2/1 => child_step_range
    9007199254741 units by 1/1 to child => child_step_range; 9007199254740991 child by 2000/1 to units => length_range; 9007199254740991 child by 1000/1 to units => 9007199254740991 lost 0/1";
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

const ANGLES: &str = "
    angle 180000000000 => angle_range; angle -180000000001 => angle_range; angle -180000000000 => -180000000000; angle 179999999999 => 179999999999; turns 180000000000 => -180000000000; turns 360000000000 => 0
    turns -180000000001 => 179999999999; turns 9223372036854775807 => -43145224193; turns -9223372036854775808 => 43145224192; 179999999999 plus 1 => -180000000000; -180000000000 plus -180000000000 => 0
    -180000000000 minus 1 => 179999999999; quarters 0 => Some(Zero); quarters 90000000000 => Some(One); quarters -180000000000 => Some(Two); quarters -90000000000 => Some(Three); quarters 90000000001 => None
    negated -180000000000 => -180000000000; skew 90000000000 => skew_range; skew -90000000000 => skew_range; skew 89999999999 => 89999999999; skew -89999999999 => -89999999999; unskew 89999999999 => -89999999999
    fault name => working_fault";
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

const QUARTER_TURNS: &str = "
    Zero 9 10 => (9, 10); One 9 10 => (-10, 9); Two 9 10 => (-9, -10); Three 9 10 => (10, -9); One 1 0 => (0, 1); One 9007199254740991 -9007199254740991 => (9007199254740991, 9007199254740991)";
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

const DECIMALS: &str = "
    digits 999999999999999999 places 18 => 999999999999999999e-18; digits 1 places 19 => decimal_range; digits 1000000000000000000 places 0 => decimal_range; digits -1000000000000000000 places 0 => decimal_range
    1.20 plus 1.2 => 240e-2; 1.20 minus 1.2 => 0e-2; 1.5 plus 2 => 35e-1; 1.20 negated => -120e-2; 0.00 negated => 0e-2; 0.1 plus 999999999999999999 => decimal_range; -0.5 times 0.5 => -25e-2; 1.20 times 1.2 => 1440e-3
    0.000000000000000000 times 0.0 => decimal_range; 0.0000000001 times 0.0000000001 => decimal_range; 123456789.123456789 times 2.000000001 => decimal_range; 1.20 amount 1.2 => Equal; 1.2 ordered 1.20 => Less
    1.20 ordered 1.3 => Less; 0.00 ordered 0 => Greater; 0.02 ratio => 1/50; 1.20 ratio => 6/5; 1.2 ratio => 6/5";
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

const ROUNDINGS: &str = "
    123456789.123456789 times 2.000000001 to 9 => 246913578370370367 lost -123456789/1000000000; 0.0000000001 times 0.0000000001 to 18 => 0 lost -1/100; 1.20 times 1.2 to 19 => decimal_range; 0 to 19 => decimal_range
    1.20 times 1.2 to 3 => 1440 lost 0/1; 1.20 times 1.2 to 5 => 144000 lost 0/1; 999999999999999999 times 10 to 0 => decimal_range; 1.2 to 2 => 120 lost 0/1; 1.2 to 1 => 12 lost 0/1; 1.25 to 1 => 13 lost 1/2
    -1.25 to 1 => -13 lost -1/2; 20.695475 to 2 => 2070 lost 181/400; 20.695475 to 2 up => 2070 lost 181/400; 20.695475 to 2 down => 2069 lost -219/400; 999999999999999999 to 1 => decimal_range; 1 over 3 to 4 => 3333 lost -1/3
    1 over 3 to 4 up => 3334 lost 2/3; 1 over 8 to 2 => 13 lost 1/2; 1 over 8 to 2 down => 12 lost -1/2; 1 over -8 to 2 => -13 lost -1/2; 0 over 7 to 3 => 0 lost 0/1; -1 over 8 to 2 => -13 lost -1/2
    -1 over 8 to 2 up => -12 lost 1/2; 1 over 3 to 19 => decimal_range; 1 over 0 to 19 => divide_by_zero; 1 over 0.0 to 2 => divide_by_zero; 1 over 0.00 to 2 => divide_by_zero; 999999999999999999 over 0.1 to 0 => decimal_range
    999999999999999999 over 0.000000000000000001 to 18 => decimal_range; 12.5 as units units/mm => 1800000 lost 0/1; 1 as units units/inch => 3657600 lost 0/1; 1 as child child/point => 50800000 lost 0/1
    1 as child child/inch => 3657600000 lost 0/1; 1 as angle nanodegrees/degree => 1000000000 lost 0/1; 1.20 as units units/point typed => 60960 lost 0/1 typed; 1.2 as units units/point => 60960 lost 0/1
    0.00001 as units units/point => 1 lost 123/250; 0.001 as child child/mm => 144000 lost 0/1; 999999999999999999 as units 144000/1 => length_range; 999999999999999999 as child 144000000/1 => child_step_range
    0.500000000000000000 as units 9223372036854775806/9223372036854775807 => 0 lost -4611686018427387903/9223372036854775807
    0.500000000000000000 as units 9223372036854775806/9223372036854775807 up => 1 lost 4611686018427387904/9223372036854775807
    0.500000000000000000 as units 9223372036854775807/9223372036854775806 => 1 lost 9223372036854775805/18446744073709551612; 180 as angle nanodegrees/degree => -180000000000 lost 0/1
    180.0000000005 as angle 1000000000/1 => -179999999999 lost 1/2; 999999999999999999 as angle 9223372036854775807/1 => -156854775807 lost 0/1; 89.9999999995 as skew 1000000000/1 => skew_range
    89.9999999995 as skew 1000000000/1 up => skew_range; 89.9999999995 as skew 1000000000/1 down => 89999999999 lost -1/2; -89.9999999995 as skew 1000000000/1 => skew_range; -89.9999999995 as skew 1000000000/1 down => skew_range
    -89.9999999995 as skew 1000000000/1 up => -89999999999 lost 1/2";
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

const WALKS: &str = "
    child 1 to-child 1/2 to-units 4000/1 round 0 => 2 lost 0/1; child -500 to-units 1/1 round 1 => 0 lost -1/2; child 1499 to-child 1/3 to-units 1/1 round 0 => 0 lost -1499/3000
    child 1499 to-child -1/3 to-units 1/1 round 0 => 0 lost 1499/3000; child 7 to-child 1/3 plus 5 to-units 5/4 round -12 parent_grid => -12 lost -11/1200 parent_grid
    child -1 to-child 1/2 plus 1 to-child 1/1 round 0 => 1 lost 1/2; child 123456 to-child 1/1 plus 0 to-child 1/1 round 0 => 123456 lost 0/1
    child 997 to-child A plus 0 to-units B round 0 => 1 lost 276701161105661657163725377858577971/92233720368547748606627963145224217000
    child 997 to-child A to-units B plus -2 round 0 => -1 lost 276701161105661657163725377858577971/92233720368547748606627963145224217000; child 997 to-child A to-units B plus -2 => fits
    child 997 to-child A to-units B plus 2 => unrounded_range; child 997 to-child A to-units B plus 2 to-units 0/1 => unrounded_range; units 3 to-units 0/1 round 0 parent_grid => 0 lost 0/1 parent_grid
    child 1997 to-child A to-units B => unrounded_range; child 1997 to-units B round 0 => 2 lost 30000000000003991/9999999999999999000
    child 1997 to-child A round 0 working_limit => 1997 lost 3994/9223372036854775783 working_limit; child 100 to-child Q to-child Q => unrounded_range
    child 100 to-child Q round 0 => 100 lost 3200000000000000000/8000000000000000001; child 100 to-child Q to-units 1000/1 round 0 => 100 lost 3200000000000000000/8000000000000000001
    child 100 to-child Q round 0 down => 99 lost -4800000000000000001/8000000000000000001; child 99 to-child Q round 0 down => 98 lost -536888888888888889/888888888888888889
    child 100 to-child Q round 0 up => 100 lost 3200000000000000000/8000000000000000001; child 100 to-child -Q round 0 down => -100 lost -3200000000000000000/8000000000000000001
    child 99 to-child -Q round 0 up => -98 lost 536888888888888889/888888888888888889
    child 9007199254740991 to-units 1000000000001/1000000000003 to-child 4000000001/1000000000007 round 0 => 36028797027647 lost 95918508264441482839596/1000000000010000000000021
    units 9007199254740991 to-units 2/1 round -9007199254740991 => 9007199254740991 lost 0/1; units 9007199254740991 to-units 2/1 round 0 => length_range; units 9007199254740991 to-child 1/1 round 0 => child_step_range
    child 7 to-units 1/3 round 5 => 5 lost -7/3000; child 7 to-units 1/3 plus 5 to-child 3/1 plus -15000 round 0 => 7 lost 0/1";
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

const DOUBLES: &str = "
    3FF8000000000000 units 1/1 => 2 lost 1/2; 3FF8000000000000 units 1/1 down => 1 lost -1/2; 3FE0000000000000 units 1/1 => 1 lost 1/2; 4004000000000000 units 1/1 => 3 lost 1/2; BFE0000000000000 units 1/1 up => 0 lost 1/2
    BFE0000000000000 units 1/1 => -1 lost -1/2; 8000000000000000 units 1/1 => 0 lost 0/1; 0000000000000000 units 1/1 up => 0 lost 0/1; 3FB999999999999A units 50800/1 => 5080 lost -635/2251799813685248
    3FB999999999999A child 50800000/1 typed => 5080000 lost -79375/281474976710656 typed; 3810000000000000 units 1/1 => 0 lost -1/85070591730234615865843651857942052864
    3800000000000000 units 2/1 => 0 lost -1/85070591730234615865843651857942052864; 3800000000000000 units 1/1 => 0 lost just_below; 3800000000000000 units 1/1 down => 0 lost just_below
    3800000000000000 units 1/1 up => 1 lost almost_step_above; 0000000000000001 units 1/1 => 0 lost just_below; 0000000000000001 child 1/1 down => 0 lost just_below; 0000000000000001 skew 1/1 up => 1 lost almost_step_above
    B800000000000000 units 1/1 => 0 lost just_above; B800000000000000 units 1/1 up => 0 lost just_above; B800000000000000 units 1/1 down => -1 lost almost_step_below; 3800000000000000 units -1/1 => 0 lost just_above
    3800000000000000 units -1/1 up => 0 lost just_above; 3800000000000000 angle -1/1 down => -1 lost almost_step_below; 0000000000000001 units 9223372036854775807/1 up => 1 lost almost_step_above
    4340000000000000 child 1/1 => child_step_range; 3CA0000000000000 units 1/9223372036854775807 => 0 lost -1/83076749736557242047480742012780544; 4340000000000000 units 1/1 => length_range
    7FE1CCF385EBC8A0 units 1/1 => length_range; 7FE1CCF385EBC8A0 skew 1/1 => skew_range; 433FFFFFFFFFFFFF units 1/1 => 9007199254740991 lost 0/1; 433FFFFFFFFFFFFF units 1/3 => 3002399751580330 lost -1/3
    C33FFFFFFFFFFFFF child 2/3 down => -6004799503160661 lost -1/3; 7FF0000000000000 units 0/1 => not_finite; FFF0000000000000 child 0/1 => not_finite; 7FF8000000000000 angle 0/1 => not_finite
    7FF0000000000001 skew 0/1 => not_finite; 4066800000000000 angle 1000000000/1 => -180000000000 lost 0/1; 7FE1CCF385EBC8A0 angle 1000000000/1 => -64000000000 lost 0/1; 7FE1CCF385EBC8A0 angle 1/3 => 50074372779 lost 1/3
    FFE1CCF385EBC8A0 angle 1/3 => -50074372779 lost -1/3; 7FE1CCF385EBC8A0 angle 1/7 down => -81396697381 lost -3/7; FFE1CCF385EBC8A0 angle 5/7 up => 46983486903 lost 1/7; 4340000000000001 angle 1/4 => -186314751 lost 1/2
    4340000000000001 angle 1/4 down => -186314752 lost -1/2; C340000000000001 angle 1/4 => 186314751 lost -1/2; C340000000000001 angle 1/4 up => 186314752 lost 1/2
    7FEFFFFFFFFFFFFF angle 9223372036854775807/9223372036854775806 => -164593737728 lost 1097364144128/4611686018427387903; 4056800000000000 skew 1000000000/1 => skew_range
    4056600000000000 skew 1000000000/1 => 89500000000 lost 0/1";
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
