//! Blank geometry, copied references and refusal on an empty linked frame.
use super::*;
use pages::Action::{Add, Duplicate};
use serde_json::json;

fn ids(b: &Book) -> Vec<String> {
    let art = b
        .work
        .doc
        .pages
        .iter()
        .flat_map(|p| std::iter::once(&p.id).chain(p.objects.iter().map(|o| &o.id)));
    let text = b
        .work
        .doc
        .stories
        .iter()
        .flat_map(|t| std::iter::once(&t.id).chain(t.frames.iter().map(|f| &f.id)));
    art.chain(text).cloned().collect()
}

fn fresh_body(cap: &Capture) -> R<Text> {
    let (book, _editor) = Book::fresh(cap)?;
    let (page, body) = (&book.work.doc.pages[0], &book.work.doc.stories[0]);
    assert_eq!((page.paper, page.objects.len()), (0xffffff, 0));
    assert!(page.fields.is_empty() && page.angles.is_empty() && page.levels.is_empty());
    assert_eq!((body.frames.len(), body.frames[0].page), (1, 0));
    assert!(body.frames[0].anchor.is_none());
    assert!(body.paragraphs.iter().all(|p| p.text.is_empty()));
    Ok(body.clone())
}

#[test]
fn cl02_blank_add_matches_fresh_body_geometry_with_new_identities() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_ref().unwrap();
    let (old, stories, slots) = (ids(b), b.work.doc.stories.len(), b.work.live.slots.clone());
    a.page_action(Add)?;
    let fresh = fresh_body(&cap)?;
    let b = a.book.as_ref().unwrap();
    let page = &b.work.doc.pages[8];
    let [body, folio] = &b.work.doc.stories[stories..] else {
        return Err("A blank page needs one body and one folio".into());
    };
    assert_eq!((body.frames.len(), folio.frames.len()), (1, 1));
    assert_eq!((body.frames[0].page, folio.frames[0].page), (8, 8));
    assert_eq!(body.frames[0].rect, [44, 52, 552, 700]);
    assert_eq!(body.frames[0].rect, fresh.frames[0].rect);
    assert_eq!(folio.frames[0].rect, [515, 784, 80, 40]);
    assert!(body.frames[0].anchor.is_none() && folio.frames[0].anchor.is_none());
    assert_eq!(
        ok(serde_json::to_value(&body.paragraphs))?,
        ok(serde_json::to_value(&fresh.paragraphs))?
    );
    assert!(page.sequence.is_none() && page.auto.is_none() && page.shared.is_empty());
    assert_eq!(
        (
            body.paragraphs[0].text.as_str(),
            folio.paragraphs[0].text.as_str()
        ),
        ("", "00")
    );
    assert_eq!(
        (page.name.as_str(), page.paper, page.objects.len()),
        ("New page", 0xfff8e9, 0)
    );
    assert!(page.angles.is_empty() && page.levels.is_empty() && page.fields.len() == 1);
    assert!(matches!(
        page.fields.get(&folio.id),
        Some(fields::Role::Number(false))
    ));
    let new = [
        &page.id,
        &body.id,
        &body.frames[0].id,
        &folio.id,
        &folio.frames[0].id,
    ];
    assert!(new.iter().all(|&k| !old.contains(k)));
    assert!(new.iter().enumerate().all(|(i, k)| !new[..i].contains(k)));
    assert!(b.work.live.slots[..8] == slots[..] && !slots.contains(&b.work.live.slots[8]));
    assert_eq!(
        (b.work.live.slots.len(), b.work.doc.stories.len()),
        (9, stories + 2)
    );
    assert_eq!(
        (b.editors.len(), b.work.live.story_count()),
        (stories + 2, stories + 2)
    );
    assert_eq!(b.work.paging.order[b.work.rank(2) + 1], 8);
    assert!(b.work.art.observed == b.work.doc.pages);
    Ok(())
}

