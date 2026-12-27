//! The seeded scan of paragraphs whose letters give (addendum 5, readings 39 to 43; X12), on the
//! draws the other scans make, each given letters by `letter_draws.rs`. Each draw is asked twice:
//!
//! - for the whole paragraph, where the build's lines, costs, total, method and reason must be what
//!   `whole_paragraph.rs` works out from the checker, and again as if the room ended after its
//!   last width when it needs more lines than that;
//! - by first fit, as `first_fit_scan.rs` asks: T12's lines at the checker's cost of them.
//!
//! The places of both answers are held to `letter_places.rs`. The plain words of `draws.rs` have too
//! many break points for the checker to list, so they are asked by first fit alone.
//!
//! **What is counted.** `KINDS` names what letters can do to a line and where, each with the least
//! number of draws the scan must hold, about two thirds of what it holds, so that a change to the
//! draws cannot leave a part of a rule untried. A line "uses its letters" when its room is shared
//! and they take some of it. Which draws are of a kind turns on the checker, or on the line's own
//! pieces for the lines an answer gives.

use verity_breaker::exact::{ExactFields, LastLine};
use verity_breaker::piece::{AfterWidths, LetterGive, Piece, RequestParts};
use verity_numbers::length::Length;

use super::checker::{CheckerFinding, CheckerRefusal, CheckerSet, Trial};
use super::checker_splits::stretches_of;
use super::checker_ways::{ThirdTry, Tried, tries_of};
use super::draws::{Drawn, corners, plain_words};
use super::finish;
use super::first_fit_scan::{Checker, walk_draw as walk_first_fit};
use super::letter_draws::with_letters;
use super::letter_places::{Shared, Sharing, places_of_answer};
use super::request_text::{fields, parts};
use super::search_draws::{coarse, spread};
use super::seeded::Seeded;
use super::seen::{checked_of, run_exact};
use super::whole_paragraph::{answer_to, cut_to_room, differences, wanted_from, whole_parts};
use super::wide_draws::{opening, ragged, strict, strict_opening, wide};

/// The seed of the scan.
const SEED: u64 = 20_261_228;

/// Which ways of searching a sort of draw is asked by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ways {
    Both,
    FirstFitAlone,
}

/// One sort of draw: how it is made, how many, and the ways it is asked by.
type Sort = (fn(&mut Seeded) -> Drawn, usize, Ways);

/// The sorts of draw, in the order they are made.
const SORTS: [Sort; 9] = [
    (spread, 700, Ways::Both),
    (coarse, 300, Ways::Both),
    (corners, 300, Ways::Both),
    (wide, 1_200, Ways::Both),
    (ragged, 400, Ways::Both),
    (strict, 800, Ways::Both),
    (opening, 2_000, Ways::Both),
    (strict_opening, 1_000, Ways::Both),
    (plain_words, 500, Ways::FirstFitAlone),
];

/// Failing draws named in full; the rest are counted.
const NAMED: usize = 5;

/// A draw as the kinds look at it.
struct Case<'a> {
    drawn: &'a Drawn,
    tried: &'a Tried,
    /// Whether the last line is judged.
    is_judged: bool,
    /// How the lines of the whole-paragraph answer share their room, and first fit's.
    whole: &'a [Shared],
    first: &'a [Shared],
    /// The give the try whose set stands added.
    added: i128,
    /// Whether the set that stands breaks elsewhere than with letters that give nothing.
    is_moved: bool,
    /// Whether a word is too wide for other slots than with letters that give nothing.
    has_other_too_wide: bool,
}

impl Case<'_> {
    /// Whether some line of the whole-paragraph answer uses its letters, and the draw's text holds
    /// `mark` among its pieces, widths and settings.
    fn uses_letters_with(&self, mark: &str) -> bool {
        let Drawn {
            pieces,
            widths,
            settings,
        } = self.drawn;
        self.whole.iter().any(uses_letters)
            && [pieces, widths, settings]
                .iter()
                .any(|text| text.contains(mark))
    }

    /// Whether the set that stands is as `is_so` says.
    fn has_set(&self, is_so: fn(&CheckerSet) -> bool) -> bool {
        self.tried.set.as_ref().is_some_and(is_so)
    }
}

