//! Separate a new release decision from replay of an earlier one.
use super::*;
use sequence::{history, recover, start, walk_copy};
use verity_studio::pagination::contraction::{Decision, Unknown};

#[test]
fn discarded_growth_still_blocks_a_new_release_after_recovery() -> R<()> {
    let cap = capture()?;
    let path = start(&cap)?;
    // The same edit succeeds while only the first release is set aside.
    let mut control = TrialJournal::open(&cap, &path)?;
    control.grow(|b, e| replace(b, e, 6))?;
    control.edit(shorten)?;
    assert_eq!(
        control.current().0.work.paging.order,
        [0, 1, 8, 2, 3, 4, 5, 6, 7]
    );

    let mut issue = TrialJournal::open(&cap, &path)?;
    issue.grow(|b, e| replace(b, e, 5))?;
    issue.history(false)?;
    issue.grow(|b, e| replace(b, e, 6))?;
    let tip = issue.snapshot()?;
    let slots = &issue.current().0.work.live.slots;
    assert_eq!(slots.len(), 15);
    for page in &slots[10..12] {
        assert!(tip.0.row(*page).is_none());
        assert!(
            tip.1
                .contains_key(&format!("detached-owner/{}", page.value()))
        );
    }
    assert!(issue.save()? > 0);
    let receipt = issue.receipt();
    issue.history(false)?;
    assert!(issue.save()? > 0);
    drop(issue);
    let backup = path.with_extension("v11.bak");
    let mirror = ok(fs::read(&backup))?;
    let copy = recover(&cap, receipt, (&[], &mirror), &tip)?;
    refused_after_open(&cap, &copy, &tip)?;
    durable::advance(&cap, &path, true)?;
    let states = history(&cap, &path, 2)?;
    assert!(states[2] == tip);
    walk_copy(&cap, &copy, &states, 2)?;
    refused_after_open(&cap, &copy, &tip)
}

fn refused_after_open(cap: &Capture, path: &Path, tip: &Snapshot) -> R<()> {
    let mut issue = TrialJournal::open(cap, path)?;
    let receipt = issue.receipt();
    let file = ok(fs::read(path))?;
    let backup = path.with_extension("v11.bak");
    let mirror = ok(backup.try_exists())?
        .then(|| ok(fs::read(&backup)))
        .transpose()?;
    let pixels = thumbnail(issue.current().0, issue.current().1)?;
    let result = issue.edit(|b, e| {
        shorten(b, e)?;
        b.check_retired_growth(e, &b.work.live.slots[10..12]);
        let parts = b.magazine_parts(e)?;
        for id in &b.work.live.slots[10..12] {
            let key = format!("detached-owner/{}", id.value());
            assert_eq!(parts.get(&key), tip.1.get(&key));
        }
        let (advice, trial) = b.combined_review(e);
        let expected =
            [8, 12, 13, 14].map(|i| (b.work.live.slots[i], Decision::Unresolved(Unknown::Host)));
        assert_eq!(advice, expected);
        assert!(trial.is_none());
        Ok(())
    });
    assert_eq!(result.unwrap_err(), "Incomplete page review");
    unchanged(&mut issue, tip, receipt, false)?;
    assert!(thumbnail(issue.current().0, issue.current().1)? == pixels);
    assert!(issue.history(true).is_err());
    assert_eq!(issue.save()?, 0);
    unchanged(&mut issue, tip, receipt, false)?;
    assert_eq!(ok(fs::read(path))?, file);
    assert_eq!(ok(backup.try_exists())?, mirror.is_some());
    if let Some(data) = mirror {
        assert_eq!(ok(fs::read(backup))?, data);
    }
    Ok(())
}

#[test]
fn retry_to_a_new_file_with_a_partial_append() -> R<()> {
    pending_copy(false)
}

#[test]
fn retry_to_a_new_file_with_a_complete_unconfirmed_append() -> R<()> {
    pending_copy(true)
}

fn pending_copy(complete: bool) -> R<()> {
    let cap = capture()?;
    let path = start(&cap)?;
    regrowth::grow_again(&cap, &path, regrowth::Addition::Story)?;
    let mut issue = TrialJournal::open(&cap, &path)?;
    let original = issue.snapshot()?;
    let receipt = issue.receipt();
    let before = ok(fs::read(&path))?;
    issue.history(false)?;
    let pending = issue.snapshot()?;
    // Reproduce both possible disk states at the point of retry using
    // the real append, without advancing the waiting editor's receipt.
    durable::append(&path, &before, &pending.0, pending.1.clone())?;
    if !complete {
        let saved = ok(fs::read(&path))?;
        let cut = before.len() + (saved.len() - before.len()) / 2;
        ok(fs::write(&path, &saved[..cut]))?;
    }
    let primary = ok(fs::read(&path))?;
    let backup = path.with_extension("v11.bak");
    assert_eq!(ok(fs::read(&backup))?, before);
    assert!(primary.starts_with(&before) && primary.len() > before.len());
    if complete {
        assert!(read(&path)? == pending);
    } else {
        assert!(TrialJournal::open(&cap, &path).is_err());
    }
    assert!(issue.save().is_err());
    unchanged(&mut issue, &pending, receipt, true)?;
    let old = recover(&cap, receipt, (&primary, &before), &original)?;
    let states = history(&cap, &old, 2)?;
    assert!(states[1] == pending);
    let copy = path.with_file_name("pending.v11");
    check_destination(&mut issue, &copy, &pending)?;
    drop(issue);
    walk_copy(&cap, &copy, &states, 1)?;
    assert_eq!(ok(fs::read(path))?, primary);
    assert_eq!(ok(fs::read(backup))?, before);
    Ok(())
}

fn check_destination(issue: &mut TrialJournal, copy: &Path, pending: &Snapshot) -> R<()> {
    let receipt = issue.receipt();
    let occupied = copy.with_file_name("occupied.v11");
    let sibling = copy.with_file_name("sibling.v11");
    let backup = sibling.with_extension("v11.bak");
    ok(fs::write(&occupied, b"occupied"))?;
    ok(fs::write(&backup, b"earlier edition"))?;
    for name in [&occupied, &sibling, &backup] {
        assert!(issue.save_pending_as(name).is_err());
        unchanged(issue, pending, receipt, true)?;
    }
    assert_eq!(ok(fs::read(occupied))?, b"occupied");
    assert_eq!(ok(fs::read(backup))?, b"earlier edition");
    assert!(!ok(sibling.try_exists())?);
    issue.save_pending_as(copy)?;
    let bytes = ok(fs::read(copy))?;
    let after = TrialJournal::open(issue.current().0.cap, copy)?.receipt();
    assert_eq!(issue.receipt(), after);
    assert_eq!(issue.save()?, 0);
    assert_eq!(ok(fs::read(copy))?, bytes);
    assert!(!ok(copy.with_extension("v11.bak").try_exists())?);
    unchanged(issue, pending, after, false)
}
