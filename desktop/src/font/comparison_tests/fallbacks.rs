//! Count the lines of the comparison's samples that the page hands back with a fallback: the
//! lines that put a mark in the margin.
//! Used by: `comparison_tests.rs`.
use super::*;

/// Asks for one line after another, as the page does, and names each fallback it is handed.
/// These are the lines that put a mark in the margin.
pub(super) fn page_fallbacks(
    fonts: &Fonts,
    question: &Question<'_>,
    (first, body): (i64, i64),
) -> R<Vec<&'static str>> {
    let mut names = vec![];
    let mut start = 0;
    loop {
        let width = if start == 0 { first } else { body };
        let width = Length::new(width).map_err(text)?;
        let run = fonts.line(question, start, width).map_err(text)?;
        names.extend(run.fallback.map(Fallback::name));
        start = run.stops.last().ok_or("no stops")?.byte;
        if run.end == End::Paragraph {
            return Ok(names);
        }
    }
}

/// How many of the sample paragraphs would get a mark in the margin, at the three widths each
/// is set at, and how many of their lines carry each cause. Kept so that a change to the breaker
/// or to the breaks it is offered shows here as a change in how often the author is told.
#[test]
fn the_samples_fallbacks_are_counted() -> R<()> {
    let cap = crate::capture()?;
    let fonts = Fonts::load()?;
    let mut marked = vec![];
    let mut lines = std::collections::BTreeMap::new();
    let widths = |sample: Sample<'static>| {
        let widths = [sample.width, sample.width * 2 / 3, sample.width * 3 / 2];
        widths.map(|width| Sample { width, ..sample })
    };
    for sample in samples().into_iter().flat_map(widths) {
        let pair = set_both(&cap, &fonts, sample)?;
        marked.extend(
            (!pair.fallbacks.is_empty()).then(|| format!("{} {}", sample.name, sample.width)),
        );
        for name in pair.fallbacks {
            *lines.entry(name).or_insert(0) += 1;
        }
    }
    let expected = [
        "notice 93",
        "address 190",
        "address 126",
        "address 285",
        "german 170",
        "german 113",
    ];
    assert_eq!(marked, expected);
    let expected = [("fell_back_no_legal_answer", 57)];
    assert_eq!(lines.into_iter().collect::<Vec<_>>(), expected);
    Ok(())
}
