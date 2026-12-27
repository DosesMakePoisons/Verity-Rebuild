//! C8c proposes whole groups on a single measured revision.
use super::*;
use verity_document::{Contraction, Document};
use verity_studio::pagination::contraction::{Decision, HostUse, Keep, Unknown};

fn example(cap: &Capture) -> R<(Book<'_>, Editor<'_>)> {
    let (mut book, mut editor, _) = archive::example_with_photo(cap, 9)?;
    book.prepare_flow(&mut editor)?;
    editor.place_test_caret(0, 23)?;
    editor.edit(Command::Text(" Hello Hello"))?;
    book.publish(&editor)?;
    book.follow(&mut editor)?;
    assert_eq!(
        book.work.paging.order,
        [0, 1, 8, 9, 10, 11, 2, 3, 4, 5, 6, 7]
    );
    Ok((book, editor))
}

#[test]
fn incomplete_evidence_on_one_page_stops_the_whole_plan() -> R<()> {
    let cap = capture()?;
    let (mut book, mut editor) = example(&cap)?;
    shorten(&mut book, &mut editor)?;
    let measured = book.work.live.document.clone();
    let plan = book.plan_removals(&editor).ok_or("Missing plan")?;
    book.work.doc.pages[8].paper ^= 1;
    book.work.art.observed[8].paper ^= 1;
    assert!(plan.rehearse(&book).is_err());
    let (advice, trial) = book.combined_review(&editor);
    let unknown = Decision::Unresolved(Unknown::Host);
    let picture = Decision::Retain(Keep::Host(HostUse::Artwork));
    let expected = [unknown, picture, unknown, unknown];
    assert_eq!(
        advice,
        book.work.live.slots[8..]
            .iter()
            .copied()
            .zip(expected)
            .collect::<Vec<_>>()
    );
    assert!(trial.is_none());
    assert_eq!(book.work.live.document, measured);
    book.work.doc.pages[8].paper ^= 1;
    book.work.art.observed[8].paper ^= 1;
    plan.rehearse(&book)?;
    Ok(())
}

#[test]
fn last_removal_failure_leaves_the_draft_book_and_disk_intact() -> R<()> {
    let cap = capture()?;
    let (mut book, mut editor) = example(&cap)?;
    let path = transform_dir()?.join("planned.v11");
    let before = book.work.live.document.clone();
    saved(&mut book, &editor, &path)?;
    shorten(&mut book, &mut editor)?;
    let parts = saved(&mut book, &editor, &path)?;
    let bytes = ok(fs::read(&path))?;
    let backup = path.with_extension("v11.bak");
    let backup_bytes = ok(fs::read(&backup))?;
    let measured = book.work.live.document.clone();
    let order = book.work.paging.order.clone();
    let slots = book.work.live.slots.clone();
    let focus = (
        book.page,
        book.active,
        editor.locations(),
        editor.fragment_floor(),
    );
    let plan = book.plan_removals(&editor).ok_or("Missing plan")?;
    let trial = plan.rehearse(&book)?;
    let records = trial.records()?;
    trial.check_last_refusal()?;
    assert!(trial.records()? == records);
    assert_eq!(book.work.live.document, measured);
    assert_eq!(book.work.paging.order, order);
    assert_eq!(book.work.live.slots, slots);
    assert_eq!(
        (
            book.page,
            book.active,
            editor.locations(),
            editor.fragment_floor()
        ),
        focus
    );
    assert!(!book.changes.dirty && !book.changes.history_dirty);
    assert!(book.magazine_parts(&editor)? == parts);
    assert!(ok(fs::read(&path))? == bytes);
    assert!(ok(fs::read(backup))? == backup_bytes);
    let (undo, redo) = plan.rehearse(&book)?.replay()?;
    assert_eq!(undo.document, before);
    assert_eq!(redo.order, [0, 1, 9, 2, 3, 4, 5, 6, 7]);
    drop((book, editor));
    let (mut book, mut editor) = Book::load(&cap, Some(path))?;
    for (redo, expected) in [(false, before), (true, measured)] {
        book.story_history(&mut editor, redo)?;
        book.publish(&editor)?;
        assert_eq!(book.work.live.document, expected);
        assert_eq!(book.work.paging.order, order);
    }
    Ok(())
}

