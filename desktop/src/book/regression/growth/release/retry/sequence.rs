//! Recover a private issue while its story and artwork have different futures.
use super::*;
use durable::{advance, reopen};
use regrowth::{Addition, extend, grow_again, move_pair, table};
use verity_document::Identity;

pub(super) fn start(cap: &Capture) -> R<PathBuf> {
    let path = transform_dir()?.join("issue.v11");
    regrowth::start(cap, &path)?;
    // Establish an owned mirror to lock even for the first changed save.
    TrialJournal::open(cap, &path)?.resume_owned_backup()?;
    Ok(path)
}

pub(super) fn recover(
    cap: &Capture,
    receipt: Receipt,
    files: (&[u8], &[u8]),
    expected: &Snapshot,
) -> R<PathBuf> {
    let copy = transform_dir()?.join("copy.v11");
    receipt.recover_copy(cap, files, &copy)?;
    let mut restored = TrialJournal::open(cap, &copy)?;
    let current = restored.receipt();
    unchanged(&mut restored, expected, current, false)?;
    assert!(read(&copy)? == *expected);
    Ok(copy)
}

// Fail twice before each accepted change reaches disk. The receipt saved
// before editing must still open the exact earlier history from backup alone.
fn retry_change(
    cap: &Capture,
    path: &Path,
    change: impl FnOnce(&mut TrialJournal) -> R<()>,
) -> R<PathBuf> {
    let before = ok(fs::read(path))?;
    let previous = read(path)?;
    let mut issue = TrialJournal::open(cap, path)?;
    let receipt = issue.receipt();
    change(&mut issue)?;
    let accepted = issue.snapshot()?;
    failed_save(&mut issue, path, &before, &accepted)?;
    let mut old = TrialJournal::open(cap, path)?;
    unchanged(&mut old, &previous, receipt, false)?;
    retry_once(&mut issue, path, &before, &accepted)?;
    drop(issue);
    let backup = ok(fs::read(path.with_extension("v11.bak")))?;
    recover(cap, receipt, (&[], &backup), &previous)
}

#[test]
fn recover_the_table_growth_grouped_photos_and_second_release() -> R<()> {
    let cap = capture()?;
    let path = start(&cap)?;
    let group = uid();
    retry_change(&cap, &path, |issue| issue.grow(|b, e| table(b, e, &group)))?;
    let (b, _) = reopen(&cap, &path)?;
    let members = b.work.insert_parts(&group);
    assert!(members.len() >= 3);
    assert!(!b.work.paging.order.contains(&9));
    let first = b.work.live.slots.len();
    let table_copy = retry_change(&cap, &path, |issue| issue.grow(|b, e| replace(b, e, 5)))?;
    let (grown, editor) = reopen(&cap, &path)?;
    assert_eq!(grown.work.live.slots.len(), first + 2);
    assert_eq!(grown.work.insert_parts(&group), members);
    clipped_preview(&grown, &editor)?;
    assert!(!grown.work.paging.order.contains(&9));
    let (prior, _) = reopen(&cap, &table_copy)?;
    assert_eq!(prior.work.insert_parts(&group), members);
    assert_eq!(prior.work.live.slots, b.work.live.slots);
    assert_eq!(prior.work.doc.assets, b.work.doc.assets);
    retry_change(&cap, &path, |issue| issue.edit(|b, e| move_pair(b, e)))?;
    retry_change(&cap, &path, |issue| issue.edit(shorten))?;
    let states = history(&cap, &path, 5)?;
    for index in 0..=5 {
        let (book, _) = reopen(&cap, &path)?;
        assert_eq!(book.work.doc.assets, b.work.doc.assets);
        let visible = book.work.insert_parts(&group);
        if index < 2 {
            assert!(visible.is_empty());
        } else {
            assert_eq!(visible, members);
        }
        check_photos(&book, index >= 4);
        assert_eq!(book.work.paging.order.contains(&9), index == 0);
        assert_eq!(
            book.work.paging.order.contains(&first),
            matches!(index, 3 | 4)
        );
        if index < 5 {
            advance(&cap, &path, true)?;
            assert!(read(&path)? == states[index + 1]);
        }
    }
    let copy = retry_change(&cap, &path, |issue| issue.history(false))?;
    assert!(read(&path)? == states[4]);
    walk_copy(&cap, &copy, &states, 5)
}

