//! Long paragraphs under the whole-paragraph search (task T16; decisions 6, 9 and 36; reading
//! 2.5.4; X1, X2, X4, X12): ordinary words, 400 and then 2,000 of them, and the limit of 100,000
//! pieces from both sides.
//!
//! The checker cannot list the sets of a long paragraph, so its cheapest set is not known here.
//! What is held instead: the method is `whole_paragraph` with no fallback reason; every line can
//! be set, and each costs what the checker says; the total is no more than first fit's, whose own
//! lines can all be set; and, for the 400 words, no one break moved to the break point before it
//! or after it gives a cheaper legal set.
//!
//! **The words** are drawn from a fixed seed, in guide units, as text of about 10 points might
//! measure: one box of 6 to 50 points; a space of 3 points that stretches by a half and shrinks
//! by a third; one word in twenty with a typed hyphen, charged 50, that adds nothing. They hold
//! no tab, no standing give and no word wider than its line.

use super::first_fit_reckoning::{EXACT_TRY, EndOfLine, ends_of, first_fit};
use super::request_text::{Written, parts};
use super::seeded::Seeded;
use super::seen::{AnswerSeen, checked_cost};
use super::whole_paragraph::{differences, fallen_back, whole_answer};
use super::{expect, finish};

/// The seed of the words.
const SEED: u64 = 20_261_227;

/// `words` ordinary words, as the opening comment describes.
fn ordinary_words(words: usize) -> String {
    let mut seeded = Seeded::new(SEED);
    let mut pieces = Vec::new();
    for word in 0..words {
        if word > 0 {
            pieces.push("g152400/76200/50800 s".to_owned());
        }
        pieces.push(format!("b{}", seeded.within(304_800, 2_540_000)));
        if seeded.one_in(1, 20) {
            pieces.push(format!("h/50/0 b{}", seeded.within(304_800, 1_270_000)));
        }
    }
    pieces.join(" ")
}

/// The breaks an answer's lines end at.
fn breaks_of(answer: &AnswerSeen) -> Vec<usize> {
    answer
        .lines
        .iter()
        .filter_map(|line| match line.end {
            EndOfLine::Break(at) => Some(at),
            EndOfLine::ParagraphEnd => None,
        })
        .collect()
}

/// The checker's total for the set `ends`, if every line can be set, and nothing if one cannot.
fn legal_total(written: &Written<'_>, ends: &[usize]) -> Result<Option<i128>, String> {
    let (lines, total) =
        checked_cost(written, ends)?.map_err(|why| format!("the checker gives no set: {why}"))?;
    Ok(lines.iter().all(|line| line.settable).then_some(total))
}

/// The checker's total for first fit's own breaks, if every line can be set.
fn first_fit_total(written: &Written<'_>) -> Result<Option<i128>, String> {
    let lines = first_fit(&parts(written)?, EXACT_TRY)?;
    legal_total(written, &ends_of(&lines))
}

/// The failures every long paragraph is held to.
fn walk_long(
    case: &str,
    written: &Written<'_>,
    answer: &AnswerSeen,
) -> Result<Vec<String>, String> {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        &format!("decision 36 {case}: the search answers, with no fallback"),
        &(answer.method, answer.fallback),
        &("whole_paragraph", None),
    );
    expect(
        &mut failures,
        &format!("decision 41 {case}: every line can be set, at the checker's total"),
        &legal_total(written, &breaks_of(answer))?,
        &Some(answer.total),
    );
    match first_fit_total(written)? {
        None => failures.push(format!(
            "{case}: a line of first fit's cannot be set, so the case proves nothing"
        )),
        Some(total) if answer.total > total => failures.push(format!(
            "decision 6 {case}: the total {} is above first fit's {total}",
            answer.total
        )),
        Some(_) => {}
    }
    Ok(failures)
}

/// The break points of the written pieces, by index.
fn break_points(written: &Written<'_>) -> Vec<usize> {
    written
        .pieces
        .split(' ')
        .enumerate()
        .filter(|(_, token)| token.starts_with(['s', 'h']))
        .map(|(at, _)| at)
        .collect()
}