#[test]
fn an_old_plan_refuses_same_length_text_counter_policy_and_slot_changes() -> R<()> {
    let cap = capture()?;
    let (mut book, mut editor) = example(&cap)?;
    shorten(&mut book, &mut editor)?;
    let measured = book.work.live.document.clone();
    let plan = book.plan_removals(&editor).ok_or("Missing plan")?;
    let mut changed = measured.snapshot();
    let paragraph = changed
        .rows
        .iter_mut()
        .find_map(|row| match &mut row.own {
            Own::Paragraph(p) if p.text == "Hello" => Some(p),
            _ => None,
        })
        .ok_or("Missing paragraph")?;
    paragraph.text = "World".into();
    let mut spent = measured.snapshot();
    spent.counter += 1;
    for snapshot in [changed, spent] {
        book.work.live.document = Document::open(snapshot).map_err(|err| format!("{err:?}"))?;
        assert!(plan.rehearse(&book).is_err());
    }
    book.work.live.document = measured.clone();
    update_policy(&mut book, |p| p.contraction = Contraction::Retain)?;
    assert!(plan.rehearse(&book).is_err());
    book.work.live.document = measured;
    book.work.live.slots.swap(8, 10);
    assert!(plan.rehearse(&book).is_err());
    book.work.live.slots.swap(8, 10);
    plan.rehearse(&book)?;
    Ok(())
}

