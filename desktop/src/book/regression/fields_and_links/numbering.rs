//! CL23 numbering: the settled candidate table against continuous folios in
//! manual order. Controls use explicit docket numbering only.
use super::*;
use fields::{Action, Role};
use std::collections::{BTreeMap, BTreeSet};
use threads::Dest;
use verity_document::{Change, Document, Identity, Numbering, Outcome, Own};
use verity_studio::pagination::{Layout, protection::Target};

const PASSES: usize = 8;

// Expected folios: one-based positions in the manual reading order.
fn continuous(b: &Book) -> Vec<String> {
    (1..=b.work.paging.order.len())
        .map(|n| n.to_string())
        .collect()
}

fn visible_labels(b: &Book) -> R<Vec<String>> {
    b.work
        .paging
        .order
        .iter()
        .map(|&slot| Ok(b.page_side(slot)?.label.clone()))
        .collect()
}

// The layout and labels that Version::confirm consumes, in manual order.
fn settled(b: &Book) -> R<(Layout, Vec<String>)> {
    let (layout, output) = b.settled_output(&b.work.live.document, PASSES)?;
    let labels = b
        .work
        .paging
        .order
        .iter()
        .map(|&slot| {
            let page = *b.work.live.slots.get(slot).ok_or("Missing page slot")?;
            let found = output
                .resolve(&Target::Page(page))
                .map_err(|_| "Missing candidate page")?;
            Ok(found.side.label.clone())
        })
        .collect::<R<Vec<_>>>()?;
    Ok((layout, labels))
}

fn candidate(b: &Book) -> R<Vec<String>> {
    Ok(settled(b)?.1)
}

// Each docket with its first candidate label and first manual position.
fn dockets(b: &Book) -> R<Vec<(Identity, String, usize)>> {
    let (_, output) = b.settled_output(&b.work.live.document, PASSES)?;
    let mut seen = BTreeMap::new();
    let mut firsts = vec![];
    for (position, &slot) in b.work.paging.order.iter().enumerate() {
        let page = *b.work.live.slots.get(slot).ok_or("Missing page slot")?;
        let side = output
            .resolve(&Target::Page(page))
            .map_err(|_| "Missing candidate page")?
            .side;
        if seen.insert(side.docket, position).is_none() {
            firsts.push((side.docket, side.label.clone(), position));
        }
    }
    Ok(firsts)
}

fn numbered(doc: &Document, starts: &[(Identity, String)]) -> R<Document> {
    let mut doc = doc.clone();
    for (docket, start) in starts {
        let Some(Own::Docket(facts)) = doc.row(*docket).map(|r| &r.own) else {
            return Err("Missing docket".into());
        };
        let mut policy = facts.pagination;
        policy.numbering = Numbering::Start(start.parse().map_err(|_| "Invalid start")?);
        if policy == facts.pagination {
            continue;
        }
        let change = Change::SetPagination(*docket, policy);
        let Outcome::Done(next, ..) = doc.apply(change).map_err(|e| e.sentence())? else {
            return Err("Missing explicit policy".into());
        };
        doc = next;
    }
    Ok(doc)
}

// Measure with another live document, then restore the original rows.
fn settle_as(a: &mut App, doc: Document) -> R<(Layout, Vec<String>)> {
    let b = a.book.as_mut().unwrap();
    let saved = std::mem::replace(&mut b.work.live.document, doc);
    let outcome = match b.refresh_positions(&a.editor) {
        Ok(()) => settled(b),
        Err(why) => Err(why),
    };
    b.work.live.document = saved;
    b.refresh_positions(&a.editor)?;
    outcome
}

fn story_rows(doc: &Document) -> Vec<(Identity, Vec<Identity>)> {
    doc.snapshot()
        .rows
        .into_iter()
        .filter_map(|r| match r.own {
            Own::Story(s) => Some((r.id, s.frames)),
            _ => None,
        })
        .collect()
}

fn frame_page(doc: &Document, frame: Identity) -> Option<Identity> {
    match doc.row(frame).map(|r| &r.own) {
        Some(Own::Frame(f)) => Some(f.page),
        _ => None,
    }
}