// Cut both axes through a tile. Visible pixels must match the full panel
// exactly, with no spill into the following row or beyond the buffer.
fn clipped_preview(book: &Book, editor: &Editor) -> R<()> {
    let render = |size| -> R<Vec<u32>> {
        let v = View {
            offset: (0, 0),
            ..View::portrait(size)
        };
        let mut pixels = vec![0; (v.size.0 * v.size.1) as usize];
        studio::navigator(book, (editor, &Workspace::default()), (v, &mut pixels))?;
        Ok(pixels)
    };
    assert!(book.work.paging.order.len() >= 12);
    let full = render((244, 1024))?;
    let small = render((180, 700))?;
    for (a, b) in small
        .as_chunks::<180>()
        .0
        .iter()
        .zip(full.as_chunks::<244>().0)
        .skip(650)
    {
        assert_eq!(a, &b[..180]);
    }
    Ok(())
}

fn check_photos(book: &Book, moved: bool) {
    let x = book.work.doc.pages[8].objects[0].rect[0];
    let y = book.work.doc.pages[2].objects.last().unwrap().rect[1];
    assert_eq!((x, y), if moved { (112, 214) } else { (100, 200) });
}

// Build the comparison on the original journal using direct Record replay.
// Earlier positions only become comparable after the final edit has spent
// its identities and populated the other side of each history stack.
pub(super) fn history(cap: &Capture, path: &Path, steps: usize) -> R<Vec<Snapshot>> {
    let mut states = vec![read(path)?];
    for _ in 0..steps {
        advance(cap, path, false)?;
        states.push(read(path)?);
    }
    branches::boundary(cap, path, false)?;
    states.reverse();
    Ok(states)
}

// Use the native save path on the recovered file. Reopen before and after
// every step. Each backup must be the exact previous journal, including
// the commands and the archived owners.
fn step(cap: &Capture, path: &Path, redo: bool, expected: &Snapshot) -> R<()> {
    let before = ok(fs::read(path))?;
    let mut issue = TrialJournal::open(cap, path)?;
    issue.history(redo)?;
    assert!(issue.snapshot()? == *expected);
    retry_once(&mut issue, path, &before, expected)
}

pub(super) fn walk_copy(cap: &Capture, path: &Path, states: &[Snapshot], at: usize) -> R<()> {
    assert!(read(path)? == states[at]);
    for expected in states[..at].iter().rev() {
        step(cap, path, false, expected)?;
    }
    branches::boundary(cap, path, false)?;
    for expected in &states[1..] {
        step(cap, path, true, expected)?;
    }
    branches::boundary(cap, path, true)
}

fn grouped(cap: &Capture) -> R<PathBuf> {
    let path = start(cap)?;
    grow_again(cap, &path, Addition::Story)?;
    extend(cap, &path, true)?;
    extend(cap, &path, false)?;
    Ok(path)
}