/// Pairs every identity on page 2 with its copy on page 8, where the first `n` stories are the originals.
fn pairing<'a>(b: &'a Book, n: usize, old: &[String]) -> BTreeMap<&'a str, &'a str> {
    let (source, copy) = (&b.work.doc.pages[2], &b.work.doc.pages[8]);
    let (stories, added) = b.work.doc.stories.split_at(n);
    let originals: Vec<_> = stories
        .iter()
        .filter_map(|t| Some((t, t.frames.iter().find(|f| f.page == 2)?)))
        .collect();
    assert_eq!(originals.len(), added.len());
    let pairs = source.objects.iter().zip(&copy.objects);
    let mut map: BTreeMap<&str, &str> =
        pairs.map(|(s, c)| (s.id.as_str(), c.id.as_str())).collect();
    for (&(t, f), c) in originals.iter().zip(added) {
        assert!(c.frames.len() == 1 && c.frames[0].page == 8 && c.frames[0].rect == f.rect);
        assert_eq!(
            c.frames[0].anchor.as_deref(),
            f.anchor.as_deref().map(|k| map[k])
        );
        map.insert(&t.id, &c.id);
        map.insert(&f.id, &c.frames[0].id);
    }
    let known = |k: &str| old.iter().any(|o| o == k);
    assert!(map.iter().all(|(k, v)| known(k) && !known(v)));
    assert_eq!(
        map.values()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        map.len()
    );
    map
}

/// The copy of original story `i`, which must have a frame on page 2.
fn copied<'a>(b: &'a Book, n: usize, i: usize) -> R<&'a Text> {
    let on = |t: &Text| t.frames.iter().any(|f| f.page == 2);
    if !on(&b.work.doc.stories[i]) {
        return Err("Story is not on the copied page".into());
    }
    let before = b.work.doc.stories[..i].iter().filter(|t| on(t)).count();
    Ok(&b.work.doc.stories[n + before])
}

fn angles_follow_copies(b: &Book, map: &BTreeMap<&str, &str>, art: &str, note: &str) {
    let (source, copy) = (&b.work.doc.pages[2], &b.work.doc.pages[8]);
    let turn = |(k, v): (&String, &i32)| {
        let (kind, id) = k.split_once('/').unwrap();
        (format!("{kind}/{}", map[id]), *v)
    };
    let turned: BTreeMap<String, i32> = source.angles.iter().map(turn).collect();
    assert!(turned.len() == 2 && copy.angles == turned);
    assert_eq!(transform::angle(copy, map[art], false), 55);
    assert_eq!(transform::angle(copy, map[note], true), 55);
}

fn linked_part_keeps_heading(b: &Book, n: usize, linked: usize) -> R<()> {
    let (source, copy) = (&b.work.doc.pages[2], &b.work.doc.pages[8]);
    let (whole, part) = (&b.work.doc.stories[linked], copied(b, n, linked)?);
    assert!(whole.frames.len() == 2 && whole.frames[0].page == 2);
    let last = part.paragraphs.len() - 1;
    assert!(
        part.paragraphs[..last]
            .iter()
            .zip(&whole.paragraphs)
            .all(|(p, q)| p.text == q.text)
    );
    assert!(
        whole.paragraphs[last]
            .text
            .starts_with(&part.paragraphs[last].text)
    );
    let size = |t: &Text| t.paragraphs.iter().map(|p| p.text.len()).sum::<usize>();
    assert!(0 < size(part) && size(part) < size(whole));
    let serial = whole.paragraphs[0].serial;
    assert_eq!(source.levels[&whole.id][&serial], 2);
    assert_eq!(
        copy.levels.get(&part.id).and_then(|m| m.get(&serial)),
        Some(&2)
    );
    assert!(!copy.levels.contains_key(&whole.id));
    let added = &b.work.doc.stories[n..];
    assert!(copy.fields.keys().all(|k| added.iter().any(|t| &t.id == k)));
    Ok(())
}

fn link_follows_copy(b: &Book, n: usize, links: usize) -> R<()> {
    let stories = &b.work.doc.stories[..n];
    let rows = ok(serde_json::to_value(&b.work.inline))?;
    let mut before = rows.as_array().ok_or("Links are not a list")?[..links]
        .iter()
        .rev();
    let mut expected = before
        .find(|l| l["source"] == json!(stories[26].id))
        .cloned()
        .ok_or("Missing original link")?;
    assert_eq!(expected["target"], json!(stories[36].id));
    expected["source"] = json!(copied(b, n, 26)?.id);
    assert_eq!((b.work.inline.len(), &rows[links]), (links + 1, &expected));
    Ok(())
}