// Fragments name the story row. Check the row against the issue story.
fn owner(b: &Book, i: usize) -> R<Identity> {
    let doc = &b.work.live.document;
    let (id, frames) = story_rows(doc)
        .into_iter()
        .nth(i)
        .ok_or("Missing story row")?;
    let story = b.work.doc.stories.get(i).ok_or("Missing story")?;
    let host = *b
        .work
        .live
        .slots
        .get(story.frames[0].page)
        .ok_or("Missing page slot")?;
    let first = frames.first().and_then(|&f| frame_page(doc, f));
    if first != Some(host) || frames.len() != story.frames.len() {
        return Err("Story rows differ from the issue order".into());
    }
    Ok(id)
}

fn story_ids(a: &App) -> BTreeSet<Identity> {
    let b = a.book.as_ref().unwrap();
    story_rows(&b.work.live.document)
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

fn lines(layout: &Layout, owner: Identity) -> Vec<usize> {
    layout
        .fragments
        .iter()
        .filter(|f| f.owner == owner)
        .map(|f| f.end)
        .collect()
}

fn heading(a: &mut App, page: usize) -> R<Dest> {
    a.visit(page)?;
    a.execute(workspace::Do::AddText)?;
    type_in(a, "Twin")?;
    let d = Dest(a.book.as_ref().unwrap().active, None);
    a.assign(Action::Heading(2))?;
    Ok(d)
}

fn reference(a: &mut App, page: usize, d: Dest) -> R<usize> {
    a.visit(page)?;
    a.execute(workspace::Do::AddText)?;
    type_in(a, "Read ")?;
    a.insert_link(d)?;
    Ok(a.book.as_ref().unwrap().active)
}

// Lines of the displayed copy, measured by the live editor.
fn shown_lines(a: &App, i: usize) -> R<(usize, String)> {
    let b = a.book.as_ref().unwrap();
    let ed = b.field(i)?.ok_or("Missing live display")?;
    let mut t = b.work.doc.stories[i].clone();
    ed.snapshot(&mut t)?;
    let count = ed.line_breaks(&t)?.len();
    Ok((count, t.paragraphs[0].text.clone()))
}

#[test]
fn cl23n_visible_folios_follow_manual_order_before_and_after_a_move() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(visible_labels(b)?, continuous(b));
    a.page_action(pages::Action::Move(5, 0, false))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [5, 0, 1, 2, 3, 4, 6, 7]);
    assert_eq!(visible_labels(b)?, continuous(b));
    assert_eq!(b.page_side(5)?.label, "1");
    assert_eq!(b.page_side(0)?.label, "2");
    Ok(())
}

#[test]
fn cl23n_candidate_labels_match_continuous_folios() -> R<()> {
    let cap = capture()?;
    let a = issue(&cap)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(
        candidate(b)?,
        continuous(b),
        "settled_output must measure the folios the page shows"
    );
    Ok(())
}

#[test]
fn cl23n_candidate_labels_follow_a_move_to_the_front() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(pages::Action::Move(5, 0, false))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [5, 0, 1, 2, 3, 4, 6, 7]);
    let labels = candidate(b)?;
    assert_eq!(labels[0], "1", "the moved page now opens the reading");
    assert_eq!(labels, continuous(b));
    assert_eq!(labels, visible_labels(b)?);
    // The same revision can be passed by value after a manual move.
    let clone = b.work.live.document.clone();
    let (_, output) = b.settled_output(&clone, PASSES)?;
    let moved = Target::Page(b.work.live.slots[5]);
    let first = output.resolve(&moved).map_err(|_| "Missing moved page")?;
    assert_eq!(first.side.label, "1");
    Ok(())
}

#[test]
fn cl23n_reopened_candidate_labels_follow_the_saved_order() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(pages::Action::Move(5, 0, false))?;
    let file = transform_dir()?.join("cl23n.v11");
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    drop(a);
    let (b, _e) = Book::load(&cap, Some(file))?;
    assert_eq!(b.work.paging.order, [5, 0, 1, 2, 3, 4, 6, 7]);
    assert_eq!(visible_labels(&b)?, continuous(&b), "visible control");
    assert_eq!(candidate(&b)?, continuous(&b));
    Ok(())
}