/// The sets one break away from `breaks`: each break moved to the break point just before it or
/// just after it, where the set stays in order.
fn sets_beside(breaks: &[usize], points: &[usize]) -> Vec<Vec<usize>> {
    let mut sets = Vec::new();
    for (index, taken) in breaks.iter().enumerate() {
        let before = points.iter().rev().find(|point| *point < taken);
        let after = points.iter().find(|point| *point > taken);
        for moved in [before, after].into_iter().flatten() {
            let mut set: Vec<usize> = breaks.iter().copied().filter(|at| at != taken).collect();
            set.insert(index, *moved);
            sets.push(set);
        }
    }
    sets.retain(|set| set.is_sorted_by(|one, next| one < next));
    sets
}

#[test]
fn long_ordinary_paragraph_cases() {
    let mut failures = Vec::new();
    for (words, width) in [
        (400, "17526000"),
        (400, "9144000"),
        (2_000, "17526000"),
        (2_000, "9144000"),
    ] {
        let pieces = ordinary_words(words);
        let written = Written {
            pieces: &pieces,
            widths: width,
            settings: "-",
        };
        let case = format!("{words} words in lines of {width}, seed {SEED}");
        let found = whole_answer(&written).and_then(|answer| walk_long(&case, &written, &answer));
        match found {
            Ok(found) => failures.extend(found),
            Err(why) => failures.push(format!("{case}: {why}")),
        }
    }
    finish(&failures);
}

/// The failures of the sets one break away from the answer to `written`.
fn walk_beside(case: &str, written: &Written<'_>) -> Result<Vec<String>, String> {
    let answer = whole_answer(written)?;
    let sets = sets_beside(&breaks_of(&answer), &break_points(written));
    let mut failures = Vec::new();
    let mut legal = 0_usize;
    for set in &sets {
        let Some(total) = legal_total(written, set)? else {
            continue;
        };
        legal = legal.saturating_add(1);
        if total < answer.total {
            failures.push(format!(
                "decision 6 {case}: the total {} is above {total}, of the legal set {set:?}",
                answer.total
            ));
        }
    }
    if legal == 0 {
        failures.push(format!(
            "{case}: no legal set was tried, so nothing is proved"
        ));
    }
    Ok(failures)
}

#[test]
fn no_cheaper_set_beside_the_answer() {
    let pieces = ordinary_words(400);
    let mut failures = Vec::new();
    for width in ["17526000", "9144000", "17526000,9144000,13208000"] {
        let written = Written {
            pieces: &pieces,
            widths: width,
            settings: "-",
        };
        let case = format!("400 words in lines of {width}, seed {SEED}");
        match walk_beside(&case, &written) {
            Ok(found) => failures.extend(found),
            Err(why) => failures.push(format!("{case}: {why}")),
        }
    }
    finish(&failures);
}

/// 4,000 words of 23 boxes of 1 each, a space between them, and `more` boxes in the last word:
/// 99,998 pieces and `more`.
fn words_of_boxes(more: usize) -> String {
    let word = ["b1"; 23].join(" ");
    let mut text = vec![word.as_str(); 4_000].join(" g5/3/2 s ");
    for _ in 0..more {
        text.push_str(" b1");
    }
    text
}

#[test]
fn piece_limit_cases() {
    // A line of four words is 107 wide, a perfect fit, so few starts are ever kept and neither
    // the work nor the candidates come near their limits.
    let mut failures = Vec::new();
    let at_limit = words_of_boxes(2);
    let past_limit = words_of_boxes(3);
    let written = |pieces| Written {
        pieces,
        widths: "107",
        settings: "-",
    };
    let counts = [&at_limit, &past_limit].map(|text| text.split(' ').count());
    expect(
        &mut failures,
        "the two paragraphs' counts of pieces",
        &counts,
        &[100_000, 100_001],
    );
    let at_limit = written(&at_limit);
    let found = whole_answer(&at_limit)
        .and_then(|answer| walk_long("exactly 100,000 pieces", &at_limit, &answer));
    failures.extend(found.unwrap_or_else(|why| vec![why]));
    let past_limit = written(&past_limit);
    let case = "reading 2.5.4 100,001 pieces, one past the limit, fall back";
    let found = fallen_back(&past_limit, "fell_back_out_of_budget")
        .and_then(|want| whole_answer(&past_limit).map(|answer| differences(case, &answer, &want)));
    failures.extend(found.unwrap_or_else(|why| vec![why]));
    finish(&failures);
}