#[test]
fn cl02_duplicate_remaps_object_angle_anchor_heading_and_link() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let linked = a.book.as_ref().unwrap().active;
    a.editor.place_test_caret(0, 0)?;
    a.mark_paragraph(2)?;
    a.jump_heading(26)?;
    a.editor.place_test_caret(0, 0)?;
    a.insert_link(threads::Dest(36, None))?;
    let b = a.book.as_mut().unwrap();
    assert_eq!((b.page, b.visible_page()), (2, 2));
    let art = b.work.doc.pages[2].objects[1].id.clone();
    let note = b
        .work
        .doc
        .stories
        .iter()
        .flat_map(|t| &t.frames)
        .find(|r| r.page == 2 && r.anchor.is_some())
        .ok_or("Missing caption")?
        .id
        .clone();
    b.work.doc.pages[2]
        .angles
        .insert(transform::key(&art, false), 55);
    b.work.doc.pages[2]
        .angles
        .insert(transform::key(&note, true), 55);
    b.publish(&a.editor)?;
    let (source, stories, links, old) = (
        b.work.doc.pages[2].clone(),
        b.work.doc.stories.clone(),
        b.work.inline.len(),
        ids(b),
    );
    a.page_action(Duplicate)?;
    let b = a.book.as_ref().unwrap();
    let (copy, n) = (&b.work.doc.pages[8], stories.len());
    // The helpers read the source page and the original stories from the book, so both must be unchanged.
    assert!(b.work.doc.pages[2] == source && b.work.doc.stories[..n] == stories);
    assert!(!old.contains(&copy.id) && source.objects.len() == copy.objects.len());
    let map = pairing(b, n, &old);
    angles_follow_copies(b, &map, &art, &note);
    linked_part_keeps_heading(b, n, linked)?;
    link_follows_copy(b, n, links)?;
    library::validate(&b.work.doc)
}

#[test]
fn cl02_refused_duplicate_keeps_identities_stories_and_slots() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let linked = a.book.as_ref().unwrap().active;
    shortcut(&mut a, "a")?;
    type_in(&mut a, "Short")?;
    let frames = &a.book.as_ref().unwrap().work.doc.stories[linked].frames;
    assert_eq!(frames.len(), 2);
    let empty = frames[1].page;
    a.visit(empty)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.visible_page(), empty);
    let (pages, stories, live, order) = (
        b.work.doc.pages.clone(),
        b.work.doc.stories.clone(),
        b.work.live.clone(),
        b.work.paging.order.clone(),
    );
    let counts = (
        b.editors.len(),
        b.work.inline.len(),
        b.viewing.previews.borrow().len(),
    );
    let state = (
        b.changes.dirty,
        b.changes.history_dirty,
        b.work.art.available(false),
        b.work.art.available(true),
    );
    let error = a.page_action(Duplicate).unwrap_err();
    assert_eq!(error, "Cannot copy an empty linked frame");
    let b = a.book.as_ref().unwrap();
    assert!(
        b.work.doc.pages == pages && b.work.art.observed == pages && b.work.doc.stories == stories
    );
    assert!(b.work.live == live && b.work.live.story_count() == stories.len());
    assert_eq!(b.work.live.slots.len(), pages.len());
    assert_eq!(
        (b.work.paging.order.as_slice(), b.visible_page()),
        (order.as_slice(), empty)
    );
    assert_eq!(
        (
            b.editors.len(),
            b.work.inline.len(),
            b.viewing.previews.borrow().len()
        ),
        counts
    );
    assert_eq!(
        (
            b.changes.dirty,
            b.changes.history_dirty,
            b.work.art.available(false),
            b.work.art.available(true)
        ),
        state
    );
    // The next command receives the slot the refused copy would have taken.
    a.page_action(Add)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        (b.work.doc.pages.len(), b.visible_page()),
        (pages.len() + 1, pages.len())
    );
    assert!(
        b.work.live.slots[..pages.len()] == live.slots[..]
            && b.work.doc.stories[..stories.len()] == stories
    );
    assert_eq!(b.work.doc.stories.len(), stories.len() + 2);
    Ok(())
}
