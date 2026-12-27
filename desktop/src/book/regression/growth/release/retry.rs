//! Exercise failed writes and recovery on separate trial files.
mod safeguard;
mod sequence;
use super::*;
use branches::{Edit, compare, control, read, replace, walk};
use native::combined::{Receipt, TrialJournal};
use verity_document::Document;

type Snapshot = (Document, magazine::Parts);

fn begin(cap: &Capture) -> R<PathBuf> {
    let path = transform_dir()?.join("retry.v11");
    branches::start(cap, &path)?;
    branches::extend(cap, &path, 4)?;
    compare(cap, &path, 10)?;
    Ok(path)
}

fn unchanged(issue: &mut TrialJournal, expected: &Snapshot, prior: Receipt, dirty: bool) -> R<()> {
    assert_eq!(issue.receipt(), prior);
    assert!(issue.snapshot()? == *expected);
    let (book, editor) = issue.current();
    assert_eq!(
        (book.changes.dirty, book.changes.history_dirty),
        (dirty, dirty)
    );
    assert_eq!(book.work.live.document, expected.0);
    assert_eq!(
        book.linked_selection(editor)?.unwrap(),
        expected.1["linked-selection"]
    );
    assert!(book.inline_at(&book.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    assert!(
        book.field_dest(&book.work.doc.stories[11]) == Some(threads::Dest(book.active, Some(0)))
    );
    let photo = book.work.doc.pages[8].objects[0].asset.as_ref().unwrap();
    assert!(book.pictures.images.contains_key(photo));
    assert_eq!(
        ok(STANDARD.decode(&book.work.doc.assets[photo]))?,
        expected.1[&format!("asset/{photo}")]
    );
    Ok(())
}

// Two unrelated changes cannot enter the journal as one linked story step.
fn mixed<'a>(book: &mut Book<'a>, editor: &mut Editor<'a>) -> R<()> {
    replace(book, editor, 1)?;
    book.work.doc.pages[2].paper ^= 1;
    book.publish(editor)
}

fn failed_save(issue: &mut TrialJournal, path: &Path, before: &[u8], expected: &Snapshot) -> R<()> {
    let prior = issue.receipt();
    let backup = path.with_extension("v11.bak");
    let original = ok(fs::read(&backup))?;
    let lock = ok(RecordSession::open_magazine(
        &backup,
        fingerprint(&original),
    ))?;
    let (book, editor) = issue.current();
    let focus = (
        book.visible_page(),
        editor.locations(),
        editor.fragment_floor(),
    );
    let pixels = thumbnail(book, editor)?;
    for _ in 0..2 {
        assert!(issue.save().is_err());
        unchanged(issue, expected, prior, true)?;
        let (book, editor) = issue.current();
        assert!(book.disk.writer.is_none() && book.disk.storage.pending());
        assert_eq!(
            (
                book.visible_page(),
                editor.locations(),
                editor.fragment_floor()
            ),
            focus
        );
        assert!(thumbnail(book, editor)? == pixels);
        assert_eq!(ok(fs::read(path))?, before);
        assert_eq!(ok(fs::read(&backup))?, original);
    }
    drop(lock);
    Ok(())
}

fn retry_once(issue: &mut TrialJournal, path: &Path, before: &[u8], expected: &Snapshot) -> R<()> {
    let added = issue.save()?;
    let saved = ok(fs::read(path))?;
    assert!(added > 0 && saved.starts_with(before));
    assert_eq!(saved.len(), before.len() + added);
    assert!(ok(magazine::read(&saved))? == *expected);
    let after = issue.receipt();
    let cap = issue.current().0.cap;
    assert!(Book::load(cap, Some(path.into())).is_err());
    let mut reopened = TrialJournal::open(cap, path)?;
    unchanged(&mut reopened, expected, after, false)?;
    assert_eq!(issue.save()?, 0);
    unchanged(issue, expected, after, false)?;
    assert_eq!(ok(fs::read(path))?, saved);
    assert_eq!(ok(fs::read(path.with_extension("v11.bak")))?, before);
    Ok(())
}

#[test]
fn a_rejected_draft_and_a_failed_save_keep_different_revisions() -> R<()> {
    let cap = capture()?;
    let path = begin(&cap)?;
    let before = ok(fs::read(&path))?;
    let disk = read(&path)?;
    let live = path.with_extension("live.v11");
    let ordinary = ok(fs::read(&live))?;
    let mut issue = TrialJournal::open(&cap, &path)?;
    let prior = issue.receipt();
    assert!(issue.edit(mixed).is_err());
    unchanged(&mut issue, &disk, prior, false)?;
    assert!(issue.current().0.disk.writer.is_none());
    issue.edit(|b, e| replace(b, e, 2))?;
    let accepted = issue.snapshot()?;
    assert_eq!(accepted.0.pages().count(), 9);
    assert_ne!(accepted.0, disk.0);
    failed_save(&mut issue, &path, &before, &accepted)?;
    assert!(issue.edit(mixed).is_err());
    unchanged(&mut issue, &accepted, prior, true)?;
    assert!(compare(&cap, &path, 10)? == disk);
    // The old rows can return with a new Redo step. Keep that change dirty.
    issue.history(false)?;
    let undone = issue.snapshot()?;
    assert_eq!(undone.0, disk.0);
    assert!(undone.1 != disk.1);
    unchanged(&mut issue, &undone, prior, true)?;
    issue.history(true)?;
    unchanged(&mut issue, &accepted, prior, true)?;
    retry_once(&mut issue, &path, &before, &accepted)?;
    drop(issue);
    assert_eq!(ok(fs::read(&live))?, ordinary);
    native_retry(&cap, &live, &ordinary)?;
    assert!(compare(&cap, &path, 9)? == accepted);
    exact_history(&cap, &path, &accepted)
}

// Apply the same edit through the ordinary Windows save path. This
// release changes the story, with all twelve physical pages kept.
fn native_retry(cap: &Capture, live: &Path, before: &[u8]) -> R<()> {
    let (mut book, mut editor) = Book::load(cap, Some(live.into()))?;
    let backup = live.with_extension("v11.bak");
    let earlier = ok(fs::read(&backup))?;
    let lock = ok(RecordSession::open_magazine(live, fingerprint(before)))?;
    replace(&mut book, &mut editor, 2)?;
    let expected = book.magazine_parts(&editor)?;
    let order = book.work.paging.order.clone();
    assert_eq!(order.len(), 12);
    assert!(book.write(&editor, live).is_err());
    assert!(book.changes.dirty && book.changes.history_dirty);
    assert_eq!(book.disk.hash, fingerprint(before));
    assert!(book.magazine_parts(&editor)? == expected);
    assert_eq!(ok(fs::read(live))?, before);
    assert_eq!(ok(fs::read(&backup))?, earlier);
    drop(lock);
    assert!(saved(&mut book, &editor, live)? == expected);
    assert_eq!(book.work.paging.order, order);
    assert!(!book.changes.dirty && !book.changes.history_dirty);
    assert_eq!(ok(fs::read(backup))?, before);
    Ok(())
}

// Compare against the independently edited ordinary issue in both directions.
// Older rows retain the fragment identities already spent by the final edit.
fn exact_history(cap: &Capture, path: &Path, tip: &Snapshot) -> R<()> {
    let second = walk(cap, path, false, 10)?;
    let first = walk(cap, path, false, 11)?;
    walk(cap, path, false, 12)?;
    branches::boundary(cap, path, false)?;
    assert!(walk(cap, path, true, 11)? == first);
    assert!(walk(cap, path, true, 10)? == second);
    assert!(walk(cap, path, true, 9)? == *tip);
    branches::boundary(cap, path, true)
}

fn retry_history(cap: &Capture, path: &Path, redo: bool, pages: usize) -> R<Snapshot> {
    let before = ok(fs::read(path))?;
    let mut issue = TrialJournal::open(cap, path)?;
    issue.history(redo)?;
    let expected = issue.snapshot()?;
    failed_save(&mut issue, path, &before, &expected)?;
    retry_once(&mut issue, path, &before, &expected)?;
    drop(issue);
    control(cap, path, if redo { Edit::Redo } else { Edit::Undo })?;
    assert!(compare(cap, path, pages)? == expected);
    Ok(expected)
}

#[test]
fn failed_undo_and_redo_saves_do_not_repeat_the_history_step() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("history.v11");
    let tip = branches::three(&cap, &path)?;
    let middle = retry_history(&cap, &path, false, 10)?;
    assert!(retry_history(&cap, &path, true, 9)? == tip);
    assert!(walk(&cap, &path, false, 10)? == middle);
    assert!(walk(&cap, &path, true, 9)? == tip);
    branches::boundary(&cap, &path, true)
}

