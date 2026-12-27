//! A restart can repeat both the heading text and its printed page number.
//! The image may be reusable even when clicking it should lead somewhere else.
use super::*;

const TITLE: &str = "Harbor";
const ARTICLE: usize = 23;

struct Fields {
    first: usize,
    second: usize,
    headers: [usize; 2],
    references: [usize; 2],
}

fn add(a: &mut App, page: usize, title: Option<&str>, action: Action) -> R<usize> {
    a.visit(page)?;
    a.execute(workspace::Do::AddText)?;
    let i = a.book.as_ref().unwrap().active;
    if let Some(title) = title {
        type_in(a, title)?;
    }
    a.assign(action)?;
    Ok(i)
}

fn example(cap: &Capture) -> R<(App<'_>, Fields)> {
    let mut a = issue(cap)?;
    update_policy(a.book.as_mut().unwrap(), |p| {
        p.numbering = Numbering::Start(42);
        p.opening_page = Opening::Left;
        p.folio_visibility = Visibility::Show;
        p.overflow = verity_document::Overflow::Automatic;
    })?;
    a.jump_heading(ARTICLE)?;
    a.assign(Action::Heading(2))?;
    let first = add(&mut a, 0, Some(TITLE), Action::Heading(1))?;
    update_policy(a.book.as_mut().unwrap(), |p| {
        p.numbering = Numbering::Start(42);
        p.folio_visibility = Visibility::Show;
    })?;
    let second = thread(&mut a, [2, 5], (300, 60), TITLE)?;
    let marked = Dest(second, Some(0));
    a.mark_paragraph(2)?;
    let headers = [
        add(&mut a, 1, None, Action::Running)?,
        add(&mut a, 3, None, Action::Running)?,
    ];
    let references = [
        add(&mut a, 6, None, Action::Reference(first, false))?,
        add(&mut a, 7, None, Action::Paragraph(marked, false))?,
    ];
    a.jump_dest(marked)?;
    Ok((
        a,
        Fields {
            first,
            second,
            headers,
            references,
        },
    ))
}

fn check_field(b: &Book, field: usize, target: Dest, line: &str) -> R<()> {
    let t = &b.work.doc.stories[field];
    assert_eq!(t.paragraphs[0].text, "Type here");
    assert_eq!(displayed(b, field)?, line);
    assert!(b.field_dest(t) == Some(target));
    Ok(())
}

// A cached image must never be used to pick a destination. Exercise
// the actual proof hit on the frame added to each of these sheets.
fn follow(a: &mut App, page: usize, expected: usize) -> R<()> {
    let (w, h) = a.view.size;
    let extra = bar::MAGAZINE_HEIGHT - bar::STRIP;
    let (x, y) = View::portrait((w, h + extra)).screen(100, 320);
    let pointer = a.pointer.replace((x, y - i64::from(extra)));
    let proof = a.bar.proof.replace(page);
    a.proof_link()?;
    assert_eq!(
        a.bar.proof,
        Some(expected),
        "Proof link on sheet {}",
        page + 1
    );
    a.bar.proof = proof;
    a.pointer = pointer;
    Ok(())
}

impl Fields {
    fn target(&self, i: usize) -> Dest {
        Dest(i, (i == self.second).then_some(0))
    }

    fn links(&self, a: &mut App, latest: usize) -> R<()> {
        follow(a, 1, 0)?;
        follow(a, 3, if latest == self.first { 0 } else { 2 })?;
        follow(a, 6, 0)?;
        follow(a, 7, 2)
    }

    fn check(&self, b: &Book, latest: usize, title: &str) -> R<()> {
        assert_eq!(b.work.total(), 8);
        assert_eq!(b.live_table()?.side_count(), 9);
        // A blank precedes the left opening. The two visible 42s are on
        // physical sides one and four. The next two headers are both on 43.
        for (i, slot, physical) in [(self.first, 0, 1), (self.second, 2, 4)] {
            let route = b.route(self.target(i))?;
            assert_eq!(
                (route.page, route.physical),
                (b.work.live.slots[slot], physical)
            );
            assert!(route.side.visible);
            assert_eq!(route.side.label, "42");
            assert_eq!(b.page_side(slot + 1)?.label, "43");
            assert_eq!(b.link_label(self.target(i)), "42");
        }
        check_field(b, self.headers[0], self.target(self.first), TITLE)?;
        check_field(b, self.headers[1], self.target(latest), title)?;
        check_field(
            b,
            self.references[0],
            self.target(self.first),
            "See page 42",
        )?;
        check_field(
            b,
            self.references[1],
            self.target(self.second),
            "See page 42",
        )
    }

