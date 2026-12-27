//! R1.10–13 and R1.19. Compare both saved stacks at the actual Add boundary.
use super::*;
use art::add_probes::{
    self as probe,
    Fault::{self, *},
};
thread_local! {
    static NEXT: Cell<Option<Fault>> = const {Cell::new(None)};
    static PRIOR: Cell<Option<(Before,native::Live)>> = const {Cell::new(None)};
}
pub(in crate::book) fn start<'a>(b: &Book<'a>, e: &Editor<'a>) -> R<()> {
    if let Some(f) = NEXT.take() {
        PRIOR.set(Some((Before::read(b, e)?, b.work.live.clone())));
        probe::arm(f);
    }
    Ok(())
}
fn reject(a: &mut App, path: &Path, fault: Fault) -> R<Before> {
    let disk = ok(fs::read(path))?;
    NEXT.set(Some(fault));
    let result = pending::without_storage(|| a.page_action(Add));
    let (before, live) = PRIOR
        .take()
        .ok_or_else(|| format!("Add never started {result:?}"))?;
    println!(
        "Add {fault:?} with {:?} returned {result:?}",
        before.history
    );
    assert!(probe::fired() && result.is_err(), "{fault:?} {result:?}");
    let b = a.book.as_ref().unwrap();
    assert!(b.work.live == live && !b.recovery_active());
    before.check(b, &a.editor)?;
    assert!(disk == ok(fs::read(path))?);
    Ok(before)
}
fn interrupt(fault: Fault) -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    for _ in 0..4 {
        b.work.doc.pages[2].objects[1].rect[0] += 2;
        b.publish(&a.editor)?;
    }
    for _ in 0..2 {
        b.object_history(&mut a.editor, false)?;
    }
    save(&mut a, &file.path())?;
    paragraph(&mut a)?;
    let before = reject(&mut a, &file.path(), fault)?;
    assert_eq!(before.history, [2, 2]);
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        b.work.doc.stories[b.active].paragraphs[0].text,
        "A paragraph before Add."
    );
    let checkpoint = add(&mut a, &file.path(), false, false)?;
    assert_eq!(checkpoint.orders, before.orders);
    assert_eq!(checkpoint.history, before.history);
    Ok(())
}
#[test]
fn add14_mixed() -> R<()> {
    interrupt(Mixed)
}
#[test]
fn add14_pre_attached() -> R<()> {
    interrupt(PreAttached)
}
#[test]
fn add14_missing() -> R<()> {
    interrupt(Missing)
}
#[test]
fn add14_lookup() -> R<()> {
    interrupt(Lookup)
}
#[test]
fn add14_attach() -> R<()> {
    interrupt(Attach)
}
#[test]
fn add14_peer() -> R<()> {
    interrupt(Peer)
}
#[test]
fn add14_sequence_art() -> R<()> {
    interrupt(SequenceArt)
}
#[test]
fn add14_duplicate_peer() -> R<()> {
    interrupt(DuplicatePeer)
}
#[test]
fn add14_older_match() -> R<()> {
    interrupt(OlderMatch)
}
#[test]
fn add14_extra() -> R<()> {
    interrupt(Extra)
}
#[test]
fn add14_page_id() -> R<()> {
    interrupt(PageId)
}
#[test]
fn add14_owner() -> R<()> {
    interrupt(Owner)
}
#[test]
fn add14_after() -> R<()> {
    interrupt(After)
}
#[test]
fn add14_slot() -> R<()> {
    interrupt(Slot)
}
#[test]
fn add14_position() -> R<()> {
    interrupt(Position)
}
#[test]
fn add14_display() -> R<()> {
    interrupt(Display)
}
#[test]
fn add14_blank() -> R<()> {
    interrupt(Blank)
}
#[test]
fn add14_mapping() -> R<()> {
    interrupt(Mapping)
}
#[test]
fn add14_folio() -> R<()> {
    interrupt(Folio)
}
#[test]
fn add14_lost_growth() -> R<()> {
    interrupt(LostGrowth)
}
#[test]
fn add14_stale_before() -> R<()> {
    interrupt(StaleBefore)
}
#[test]
fn add14_silent_peer() -> R<()> {
    interrupt(SilentPeer)
}

#[test]
fn add14_empty_implicit_history() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &file.path())?;
    reopen(&mut a, &file.path())?;
    let before = reject(&mut a, &file.path(), Missing)?;
    assert_eq!(before.history, [0, 0]);
    assert!(!add(&mut a, &file.path(), false, false)?.explicit);
    Ok(())
}
#[test]
fn add14_earlier_automatic_continuation() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &file.path())?;
    let before = reject(&mut a, &file.path(), Attach)?;
    assert_eq!(before.orders.display, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert!(add(&mut a, &file.path(), false, false)?.explicit);
    let t = &a.book.as_ref().unwrap().work.doc.stories[i];
    assert_eq!(t.paragraphs[0].text, "Hello Hello Hello");
    assert_eq!(
        t.frames.iter().map(|f| f.page).collect::<Vec<_>>(),
        [1, 1, 8]
    );
    Ok(())
}

fn picture(shared: bool) -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    a.asset_action(assets::Action::Jump(2, 1))?;
    if shared {
        a.library_action(library::Action::Create(false))?;
        a.visit(4)?;
        a.library_action(library::Action::Place(0))?;
        a.library_action(library::Action::Source(0))?;
    }
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    let prior = b.work.doc.pages.clone();
    let bytes = ok(STANDARD.decode(&b.work.doc.assets["2"]))?;
    b.import_named(&bytes, "Signal.png".into())?;
    b.publish(&a.editor)?;
    let changed = b.work.doc.pages.clone();
    assert!(prior[2] != changed[2]);
    assert_eq!(prior[4] != changed[4], shared);
    a.visit(6)?;
    add(&mut a, &file.path(), false, false)?;
    let b = a.book.as_mut().unwrap();
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.doc.pages[..changed.len()] == changed);
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.doc.pages[..prior.len()] == prior);
    b.object_history(&mut a.editor, true)?;
    assert!(b.work.doc.pages[..changed.len()] == changed);
    b.object_history(&mut a.editor, true)?;
    assert_eq!(b.work.total(), 9);
    Ok(())
}
#[test]
fn add14_independent_photo() -> R<()> {
    picture(false)
}
#[test]
fn add14_shared_picture() -> R<()> {
    picture(true)
}
