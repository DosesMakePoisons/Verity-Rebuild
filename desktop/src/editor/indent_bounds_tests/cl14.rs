//! CL14 controls for the two existing indent paths, written before any move.
//! `loaded` gives a publication paragraph (48 steps); `sample` gives the non-magazine editor
//! (18 steps). Each path is driven through its own command and neither borrows the other's rule.
use super::super::sample::{TITLE, sample};
use super::*;

fn first(e: &Editor<'_>) -> Result<i64, String> {
    Ok(indents(e)?.1)
}
fn text(e: &Editor<'_>, i: usize) -> Result<String, String> {
    let read = ok(e.story.read(&e.story.stamp()))?;
    Ok(ok(read.paragraph(i))?.text().to_string())
}

#[test]
fn cl14_publication_tab_steps_48_96_120_then_reverses_to_96() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = loaded(&cap, 0, 0)?;
    for (n, expected) in [48, 96, 120].into_iter().enumerate() {
        e.publication_tab(false)?;
        assert_eq!(indents(&e)?, (0, expected));
        assert_eq!(e.undo.len(), n + 1);
    }
    e.publication_tab(true)?;
    assert_eq!(indents(&e)?, (0, 96));
    e.publication_tab(true)?;
    assert_eq!(indents(&e)?, (0, 48));
    e.publication_tab(true)?;
    assert_eq!(indents(&e)?, (0, 0));
    assert_eq!(e.undo.len(), 6);
    Ok(())
}

#[test]
fn cl14_publication_tab_at_a_limit_changes_nothing_and_keeps_history() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = loaded(&cap, 0, 0)?;
    e.publication_tab(true)?;
    assert_eq!((first(&e)?, e.undo.len()), (0, 0));
    for _ in 0..3 {
        e.publication_tab(false)?;
    }
    e.publication_tab(true)?;
    e.history(false)?;
    assert_eq!(first(&e)?, 120);
    let (undo, redo) = (e.undo.len(), e.redo.len());
    assert_eq!((undo, redo), (3, 1));
    let style = e.state()?.1;
    e.publication_tab(false)?;
    assert!(e.state()?.1 == style);
    assert_eq!((e.undo.len(), e.redo.len()), (undo, redo));
    // The refused step consumed neither stack: Redo still reaches 96 and Undo still unwinds.
    e.history(true)?;
    assert_eq!(first(&e)?, 96);
    for expected in [120, 96, 48, 0] {
        e.history(false)?;
        assert_eq!(first(&e)?, expected);
    }
    assert!(e.undo.is_empty());
    Ok(())
}

#[test]
fn cl14_publication_tab_undo_and_redo_replay_each_step() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = loaded(&cap, 0, 0)?;
    for _ in 0..3 {
        e.publication_tab(false)?;
    }
    for expected in [96, 48, 0] {
        e.history(false)?;
        assert_eq!(indents(&e)?, (0, expected));
    }
    for expected in [48, 96, 120] {
        e.history(true)?;
        assert_eq!(indents(&e)?, (0, expected));
    }
    assert_eq!((e.undo.len(), e.redo.len()), (3, 0));
    Ok(())
}

#[test]
fn cl14_publication_tab_on_stored_values_between_the_steps() -> Result<(), String> {
    let cap = crate::capture()?;
    // Stored first indent, reverse, result. 120 alone goes back to 96, not 72.
    let cases = [
        (100, false, 120),
        (100, true, 52),
        (30, true, 0),
        (73, false, 120),
        (72, false, 120),
        (71, false, 119),
        (119, true, 71),
        (120, true, 96),
    ];
    let mut failures = vec![];
    for (stored, reverse, expected) in cases {
        let mut e = loaded(&cap, 0, stored)?;
        e.publication_tab(reverse)?;
        if (first(&e)?, e.undo.len()) != (expected, 1) {
            failures.push(format!("{stored} reverse {reverse}: {}", first(&e)?));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    Ok(())
}

#[test]
fn cl14_sample_steps_18_and_reverses_120_to_102() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    assert_eq!(first(&e)?, 0);
    e.format(IndentStep(false))?;
    assert_eq!(first(&e)?, 18);
    e.format(IndentStep(false))?;
    assert_eq!(first(&e)?, 36);
    e.format(First(120))?;
    assert_eq!(first(&e)?, 120);
    let undo = e.undo.len();
    e.format(IndentStep(false))?;
    assert_eq!((first(&e)?, e.undo.len()), (120, undo));
    // Shift+Tab at a collapsed caret with no tab character beside it steps the indent back.
    e.tab(true)?;
    assert_eq!((first(&e)?, e.undo.len()), (102, undo + 1));
    e.tab(true)?;
    assert_eq!(first(&e)?, 84);
    e.history(false)?;
    assert_eq!(first(&e)?, 102);
    e.history(false)?;
    assert_eq!(first(&e)?, 120);
    e.history(true)?;
    assert_eq!(first(&e)?, 102);
    assert_eq!(text(&e, 0)?, TITLE);
    Ok(())
}

#[test]
fn cl14_sample_reverse_stops_at_zero_and_forward_stops_at_120() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.tab(true)?;
    assert_eq!((first(&e)?, e.undo.len()), (0, 0));
    e.format(First(10))?;
    e.tab(true)?;
    assert_eq!(first(&e)?, 0);
    e.format(First(110))?;
    e.format(IndentStep(false))?;
    assert_eq!(first(&e)?, 120);
    let undo = e.undo.len();
    e.format(IndentStep(false))?;
    assert_eq!((first(&e)?, e.undo.len()), (120, undo));
    Ok(())
}

#[test]
fn cl14_sample_tab_in_one_paragraph_inserts_text_and_leaves_the_indent() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    assert_eq!(e.paragraph_count(), 1);
    e.tab(false)?;
    assert_eq!(text(&e, 0)?, format!("\t{TITLE}"));
    assert_eq!((first(&e)?, e.undo.len()), (0, 1));
    // Shift+Tab beside the tab character removes it and still leaves the indent alone.
    e.tab(true)?;
    assert_eq!(text(&e, 0)?, TITLE);
    assert_eq!(first(&e)?, 0);
    e.history(false)?;
    assert_eq!(text(&e, 0)?, format!("\t{TITLE}"));
    e.history(false)?;
    assert_eq!(text(&e, 0)?, TITLE);
    assert!(e.undo.is_empty());
    e.history(true)?;
    assert_eq!(text(&e, 0)?, format!("\t{TITLE}"));
    assert_eq!(first(&e)?, 0);
    Ok(())
}