    fn checkpoint(&self, a: &mut App, file: &Path, (latest, title): (usize, &str)) -> R<Saved> {
        // The second heading belongs to the active linked story. Its selection
        // must survive the save, including the range restored by Undo.
        assert_eq!(a.book.as_ref().unwrap().active, self.second);
        let b = a.book.as_ref().unwrap();
        self.check(b, latest, title)?;
        let panel = draw(b, &a.editor)?;
        let pages = b.viewing.previews.borrow().clone();
        assert_eq!(pages.len(), 8);
        assert!(pages.iter().all(Option::is_some));
        self.links(a, latest)?;
        let records = reopen(a, file)?;
        assert!(records.1.contains_key("linked-selection"));
        let b = a.book.as_ref().unwrap();
        assert!(b.viewing.previews.borrow().iter().all(Option::is_none));
        assert_eq!(b.viewing.previews.borrow().len(), pages.len());
        self.check(b, latest, title)?;
        assert!(panel == draw(b, &a.editor)?, "Pages panel changed on open");
        for (slot, (warm, cold)) in pages
            .iter()
            .zip(b.viewing.previews.borrow().iter())
            .enumerate()
        {
            assert!(warm == cold, "Preview {} changed on open", slot + 1);
        }
        self.links(a, latest)?;
        Ok(records)
    }
}

// Check retention before drawing, while a discarded thumbnail is still absent.
// Then check that drawing used the same buffer and the same pixels.
fn edit(a: &mut App, changes_title: bool, change: impl FnOnce(&mut App) -> R<()>) -> R<()> {
    let b = a.book.as_ref().unwrap();
    draw(b, &a.editor)?;
    let slots = [0, 1, 3, 4, 6, 7];
    let before = slots.map(|slot| {
        let previews = b.viewing.previews.borrow();
        let pixels = &previews[slot].as_ref().unwrap().1;
        (pixels.as_ptr(), pixels.clone())
    });
    change(a)?;
    let b = a.book.as_ref().unwrap();
    for slot in slots {
        assert_eq!(
            b.viewing.previews.borrow()[slot].is_none(),
            changes_title && slot == 3,
            "Incorrect invalidation on sheet {}",
            slot + 1
        );
    }
    draw(b, &a.editor)?;
    let previews = b.viewing.previews.borrow();
    for (slot, (address, pixels)) in slots.into_iter().zip(before) {
        let now = &previews[slot].as_ref().unwrap().1;
        if changes_title && slot == 3 {
            assert!(pixels != *now, "The changed header kept its old image");
        } else {
            assert_eq!(address, now.as_ptr(), "Sheet {} was redrawn", slot + 1);
            assert!(pixels == *now);
        }
    }
    Ok(())
}

#[test]
fn identical_titles_can_reuse_a_preview_without_reusing_its_destination() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("restart-headings.v11");
    let (mut a, f) = example(&cap)?;
    let start = f.checkpoint(&mut a, &path, (f.first, TITLE))?;
    edit(&mut a, false, |a| a.mark_paragraph(1))?;
    let moved = f.checkpoint(&mut a, &path, (f.second, TITLE))?;
    edit(&mut a, false, |a| history(a, false))?;
    let undo = f.checkpoint(&mut a, &path, (f.first, TITLE))?;
    assert_eq!(start.0, undo.0);
    edit(&mut a, false, |a| history(a, true))?;
    assert!(f.checkpoint(&mut a, &path, (f.second, TITLE))? == moved);
    edit(&mut a, false, |a| history(a, false))?;
    assert!(f.checkpoint(&mut a, &path, (f.first, TITLE))? == undo);
    a.jump_heading(ARTICLE)?;
    let other = a.book.as_ref().unwrap().work.name_of(Dest(ARTICLE, None));
    assert_ne!(other, TITLE);
    edit(&mut a, true, |a| {
        a.assign(Action::Heading(1))?;
        a.jump_dest(f.target(f.second))
    })?;
    let branch = f.checkpoint(&mut a, &path, (ARTICLE, &other))?;
    assert!(!branch.1.keys().any(|k| k.starts_with("art/1/")));
    edit(&mut a, false, |a| history(a, true))?;
    assert!(f.checkpoint(&mut a, &path, (ARTICLE, &other))? == branch);
    edit(&mut a, true, |a| history(a, false))?;
    let next = f.checkpoint(&mut a, &path, (f.first, TITLE))?;
    assert_eq!(next.0, undo.0);
    assert!(next.1["art/1/0"] != undo.1["art/1/0"]);
    edit(&mut a, true, |a| history(a, true))?;
    assert!(f.checkpoint(&mut a, &path, (ARTICLE, &other))? == branch);
    Ok(())
}

