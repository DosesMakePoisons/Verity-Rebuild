//! Check the lines the page gets for Knuth-Plass text, through the same question it asks.
use super::*;
use verity_door::story::{Action, Identity, Overrides};

type R<T> = Result<T, String>;

fn text<E: std::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}

const SENTENCE: &str = "By six the tide had covered the steps, and from the end of the pier we watched a light move across the water. ";

/// Sets a whole paragraph, asking for each line in turn. `widths` has the width of each line,
/// the last one for all that follow.
fn lines(fonts: &Fonts, words: &str, widths: &[i64], alignment: Alignment) -> R<Vec<Run>> {
    let ask = |q: &Question<'_>, start, width| fonts.line(q, start, width);
    lines_by(ask, words, widths, alignment)
}

fn lines_by(
    ask: impl Fn(&Question<'_>, usize, Length) -> Result<Run, Failure>,
    words: &str,
    widths: &[i64],
    alignment: Alignment,
) -> R<Vec<Run>> {
    let cap = crate::capture()?;
    let owner = Identity::new(1).ok_or("owner")?;
    let revision = cap.revision().ok_or("revision")?;
    let mut story = cap.story(revision, owner, words).map_err(text)?;
    let format = Overrides {
        composition: Composition::KnuthPlass,
        alignment: Some(alignment),
        size: Some(Length::new(12).map_err(text)?),
        // The capture's own first-line indent is test data in another unit, which no line fits.
        first: Some(Length::ZERO),
        ..Overrides::default()
    };
    let plan = story
        .preview(&story.stamp(), [Action::Format(0, format)])
        .map_err(text)?;
    story.accept(plan).map_err(text)?;
    let view = story.read(&story.stamp()).map_err(text)?;
    let question = view.measure(0).map_err(text)?;
    let mut made: Vec<Run> = vec![];
    let mut start = 0;
    loop {
        let width = widths.get(made.len()).or(widths.last()).ok_or("width")?;
        let width = Length::new(*width).map_err(text)?;
        let run = ask(&question, start, width).map_err(text)?;
        start = run.stops.last().ok_or("stops")?.byte;
        let is_last = run.end == End::Paragraph;
        made.push(run);
        if is_last {
            return Ok(made);
        }
    }
}

fn bytes(run: &Run) -> (usize, usize) {
    (run.stops[0].byte, run.stops[run.stops.len() - 1].byte)
}

fn place(run: &Run, stop: usize) -> i64 {
    run.stops[stop].advance.result().count()
}

/// Every stop of every line: its byte and its place.
type Drawn = Vec<Vec<(usize, i64)>>;

/// Everything about lines that the page draws.
fn drawn(lines: &[Run]) -> Drawn {
    let stops = |run: &Run| {
        let each = run.stops.iter();
        each.map(|stop| (stop.byte, stop.advance.result().count()))
            .collect()
    };
    lines.iter().map(stops).collect()
}

/// The room of the loosest line's spaces, as hundredths of their usual width, the last line
/// left out.
fn loosest(fonts: &Fonts, words: &str, made: &[Run]) -> i64 {
    let style = Ink::default();
    let looseness = made[..made.len() - 1].iter().map(|run| {
        let (from, to) = bytes(run);
        let line = words[from..to].trim_end();
        let spaces = line.matches(' ').count() as i64;
        let letters = fonts.width(&line.replace(' ', ""), 12, style);
        (239 - letters) * 100 / (spaces * fonts.width(" ", 12, style)).max(1)
    });
    looseness.max().unwrap_or(0)
}

// The earlier planning gave up past 300 places to break and filled each line in turn.
#[test]
fn a_very_long_paragraph_is_planned_whole() -> R<()> {
    let fonts = Fonts::load()?;
    let words = SENTENCE.repeat(30);
    let filled = |q: &Question<'_>, at, width| composition::earlier::line(&fonts, q, at, width);
    let filled = lines_by(filled, &words, &[240], Alignment::Justified)?;
    let planned = lines(&fonts, &words, &[240], Alignment::Justified)?;
    let (filled, planned) = (
        loosest(&fonts, &words, &filled),
        loosest(&fonts, &words, &planned),
    );
    assert!(planned < filled, "planned {planned}, filled {filled}");
    Ok(())
}

// Alignment is worked from the last stop, so it must be where the words end and not the edge.
#[test]
fn a_line_ends_just_after_its_words() -> R<()> {
    let fonts = Fonts::load()?;
    for alignment in [Alignment::Start, Alignment::Centre, Alignment::End] {
        let made = lines(&fonts, &SENTENCE.repeat(3), &[240], alignment)?;
        let mut short = 0;
        for run in &made[..made.len() - 1] {
            assert_eq!(run.end, End::Space);
            let space = run.stops.len() - 2;
            assert_eq!(place(run, space) + 1, place(run, space + 1));
            assert!(place(run, space + 1) <= 240);
            short += usize::from(place(run, space) < 235);
        }
        assert!(short > 0, "{alignment:?}: every line reaches the edge");
    }
    Ok(())
}

// A run of spaces may break inside, and a space that starts a line keeps its room.
#[test]
fn a_space_after_a_break_starts_the_next_line() -> R<()> {
    let fonts = Fonts::load()?;
    let words = "one two three     four five six";
    let style = Ink::default();
    let width = fonts.width("one two three   ", 12, style) + 1;
    let made = lines(&fonts, words, &[width], Alignment::Start)?;
    let (_, next) = bytes(&made[0]);
    assert_eq!(&words[next..=next], " ", "all the spaces stayed behind");
    assert!(place(&made[1], 1) >= 2);
    Ok(())
}

/// What the page draws of a paragraph set ragged, then justified.
fn in_both(fonts: &Fonts, words: &str, widths: &[i64]) -> R<[Drawn; 2]> {
    let set = |alignment| lines(fonts, words, widths, alignment);
    Ok([
        drawn(&set(Alignment::Start)?),
        drawn(&set(Alignment::Justified)?),
    ])
}

// The same question has the same answer, whatever plans are kept from before it.
#[test]
fn kept_plans_never_change_a_line() -> R<()> {
    let shared = Fonts::load()?;
    let one = SENTENCE.repeat(4);
    let edited = one.replacen("light", "lights", 1);
    for words in [&one, &edited, &one] {
        for widths in [&[240][..], &[180], &[240, 240, 240, 150], &[150, 240]] {
            let set = |fonts: &Fonts| in_both(fonts, words, widths);
            assert_eq!(set(&shared)?, set(&Fonts::load()?)?);
        }
    }
    Ok(())
}

// Only a line that ends with a space needs room for the caret after it.
#[test]
fn text_that_just_fits_stays_whole() -> R<()> {
    let fonts = Fonts::load()?;
    for (words, width) in [("harbour", 43), ("Contents", 48), ("the tide had", 63)] {
        for alignment in [Alignment::Start, Alignment::Justified] {
            let made = lines(&fonts, words, &[width], alignment)?;
            assert_eq!(made.len(), 1, "{words} does not fit {width}");
        }
    }
    Ok(())
}

// A stop stands every 48 counts, and text that is drawn on one goes on to the next.
#[test]
fn a_tab_always_has_room() -> R<()> {
    let fonts = Fonts::load()?;
    let mut on_a_stop = 0;
    for count in 1..60 {
        let words = ["i", "n", "to ", "Friday "].map(|word| word.repeat(count));
        for words in words.map(|words| format!("{}\tx", words.trim_end())) {
            let made = lines(&fonts, &words, &[4_000], Alignment::Start)?;
            let tab = words.len() - 2;
            let (from, to) = (place(&made[0], tab), place(&made[0], tab + 1));
            assert_eq!(to, (from / 48 + 1) * 48, "{words:?}");
            on_a_stop += usize::from(from % 48 == 0);
        }
    }
    assert!(on_a_stop > 0, "no text ends on a stop");
    Ok(())
}

// Where a paragraph changes width its next lines may match no whole plan. Planning all that is
// left for each of them made typing slow.
#[test]
fn a_change_of_width_plans_only_the_lines_ahead() -> R<()> {
    let fonts = Fonts::load()?;
    let words = SENTENCE.repeat(30);
    lines(&fonts, &words, &[240, 240, 200], Alignment::Start)?;
    let sizes = fonts.plans.borrow().sizes();
    let large = sizes.iter().filter(|&&size| size > words.len() / 4).count();
    assert!(large <= 2 && sizes.len() > 2, "planned {sizes:?} glyphs");
    Ok(())
}

/// Checks that lines hold all the text once, and run past the edge only as the page allows.
fn check_every_letter(made: &[Run], width: i64, words: &str) {
    let mut next = 0;
    for run in made {
        let (from, to) = bytes(run);
        assert!(from == next && to > from, "width {width}");
        assert_eq!(place(run, 0), 0, "width {width}");
        next = to;
        let excess = place(run, run.stops.len() - 1) - width;
        let expected = (excess > 0).then_some(excess);
        assert_eq!(run.overrun.map(Length::count), expected, "width {width}");
        assert!(excess <= 0 || run.stops.len() == 2, "width {width}");
    }
    assert_eq!(next, words.len());
}

// A frame may be drawn narrower than a letter. Every line still takes some text.
#[test]
fn the_narrowest_frames_still_set_every_letter() -> R<()> {
    let fonts = Fonts::load()?;
    let words = "\tWide  words\tWW ";
    for width in [0, 1, 2, 5, 12, 20] {
        for alignment in [Alignment::Start, Alignment::Justified] {
            check_every_letter(&lines(&fonts, words, &[width], alignment)?, width, words);
        }
    }
    Ok(())
}

// A word too long for its line is split, but never so that its first or last letter stands alone
// where the line had room for two.
#[test]
fn a_split_word_leaves_no_letter_alone() -> R<()> {
    let fonts = Fonts::load()?;
    let words = "Wide incomprehensibilities at a floccinaucinihilipilification WWWWWWWWW it";
    let is_letter = |at: usize| words.as_bytes().get(at).is_some_and(|byte| *byte != b' ');
    let mut splits = 0;
    for (width, alignment) in
        (26..90).flat_map(|width| [Alignment::Start, Alignment::Justified].map(|a| (width, a)))
    {
        let made = lines(&fonts, words, &[width], alignment)?;
        let starts = made.iter().skip(1).map(|run| bytes(run).0);
        for at in starts.filter(|&at| is_letter(at - 1) && is_letter(at)) {
            splits += 1;
            let whole = at >= 2 && is_letter(at - 2) && is_letter(at + 1);
            assert!(whole, "width {width} strands a letter at byte {at}");
        }
    }
    assert!(splits > 0, "no word was split");
    Ok(())
}

// The page marks a paragraph by what its lines say, so a line says so exactly when it was not set
// as planned.
#[test]
fn a_line_says_why_it_was_not_set_as_planned() -> R<()> {
    let fonts = Fonts::load()?;
    let long = "a floccinaucinihilipilification it";
    let search = "i ".repeat(2040);
    for (words, width, alignment, expected) in [
        (SENTENCE, 240, Alignment::Start, None),
        (SENTENCE, 240, Alignment::Justified, None),
        (long, 60, Alignment::Start, Some(Fallback::NoLegalAnswer)),
        (
            &search,
            750,
            Alignment::Justified,
            Some(Fallback::OutOfBudget),
        ),
    ] {
        let made = lines(&fonts, words, &[width], alignment)?;
        let said = made.iter().all(|run| run.fallback == expected);
        assert!(said, "{width} {alignment:?}: not all {expected:?}");
    }
    // No break may leave one letter of a word alone, so the plan runs over and the line is filled.
    let made = lines(&fonts, "WWW", &[30], Alignment::Start)?;
    let said: Vec<_> = made.iter().map(|run| run.fallback).collect();
    assert_eq!(said, [Some(Fallback::PlanRanOver), None]);
    assert!(made.iter().all(|run| run.overrun.is_none()));
    Ok(())
}

// The two names stand for the breaker's own, and a name once published does not change.
#[test]
fn a_fallback_keeps_the_breakers_names() {
    use verity_breaker::answer::FallbackReason;
    for (ours, breakers) in [
        (Fallback::OutOfBudget, FallbackReason::OutOfBudget),
        (Fallback::NoLegalAnswer, FallbackReason::NoLegalAnswer),
    ] {
        assert_eq!(ours.name(), breakers.name());
    }
    assert_eq!(Fallback::NoPlan.name(), "filled_without_a_plan");
    assert_eq!(Fallback::PlanRanOver.name(), "filled_after_plan_ran_over");
}