#[test]
fn recovered_story_branch_replaces_growth_but_keeps_the_photo_redo() -> R<()> {
    let cap = capture()?;
    let path = grouped(&cap)?;
    let old = history(&cap, &path, 4)?;
    advance(&cap, &path, true)?;
    assert!(read(&path)? == old[1]);
    let (prior, editor) = reopen(&cap, &path)?;
    let floor = editor.fragment_floor();
    let slots = prior.work.live.slots;
    let spent = old[1].0.snapshot().counter;
    let artwork = &old[1].1["art/1/0"];
    assert!(editor.page_step(true).iter().map(|p| p.0).eq([10, 11]));
    let previous = retry_change(&cap, &path, |issue| issue.grow(|b, e| replace(b, e, 6)))?;
    let branch = read(&path)?;
    assert_eq!(&branch.1["art/1/0"], artwork);
    assert!(
        !branch
            .1
            .keys()
            .any(|k| k.starts_with("step/") && k.contains("/1/"))
    );
    let (b, e) = reopen(&cap, &path)?;
    assert!(b.work.live.slots.starts_with(&slots));
    assert!(b.work.live.slots[12..].iter().all(|id| id.value() > spent));
    assert!(e.fragment_floor() > floor);
    assert_eq!(b.work.paging.order, [0, 1, 8, 12, 13, 14, 2, 3, 4, 5, 6, 7]);
    assert_eq!(b.visible_page(), 14);
    walk_copy(&cap, &previous, &old, 1)?;
    assert!(read(&path)? == branch);
    let copy = retry_change(&cap, &path, |issue| issue.history(false))?;
    let (restored, redo) = reopen(&cap, &path)?;
    assert!(redo.page_step(true).iter().map(|p| p.0).eq([12, 13, 14]));
    assert!(restored.work.art.available(true));
    advance(&cap, &path, true)?;
    check_branch(&cap, &path, &copy, &slots[10..])?;
    independent_photos(&cap, &copy)
}

fn independent_photos(cap: &Capture, copy: &Path) -> R<()> {
    // The combined future ended. The artwork stack is still independently
    // usable on the recovered issue, exactly as it was before branching.
    let (mut book, mut editor) = reopen(cap, copy)?;
    let selection = book.linked_selection(&editor)?.unwrap();
    let order = book.work.paging.order.clone();
    let original = book.magazine_parts(&editor)?;
    let mut moved = None;
    check_photos(&book, false);
    for redo in [true, false, true] {
        // A standalone artwork command visits the first changed picture.
        // Return to the saved story before comparing the native records.
        book.object_history(&mut editor, redo)?;
        check_photos(&book, redo);
        assert_eq!(book.visible_page(), 2);
        book.restore_linked_selection(&mut editor, &selection)?;
        assert_eq!(book.visible_page(), 14);
        assert_eq!(book.work.paging.order, order);
        let parts = book.magazine_parts(&editor)?;
        if redo {
            assert!(moved.get_or_insert_with(|| parts.clone()) == &parts);
        } else {
            assert!(parts == original);
        }
    }
    Ok(())
}

// The old illustration bytes remain private history resources, even when
// a different grouped table replaces all the earlier artwork Redo steps.
#[test]
fn a_replacement_table_keeps_fresh_pages_and_the_previous_backup() -> R<()> {
    let cap = capture()?;
    let path = start(&cap)?;
    let old_group = grow_again(&cap, &path, Addition::Table)?;
    let old = history(&cap, &path, 2)?;
    advance(&cap, &path, true)?;
    let (prior, _) = reopen(&cap, &path)?;
    let slots = prior.work.live.slots;
    let spent = old[1].0.snapshot().counter;
    let group = uid();
    let earlier = retry_change(&cap, &path, |issue| issue.grow(|b, e| table(b, e, &group)))?;
    let branch = read(&path)?;
    let (new, _) = reopen(&cap, &path)?;
    let members = new.work.insert_parts(&group);
    assert!(members.len() >= 3);
    assert!(new.work.insert_parts(&old_group).is_empty());
    assert!(new.work.live.slots.starts_with(&slots));
    assert!(
        new.work.live.slots[slots.len()..]
            .iter()
            .all(|p| p.value() > spent)
    );
    assert!(!new.work.art.available(true));
    assert!(!branch.1.keys().any(|k| k.starts_with("art/1/")));
    walk_copy(&cap, &earlier, &old, 1)?;
    assert!(
        reopen(&cap, &earlier)?
            .0
            .work
            .insert_parts(&old_group)
            .len()
            >= 3
    );
    let copy = retry_change(&cap, &path, |issue| issue.history(false))?;
    assert!(reopen(&cap, &path)?.0.work.insert_parts(&group).is_empty());
    advance(&cap, &path, true)?;
    check_branch(&cap, &path, &copy, &slots[10..])?;
    let (restored, _) = reopen(&cap, &copy)?;
    assert_eq!(restored.work.insert_parts(&group), members);
    assert!(restored.work.insert_parts(&old_group).is_empty());
    assert!(!restored.work.art.available(true));
    assert!(
        prior
            .work
            .doc
            .assets
            .iter()
            .all(|(k, v)| restored.work.doc.assets.get(k) == Some(v))
    );
    Ok(())
}

