//! Native measurements on the proposed order.
use super::*;
use durable::{advance, reopen, write_trial};
use fields::Role;
use verity_document::{Identity, NumberStyle, Numbering, Opening, Visibility};
use verity_studio::pagination::{
    Layout, Reference,
    contraction::{Decision, Unknown},
};

pub(super) fn example(cap: &Capture, opening: Opening, start: u32) -> R<(Book<'_>, Editor<'_>)> {
    let (mut b, e, _) = archive::example_with_photo(cap, 8)?;
    let first = b
        .live
        .document
        .page_place(b.live.slots[0])
        .map_err(|e| e.sentence())?
        .docket;
    let second = b
        .live
        .document
        .page_place(b.live.slots[2])
        .map_err(|e| e.sentence())?
        .docket;
    let mut changes = vec![];
    for id in b.live.document.dockets() {
        let Some(Own::Docket(d)) = b.live.document.row(id).map(|r| &r.own) else {
            return Err("Missing docket".into());
        };
        let mut p = d.pagination;
        p.numbering = if id == first {
            Numbering::Start(start)
        } else {
            Numbering::Continue
        };
        if id == second {
            p.opening_page = opening;
            p.folio_visibility = Visibility::SuppressOpening;
        }
        changes.push(Change::SetPagination(id, p));
    }
    if let Outcome::Done(doc, ..) = b
        .live
        .document
        .apply_group(changes)
        .map_err(|e| e.sentence())?
    {
        b.live.document = doc;
    }

    Ok((b, e))
}

pub(super) fn owner(b: &Book, index: usize) -> Identity {
    b.live
        .document
        .snapshot()
        .rows
        .into_iter()
        .find_map(|row| match row.own {
            Own::Story(s) if s.key == b.doc.stories[index].id => Some(row.id),
            _ => None,
        })
        .expect("Missing test story")
}

fn label(layout: &Layout, target: Identity, page: Identity, folio: u64) {
    let expected = Reference {
        page,
        folio,
        label: folio.to_string(),
    };
    assert_eq!(layout.references.get(&target), Some(&expected));
}

fn ends(layout: &Layout, id: Identity) -> Vec<(Identity, usize)> {
    layout
        .fragments
        .iter()
        .filter(|f| f.owner == id)
        .map(|f| (f.page, f.end))
        .collect()
}

fn add_field(b: &mut Book, page: usize, role: Role) -> R<usize> {
    let field = overflow::frame(page, [40, 45, 550, 360], "X", 14);
    let editor = b.live.editor(b.cap, &field)?;
    let index = b.doc.stories.len();
    b.doc.pages[page].fields.insert(field.id.clone(), role);
    b.doc.stories.push(field);
    b.editors.push(Some(editor));
    Ok(index)
}

#[test]
fn right_opening_replaces_one_removed_page_with_one_unprinted_side() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Right, 1)?;
    let hidden = add_field(&mut b, 2, Role::Number(false))?;
    let total = add_field(&mut b, 3, Role::Number(true))?;
    let contents = add_field(&mut b, 7, Role::Contents(3))?;
    b.publish(&e)?;
    shorten(&mut b, &mut e)?;
    let full = b.settle_pages(&b.live.document, 2)?;
    let (_, short) = b.plan_removals(&e).unwrap().rehearse(&b)?.replay()?;
    let output = b.settle_pages(&short.document, 2)?;
    let slots = &b.live.slots;
    let opening = short
        .document
        .page_place(slots[2])
        .map_err(|e| e.sentence())?
        .docket;
    assert!(full.blanks.is_empty());
    assert_eq!(output.blanks, [opening]);
    assert_eq!(short.document.pages().count(), 9);
    assert_eq!(full.references.len(), output.references.len() + 1);
    assert!(!output.references.contains_key(&slots[9]));
    for (id, reference) in &output.references {
        assert_eq!(full.references.get(id), Some(reference));
    }
    label(&output, owner(&b, 23), slots[2], 5);
    label(&output, owner(&b, 32), slots[4], 7);
    assert!(ends(&output, owner(&b, hidden)).is_empty());
    assert_eq!(
        ends(&output, owner(&b, total)),
        [(slots[3], "Page 6 of 10".len() + 1)]
    );
    let entries = ends(&output, owner(&b, contents));
    assert_eq!(entries.len(), b.entries(3).len());
    assert!(entries.iter().all(|&(page, _)| page == slots[7]));
    assert_eq!(entries[0].1, "01    Hello".len() + 1);
    assert_eq!(output.continuations[&owner(&b, contents)], 0);
    assert_eq!(output.continuations[&owner(&b, b.active)], 0);
    assert_eq!(output.fragments, full.fragments);
    assert_eq!(
        short.document.snapshot().counter,
        b.live.document.snapshot().counter
    );
    assert_eq!(b.order.len(), 10);
    Ok(())
}

