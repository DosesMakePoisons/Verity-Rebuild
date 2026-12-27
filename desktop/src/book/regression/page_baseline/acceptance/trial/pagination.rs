//! Interrupt only the command following accepted input. Compare the actual
//! checkpoint with the book returned to the caller.
use super::*;
mod cl16;
mod combined;
mod manual;
mod placement;
mod warnings;
use Fault::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::book) enum Fault {
    None,
    Sequence,
    Rebuilt,
    Alter,
    Append,
    Grow,
    FinalSync,
    Exhaust,
    Zero(usize),
    Lose(usize),
    Swap,
}
#[derive(Clone, Copy)]
struct Script {
    faults: [Fault; 3],
    pass: usize,
    started: bool,
    hit: bool,
    appended: bool,
}
struct Saved {
    before: Before,
    live: native::Live,
    pagination: Option<overflow::Inputs>,
}
thread_local! {
    static SCRIPT: Cell<Option<Script>> = const {Cell::new(Option::None)};
    static SAVED: Cell<Option<Saved>> = const {Cell::new(Option::None)};
    // CL16 counts each settle iteration here. Script.pass counts calls.
    static TURNS: Cell<usize> = const {Cell::new(0)};
}

fn play<T>(faults: [Fault; 3], run: impl FnOnce() -> T) -> (T, Script) {
    assert!(
        SCRIPT
            .replace(Some(Script {
                faults,
                pass: 0,
                started: false,
                hit: false,
                appended: false,
            }))
            .is_none()
    );
    let result = run();
    let script = SCRIPT.take().unwrap();
    println!(
        "Pagination {faults:?}, passes {}, hit {}",
        script.pass, script.hit
    );
    (result, script)
}
pub(in crate::book) fn start<'a>(b: &Book<'a>, e: &Editor<'a>) -> R<()> {
    if let Some(mut s) = SCRIPT.get() {
        assert!(!s.started);
        s.started = true;
        SCRIPT.set(Some(s));
        SAVED.set(Some(Saved {
            before: Before::read(b, e)?,
            live: b.work.live.clone(),
            pagination: b.work.paging.inputs.clone(),
        }));
    }
    Ok(())
}
fn fault() -> Fault {
    SCRIPT.get().map_or(None, |s| s.faults[s.pass.min(2)])
}
fn hit() {
    let mut s = SCRIPT.get().unwrap();
    s.hit = true;
    SCRIPT.set(Some(s));
}
pub(in crate::book) fn stop(at: Fault) -> R<()> {
    if at == Append && fault() == Grow {
        let mut script = SCRIPT.get().unwrap();
        script.appended = true;
        SCRIPT.set(Some(script));
        return Ok(());
    }
    if SCRIPT.get().is_some_and(|s| {
        s.started
            && (if at == FinalSync {
                s.faults[2]
            } else {
                fault()
            }) == at
    }) {
        hit();
        return Err(format!("Pagination stop {at:?}"));
    }
    Ok(())
}
pub(in crate::book) fn enter(b: &mut Book) -> R<()> {
    if let Some(mut s) = SCRIPT.get()
        && s.started
    {
        s.pass += 1;
        SCRIPT.set(Some(s));
    }
    match fault() {
        Alter => {
            b.work.doc.pages[2].paper ^= 0xff;
            hit();
            // Identical text must never turn a structural error into a warning.
            Err("Contents page numbers did not stabilize. Resize the contents frame.".into())
        }
        Append | Grow => {
            let t = &b.work.doc.stories[10];
            b.work.doc.pages[t.frames[0].page]
                .fields
                .insert(t.id.clone(), fields::Role::Contents(3));
            Ok(())
        }
        _ => Ok(()),
    }
}
pub(in crate::book) fn exhaust(order: &mut Vec<usize>) -> bool {
    TURNS.set(TURNS.get() + 1);
    match fault() {
        Lose(n) => order.retain(|&p| p != n),
        Swap => order.swap(2, 3),
        Exhaust => {}
        _ => return false,
    }
    hit();
    true
}
pub(in crate::book) fn remaining(mut flow: threads::Flow) -> threads::Flow {
    if let Zero(n) = fault() {
        let left = flow.start.checked_sub(n).unwrap();
        for r in flow.ranges.values_mut() {
            r.start = r.start.min(left);
            r.end = r.end.min(left);
        }
        flow.start = left;
    }
    flow
}
pub(in crate::book) fn zero() -> bool {
    if matches!(fault(), Zero(_)) {
        hit();
        return true;
    }
    false
}