#[test]
fn recovery_restores_both_stacks_from_the_previous_generation_alone() -> R<()> {
    let cap = capture()?;
    let dir = transform_dir()?;
    let path = dir.join("source.v11");
    let backup = path.with_extension("v11.bak");
    let fresh = dir.join("recovered.v11");
    let tip = branches::three(&cap, &path)?;
    let second = walk(&cap, &path, false, 10)?;
    let prior = ok(fs::read(&path))?;
    let receipt = TrialJournal::open(&cap, &path)?.receipt();
    ok(fs::copy(
        path.with_extension("live.v11"),
        fresh.with_extension("live.v11"),
    ))?;
    let first = walk(&cap, &path, false, 11)?;
    let latest = TrialJournal::open(&cap, &path)?.receipt();
    let current = ok(fs::read(&path))?;
    let mirror = ok(fs::read(&backup))?;
    assert_eq!(mirror, prior);
    let torn = &current[..current.len() - 1];
    assert!(magazine::read(torn).is_err());
    assert!(latest.recover_copy(&cap, (torn, &mirror), &fresh).is_err());
    assert!(!fresh.exists());
    assert!(receipt.recover_copy(&cap, (torn, &mirror), &path).is_err());
    assert!(
        receipt
            .recover_copy(&cap, (torn, &mirror), &backup)
            .is_err()
    );
    receipt.recover_copy(&cap, (&[], &mirror), &fresh)?;
    assert!(compare(&cap, &fresh, 10)? == second);
    assert!(walk(&cap, &fresh, false, 11)? == first);
    walk(&cap, &fresh, false, 12)?;
    branches::boundary(&cap, &fresh, false)?;
    assert!(walk(&cap, &fresh, true, 11)? == first);
    assert!(walk(&cap, &fresh, true, 10)? == second);
    assert!(walk(&cap, &fresh, true, 9)? == tip);
    branches::boundary(&cap, &fresh, true)?;
    assert_eq!(ok(fs::read(path))?, current);
    assert_eq!(ok(fs::read(backup))?, mirror);
    Ok(())
}