#[test]
fn number_width_changes_but_the_inline_and_paragraph_targets_survive() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Next, 94)?;
    shorten(&mut b, &mut e)?;
    let full = b.settle_pages(&b.live.document, 2)?;
    let (_, short) = b.plan_removals(&e).unwrap().rehearse(&b)?.replay()?;
    let output = b.settle_pages(&short.document, 2)?;
    let slots = &b.live.slots;
    let heading = owner(&b, 32);
    let paragraph =
        Identity::new(owner(&b, b.active).value() + b.doc.stories[b.active].paragraphs[0].serial)
            .unwrap();
    assert!(output.blanks.is_empty());
    label(&full, heading, slots[4], 100);
    label(&output, heading, slots[4], 99);
    label(&output, paragraph, slots[0], 94);
    assert_eq!(ends(&output, owner(&b, 11))[0].1, "See page 94".len() + 1);
    let source = owner(&b, 26);
    assert_eq!(
        ends(&full, source).last().unwrap().1,
        ends(&output, source).last().unwrap().1 + 1
    );
    assert!(b.inline_at(&b.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    assert_eq!(b.order.len(), 10);
    Ok(())
}

#[test]
fn reopening_rebuilds_the_blank_and_demand_after_each_direction() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Right, 1)?;
    let path = transform_dir()?.join("sides.v11");
    let initial = b.settle_pages(&b.live.document, 2)?;
    let key = owner(&b, b.active);
    assert_eq!(initial.continuations[&key], 2);
    assert_eq!(ends(&initial, key).last(), Some(&(b.live.slots[9], 24)));
    shorten(&mut b, &mut e)?;
    let (_, short) = b.plan_removals(&e).unwrap().rehearse(&b)?.replay()?;
    let settled = b.settle_pages(&short.document, 2)?;
    assert_eq!(settled.continuations[&key], 0);
    assert_eq!(ends(&settled, key), [(b.live.slots[0], 6)]);
    assert_eq!(settled.blanks.len(), 1);
    let ordinary = write_trial(&mut b, &e, &path)?;
    drop((b, e));
    for redo in [false, true, false, true] {
        advance(&cap, &path, redo)?;
        let (b, _) = reopen(&cap, &path)?;
        let rebuilt = b.settle_pages(&b.live.document, 2)?;
        assert_eq!(&rebuilt, if redo { &settled } else { &initial });
        assert_eq!(ok(fs::read(path.with_extension("live.v11")))?, ordinary);
    }
    Ok(())
}

#[test]
fn a_late_numbering_refusal_blocks_the_group_and_leaves_the_saved_issue_intact() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Right, 1)?;
    update_policy(&mut b, |p| {
        p.numbering = Numbering::Start(999_999);
        p.number_style = NumberStyle::UpperRoman;
    })?;
    shorten(&mut b, &mut e)?;
    let path = transform_dir()?.join("count.v11");
    let saved_parts = saved(&mut b, &e, &path)?;
    let bytes = ok(fs::read(&path))?;
    let measured = b.live.document.clone();
    let order = b.order.clone();
    let focus = (b.page, b.active, e.locations(), e.fragment_floor());
    let plan = b.plan_removals(&e).ok_or("Missing plan")?;
    let reason = plan.rehearse(&b).err().ok_or("Unexpected approval")?;
    assert_eq!(
        reason,
        verity_document::Refusal::LimitPassed("roman_folio").sentence()
    );
    let (review, trial) = b.combined_review(&e);
    assert!(trial.is_none());
    assert_eq!(
        review.last().unwrap().1,
        Decision::Unresolved(Unknown::Host)
    );
    assert_eq!(b.live.document, measured);
    assert_eq!(b.order, order);
    assert_eq!((b.page, b.active, e.locations(), e.fragment_floor()), focus);
    assert!(b.magazine_parts(&e)? == saved_parts);
    assert!(!b.history_dirty && !b.dirty);
    assert_eq!(ok(fs::read(&path))?, bytes);
    Ok(())
}