#[test]
fn cl23n_explicit_restart_41_agrees_in_candidate_and_visible_tables() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let cover = b.work.live.slots[0];
    let legacy = b.work.live.document.clone();
    let docket = legacy.page_place(cover).map_err(|e| e.sentence())?.docket;
    let explicit = numbered(&legacy, &[(docket, "41".to_owned())])?;
    b.work.live.document = explicit;
    b.refresh_positions(&a.editor)?;
    let shown = visible_labels(b)?;
    let labels = candidate(b)?;
    assert_eq!(&shown[..2], ["41", "42"]);
    assert_eq!(labels, shown, "explicit numbering is the agreeing control");
    b.work.live.document = legacy;
    b.refresh_positions(&a.editor)?;
    assert_eq!(visible_labels(b)?, continuous(b));
    Ok(())
}

#[test]
fn cl23n_settled_number_field_prints_the_continuous_folio() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(22)?;
    a.assign(Action::Number(true))?;
    for step in 0..2 {
        if step == 1 {
            a.page_action(pages::Action::Move(5, 0, false))?;
        }
        let b = a.book.as_ref().unwrap();
        let slot = b.work.doc.stories[22].frames[0].page;
        let rank = b
            .work
            .paging
            .order
            .iter()
            .position(|&s| s == slot)
            .ok_or("Missing slot")?;
        let expected = format!("Page {} of {}", rank + 1, b.work.paging.order.len());
        let t = &b.work.doc.stories[22];
        assert_eq!(
            b.resolve(t, &Role::Number(true))?,
            std::slice::from_ref(&expected)
        );
        let id = owner(b, 22)?;
        let (layout, _) = settled(b)?;
        // One paragraph contributes its bytes and one separator.
        assert_eq!(
            lines(&layout, id).last(),
            Some(&(expected.len() + 1)),
            "step {step}: the settled output must measure {expected}"
        );
    }
    Ok(())
}

#[test]
fn cl23n_inline_reference_at_a_wrap_boundary_measures_the_displayed_folio() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let d = heading(&mut a, 5)?;
    let before = story_ids(&a);
    let i = reference(&mut a, 2, d)?;
    let added: Vec<_> = story_ids(&a).difference(&before).copied().collect();
    let [note] = added[..] else {
        return Err("Missing the reference story row".into());
    };
    let (start, text) = shown_lines(&a, i)?;
    assert!(text.ends_with("See page 6"), "{text}");
    // Narrow filler before the link moves its label toward the line end.
    a.editor.place_test_caret(0, 0)?;
    let mut typed = 0;
    while shown_lines(&a, i)?.0 == start {
        if typed == 400 {
            return Err("The reference never reached a line end".into());
        }
        type_in(&mut a, "i")?;
        typed += 1;
    }
    key(&mut a, N::Backspace)?;
    let (count, text) = shown_lines(&a, i)?;
    assert_eq!(count, start, "one more character wraps the displayed label");
    assert!(text.ends_with("See page 6"), "{text}");
    let b = a.book.as_ref().unwrap();
    let firsts = dockets(b)?;
    let wide: Vec<_> = firsts
        .iter()
        .map(|(k, _, at)| (*k, (170 + at).to_string()))
        .collect();
    let narrow: Vec<_> = firsts
        .iter()
        .map(|(k, _, at)| (*k, (at + 1).to_string()))
        .collect();
    let wide_doc = numbered(&b.work.live.document, &wide)?;
    let narrow_doc = numbered(&b.work.live.document, &narrow)?;
    let (legacy, legacy_labels) = settled(b)?;
    let (narrow_layout, narrow_labels) = settle_as(&mut a, narrow_doc)?;
    let (wide_layout, wide_labels) = settle_as(&mut a, wide_doc)?;
    // Controls: explicit continuous numbering reproduces the display, and
    // the explicit three-digit control crosses the line end.
    let b = a.book.as_ref().unwrap();
    assert_eq!(narrow_labels, continuous(b), "continuous control");
    assert_eq!(wide_labels[5], "175", "long-label control");
    assert!(
        wide_labels[5].len() > narrow_labels[5].len(),
        "{wide_labels:?}"
    );
    assert_eq!(
        lines(&narrow_layout, note).len(),
        start,
        "single label fits"
    );
    assert_eq!(
        lines(&wide_layout, note).len(),
        start + 1,
        "a longer label crosses the boundary"
    );

    assert_eq!(
        lines(&legacy, note),
        lines(&narrow_layout, note),
        "the settled output must break lines where the page shows them"
    );
    assert_eq!(legacy_labels[5], "6");
    Ok(())
}