fn rename(a: &mut App, text: &str) -> R<()> {
    a.editor.select_all()?;
    a.editor.paste(text)?;
    a.sync_page(0)
}

#[test]
fn changing_the_second_heading_refreshes_only_dependent_displays_on_each_branch() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("restart-titles.v11");
    let (mut a, f) = example(&cap)?;
    a.mark_paragraph(1)?;
    f.checkpoint(&mut a, &path, (f.second, TITLE))?;
    let id = settlement::owner(a.book.as_ref().unwrap(), f.second).value();
    let redo = format!("step/{id}/1/");
    let key = format!("{redo}0");
    edit(&mut a, true, |a| rename(a, "Beacon"))?;
    let original = f.checkpoint(&mut a, &path, (f.second, "Beacon"))?;
    edit(&mut a, true, |a| story_step(a, false))?;
    let undo = f.checkpoint(&mut a, &path, (f.second, TITLE))?;
    assert!(undo.1.contains_key(&key));
    assert_eq!(a.editor.locations(), [(0, 0, 1), (0, TITLE.len(), 1)]);
    edit(&mut a, true, |a| story_step(a, true))?;
    assert!(f.checkpoint(&mut a, &path, (f.second, "Beacon"))? == original);
    edit(&mut a, true, |a| story_step(a, false))?;
    assert!(f.checkpoint(&mut a, &path, (f.second, TITLE))? == undo);
    let prior = ok(fs::read(&path))?;
    edit(&mut a, true, |a| rename(a, "Café"))?;
    let branch = f.checkpoint(&mut a, &path, (f.second, "Café"))?;
    assert!(branch.1.keys().all(|k| !k.starts_with(&redo)));
    assert_eq!(ok(fs::read(path.with_extension("v11.bak")))?, prior);
    restored_backup(&cap, &path, &original)?;
    edit(&mut a, false, |a| story_step(a, true))?;
    assert!(f.checkpoint(&mut a, &path, (f.second, "Café"))? == branch);
    edit(&mut a, true, |a| story_step(a, false))?;
    let next = f.checkpoint(&mut a, &path, (f.second, TITLE))?;
    assert!(next.1[&key] != undo.1[&key]);
    edit(&mut a, true, |a| story_step(a, true))?;
    assert!(f.checkpoint(&mut a, &path, (f.second, "Café"))? == branch);
    Ok(())
}

// Keep the same thumbnails through both edits and both Undos. The new
// branch has the same two printed numbers and different words to show.
#[test]
fn a_warm_preview_tracks_the_new_branch_before_the_first_reopen() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("restart-warm.v11");
    let (mut a, f) = example(&cap)?;
    let id = settlement::owner(a.book.as_ref().unwrap(), f.second).value();
    let future = format!("step/{id}/1/");
    // The marked paragraph is still level two. Renaming it must leave
    // both running headers pointing to the earlier heading.
    edit(&mut a, false, |a| rename(a, "Beacon"))?;
    f.check(a.book.as_ref().unwrap(), f.first, TITLE)?;
    f.links(&mut a, f.first)?;
    edit(&mut a, true, |a| a.mark_paragraph(1))?;
    f.check(a.book.as_ref().unwrap(), f.second, "Beacon")?;
    f.links(&mut a, f.second)?;
    edit(&mut a, true, |a| history(a, false))?;
    edit(&mut a, false, |a| story_step(a, false))?;
    f.check(a.book.as_ref().unwrap(), f.first, TITLE)?;
    let b = a.book.as_mut().unwrap();
    let before = b.magazine_parts(&a.editor)?;
    assert!(before.contains_key("art/1/0"));
    assert!(before.contains_key(&format!("{future}0")));
    edit(&mut a, false, |a| rename(a, "Café"))?;
    f.check(a.book.as_ref().unwrap(), f.first, TITLE)?;
    edit(&mut a, true, |a| a.mark_paragraph(1))?;
    let branch = f.checkpoint(&mut a, &path, (f.second, "Café"))?;
    for prefix in ["art/1/", &future] {
        assert!(branch.1.keys().all(|k| !k.starts_with(prefix)));
    }
    edit(&mut a, false, |a| history(a, true))?;
    edit(&mut a, false, |a| story_step(a, true))?;
    assert!(f.checkpoint(&mut a, &path, (f.second, "Café"))? == branch);
    Ok(())
}
