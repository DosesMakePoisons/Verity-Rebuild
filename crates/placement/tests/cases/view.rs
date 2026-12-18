//! Cross-frame movement and exact borrowed line checks.
//! Used by: placement acceptance and X10.
use super::{
    Check, Document, Draft, Error, Identity, L, Plan, Position as P, StandIn, fixture, frame, key,
    length, ok,
};
use verity_document::story::Edit;
use verity_placement::{Frame, Move, Placed};
use verity_text_seam::Clearance;

#[test]
fn page_reads_keep_original_bytes_and_order() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let draft = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "abcdefg"))?;
    let a = frame(4, 11, 20)?;
    let b = frame(5, 11, 20)?;
    let c = Frame { key: key(6)?, ..a };
    let plan = ok(Plan::new(vec![a, b, c], L))?;

    assert!(plan.same_page(0, 2));
    assert!(!plan.same_page(0, 1));
    assert!(!plan.same_page(3, 3));
    let p = ok(plan.place(&draft, &StandIn))?;
    let lines = ok(p.page_lines(a.page).collect::<Result<Vec<_>, _>>())?;
    assert_eq!(
        lines
            .iter()
            .map(|l| (l.text, l.first.line, l.last.frame))
            .collect::<Vec<_>>(),
        [("ab", 0, a.key), ("ef", 2, c.key)]
    );
    assert_eq!(p.page_lines(Identity::PROJECT).count(), 0);
    assert_eq!(ok(p.line(1))?.text, "cd");
    assert_eq!(p.line(3).err(), Some(Error::Missing));
    assert_eq!(ok(p.baseline_gap(1))?, None);
    assert_eq!(p.baseline_gap(3), Err(Error::Missing));
    assert_eq!(p.highlights(P(0, 1), P(0, 7)), Err(Error::Missing));
    assert_eq!(p.highlights(P(0, 8), P(0, 8)), Err(Error::Missing));
    assert_eq!(ok(p.navigate(ok(p.line(2))?.last, Move::Next))?, None);
    selection(&p)
}

fn selection(p: &Placed<'_>) -> Check {
    let h = ok(p.highlights(P(0, 1), P(0, 5)))?;
    assert_eq!(h, ok(p.highlights(P(0, 5), P(0, 1)))?);
    assert_eq!(
        h.iter()
            .map(|s| (s.from.line, s.from.source.1, s.to.source.1, s.separator))
            .collect::<Vec<_>>(),
        [(0, 1, 2, false), (1, 2, 4, false), (2, 4, 5, false)]
    );
    let only = ok(p.highlights(P(0, 2), P(0, 4)))?;
    assert_eq!(only.len(), 1);
    assert_eq!(only.first().ok_or("segment")?.from.line, 1);
    assert!(ok(p.highlights(P(0, 3), P(0, 3)))?.is_empty());
    Ok(())
}

#[test]
fn move_across_clusters_and_both_sides_of_wraps() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let draft = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "a\u{301}bcd"))?;
    let plan = ok(Plan::new(vec![frame(4, 11, 40)?], L))?;
    let p = ok(plan.place(&draft, &StandIn))?;
    let a = ok(p.line(0))?;
    let b = ok(p.line(1))?;
    assert_eq!(a.text, "a\u{301}b");
    assert_eq!(p.highlights(P(0, 1), P(0, 4)), Err(Error::Missing));
    let middle = ok(p.navigate(a.first, Move::Next))?.ok_or("middle")?;
    assert_eq!(middle.source, P(0, 3));
    assert_eq!(ok(p.navigate(middle, Move::Previous))?, Some(a.first));
    assert_eq!(ok(p.navigate(middle, Move::Home))?, Some(a.first));
    assert_eq!(ok(p.navigate(middle, Move::End))?, Some(a.last));
    assert_eq!(ok(p.navigate(a.last, Move::Next))?, Some(b.first));
    assert_eq!(ok(p.navigate(b.first, Move::Previous))?, Some(a.last));
    assert_eq!(ok(p.navigate(a.first, Move::Previous))?, None);
    assert_eq!(ok(p.navigate(b.last, Move::Next))?, None);
    assert_eq!(
        ok(p.navigate(a.first, Move::Down(b.last.point.x)))?,
        Some(b.last)
    );
    assert_eq!(
        ok(p.navigate(b.last, Move::Up(a.first.point.x)))?,
        Some(a.first)
    );
    assert_eq!(ok(p.navigate(a.first, Move::Up(length(1)?)))?, None);
    assert_eq!(ok(p.navigate(b.last, Move::Down(length(1)?)))?, None);
    let mut wrong = a.first;
    wrong.frame = key(44)?;
    assert_eq!(p.navigate(wrong, Move::Next), Err(Error::Missing));
    wrong.source = P(0, 1);
    assert_eq!(p.navigate(wrong, Move::Previous), Err(Error::Missing));
    assert_eq!(ok(p.baseline_gap(0))?, None);
    assert_eq!(ok(p.baseline_gap(1))?, Some(length(20)?));
    Ok(())
}