/// Whether a line's letters take some of its room.
fn uses_letters(line: &Shared) -> bool {
    match line.how {
        Sharing::Natural => false,
        Sharing::Closing => line.narrow > 0,
        Sharing::Opening | Sharing::PastLetters => line.widen > 0,
    }
}

/// A line's room past what its glue and letters may open to.
fn past_opening(line: &Shared) -> i128 {
    line.room
        .saturating_sub(line.stretch)
        .saturating_sub(line.widen)
}

/// Whether a line uses its letters in the way `how`.
fn uses(line: &Shared, how: Sharing) -> bool {
    line.how == how && uses_letters(line)
}

/// One kind of draw: its name, the least the scan must hold, and whether a draw is of it.
type Kind = (&'static str, usize, fn(&Case<'_>) -> bool);

const KINDS: [Kind; 29] = [
    ("letters and glue opening together", 1_450, |case| {
        case.whole.iter().any(|line| uses(line, Sharing::Opening))
    }),
    ("letters at their limit", 350, |case| {
        case.whole
            .iter()
            .any(|line| uses(line, Sharing::PastLetters))
    }),
    ("letters just at their limit", 110, |case| {
        case.whole
            .iter()
            .any(|line| uses_letters(line) && past_opening(line) == 0)
    }),
    ("letters one unit past their limit", 95, |case| {
        case.whole
            .iter()
            .any(|line| uses_letters(line) && past_opening(line) == 1)
    }),
    ("letters and glue closing together", 1_250, |case| {
        case.whole.iter().any(|line| uses(line, Sharing::Closing))
    }),
    ("a line set only because its letters close", 950, |case| {
        case.whole
            .iter()
            .any(|line| uses(line, Sharing::Closing) && line.room.saturating_add(line.shrink) < 0)
    }),
    ("a line closed to its last unit", 150, |case| {
        case.whole.iter().any(|line| {
            let closed = line.shrink.saturating_add(line.narrow);
            uses(line, Sharing::Closing) && line.room.saturating_add(closed) == 0
        })
    }),
    ("letters with no stretch to help", 1_250, |case| {
        case.whole.iter().any(|line| line.has_idle_letters)
    }),
    (
        "a line opened past its glue and letters, within the try's give",
        85,
        |case| {
            case.whole
                .iter()
                .any(|line| uses(line, Sharing::PastLetters) && past_opening(line) <= case.added)
        },
    ),
    ("a line opened past the try's give too", 25, |case| {
        case.added > 0
            && case
                .whole
                .iter()
                .any(|line| uses(line, Sharing::PastLetters) && past_opening(line) > case.added)
    }),
    (
        "first fit's letters and glue opening together",
        1_950,
        |case| case.first.iter().any(|line| uses(line, Sharing::Opening)),
    ),
    ("first fit's letters at their limit", 700, |case| {
        case.first
            .iter()
            .any(|line| uses(line, Sharing::PastLetters))
    }),
    ("letters that move a break", 1_250, |case| case.is_moved),
    (
        "letters that change where a word is too wide",
        235,
        |case| case.has_other_too_wide,
    ),
    ("a later try's set", 700, |case| {
        case.added > 0 && case.uses_letters_with("extra=")
    }),
    ("the third try's set", 75, |case| {
        matches!(case.tried.third, ThirdTry::Stands { .. }) && case.uses_letters_with("extra=")
    }),
    (
        "a third try asked for whose set does not stand",
        350,
        |case| {
            matches!(
                case.tried.third,
                ThirdTry::Skipped | ThirdTry::NoSet | ThirdTry::NoGain
            ) && case.uses_letters_with("extra=")
        },
    ),
    ("a line that splits a word", 550, |case| {
        case.uses_letters_with(" r/")
            && case.has_set(|set| {
                set.lines.iter().any(|line| {
                    !line.is_kept && line.finding == Some(CheckerFinding::LastResortBreak)
                })
            })
    }),
    ("a line kept where its start is stuck", 750, |case| {
        case.uses_letters_with("b") && case.has_set(|set| set.lines.iter().any(|line| line.is_kept))
    }),
    ("no set, so first fit sets it", 255, |case| {
        case.tried.set.is_none() && case.uses_letters_with("b")
    }),
    ("letters used beside a tab", 1_250, |case| {
        case.uses_letters_with(" t ")
    }),
    ("letters used beside a standing give", 1_850, |case| {
        case.uses_letters_with("+")
    }),
    (
        "letters used where widths are listed in turn",
        1_950,
        |case| case.uses_letters_with(","),
    ),
    ("letters used under a loosest strain", 1_350, |case| {
        case.uses_letters_with("loosest=")
    }),
    ("letters used, the last line judged", 650, |case| {
        case.is_judged && case.uses_letters_with("b")
    }),
    ("letters used, the last line free", 2_000, |case| {
        !case.is_judged && case.uses_letters_with("b")
    }),
    ("letters used beside a typed hyphen", 1_200, |case| {
        case.uses_letters_with(" h/")
    }),
    ("letters used beside a box of no width", 1_450, |case| {
        case.uses_letters_with("b0~")
    }),
    (
        "letters closing, one box given more than its width",
        1_050,
        |case| {
            case.whole.iter().any(|line| uses(line, Sharing::Closing))
                && case.drawn.pieces.split(' ').any(narrows_past_its_width)
        },
    ),
];