#[test]
fn a_known_interrupted_backup_can_resume_before_the_same_edit_retries() -> R<()> {
    let cap = capture()?;
    let path = begin(&cap)?;
    let backup = path.with_extension("v11.bak");
    let before = ok(fs::read(&path))?;
    let earlier = ok(fs::read(&backup))?;
    assert!(before.starts_with(&earlier));
    // Stop the fixture's mirror partway through a real journal entry.
    let partial = &before[..earlier.len() + (before.len() - earlier.len()) / 2];
    assert!(magazine::read(partial).is_err());
    ok(fs::write(&backup, partial))?;
    let mut issue = TrialJournal::open(&cap, &path)?;
    let prior = issue.receipt();
    issue.edit(|b, e| replace(b, e, 2))?;
    let accepted = issue.snapshot()?;
    assert!(issue.save().is_err());
    unchanged(&mut issue, &accepted, prior, true)?;
    assert_eq!(ok(fs::read(&path))?, before);
    assert_eq!(ok(fs::read(&backup))?, partial);
    issue.resume_owned_backup()?;
    unchanged(&mut issue, &accepted, prior, true)?;
    assert_eq!(ok(fs::read(&backup))?, before);
    retry_once(&mut issue, &path, &before, &accepted)?;
    drop(issue);
    control(&cap, &path, Edit::Replace(2))?;
    assert!(compare(&cap, &path, 9)? == accepted);
    exact_history(&cap, &path, &accepted)
}