fn check_branch(cap: &Capture, path: &Path, copy: &Path, retired: &[Identity]) -> R<()> {
    let states = history(cap, path, 2)?;
    walk_copy(cap, copy, &states, 2)?;
    for id in retired {
        assert!(states.iter().all(|(doc, parts)| doc.row(*id).is_none()
            && parts.contains_key(&format!("detached/{}", id.value()))
            && parts.contains_key(&format!("detached-owner/{}", id.value()))));
    }
    Ok(())
}

// Several unsaved edits can lead back to the same visible pages. The
// retained slots, independent stacks and allocated identities still differ.
#[test]
fn branch_while_undo_is_unsaved_and_recover_both_complete_histories() -> R<()> {
    let cap = capture()?;
    let path = grouped(&cap)?;
    let before = ok(fs::read(&path))?;
    let mut issue = TrialJournal::open(&cap, &path)?;
    let original = issue.snapshot()?;
    let receipt = issue.receipt();
    let order = issue.current().0.work.paging.order.clone();
    issue.history(false)?;
    let pending = issue.snapshot()?;
    failed_save(&mut issue, &path, &before, &pending)?;
    issue.history(false)?;
    issue.history(false)?;
    issue.grow(|b, e| replace(b, e, 6))?;
    issue.edit(|b, e| move_pair(b, e))?;
    let tip = issue.snapshot()?;
    check_photos(issue.current().0, true);
    // Retired growth is still archived. The live release check requires
    // an empty native archive. Refusal must leave the new branch intact.
    assert_eq!(issue.edit(shorten).unwrap_err(), "Incomplete page review");
    unchanged(&mut issue, &tip, receipt, true)?;
    issue.history(false)?;
    issue.history(false)?;
    let replacement = issue.snapshot()?;
    assert_eq!(issue.current().0.work.paging.order, order);
    assert!(replacement.0.snapshot().counter > original.0.snapshot().counter);
    assert!(replacement.1 != original.1);
    check_photos(issue.current().0, false);
    unchanged(&mut issue, &replacement, receipt, true)?;
    failed_save(&mut issue, &path, &before, &replacement)?;
    retry_once(&mut issue, &path, &before, &replacement)?;
    let latest = issue.receipt();
    drop(issue);
    let mirror = ok(fs::read(path.with_extension("v11.bak")))?;
    assert_eq!(mirror, before);
    let old = recover(&cap, receipt, (&[], &mirror), &original)?;
    let saved = ok(fs::read(&path))?;
    let cut = &saved[..saved.len() - 1];
    let incomplete = path.with_file_name("incomplete.v11");
    assert!(
        latest
            .recover_copy(&cap, (cut, &mirror), &incomplete)
            .is_err()
    );
    assert!(!incomplete.exists());
    let fresh = recover(&cap, latest, (&saved, &mirror), &replacement)?;
    let prior = history(&cap, &old, 4)?;
    advance(&cap, &path, true)?;
    advance(&cap, &path, true)?;
    let next = history(&cap, &path, 3)?;
    assert_eq!(prior[2].0.pages().count() + 1, next[2].0.pages().count());
    assert!(prior[4] == original && next[1] == replacement && next[3] == tip);
    walk_copy(&cap, &old, &prior, 0)?;
    walk_copy(&cap, &fresh, &next, 1)?;
    Ok(())
}
