//! CL17 controls: stable link targets, printed folios and missing-link replies.
use super::*;
use fields::{Action, Role};
use threads::Dest;
use verity_document::Identity;
use verity_studio::pagination::protection::Target;

fn twin(a: &mut App, page: usize) -> R<Dest> {
    a.visit(page)?;
    a.execute(workspace::Do::AddText)?;
    type_in(a, "Twin")?;
    let d = Dest(a.book.as_ref().unwrap().active, None);
    a.assign(Action::Heading(2))?;
    Ok(d)
}

fn note(a: &mut App, page: usize, dests: &[Dest]) -> R<usize> {
    a.visit(page)?;
    a.execute(workspace::Do::AddText)?;
    for (n, d) in dests.iter().enumerate() {
        type_in(a, if n == 0 { "Read " } else { " then " })?;
        a.insert_link(*d)?;
    }
    Ok(a.book.as_ref().unwrap().active)
}

fn printed(a: &App, d: Dest) -> R<(Identity, String)> {
    let route = a.book.as_ref().unwrap().route(d)?;
    Ok((route.page, route.side.label.clone()))
}

fn shown(a: &App, i: usize) -> R<String> {
    let b = a.book.as_ref().unwrap();
    let mut t = b.work.doc.stories[i].clone();
    b.field(i)?.ok_or("Missing display")?.snapshot(&mut t)?;
    Ok(navigation::headline(&t))
}

fn marked<'a>(cap: &'a Capture) -> R<(App<'a>, Dest, String, u64)> {
    let mut a = issue(cap)?;
    a.editor.place_test_caret(2, 0)?;
    a.mark_paragraph(2)?;
    let t = &a.book.as_ref().unwrap().work.doc.stories[26];
    let found = (t.id.clone(), t.paragraphs[2].serial);
    Ok((a, Dest(26, Some(2)), found.0, found.1))
}

#[test]
fn cl17_identical_titles_keep_their_own_targets_when_pages_reorder() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let (first, second) = (twin(&mut a, 3)?, twin(&mut a, 7)?);
    let i = note(&mut a, 2, &[first, second])?;
    a.jump_heading(first.0)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.name_of(first), "Twin");
    assert_eq!(b.work.name_of(first), b.work.name_of(second));
    let ids = [first, second].map(|d| b.work.doc.stories[d.0].id.clone());
    let (one, two) = (printed(&a, first)?, printed(&a, second)?);
    assert_eq!((one.1.as_str(), two.1.as_str()), ("4", "8"));
    assert_eq!(shown(&a, i)?, "Read See page 4 then See page 8");
    a.page_action(pages::Action::Move(7, 3, false))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 2, 7, 3, 4, 5, 6]);
    assert_eq!(printed(&a, first)?, (one.0, "5".to_owned()));
    assert_eq!(printed(&a, second)?, (two.0, "4".to_owned()));
    assert_eq!(
        (b.destination_slot(first)?, b.destination_slot(second)?),
        (3, 7)
    );
    let rows = b.work.entries(3);
    let at = |d: Dest| rows.iter().position(|row| row.0 == d);
    assert!(at(second).is_some() && at(second) < at(first));
    assert_eq!(shown(&a, i)?, "Read See page 5 then See page 4");
    let file = transform_dir()?.join("cl17.v11");
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    drop(a);
    let (b, _e) = Book::load(&cap, Some(file))?;
    for (id, label) in ids.iter().zip(["5", "4"]) {
        let d = b.work.find_dest(id, None).ok_or("Missing twin")?;
        assert_eq!(b.route(d)?.side.label, label);
    }
    Ok(())
}

#[test]
fn cl17_one_target_keeps_its_page_while_the_printed_number_changes() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let d = twin(&mut a, 7)?;
    let i = note(&mut a, 2, &[d])?;
    a.jump_heading(11)?;
    a.assign(Action::Reference(d.0, false))?;
    let target = a.book.as_ref().unwrap().work.doc.stories[d.0].id.clone();
    let role = Role::Reference(target, false);
    let check = |a: &App, page: Identity, label: &str| -> R<()> {
        let b = a.book.as_ref().unwrap();
        assert_eq!(printed(a, d)?, (page, label.to_owned()));
        assert_eq!(b.destination_slot(d)?, 7);
        assert_eq!(
            b.resolve(&b.work.doc.stories[11], &role)?,
            [format!("See page {label}")]
        );
        assert_eq!(b.inline_labels(&b.work.doc.stories[i])?, [label]);
        assert_eq!(shown(a, i)?, format!("Read See page {label}"));
        Ok(())
    };
    let (page, old) = printed(&a, d)?;
    assert_eq!(old, "8");
    check(&a, page, "8")?;
    a.jump_heading(10)?;
    a.assign(Action::Contents(3))?;
    let b = a.book.as_ref().unwrap();
    let new = (b.work.rank(7) + 1).to_string();
    assert!(b.work.total() > 8 && new != old);
    check(&a, page, &new)?;
    b.export_pages(&a.editor, &transform_dir()?)?;
    a.assign(Action::Plain)?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 8);
    check(&a, page, "8")
}