fn restored(a: &App) -> R<()> {
    let b = a.book.as_ref().unwrap();
    let saved = SAVED.take().ok_or("missed checkpoint")?;
    assert!(b.work.live == saved.live);
    assert!(b.work.paging.inputs == saved.pagination);
    saved.before.check(b, &a.editor)?;
    assert!(!b.recovery_active());
    Ok(())
}

fn rejected_add(faults: [Fault; 3], typing: bool) -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    if typing {
        let b = a.book.as_mut().unwrap();
        b.publish(&a.editor)?;
        b.work.doc.pages[b.page].objects[1].rect[0] += 7;
        b.publish(&a.editor)?;
        b.object_history(&mut a.editor, false)?;
        assert_eq!(history(b)?, [0, 1]);
    }
    save(&mut a, &file.path())?;
    let disk = ok(fs::read(file.path()))?;
    if typing {
        paragraph(&mut a)?;
    }
    let stamp = a.editor.draft_stamp();
    let (result, s) = play(faults, || pending::without_storage(|| a.page_action(Add)));
    assert!(result.is_err() && s.hit, "{faults:?} {result:?}");
    assert_eq!(s.appended, faults[1] == Grow);
    restored(&a)?;
    assert!(a.editor.matches_draft(&stamp));
    assert!(disk == ok(fs::read(file.path()))?);
    let b = a.book.as_ref().unwrap();
    assert_eq!((b.changes.dirty, b.changes.history_dirty), (typing, typing));
    if typing {
        assert_eq!(
            b.work.doc.stories[b.active].paragraphs[0].text,
            "A paragraph before Add."
        );
    }
    a.page_action(Add)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), 9);
    assert_eq!(history(b)?, [1, 0]);
    Ok(())
}
#[test]
fn paginate13_add_sequence_write() -> R<()> {
    rejected_add([Sequence, None, None], true)
}
#[test]
fn paginate13_add_order_rebuild() -> R<()> {
    rejected_add([None, Rebuilt, None], true)
}
#[test]
fn paginate13_add_append() -> R<()> {
    rejected_add([None, Append, None], true)
}
#[test]
fn paginate13_add_existing_page() -> R<()> {
    rejected_add([None, Alter, None], false)
}
#[test]
fn paginate13_add_final_layout() -> R<()> {
    rejected_add([None, None, Alter], true)
}
#[test]
fn paginate13_add_fresh_unsettled() -> R<()> {
    rejected_add([None, Exhaust, None], false)?;
    rejected_add([None, None, Exhaust], true)
}
#[test]
fn paginate13_add_second_sync() -> R<()> {
    for typing in [false, true] {
        rejected_add([None, None, FinalSync], typing)?;
    }
    Ok(())
}
fn insert(a: &mut App) -> R<()> {
    a.book.as_mut().unwrap().install(&a.editor, table(), uid())
}
#[test]
fn paginate13_insert_cannot_mask_failed_reset() -> R<()> {
    let cap = capture()?;
    for f in [Alter, Append, Exhaust] {
        for faults in [[None, f, None], [None, None, f]] {
            let mut a = issue(&cap)?;
            paragraph(&mut a)?;
            let (result, s) = play(faults, || insert(&mut a));
            assert!(result.is_err() && s.hit, "{faults:?} {result:?}");
            restored(&a)?;
            insert(&mut a)?;
            let b = a.book.as_ref().unwrap();
            assert_eq!(b.work.total(), 10);
            assert_eq!(history(b)?, [1, 0]);
        }
    }
    Ok(())
}

#[test]
fn paginate13_final_sync_after_real_contents_growth() -> R<()> {
    for typing in [false, true] {
        rejected_add([None, Grow, FinalSync], typing)?;
    }
    Ok(())
}