#[test]
fn an_old_plan_rechecks_links_artwork_and_new_dependencies() -> R<()> {
    let cap = capture()?;
    let (mut book, mut editor) = example(&cap)?;
    shorten(&mut book, &mut editor)?;
    let measured = book.work.live.document.clone();
    let plan = book.plan_removals(&editor).ok_or("Missing plan")?;
    let link = book.work.inline.pop().ok_or("Missing link")?;
    assert!(plan.rehearse(&book).is_err());
    book.work.inline.push(link);
    // The photo page is still protected, but its placement has changed.
    book.work.doc.pages[9].objects[0].rect[0] += 1;
    book.work.art.observed[9] = book.work.doc.pages[9].clone();
    assert!(plan.rehearse(&book).is_err());
    book.work.doc.pages[9].objects[0].rect[0] -= 1;
    book.work.art.observed[9] = book.work.doc.pages[9].clone();
    place_photo(&mut book, 8)?;
    book.publish(&editor)?;
    assert_eq!(book.work.live.document, measured);
    assert!(plan.rehearse(&book).is_err());
    let (advice, updated) = book.combined_review(&editor);
    assert_eq!(advice[0].1, Decision::Retain(Keep::Host(HostUse::Artwork)));
    let (_, short) = updated.ok_or("Missing fresh plan")?.replay()?;
    assert_eq!(short.order, [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
    Ok(())
}

#[test]
fn reservation_and_photo_separate_the_planned_pages() -> R<()> {
    let cap = capture()?;
    let (mut book, mut editor) = example(&cap)?;
    let [first, photo, reserved, last] = std::array::from_fn(|i| book.work.live.slots[i + 8]);
    let PageRole::Continuation { owner } = book
        .work
        .live
        .document
        .page_facts(reserved)
        .map_err(|e| e.sentence())?
        .role
    else {
        return Err("Missing owner".into());
    };
    let role = PageRole::Reserved {
        purpose: Some("Captions".into()),
        allowed_owner: Some(owner),
    };
    let Outcome::Done(revised, ..) = book
        .work
        .live
        .document
        .apply(Change::SetPageRole(reserved, role))
        .map_err(|e| e.sentence())?
    else {
        return Err("Missing reservation".into());
    };
    book.work.live.document = revised.clone();
    shorten(&mut book, &mut editor)?;
    let (advice, trial) = book.combined_review(&editor);
    assert_eq!(
        advice,
        [
            (first, Decision::Eligible),
            (photo, Decision::Retain(Keep::Host(HostUse::Artwork))),
            (reserved, Decision::Retain(Keep::Reserved)),
            (last, Decision::Eligible)
        ]
    );
    let (undo, redo) = trial.ok_or("Missing trial")?.replay()?;
    assert_eq!(undo.document, revised);
    assert_eq!(redo.order, [0, 1, 9, 10, 2, 3, 4, 5, 6, 7]);
    assert_eq!(book.work.live.document.pages().count(), 12);
    assert!(
        book.field_dest(&book.work.doc.stories[11]) == Some(threads::Dest(book.active, Some(0)))
    );
    assert!(book.inline_at(&book.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    Ok(())
}

#[test]
fn a_second_story_occupied_host_and_empty_neighbor_stay_in_place() -> R<()> {
    let cap = capture()?;
    let (mut book, mut editor) = example(&cap)?;
    let first = book.active;
    add_story_on(&mut book, &mut editor, (2, 3))?;
    book.prepare_flow(&mut editor)?;
    editor.place_test_caret(0, 11)?;
    editor.edit(Command::Text(" Hello"))?;
    book.publish(&editor)?;
    book.follow(&mut editor)?;
    let other = book.work.live.slots[12];
    book.focus(&mut editor, 0, first)?;
    let doc = &book.work.live.document;
    let docket = doc
        .page_place(book.work.live.slots[8])
        .map_err(|e| e.sentence())?
        .docket;
    let Some(Own::Docket(mut neighbor)) = doc.row(docket).map(|r| r.own.clone()) else {
        return Err("Missing first docket".into());
    };
    neighbor.name = "Empty neighbor".into();
    let at = doc.dockets().position(|d| d == docket).unwrap() + 1;
    let Outcome::Done(before, ..) = doc
        .apply(Change::AddDocket(neighbor, at))
        .map_err(|e| e.sentence())?
    else {
        return Err("No empty docket".into());
    };
    let empty = before.dockets().nth(at).unwrap();
    book.work.live.document = before.clone();
    book.prepare_flow(&mut editor)?;
    editor.select_all()?;
    editor.paste("Hello Hello Hello")?;
    book.publish(&editor)?;
    book.follow(&mut editor)?;
    let (advice, trial) = book.combined_review(&editor);
    let (undo, short) = trial.ok_or("Missing plan with two stories")?.replay()?;
    assert_eq!(undo.document, before);
    assert_eq!(advice.len(), 3);
    assert_eq!(short.order, [0, 1, 8, 9, 2, 3, 12, 4, 5, 6, 7]);
    let layout = book.settle_pages(&short.document, 2)?;
    check_demand(&short.document, &layout, [book.work.live.slots[8], other])?;
    assert!(!layout.blanks.contains(&empty));
    assert_eq!(short.document.row(other), before.row(other));
    assert_eq!(short.document.row(empty), before.row(empty));
    assert_eq!(short.document.row(empty).unwrap().order().count(), 0);
    assert_eq!(book.work.doc.stories[first].frames.last().unwrap().page, 8);
    assert_eq!(book.work.live.document.pages().count(), 13);
    Ok(())
}

fn check_demand(
    doc: &Document,
    layout: &verity_studio::pagination::Layout,
    pages: [verity_document::Identity; 2],
) -> R<()> {
    for page in pages {
        let PageRole::Continuation { owner } = doc.page_facts(page).unwrap().role else {
            return Err("Missing continuation".into());
        };
        assert_eq!(layout.continuations[&owner], 1);
        assert!(
            layout
                .fragments
                .iter()
                .any(|f| f.owner == owner && f.page == page && f.end == 18)
        );
    }
    Ok(())
}