#[test]
fn cl17_a_missing_serial_shows_a_placeholder_and_refuses_the_jump() -> R<()> {
    let cap = capture()?;
    let (mut a, d, key, serial) = marked(&cap)?;
    a.jump_heading(11)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(d)?;
    let b = a.book.as_mut().unwrap();
    let host = b.work.doc.stories[26].frames[0].page;
    assert!(b.work.find_dest(&key, Some(serial)) == Some(d) && b.work.inline_targets_resolve());
    assert_eq!(b.inline_labels(&b.work.doc.stories[11])?, ["3"]);
    let levels = b.work.doc.pages[host]
        .levels
        .get_mut(&key)
        .ok_or("Missing levels")?;
    let level = levels.remove(&serial).ok_or("Missing level")?;
    b.refresh_positions(&a.editor)?;
    assert!(b.work.find_dest(&key, Some(serial)).is_none() && !b.work.inline_targets_resolve());
    assert_eq!(b.inline_labels(&b.work.doc.stories[11])?, ["?"]);
    assert_eq!(
        b.inline_field(&b.work.doc.stories[11]).err().as_deref(),
        Some("Missing inline heading")
    );
    assert!(b.inline_at(&b.work.doc.stories[11], (0, 2)).is_none());
    let why = b.route(d).err();
    assert!(why.is_some());
    let place = (b.page, b.active);
    assert_eq!(a.jump_dest(d).err(), why);
    assert_eq!(
        a.jump_dest(Dest(usize::MAX, None)).err().as_deref(),
        Some("Missing destination story")
    );
    let b = a.book.as_mut().unwrap();
    assert_eq!((b.page, b.active), place);
    assert_eq!(
        b.route(Dest(26, Some(usize::MAX))).err().as_deref(),
        Some("Missing destination paragraph")
    );
    b.work.doc.pages[host]
        .levels
        .get_mut(&key)
        .ok_or("Missing levels")?
        .insert(serial, level);
    b.refresh_positions(&a.editor)?;
    assert!(b.work.find_dest(&key, Some(serial)) == Some(d) && b.work.inline_targets_resolve());
    assert_eq!(b.inline_labels(&b.work.doc.stories[11])?, ["3"]);
    Ok(())
}

#[test]
fn cl17_a_stale_field_names_its_page_and_blocks_settled_output() -> R<()> {
    let cap = capture()?;
    let (mut a, d, key, serial) = marked(&cap)?;
    let b = a.book.as_mut().unwrap();
    let (id, host) = {
        let t = &b.work.doc.stories[11];
        (t.id.clone(), t.frames[0].page)
    };
    let settled = |b: &Book| b.settled_output(&b.work.live.document, 8).err();
    assert!(
        b.work
            .bound_dest(&Role::Paragraph(key.clone(), serial, false))
            == Some(d)
    );
    assert_eq!(settled(&*b), None);
    for role in [
        Role::Paragraph(key.clone(), u64::MAX, false),
        Role::Paragraph("gone".into(), serial, false),
        Role::Reference("gone".into(), false),
    ] {
        assert!(b.work.bound_dest(&role).is_none());
        let old = b.work.doc.pages[host]
            .fields
            .insert(id.clone(), role.clone());
        let why = b.resolve(&b.work.doc.stories[11], &role).unwrap_err();
        assert!(
            why.starts_with("Missing heading for field on page "),
            "{why}"
        );
        assert_eq!(
            settled(&*b).as_deref(),
            Some("Missing reference destination")
        );
        match old {
            Some(former) => b.work.doc.pages[host].fields.insert(id.clone(), former),
            None => b.work.doc.pages[host].fields.remove(&id),
        };
    }
    assert_eq!(settled(&*b), None);
    assert!(b.work.bound_dest(&Role::Paragraph(key, serial, false)) == Some(d));
    Ok(())
}

#[test]
fn cl17_legacy_numbers_yield_to_an_explicit_policy_after_refresh() -> R<()> {
    use verity_document::{Change, Numbering, Outcome, Own};
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let cover = b.work.live.slots[0];
    let legacy = b.work.live.document.clone();
    let docket = legacy.page_place(cover).map_err(|e| e.sentence())?.docket;
    let Some(Own::Docket(facts)) = legacy.row(docket).map(|r| &r.own) else {
        return Err("Missing docket".into());
    };
    let mut policy = facts.pagination;
    policy.numbering = Numbering::Start(41);
    let change = Change::SetPagination(docket, policy);
    let Outcome::Done(explicit, ..) = legacy.apply(change).map_err(|e| e.sentence())? else {
        return Err("Missing explicit policy".into());
    };
    assert_eq!(b.page_side(0)?.label, "1");
    assert_eq!(
        b.resolve(&b.work.doc.stories[23], &Role::Number(true))?,
        ["Page 3 of 8"]
    );
    b.work.live.document = explicit;
    assert_eq!(b.page_side(0)?.label, "1", "the confirmed table is reused");
    b.refresh_positions(&a.editor)?;
    assert_eq!(b.page_side(0)?.label, "41");
    assert_eq!(b.page_route(0)?.page, cover);
    let (_, output) = b.settled_output(&b.work.live.document, 8)?;
    let side = output.resolve(&Target::Page(cover)).unwrap().side;
    assert_eq!(side.label, "41");
    b.work.live.document = legacy;
    b.refresh_positions(&a.editor)?;
    assert_eq!(b.page_side(0)?.label, "1");
    assert_eq!(
        b.resolve(&b.work.doc.stories[23], &Role::Number(true))?,
        ["Page 3 of 8"]
    );
    Ok(())
}