/// Whether a piece's text is a box whose letters are given more narrowing than its width.
fn narrows_past_its_width(token: &str) -> bool {
    let numbers = token.strip_prefix('b').and_then(|text| {
        let (width, give) = text.split_once('~')?;
        let (_, narrow) = give.split_once('/')?;
        Some((width.parse::<i64>().ok()?, narrow.parse::<i64>().ok()?))
    });
    numbers.is_some_and(|(width, narrow)| narrow > width)
}

/// The same request with letters that give nothing.
fn without_letters(parts: &RequestParts) -> RequestParts {
    let mut plain = parts.clone();
    for piece in &mut plain.pieces {
        if let Piece::Box { letters, .. } = piece {
            *letters = LetterGive {
                widen: Length::ZERO,
                narrow: Length::ZERO,
            };
        }
    }
    plain
}

/// Whether each word of the first try is too wide for each width listed.
fn too_wide(parts: &RequestParts, fields: &ExactFields) -> Option<Vec<Vec<bool>>> {
    let trial = Trial {
        parts,
        fields,
        added: 0,
        split_charge: None,
    };
    let slots = 0..parts.widths.len();
    let stretches = stretches_of(&trial)?;
    let words = stretches
        .iter()
        .map(|word| slots.clone().map(|slot| word.is_too_wide_for(slot)));
    Some(words.map(Iterator::collect).collect())
}

/// The failures of a draw's whole-paragraph answers, and how the lines of the first share.
fn walk_whole(drawn: &Drawn, tried: &Tried) -> Result<(Vec<Shared>, Vec<String>), String> {
    let written = drawn.written();
    let exact = fields(&written)?;
    let set = tried.set.clone().ok_or(CheckerRefusal::NoLegalSet);
    let want = wanted_from(&written, checked_of(set))?;
    let asked = whole_parts(&written, AfterWidths::LastRepeats)?;
    let answer = answer_to(&written, asked.clone())?;
    let mut failures = differences("the last width repeats", &answer, &want);
    let (lines, places) = places_of_answer(&asked, &exact, &answer)?;
    failures.extend(places);
    let widths = asked.widths.len();
    if want.lines.len() > widths {
        let asked = whole_parts(&written, AfterWidths::NoMoreRoom)?;
        let answer = answer_to(&written, asked.clone())?;
        let cut = cut_to_room(want, widths);
        failures.extend(differences("decision 61 no more room", &answer, &cut));
        failures.extend(places_of_answer(&asked, &exact, &answer)?.1);
    }
    Ok((lines, failures))
}