#[test]
fn empty_paragraphs_keep_selected_separators() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let draft = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "abcd"))?;
    let draft = ok(draft.edit(draft.paragraphs().first().ok_or("first")?, Edit::Split(2)))?;
    let draft = ok(draft.edit(draft.paragraphs().last().ok_or("last")?, Edit::Split(0)))?;
    let plan = ok(Plan::new(vec![frame(4, 11, 100)?], L))?;
    let p = ok(plan.place(&draft, &StandIn))?;
    assert_eq!(ok(p.baseline_gap(2))?, Some(length(27)?));
    let h = ok(p.highlights(P(0, 2), P(2, 0)))?;
    assert_eq!(h.len(), 2);
    assert!(h.iter().all(|s| s.from == s.to && s.separator));
    assert_eq!(ok(p.line(1))?.text, "");
    let all = ok(p.highlights(P(0, 0), P(2, 1)))?;
    assert_eq!(
        all.iter().map(|s| s.separator).collect::<Vec<_>>(),
        [true, true, false]
    );
    Ok(())
}

#[test]
fn long_proof_x10_walk_every_occurrence_across_twenty_five_pages() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let text = "abcd".repeat(250);
    let draft = ok(Draft::new(&doc, Identity::STARTING_DOCKET, &text))?;
    let frames = (4..29)
        .map(|i| frame(i, 55, 80))
        .collect::<Result<Vec<_>, _>>()?;
    let plan = ok(Plan::new(frames, L))?;
    let placed = ok(plan.place(&draft, &StandIn))?;
    assert_eq!(placed.remainder(), None);
    assert_eq!(placed.rows().len(), 100);
    let mut joined = String::new();
    let mut previous = None;
    for f in plan.frames() {
        for view in placed.page_lines(f.page) {
            let line = ok(view)?;
            assert_eq!(line.first.frame, f.key);
            joined.push_str(line.text);
            walk(&placed, &line, previous)?;
            previous = Some(line.last);
        }
    }
    assert_eq!(joined, text);
    assert_eq!(ok(placed.highlights(P(0, text.len()), P(0, 0)))?.len(), 100);
    Ok(())
}

fn walk(
    placed: &Placed<'_>,
    line: &verity_placement::LineView<'_>,
    mut previous: Option<verity_placement::Caret>,
) -> Check {
    let mut here = line.first;
    for stop in &line.row.run.stops {
        assert_eq!(here.source, P(0, stop.byte));
        assert_eq!(ok(placed.navigate(here, Move::Previous))?, previous);
        assert!(ok(placed.carets(here.source))?.contains(&here));
        assert_eq!(ok(placed.nearest(here.line, here.point.x))?, here);
        previous = Some(here);
        if here != line.last {
            here = ok(placed.navigate(here, Move::Next))?.ok_or("stop")?;
        }
    }
    assert_eq!(previous, Some(line.last));
    Ok(())
}

#[test]
fn strip_hits_keep_overlapping_and_empty_frames_and_respect_gaps() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let draft = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "abcd"))?;
    let draft = ok(draft.edit(draft.paragraphs().first().ok_or("p")?, Edit::Split(2)))?;
    let body = frame(4, 11, 60)?;
    let blank = Frame {
        key: key(5)?,
        ..body
    };
    let plan = ok(Plan::new(vec![body, blank], L))?;
    let placed = ok(plan.place(&draft, &StandIn))?;
    for (y, line) in [
        (10, 0),
        (29, 0),
        (30, 0),
        (36, 0),
        (37, 1),
        (38, 1),
        (57, 1),
        (69, 1),
    ] {
        let at = verity_placement::Point::new(length(0)?, length(y)?);
        let hits = ok(placed.strip_candidates(body.page, at))?;
        assert_eq!(
            hits.iter()
                .map(|h| (h.frame, h.caret.map(|c| c.line)))
                .collect::<Vec<_>>(),
            [(body.key, Some(line)), (blank.key, None)]
        );
    }
    Ok(())
}
