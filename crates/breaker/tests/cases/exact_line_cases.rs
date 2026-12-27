//! Exact's judging of one line, read through the `Scheme` trait (task T13; the brief, sections 4,
//! 4a and 6; readings 6 to 9, 11, 25 and 26; addenda 1 to 3; X1, X2, X4): whether the line can be
//! set (question 1), its score (question 2) and its class (question 3). Its cost, its charges and
//! its setting are in `exact_cost_cases.rs`. The lines are made by `exact_cases.rs`. A score is
//! in hundredths of a badness (the order, "Units").

use verity_breaker::exact::Exact;
use verity_breaker::scheme::{Memory, Scheme, Settable};

use super::exact_cases::{Asked, Ending, GIVE, exact_with, facts, later};
use super::seen::published;
use super::{expect, finish};

/// -(2^37 + 2): a shortfall past Exact's declared size.
const PAST_RANGE: i64 = -137_438_953_474;

/// What Exact answers to question 1, by a label of the case writer's.
fn settable_label(settable: Settable) -> &'static str {
    match settable {
        Settable::Yes => "yes",
        Settable::No => "no",
        Settable::StopThisStart => "stop considering this start",
    }
}

/// A later line of `glue_pieces` with a shortfall and give.
const fn with_glue(shortfall: i64, give: i64, glue_pieces: u32) -> Asked {
    Asked {
        glue_pieces,
        ..later(shortfall, give)
    }
}

/// A last line, after a normal line, with a shortfall and give and `glue_pieces`.
pub(crate) const fn last(shortfall: i64, give: i64, glue_pieces: u32) -> Asked {
    Asked {
        glue_pieces,
        ending: Ending::ParagraphEnd,
        ..later(shortfall, give)
    }
}

/// Exact under `settings` asked `asked`, after a normal line, by `ask`.
pub(crate) fn asked_of<T>(
    settings: &str,
    asked: &Asked,
    ask: fn(&Exact, &Asked) -> Result<T, String>,
) -> Result<T, String> {
    let exact = exact_with(settings)?;
    ask(&exact, asked)
}

/// The memory Exact keeps after a normal line, a strain of nought.
pub(crate) fn after_normal(exact: &Exact) -> Result<Memory, String> {
    let before = facts(&later(0, GIVE), exact.first_memory())?;
    let score = exact
        .score(&before)
        .map_err(|refusal| published(refusal).to_owned())?;
    Ok(exact.remember(&before, exact.class(&before, score)))
}

/// Question 1 for `asked`.
fn can_set(exact: &Exact, asked: &Asked) -> Result<&'static str, String> {
    Ok(settable_label(
        exact.can_set(&facts(asked, after_normal(exact)?)?),
    ))
}

/// Question 2 for `asked`, a refusal seen by its published name.
fn score(exact: &Exact, asked: &Asked) -> Result<Result<i64, &'static str>, String> {
    let line = facts(asked, after_normal(exact)?)?;
    Ok(exact.score(&line).map(|score| score.0).map_err(published))
}

/// Question 2 then question 3 for `asked`: its score and class number.
fn score_and_class(exact: &Exact, asked: &Asked) -> Result<(i64, u8), String> {
    let line = facts(asked, after_normal(exact)?)?;
    let score = exact
        .score(&line)
        .map_err(|refusal| published(refusal).to_owned())?;
    Ok((score.0, exact.class(&line, score).0))
}

/// The cases of question 1: a label of each line's answer.
const CAN_SET: [(&str, &str, Asked, &str); 16] = [
    (
        "decision 41 a strain of exactly -1 can be set",
        "-",
        later(-2_000_000, GIVE),
        "yes",
    ),
    (
        "decision 41 a strain just above -1 can be set",
        "-",
        later(-1_999_999, GIVE),
        "yes",
    ),
    (
        "decision 41 a strain just past -1 cannot be set: too long to shrink",
        "-",
        later(-2_000_001, GIVE),
        "no",
    ),
    (
        "decision 41 field 4 none: any strain above nought can be set",
        "-",
        later(100_000_000, 1),
        "yes",
    ),
    (
        "decision 41 field 4 at 3/2: a strain of exactly 3/2 can be set",
        "loosest=3/2",
        later(3_000_000, GIVE),
        "yes",
    ),
    (
        "decision 41 field 4 at 3/2: a strain just below it can be set",
        "loosest=3/2",
        later(2_999_999, GIVE),
        "yes",
    ),
    (
        "decision 41 field 4 at 3/2: a strain just past it cannot be set",
        "loosest=3/2",
        later(3_000_001, GIVE),
        "no",
    ),
    (
        "decision 58 an exact fit with no give can be set",
        "-",
        with_glue(0, 0, 1),
        "yes",
    ),
    (
        "reading 6 addendum 1 a lone word, no glue and no give, falling short, can be set",
        "-",
        with_glue(20, 0, 0),
        "yes",
    ),
    (
        "reading 6 a lone word can be set when field 4 is set too",
        "loosest=3/2",
        with_glue(20, 0, 0),
        "yes",
    ),
    (
        "reading 9 addendum 1 a line of glue with no give, falling short, cannot be set",
        "-",
        with_glue(20, 0, 1),
        "no",
    ),
    (
        "reading 25 a line too wide with nothing to shrink cannot be set",
        "-",
        with_glue(-10, 0, 1),
        "no",
    ),
    (
        "reading 25 a lone word too wide with nothing to shrink cannot be set",
        "-",
        with_glue(-10, 0, 0),
        "no",
    ),
    (
        "reading 26 a free last line that falls short can be set whatever field 4 says",
        "loosest=1/2",
        last(40, 12, 1),
        "yes",
    ),
    (
        "reading 26 a free last line that falls short with no glue can be set whatever field 4 says",
        "loosest=1/2",
        last(40, 0, 0),
        "yes",
    ),
    (
        "addendum 3 point 6 a line ending at an added hyphen is judged by its strain alone",
        "-",
        Asked {
            ending: Ending::AddedHyphen,
            ..later(1_000_000, GIVE)
        },
        "yes",
    ),
];