/// The failures of a draw's first-fit answer, and how its lines share.
fn walk_first(drawn: &Drawn) -> Result<(Vec<Shared>, Vec<String>), String> {
    let written = drawn.written();
    let mut failures = walk_first_fit(drawn, Checker::Always)?;
    let answer = run_exact(&written)?.map_err(|refusal| format!("refused as {refusal:?}"))?;
    let (lines, places) = places_of_answer(&parts(&written)?, &fields(&written)?, &answer)?;
    failures.extend(places);
    let failures = failures.into_iter().map(|why| format!("first fit: {why}"));
    Ok((lines, failures.collect()))
}

/// Runs one draw, counts its kinds, and gives its failures.
fn walk_draw(drawn: &Drawn, ways: Ways, counts: &mut [usize]) -> Result<Vec<String>, String> {
    let written = drawn.written();
    let (first, mut failures) = walk_first(drawn)?;
    let exact = fields(&written)?;
    let asked = parts(&written)?;
    let plain = without_letters(&asked);
    let nothing = || Tried {
        set: None,
        third: ThirdTry::NotAsked,
    };
    let refused = |refusal| format!("the checker refuses it as {refusal:?}");
    let (tried, still, whole) = match ways {
        Ways::FirstFitAlone => (nothing(), nothing(), Vec::new()),
        Ways::Both => {
            let tried = tries_of(&asked, &exact).map_err(refused)?;
            let (whole, found) = walk_whole(drawn, &tried)?;
            failures.extend(found);
            (tried, tries_of(&plain, &exact).map_err(refused)?, whole)
        }
    };
    let ends = |set: &CheckerSet| set.lines.iter().map(|line| line.end).collect::<Vec<_>>();
    let case = Case {
        drawn,
        is_judged: matches!(exact.last_line, LastLine::Judged),
        whole: &whole,
        first: &first,
        added: tried.set.as_ref().map_or(0, |set| set.added),
        is_moved: tried.set.as_ref().map(ends) != still.set.as_ref().map(ends),
        has_other_too_wide: too_wide(&asked, &exact) != too_wide(&plain, &exact),
        tried: &tried,
    };
    for (count, (_, _, is_of)) in counts.iter_mut().zip(KINDS) {
        *count = count.saturating_add(usize::from(is_of(&case)));
    }
    Ok(failures)
}

/// The draws of a scan from `seed`, each with the ways it is asked by.
fn draws_from(seed: u64) -> Vec<(Drawn, Ways)> {
    let mut seeded = Seeded::new(seed);
    let mut drawn = Vec::new();
    for (draw, draws, ways) in SORTS {
        for _ in 0..draws {
            let plain = draw(&mut seeded);
            drawn.push((with_letters(&mut seeded, &plain), ways));
        }
    }
    drawn
}

#[test]
fn letter_scan() {
    let mut counts = [0_usize; KINDS.len()];
    let mut failures = Vec::new();
    for (index, (drawn, ways)) in draws_from(SEED).iter().enumerate() {
        let found = walk_draw(drawn, *ways, &mut counts).unwrap_or_else(|why| vec![why]);
        let name = |found| format!("readings 39 to 43 draw {index} ({drawn:?}): {found}");
        failures.extend((!found.is_empty()).then(|| name(found.join("; "))));
    }
    let failing = failures.len();
    if failing > NAMED {
        failures.drain(NAMED..);
        failures.push(format!("{failing} draws fail"));
    }
    for ((kind, least, _), count) in KINDS.iter().zip(counts) {
        if count < *least {
            failures.push(format!(
                "the scan held {count} draws of {kind}, want {least}"
            ));
        }
    }
    finish(&failures);
}
