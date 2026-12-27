//! A03.4 and A04.7. Keep the batch separate from the archive and file attempt.
use super::*;

#[test]
fn a03_handoff_archive_split_and_removal_are_one_batch() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    b.object_history(&mut a.editor, false)?;
    let archived = b.work.live.slots[8];
    assert!(b.work.live.document.row(archived).is_none());
    let i = b
        .work
        .doc
        .stories
        .iter()
        .position(|t| t.frames[0].page == 8)
        .unwrap();
    assert_ne!(i, b.active);
    b.work.doc.stories.remove(i);
    b.editors.remove(i);
    let before = b.work.live.clone();
    let mut handoff = Handoff::begin(b, &a.editor)?;
    for _ in 0..2 {
        stop(Point::BeforeSplit, || handoff.complete(b, &a.editor));
        assert!(before == b.work.live);
        assert_eq!(handoff.pending(), Pending::First { linked: false });
    }
    let mut work = handoff.complete(b, &a.editor)?;
    assert_eq!(b.work.live.story_count(), b.work.doc.stories.len());
    assert!(b.work.live.document.row(archived).is_none());
    assert!(
        b.work
            .live
            .invalidated
            .starts_with(&(0..9).collect::<Vec<_>>())
    );
    assert_eq!(work.next(), Next::Positions);
    work.finish(b, &a.editor)?;
    assert!(b.work.live.invalidated.is_empty());
    unchanged(b, &a.editor)
}

#[cfg(feature = "journal-tests")]
#[test]
fn a03_handoff_quiet_pass_leaves_incomplete_backup_alone() -> R<()> {
    use magazine::trials::{Fault, during};
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let backup = path.with_extension("v11.bak");
    let mut a = issue(&cap)?;
    a.book.as_mut().unwrap().write(&a.editor, &path)?;
    type_in(&mut a, "Changes awaiting save")?;
    let b = a.book.as_mut().unwrap();
    assert!(during(Fault::MirrorPartial, || b.save(&a.editor, false)).is_err());
    let primary = ok(fs::read(&path))?;
    let partial = ok(fs::read(&backup))?;
    assert!(b.disk.storage.incomplete() && partial.len() < primary.len());
    let saved = b.changes.saved_pages.clone();
    crate::book::regression::page_baseline::pending::without_storage(|| {
        let mut work = start(b, &a.editor)?;
        assert_eq!(work.next(), Next::Drain);
        work.until(b, &a.editor, Next::Dirty)?;
        work.finish(b, &a.editor)
    })?;
    assert!(b.disk.storage.incomplete() && b.changes.dirty && b.changes.saved_pages == saved);
    assert!(ok(fs::read(path))? == primary && ok(fs::read(backup))? == partial);
    Ok(())
}

fn prepare<'a>(cap: &'a Capture, path: &Path, active: usize) -> R<(Book<'a>, Editor<'a>)> {
    let (mut b, mut e) = Book::load(cap, Some(path.to_path_buf()))?;
    b.focus(&mut e, 1, active)?;
    b.work.doc.pages[3].objects[0].rect[0] += 4;
    b.publish(&e)?;
    let parked = b.editors[10].as_mut().unwrap();
    parked.place_test_caret(0, 0)?;
    parked.paste("Lantern")?;
    parked.paste(" Redo")?;
    parked.history(false)?;
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 11)?;
    e.edit(Command::Text(" Hello Hello"))?;
    Ok((b, e))
}

// Real original accept versus two failed batches and resumed completion.
// The two runs mint independent display keys for exactly the two new pages.
#[test]
fn a03_handoff_matches_original_with_earlier_art_and_parked_redo() -> R<()> {
    use crate::book::regression::page_baseline::acceptance::trial::parts;
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let (mut seed, mut editor) = Book::load(&cap, None)?;
    add_story(&mut seed, &mut editor)?;
    saved(&mut seed, &editor, &path)?;
    let active = seed.active;
    drop(seed);
    let (mut control, original) = prepare(&cap, &path, active)?;
    control.publish(&original)?;
    let (mut b, e) = prepare(&cap, &path, active)?;
    let mut attempt = Handoff::begin(&mut b, &e)?;
    attempt.advance(&mut b, &e)?;
    attempt.advance(&mut b, &e)?;
    for _ in 0..2 {
        assert_eq!(attempt.without_host(&mut b, &e, 10).unwrap_err(), "Page");
    }
    let mut work = attempt.complete(&mut b, &e)?;
    work.until(&mut b, &e, Next::Capture)?;
    work.finish(&mut b, &e)?;
    assert!(b.work.live == control.work.live && b.work.doc.stories == control.work.doc.stories);
    assert_eq!(b.work.paging.order, control.work.paging.order);
    assert_eq!(b.work.paging.positions, control.work.paging.positions);
    assert_eq!(e.locations(), original.locations());
    assert_eq!(
        (b.changes.dirty, b.changes.history_dirty),
        (control.changes.dirty, control.changes.history_dirty)
    );
    let mut actual = parts(&b, &e)?;
    let expected = parts(&control, &original)?;
    assert_eq!(b.work.total(), 10);
    assert_ne!(b.work.doc.pages[8].id, b.work.doc.pages[9].id);
    for i in [8, 9] {
        let mut page = b.work.doc.pages[i].clone();
        assert!(
            b.work.art.observed[i] == page
                && control.work.art.observed[i] == control.work.doc.pages[i]
        );
        page.id.clone_from(&control.work.doc.pages[i].id);
        assert!(page == control.work.doc.pages[i]);
        actual.insert(format!("page/{i}"), ok(serde_json::to_vec(&page))?);
    }
    assert!(actual == expected);
    let parked = b.editors[10].as_mut().unwrap();
    assert_eq!(
        parked
            .entire_history(&b.work.doc.stories[10])?
            .map(|v| v.len()),
        [1, 1]
    );
    parked.history(true)?;
    assert!(parked.draft_words()?.starts_with("Lantern Redo"));
    Ok(())
}