#[test]
fn exact_can_set_cases() {
    let mut failures = Vec::new();
    for (case, settings, asked, want) in &CAN_SET {
        let name = format!("{case} (never stop considering this start, brief 4a)");
        expect(
            &mut failures,
            &name,
            &asked_of(settings, asked, can_set),
            &Ok(*want),
        );
    }
    finish(&failures);
}

/// The cases of question 2: each line's score in hundredths, or the refusal it is given.
const SCORES: [(&str, &str, Asked, Result<i64, &str>); 16] = [
    (
        "decision 51 a strain of nought scores 0.00",
        "-",
        later(0, GIVE),
        Ok(0),
    ),
    (
        "decision 51 a strain of 1/2 scores 12.50",
        "-",
        later(1_000_000, GIVE),
        Ok(1_250),
    ),
    (
        "decision 51 a strain of -1/2 scores 12.50, by the size of the strain",
        "-",
        later(-1_000_000, GIVE),
        Ok(1_250),
    ),
    (
        "decision 51 a strain of 13/6 scores 1,017.13",
        "-",
        later(26, 12),
        Ok(101_713),
    ),
    (
        "decision 51 just below the ceiling, 4.641, scores 9,996.19",
        "-",
        later(4_641_000, 1_000_000),
        Ok(999_619),
    ),
    (
        "decision 51 just above the ceiling, 4.642, scores 10,000.00",
        "-",
        later(4_642_000, 1_000_000),
        Ok(1_000_000),
    ),
    (
        "reading 6 a lone word scores 10,000.00 when field 4 is none",
        "-",
        with_glue(20, 0, 0),
        Ok(1_000_000),
    ),
    (
        "reading 6 a lone word scores the badness of field 4's strain, 3/2: 337.50",
        "loosest=3/2",
        with_glue(20, 0, 0),
        Ok(33_750),
    ),
    (
        "reading 9 a line of glue with no give scores 10,000.00 when field 4 is none",
        "-",
        with_glue(20, 0, 1),
        Ok(1_000_000),
    ),
    (
        "reading 9 addendum 1 a line of glue with no give scores 10,000.00 when field 4 is set, unlike a lone word",
        "loosest=3/2",
        with_glue(20, 0, 1),
        Ok(1_000_000),
    ),
    (
        "reading 25 a line too wide with nothing to shrink scores 10,000.00",
        "-",
        with_glue(-10, 0, 1),
        Ok(1_000_000),
    ),
    (
        "reading 8 a free last line that falls short scores nought",
        "-",
        last(40, 12, 1),
        Ok(0),
    ),
    (
        "field 12 a judged last line that falls short scores its badness, strain 10/3: 3,703.70",
        "last=judged",
        last(40, 12, 1),
        Ok(370_370),
    ),
    (
        "reading 8 a free last line that must be squeezed is judged: strain -3/4 scores 42.19",
        "-",
        last(-6, 8, 1),
        Ok(4_219),
    ),
    (
        "reading 8 a judged last line squeezed the same scores the same",
        "last=judged",
        last(-6, 8, 1),
        Ok(4_219),
    ),
    (
        "reading 11 the overrun first fit must take, past 2^37, is asked and refused by Numbers' strain_range",
        "-",
        with_glue(PAST_RANGE, 1, 1),
        Err("strain_range"),
    ),
];

#[test]
fn exact_score_cases() {
    let mut failures = Vec::new();
    for (case, settings, asked, want) in &SCORES {
        expect(
            &mut failures,
            case,
            &asked_of(settings, asked, score),
            &Ok(*want),
        );
    }
    finish(&failures);
}

/// The cases of lines with no give, and of a free last line: each score and class number.
const LONE_LINES: [(&str, &str, Asked, (i64, u8)); 4] = [
    (
        "reading 6 addendum 1 one box alone, falling short: 10,000.00, very loose",
        "-",
        with_glue(20, 0, 0),
        (1_000_000, 3),
    ),
    (
        "reading 9 addendum 1 two boxes joined by glue with no give, kept: 10,000.00, very loose",
        "-",
        with_glue(20, 0, 1),
        (1_000_000, 3),
    ),
    (
        "reading 25 a line too wide with nothing to shrink, kept as an overrun: 10,000.00, tight",
        "-",
        with_glue(-10, 0, 1),
        (1_000_000, 0),
    ),
    (
        "reading 26 reading 8 a free last line falling short: nought, normal",
        "loosest=1/2",
        last(40, 12, 1),
        (0, 1),
    ),
];

#[test]
fn exact_lone_line_cases() {
    let mut failures = Vec::new();
    for (case, settings, asked, want) in &LONE_LINES {
        expect(
            &mut failures,
            case,
            &asked_of(settings, asked, score_and_class),
            &Ok(*want),
        );
    }
    finish(&failures);
}