#[test]
fn a_single_pass_cannot_clear_a_candidate_for_review() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Next, 1)?;
    shorten(&mut b, &mut e)?;
    let plan = b.plan_removals(&e).unwrap();
    let (undo, short) = plan.rehearse(&b)?.replay()?;
    let measured = b.live.document.clone();
    for limit in [0, 1] {
        assert!(
            b.settle_pages(&short.document, limit)
                .unwrap_err()
                .contains("pass limit")
        );
        assert_eq!(b.live.document, measured);
    }
    let first = b.settle_pages(&short.document, 2)?;
    let (again, repeat) = plan.rehearse(&b)?.replay()?;
    assert_eq!(undo.document, again.document);
    assert_eq!(short.document, repeat.document);
    assert_eq!(first, b.settle_pages(&repeat.document, 8)?);
    Ok(())
}

#[test]
fn the_hidden_opening_restarts_after_the_blank_but_references_keep_its_roman_label() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Right, 1)?;
    let docket = b
        .live
        .document
        .page_place(b.live.slots[2])
        .map_err(|e| e.sentence())?
        .docket;
    let Some(Own::Docket(d)) = b.live.document.row(docket).map(|r| &r.own) else {
        return Err("Missing second docket".into());
    };
    let mut p = d.pagination;
    p.numbering = Numbering::Restart;
    p.number_style = NumberStyle::LowerRoman;
    let Outcome::Done(doc, ..) = b
        .live
        .document
        .apply(Change::SetPagination(docket, p))
        .map_err(|e| e.sentence())?
    else {
        return Err("Missing restart".into());
    };
    b.live.document = doc;
    let target = b.doc.stories[23].id.clone();
    let field = add_field(&mut b, 7, Role::Reference(target, false))?;
    b.publish(&e)?;
    shorten(&mut b, &mut e)?;
    let (_, short) = b.plan_removals(&e).unwrap().rehearse(&b)?.replay()?;
    let output = b.settle_pages(&short.document, 2)?;
    assert_eq!(output.blanks, [docket]);
    let first = &output.references[&owner(&b, 23)];
    assert_eq!(
        (first.page, first.folio, first.label.as_str()),
        (b.live.slots[2], 1, "i")
    );
    assert_eq!(output.references[&b.live.slots[3]].label, "ii");
    assert_eq!(
        ends(&output, owner(&b, field)),
        [(b.live.slots[7], "See page i".len() + 1)]
    );
    Ok(())
}

#[test]
fn if_new_page_text_overflows_the_short_order_cannot_be_approved() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Next, 1)?;
    update_policy(&mut b, |p| {
        p.numbering = Numbering::Start(38_888);
        p.number_style = NumberStyle::UpperRoman;
    })?;
    b.publish(&e)?;
    shorten(&mut b, &mut e)?;
    let plan = b.plan_removals(&e).ok_or("Missing plan")?;
    let measured = b.live.document.clone();
    let history = b.magazine_parts(&e)?;
    let why = plan.rehearse(&b).err().ok_or("Unexpected approval")?;
    assert!(why.contains("Overflow"), "{why}");
    assert!(b.combined_review(&e).1.is_none());
    assert_eq!(b.live.document, measured);
    assert!(b.magazine_parts(&e)? == history);
    assert!(b.order.contains(&9));
    Ok(())
}

#[test]
fn a_moved_paragraph_needs_another_pass_and_cannot_replace_the_measured_breaks() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Next, 1)?;
    shorten(&mut b, &mut e)?;
    let plan = b.plan_removals(&e).unwrap();
    let (_, short) = plan.rehearse(&b)?.replay()?;
    let key = owner(&b, b.active);
    let serial = b.doc.stories[b.active].paragraphs[0].serial;
    let expected = b.settle_pages(&short.document, 2)?;
    let mut breaks: Vec<_> = expected
        .fragments
        .iter()
        .filter(|f| f.owner == key)
        .cloned()
        .collect();
    short.confirm(&b, Some((key, &breaks)))?;
    breaks[0].end -= 1;
    assert!(
        short
            .confirm(&b, Some((key, &breaks)))
            .unwrap_err()
            .contains("measured pages")
    );

    // Seed the private feedback loop with the heading in the second frame.
    // The first pass moves it. The next resolves the reference on page one.
    assert_eq!(b.positions.insert((b.active, serial), 1), Some(0));
    assert!(plan.rehearse(&b).is_err());
    assert!(
        b.settle_pages(&short.document, 2)
            .unwrap_err()
            .contains("pass limit")
    );
    assert_eq!(b.settle_pages(&short.document, 3)?, expected);
    assert_eq!(b.positions[&(b.active, serial)], 1);
    b.positions.insert((b.active, serial), 0);
    plan.rehearse(&b)?;
    Ok(())
}
