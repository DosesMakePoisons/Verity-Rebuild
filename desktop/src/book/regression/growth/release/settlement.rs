//! Native measurements on the proposed order.
// H9 reason: These cases share one example and its label and field helpers, and the CL23 numbering cases are read beside the measurements they are compared with.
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
        .work
        .live
        .document
        .page_place(b.work.live.slots[0])
        .map_err(|e| e.sentence())?
        .docket;
    let second = b
        .work
        .live
        .document
        .page_place(b.work.live.slots[2])
        .map_err(|e| e.sentence())?
        .docket;
    let mut changes = vec![];
    for id in b.work.live.document.dockets() {
        let Some(Own::Docket(d)) = b.work.live.document.row(id).map(|r| &r.own) else {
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
        .work
        .live
        .document
        .apply_group(changes)
        .map_err(|e| e.sentence())?
    {
        b.work.live.document = doc;
    }

    Ok((b, e))
}

pub(super) fn owner(b: &Book, index: usize) -> Identity {
    b.work
        .live
        .document
        .snapshot()
        .rows
        .into_iter()
        .find_map(|row| match row.own {
            Own::Story(s) if s.key == b.work.doc.stories[index].id => Some(row.id),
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
    let editor = b.work.live.editor(b.cap, &field)?;
    let index = b.work.doc.stories.len();
    b.work.doc.pages[page].fields.insert(field.id.clone(), role);
    b.work.doc.stories.push(field);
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
    let full = b.settle_pages(&b.work.live.document, 2)?;
    let (_, short) = b.plan_removals(&e).unwrap().rehearse(&b)?.replay()?;
    let output = b.settle_pages(&short.document, 2)?;
    let slots = &b.work.live.slots;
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
    assert_eq!(entries.len(), b.work.entries(3).len());
    assert!(entries.iter().all(|&(page, _)| page == slots[7]));
    assert_eq!(entries[0].1, "01    Hello".len() + 1);
    assert_eq!(output.continuations[&owner(&b, contents)], 0);
    assert_eq!(output.continuations[&owner(&b, b.active)], 0);
    assert_eq!(output.fragments, full.fragments);
    assert_eq!(
        short.document.snapshot().counter,
        b.work.live.document.snapshot().counter
    );
    assert_eq!(b.work.paging.order.len(), 10);
    Ok(())
}

#[test]
fn number_width_changes_but_the_inline_and_paragraph_targets_survive() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Next, 94)?;
    shorten(&mut b, &mut e)?;
    let full = b.settle_pages(&b.work.live.document, 2)?;
    let (_, short) = b.plan_removals(&e).unwrap().rehearse(&b)?.replay()?;
    let output = b.settle_pages(&short.document, 2)?;
    let slots = &b.work.live.slots;
    let heading = owner(&b, 32);
    let paragraph = Identity::new(
        owner(&b, b.active).value() + b.work.doc.stories[b.active].paragraphs[0].serial,
    )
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
    assert!(b.inline_at(&b.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    assert_eq!(b.work.paging.order.len(), 10);
    Ok(())
}

#[test]
fn reopening_rebuilds_the_blank_and_demand_after_each_direction() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = example(&cap, Opening::Right, 1)?;
    let path = transform_dir()?.join("sides.v11");
    let initial = b.settle_pages(&b.work.live.document, 2)?;
    let key = owner(&b, b.active);
    assert_eq!(initial.continuations[&key], 2);
    assert_eq!(
        ends(&initial, key).last(),
        Some(&(b.work.live.slots[9], 24))
    );
    shorten(&mut b, &mut e)?;
    let (_, short) = b.plan_removals(&e).unwrap().rehearse(&b)?.replay()?;
    let settled = b.settle_pages(&short.document, 2)?;
    assert_eq!(settled.continuations[&key], 0);
    assert_eq!(ends(&settled, key), [(b.work.live.slots[0], 6)]);
    assert_eq!(settled.blanks.len(), 1);
    let ordinary = write_trial(&mut b, &e, &path)?;
    drop((b, e));
    for redo in [false, true, false, true] {
        advance(&cap, &path, redo)?;
        let (b, _) = reopen(&cap, &path)?;
        let rebuilt = b.settle_pages(&b.work.live.document, 2)?;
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
    let measured = b.work.live.document.clone();
    let order = b.work.paging.order.clone();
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
    assert_eq!(b.work.live.document, measured);
    assert_eq!(b.work.paging.order, order);
    assert_eq!((b.page, b.active, e.locations(), e.fragment_floor()), focus);
    assert!(b.magazine_parts(&e)? == saved_parts);
    assert!(!b.changes.history_dirty && !b.changes.dirty);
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
    let measured = b.work.live.document.clone();
    for limit in [0, 1] {
        assert!(
            b.settle_pages(&short.document, limit)
                .unwrap_err()
                .contains("pass limit")
        );
        assert_eq!(b.work.live.document, measured);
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
        .work
        .live
        .document
        .page_place(b.work.live.slots[2])
        .map_err(|e| e.sentence())?
        .docket;
    let Some(Own::Docket(d)) = b.work.live.document.row(docket).map(|r| &r.own) else {
        return Err("Missing second docket".into());
    };
    let mut p = d.pagination;
    p.numbering = Numbering::Restart;
    p.number_style = NumberStyle::LowerRoman;
    let Outcome::Done(doc, ..) = b
        .work
        .live
        .document
        .apply(Change::SetPagination(docket, p))
        .map_err(|e| e.sentence())?
    else {
        return Err("Missing restart".into());
    };
    b.work.live.document = doc;
    let target = b.work.doc.stories[23].id.clone();
    let field = add_field(&mut b, 7, Role::Reference(target, false))?;
    b.publish(&e)?;
    shorten(&mut b, &mut e)?;
    let (_, short) = b.plan_removals(&e).unwrap().rehearse(&b)?.replay()?;
    let output = b.settle_pages(&short.document, 2)?;
    assert_eq!(output.blanks, [docket]);
    let first = &output.references[&owner(&b, 23)];
    assert_eq!(
        (first.page, first.folio, first.label.as_str()),
        (b.work.live.slots[2], 1, "i")
    );
    assert_eq!(output.references[&b.work.live.slots[3]].label, "ii");
    assert_eq!(
        ends(&output, owner(&b, field)),
        [(b.work.live.slots[7], "See page i".len() + 1)]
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
    let measured = b.work.live.document.clone();
    let history = b.magazine_parts(&e)?;
    let why = plan.rehearse(&b).err().ok_or("Unexpected approval")?;
    assert!(why.contains("Overflow"), "{why}");
    assert!(b.combined_review(&e).1.is_none());
    assert_eq!(b.work.live.document, measured);
    assert!(b.magazine_parts(&e)? == history);
    assert!(b.work.paging.order.contains(&9));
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
    let serial = b.work.doc.stories[b.active].paragraphs[0].serial;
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
    assert_eq!(
        b.work.paging.positions.insert((b.active, serial), 1),
        Some(0)
    );
    assert!(plan.rehearse(&b).is_err());
    assert!(
        b.settle_pages(&short.document, 2)
            .unwrap_err()
            .contains("pass limit")
    );
    assert_eq!(b.settle_pages(&short.document, 3)?, expected);
    assert_eq!(b.work.paging.positions[&(b.active, serial)], 1);
    b.work.paging.positions.insert((b.active, serial), 0);
    plan.rehearse(&b)?;
    Ok(())
}

// CL23 numbering through the one production consumer. `combined_review`
// runs `Combined::capture`, which calls `Version::confirm` on the detached
// proposal, so `settled_output` measures a revision that is not the live one.
use verity_document::Contraction;
use verity_studio::pagination::{Destinations, protection::Target};

const CL23N_PASSES: usize = 8;

fn cl23n_continuous(count: usize) -> Vec<String> {
    (1..=count).map(|n| n.to_string()).collect()
}

// Each page's label in the given reading order, read from one table.
fn cl23n_labels(table: &Destinations, slots: &[Identity], order: &[usize]) -> R<Vec<String>> {
    order
        .iter()
        .map(|&slot| {
            let page = *slots.get(slot).ok_or("Missing page slot")?;
            table
                .resolve(&Target::Page(page))
                .map(|found| found.side.label.clone())
                .map_err(|_| String::from("Missing page destination"))
        })
        .collect()
}

fn cl23n_rank(order: &[usize], slot: usize) -> R<usize> {
    order
        .iter()
        .position(|&s| s == slot)
        .ok_or_else(|| String::from("Missing slot in the reading order"))
}

// The bundled legacy magazine with one grown continuation (slot 8) that
// the shorter text can release. A reference on slot 6 names the heading
// on slot 4, so both sit after the released page. With `moved`, a native
// move (as in `interleaved.rs`) reorders the rows before the story grows
// after slot 3. Without it, the story grows after slot 1.
fn cl23n_grown(cap: &Capture, moved: bool) -> R<(Book<'_>, Editor<'_>, usize)> {
    let mut a = issue(cap)?;
    if moved {
        a.page_action(pages::Action::Move(4, 6, true))?;
    }
    let mut b = a.book.take().ok_or("Missing book")?;
    let mut e = a.editor;
    if moved {
        assert_eq!(membership(&b), [0, 1, 2, 3, 5, 6, 4, 7]);
        add_story_on(&mut b, &mut e, (2, 3))?;
    } else {
        add_story(&mut b, &mut e)?;
    }
    grow(&mut b, &mut e)?;
    let target = b.work.doc.stories[32].id.clone();
    let field = add_field(&mut b, 6, Role::Reference(target, false))?;
    b.publish(&e)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    Ok((b, e, field))
}

// A manual cross-docket move changes only the reading sequence. The
// linked proposal is refused at growth, before any capture can run.
fn cl23n_manual_move_refuses_growth(cap: &Capture) -> R<()> {
    let mut a = issue(cap)?;
    a.page_action(pages::Action::Move(5, 0, false))?;
    let mut b = a.book.take().ok_or("Missing book")?;
    let mut e = a.editor;
    assert_ne!(
        b.work.paging.order,
        membership(&b),
        "a manual move reorders only the reading sequence"
    );
    add_story(&mut b, &mut e)?;
    let why = grow(&mut b, &mut e)
        .err()
        .ok_or("Growth accepted a manual cross-docket move")?;
    assert!(why.contains("Unverified original page sequence"), "{why}");
    Ok(())
}

// What the grown issue shows, and what its shortened proposal confirms.
struct Cl23nRelease {
    field: usize,
    order: Vec<usize>,
    shown: Vec<String>,
    at: usize,
    before: u64,
    candidate: Vec<String>,
    after: u64,
}

// Read every label before release. `prior` is the slot the grown
// continuation follows.
fn cl23n_shown(b: &Book, field: usize, prior: usize) -> R<Cl23nRelease> {
    let order = b.work.paging.order.clone();
    assert_eq!(
        order,
        membership(b),
        "without a manual move both orders agree"
    );
    let at = cl23n_rank(&order, 8)?;
    assert_eq!(&order[at - 1..=at], [prior, 8]);
    assert!(cl23n_rank(&order, 4)? > at && cl23n_rank(&order, 6)? > at);
    let shown = cl23n_labels(b.live_table()?, &b.work.live.slots, &order)?;
    assert_eq!(shown, cl23n_continuous(order.len()));
    let before = (cl23n_rank(&order, 4)? + 1) as u64;
    let layout = b.settle_pages(&b.work.live.document, CL23N_PASSES)?;
    label(&layout, owner(b, 32), b.work.live.slots[4], before);
    Ok(Cl23nRelease {
        field,
        order,
        shown,
        at,
        before,
        candidate: vec![],
        after: 0,
    })
}

// The production path: `combined_review` runs capture, which detaches the
// page and calls `Version::confirm`. Compare every label, refuse a copy
// whose order alone changed, then reopen the adopted proposal.
fn cl23n_release<'c>(
    b: &mut Book<'c>,
    e: &Editor<'c>,
    case: &mut Cl23nRelease,
    name: &str,
) -> R<(Book<'c>, Editor<'c>)> {
    let slots = b.work.live.slots.clone();
    let released = slots[8];
    let cap = b.cap;
    let path = transform_dir()?.join(name);
    let mut parts = saved(b, e, &path)?;
    let measured = b.work.live.document.clone();
    let (review, trial) = b.combined_review(e);
    assert_eq!(review, [(released, Decision::Eligible)]);
    let trial = trial.ok_or("Version::confirm refused the shortened proposal")?;
    let records = trial.records()?;
    let (_, short) = trial.replay()?;
    let expected: Vec<usize> = case.order.iter().copied().filter(|&s| s != 8).collect();
    assert_eq!(short.order, expected);
    assert!(short.document.row(released).is_none());
    assert_ne!(
        short.document, b.work.live.document,
        "confirm reads the proposal"
    );
    assert!(
        short
            .document
            .pages()
            .eq(short.order.iter().map(|&s| slots[s])),
        "every surviving native page keeps its identity and order"
    );
    short.confirm(b, None)?;
    let mut swapped = short.clone();
    swapped.order.swap(case.at, case.at + 1);
    assert_eq!(swapped.document, short.document);
    assert_eq!(
        swapped.confirm(b, None).unwrap_err(),
        "The proposed reading order changed"
    );
    let (layout, output) = b.settled_output(&short.document, CL23N_PASSES)?;
    assert!(output.resolve(&Target::Page(released)).is_err());
    let candidate = cl23n_labels(&output, &slots, &short.order)?;
    assert_eq!(candidate, cl23n_continuous(short.order.len()));
    for (i, &slot) in short.order.iter().enumerate() {
        let prior = &case.shown[cl23n_rank(&case.order, slot)?];
        let expected = if i < case.at { i + 1 } else { i + 2 };
        assert_eq!(prior, &expected.to_string(), "slot {slot} before release");
        assert_eq!(
            candidate[i],
            (i + 1).to_string(),
            "slot {slot} after release"
        );
    }
    let after = (cl23n_rank(&short.order, 4)? + 1) as u64;
    assert_eq!(
        after + 1,
        case.before,
        "the heading shifts by the released page"
    );
    label(&layout, owner(b, 32), slots[4], after);
    let note = format!("See page {after}");
    assert_eq!(
        ends(&layout, owner(b, case.field)),
        [(slots[6], note.len() + 1)]
    );
    assert_eq!(b.work.live.document, measured);
    assert_eq!(b.work.paging.order, case.order);
    case.candidate = candidate;
    case.after = after;

    // Adopt the proposal as a reopened issue. Never write the
    // hypothetical page order to disk.
    let mut cover = b.work.doc.pages[0].clone();
    let mut sequence = b.work.sequence();
    sequence.pages.clone_from(&short.order);
    cover.sequence = Some(sequence);
    parts.insert("page/0".into(), ok(serde_json::to_vec(&cover))?);
    parts.extend(
        records
            .into_iter()
            .filter(|(key, _)| !key.starts_with("trial-")),
    );
    let bytes = ok(magazine::base(&short.document, &parts))?;
    let (adopted, editor) = Book::open_body(cap, &bytes, None, false)?;
    assert_eq!(adopted.work.live.document, short.document);
    assert_eq!(adopted.work.paging.order, short.order);
    assert_eq!(adopted.work.live.slots, slots);
    Ok((adopted, editor))
}

// The adopted issue's live table is the confirmed candidate, label by label.
fn cl23n_adopted(b: &Book, adopted: &Book, case: &Cl23nRelease) -> R<()> {
    let slots = &adopted.work.live.slots;
    let confirmed = cl23n_labels(adopted.live_table()?, slots, &adopted.work.paging.order)?;
    assert_eq!(
        confirmed, case.candidate,
        "the candidate is the table the issue shows"
    );
    for (i, (&slot, folio)) in adopted.work.paging.order.iter().zip(&confirmed).enumerate() {
        assert_eq!(folio, &(i + 1).to_string(), "slot {slot} after adoption");
    }
    let (settled, _) = adopted.settled_output(&adopted.work.live.document, CL23N_PASSES)?;
    label(&settled, owner(b, 32), slots[4], case.after);
    let key = b.work.doc.stories[case.field].id.clone();
    let index = adopted
        .work
        .destination(&key)
        .ok_or("Missing reference field")?;
    let role = Role::Reference(b.work.doc.stories[32].id.clone(), false);
    let note = format!("See page {}", case.after);
    assert_eq!(
        adopted.resolve(&adopted.work.doc.stories[index], &role)?,
        std::slice::from_ref(&note)
    );
    Ok(())
}

#[test]
fn cl23n_a_shortened_legacy_proposal_confirms_the_shifted_folios_the_adopted_issue_shows() -> R<()>
{
    let cap = capture()?;
    let (mut b, mut e, field) = cl23n_grown(&cap, false)?;
    shorten(&mut b, &mut e)?;
    let mut case = cl23n_shown(&b, field, 1)?;
    let (adopted, _editor) = cl23n_release(&mut b, &e, &mut case, "cl23n-release.v11")?;
    cl23n_adopted(&b, &adopted, &case)
}

#[test]
fn cl23n_a_native_move_confirms_the_shortened_proposal_but_a_manual_move_refuses_growth() -> R<()> {
    let cap = capture()?;
    cl23n_manual_move_refuses_growth(&cap)?;
    let (mut b, mut e, field) = cl23n_grown(&cap, true)?;
    shorten(&mut b, &mut e)?;
    let mut case = cl23n_shown(&b, field, 3)?;
    assert_eq!(case.order, [0, 1, 2, 3, 8, 5, 6, 4, 7]);
    let (adopted, _editor) = cl23n_release(&mut b, &e, &mut case, "cl23n-moved.v11")?;
    assert_eq!(adopted.work.paging.order, [0, 1, 2, 3, 5, 6, 4, 7]);
    assert_eq!((case.before, case.after), (8, 7));
    cl23n_adopted(&b, &adopted, &case)
}
