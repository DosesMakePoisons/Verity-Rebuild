//! A plausible last entry cannot stand in for a new page transaction.
use super::*;
use art::add_probes::{
    self as probe,
    Fault::{self, *},
};
fn reject(cmd: Action, f: Fault) -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = Trial::new()?;
    let path = dir.path();
    if f == LostReference {
        share(&mut a)?;
    }
    if f == Replacement {
        a.jump_heading(10)?;
        a.assign(fields::Action::Contents(3))?;
        a.visit(8)?;
    }
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    b.work.doc.pages[2].objects[1].rect[0] += 2;
    b.publish(&a.editor)?;
    b.object_history(&mut a.editor, false)?;
    if f == Replacement {
        a.visit(8)?;
    } else {
        a.visit(2)?;
    }
    save(&mut a, &path)?;
    let b = a.book.as_ref().unwrap();
    let before = Before::read(b, &a.editor)?;
    let live = b.work.live.clone();
    let disk = ok(fs::read(&path))?;
    assert!(before.history[1] > 0);
    probe::arm(f);
    let result = pending::without_storage(|| a.page_action(cmd));
    println!("manual {f:?} {result:?}");
    assert!(probe::fired() && result.is_err(), "{f:?} {result:?}");
    let b = a.book.as_ref().unwrap();
    before.check(b, &a.editor)?;
    assert!(b.work.live == live && ok(fs::read(&path))? == disk);
    a.page_action(cmd)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(history(b)?, [before.history[0] + 1, 0]);
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b).manual, before.orders.manual);
    assert_eq!(orders(b).display, before.orders.display);
    shortcut(&mut a, "y")?;
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    assert_eq!(
        history(a.book.as_ref().unwrap())?,
        [before.history[0] + 1, 0]
    );
    Ok(())
}
#[test]
fn manual17_copy_stop() -> R<()> {
    reject(Duplicate, CopyStop)
}
#[test]
fn manual17_copy_remap() -> R<()> {
    reject(Duplicate, Remap)
}
#[test]
fn manual17_copy_peer() -> R<()> {
    reject(Duplicate, ManualPeer)
}
#[test]
fn manual17_copy_lost_reference() -> R<()> {
    reject(Duplicate, LostReference)
}
#[test]
fn manual17_copy_stale() -> R<()> {
    reject(Duplicate, OlderMatch)
}
#[test]
fn manual17_delete_replacement() -> R<()> {
    reject(Delete, Replacement)
}
#[test]
fn manual17_delete_peer() -> R<()> {
    reject(Delete, ManualPeer)
}
#[test]
fn manual17_delete_order() -> R<()> {
    reject(Delete, OtherOrder)
}
#[test]
fn manual17_delete_missing() -> R<()> {
    reject(Delete, Dropped)
}
#[test]
fn manual17_move_peer() -> R<()> {
    reject(Move(4, 2, false), ManualPeer)
}
#[test]
fn manual17_move_direction() -> R<()> {
    reject(Move(4, 2, false), Direction)
}
#[test]
fn manual17_move_slots() -> R<()> {
    reject(Move(4, 2, false), Misplaced)
}
#[test]
fn manual17_move_stale() -> R<()> {
    reject(Move(4, 2, false), OlderMatch)
}