#[test]
fn a_divergent_backup_is_never_replaced_by_the_dirty_issue() -> R<()> {
    let cap = capture()?;
    let path = begin(&cap)?;
    let backup = path.with_extension("v11.bak");
    let before = ok(fs::read(&path))?;
    let foreign = ok(fs::read(path.with_extension("live.v11")))?;
    assert!(!before.starts_with(&foreign));
    ok(fs::write(&backup, &foreign))?;
    let mut issue = TrialJournal::open(&cap, &path)?;
    let prior = issue.receipt();
    issue.history(false)?;
    let pending = issue.snapshot()?;
    assert!(issue.save().is_err());
    assert!(issue.resume_owned_backup().is_err());
    assert!(issue.save().is_err());
    unchanged(&mut issue, &pending, prior, true)?;
    assert_eq!(ok(fs::read(&backup))?, foreign);
    assert_eq!(ok(fs::read(&path))?, before);
    Ok(())
}

#[test]
fn retry_refuses_a_new_generation_even_when_its_records_match_again() -> R<()> {
    let cap = capture()?;
    let path = begin(&cap)?;
    let mut waiting = TrialJournal::open(&cap, &path)?;
    let prior = waiting.receipt();
    let original = waiting.snapshot()?;
    waiting.edit(|b, e| replace(b, e, 2))?;
    let accepted = waiting.snapshot()?;
    let mut other = TrialJournal::open(&cap, &path)?;
    assert_eq!(other.save()?, 0);
    assert!(waiting.save().is_err());
    unchanged(&mut waiting, &accepted, prior, true)?;
    for redo in [false, true] {
        other.history(redo)?;
        assert!(other.save()? > 0);
    }
    assert_ne!(other.receipt(), prior);
    drop(other);
    assert!(read(&path)? == original);
    let current = ok(fs::read(&path))?;
    let backup = path.with_extension("v11.bak");
    let previous = ok(fs::read(&backup))?;
    assert!(waiting.save().is_err());
    unchanged(&mut waiting, &accepted, prior, true)?;
    assert_eq!(ok(fs::read(path))?, current);
    assert_eq!(ok(fs::read(backup))?, previous);
    Ok(())
}

#[test]
fn a_torn_append_recovers_only_the_verified_prefix_to_a_fresh_name() -> R<()> {
    let cap = capture()?;
    let path = begin(&cap)?;
    let prior = read(&path)?;
    let mut issue = TrialJournal::open(&cap, &path)?;
    let committed = issue.receipt();
    issue.edit(|b, e| replace(b, e, 2))?;
    let added = issue.save()?;
    let latest = issue.receipt();
    drop(issue);
    let complete = ok(fs::read(&path))?;
    let interrupted = &complete[..complete.len() - added / 2];
    assert!(magazine::read(interrupted).is_err());
    let fresh = path.with_file_name("prefix.v11");
    assert!(
        latest
            .recover_copy(&cap, (interrupted, &[]), &fresh)
            .is_err()
    );
    assert!(!fresh.exists());
    let occupied = path.with_file_name("occupied.v11");
    ok(fs::write(&occupied, b"another publication"))?;
    assert!(
        committed
            .recover_copy(&cap, (interrupted, &[]), &occupied)
            .is_err()
    );
    assert_eq!(ok(fs::read(occupied))?, b"another publication");
    committed.recover_copy(&cap, (interrupted, &[]), &fresh)?;
    ok(fs::copy(
        path.with_extension("live.v11"),
        fresh.with_extension("live.v11"),
    ))?;
    assert!(compare(&cap, &fresh, 10)? == prior);
    let first = walk(&cap, &fresh, false, 11)?;
    walk(&cap, &fresh, false, 12)?;
    assert!(walk(&cap, &fresh, true, 11)? == first);
    assert!(walk(&cap, &fresh, true, 10)? == prior);
    branches::boundary(&cap, &fresh, true)?;
    assert_eq!(ok(fs::read(&path))?, complete);
    Ok(())
}
