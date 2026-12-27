//! CL07. One accepted-typing checkpoint serves every depth of the page trial and replay.
use super::*;
use crate::editing::interruption::{
    Point::{ManualPublish, ReplayOrder, ReplaySync},
    failure,
};
use art::add_probes::{self as probe, Fault::Attach};

#[test]
fn cl07_add_faults_share_one_typing_checkpoint() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let disk = ok(fs::read(&path))?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let story = b.active;
    b.publish(&a.editor)?;
    let before = Before::read(b, &a.editor)?;
    let trial = (
        b.work.live.clone(),
        b.work.paging.inputs.clone(),
        b.refused.warned_close,
    );
    assert_eq!((before.dirty, before.history), ((true, true), [0, 0]));
    // First stop before the candidate is published, then after its entry is attached.
    for attach in [false, true] {
        let reason = if attach {
            probe::arm(Attach);
            pending::without_storage(|| a.page_action(Add)).unwrap_err()
        } else {
            pending::without_storage(|| failure(ManualPublish, || a.page_action(Add)))
        };
        assert!(probe::fired() && reason.contains("No page change was made"));
        let cause = if attach {
            "Interrupted Add attachment"
        } else {
            "ManualPublish"
        };
        assert!(reason.contains(cause), "{reason}");
        let b = a.book.as_ref().unwrap();
        before.check(b, &a.editor)?;
        assert!(
            b.work.live == trial.0
                && b.work.paging.inputs == trial.1
                && b.refused.warned_close == trial.2
        );
        assert!(!b.recovery_active() && ok(fs::read(&path))? == disk);
        assert!(bytes(&mut a)? == text);
    }
    // The retry starts from the same checkpoint and adds exactly one page.
    let c = add(&mut a, &path, false, false)?;
    assert!(c.orders == before.orders && c.slots == before.slots);
    assert_eq!(c.history, before.history);
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), 9);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? == text);
    Ok(())
}

#[test]
fn cl07_replay_restores_the_unsaved_checkpoint_both_ways() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let disk = ok(fs::read(&path))?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let story = a.book.as_ref().unwrap().active;
    a.page_action(Add)?;
    let added = orders(a.book.as_ref().unwrap());
    for (redo, point, steps) in [(false, ReplaySync, [1, 0]), (true, ReplayOrder, [0, 1])] {
        let b = a.book.as_mut().unwrap();
        let before = Before::read(b, &a.editor)?;
        let trial = (
            b.work.live.clone(),
            b.work.paging.inputs.clone(),
            b.refused.warned_close,
        );
        assert_eq!((before.dirty, before.history), ((true, true), steps));
        let reason =
            pending::without_storage(|| failure(point, || b.object_history(&mut a.editor, redo)));
        assert!(reason.contains(&format!("{point:?}")), "{reason}");
        before.check(b, &a.editor)?;
        assert!(
            b.work.live == trial.0
                && b.work.paging.inputs == trial.1
                && b.refused.warned_close == trial.2
        );
        assert!(a.transforming() && ok(fs::read(&path))? == disk);
        shortcut(&mut a, if redo { "y" } else { "z" })?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(history(b)?, [steps[1], steps[0]]);
        assert_eq!(
            (orders(b) == added, b.work.total()),
            (redo, 8 + usize::from(redo))
        );
        assert!(b.changes.dirty && b.changes.history_dirty);
        assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? == text);
    }
    // Neither refusal nor either replay reached the file. Typing and the page save together.
    assert!(ok(fs::read(&path))? == disk);
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!((orders(b), history(b)?), (added, [1, 0]));
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? == text);
    Ok(())
}
