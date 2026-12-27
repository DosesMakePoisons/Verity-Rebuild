//! One-shot faults after earlier edits have settled. Never used on replay.
use super::*;
use Fault::*;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::book) enum Fault {
    Missing,
    Peer,
    SequenceArt,
    DuplicatePeer,
    OlderMatch,
    Extra,
    Lookup,
    PageId,
    Owner,
    After,
    Slot,
    Position,
    Attach,
    Display,
    Blank,
    Mapping,
    Folio,
    LostGrowth,
    Mixed,
    PreAttached,
    StaleBefore,
    SilentPeer,
    ManualPeer,
    Remap,
    Dropped,
    Direction,
    Misplaced,
    CopyStop,
    LostReference,
    OtherOrder,
    Replacement,
}
thread_local! {
    static NEXT: Cell<Option<Fault>> = const { Cell::new(None) };
}
pub(in crate::book) fn arm(f: Fault) {
    NEXT.set(Some(f));
}
pub(in crate::book) fn fired() -> bool {
    NEXT.take().is_none()
}

pub(super) fn capture(pages: &mut [Page]) -> bool {
    match NEXT.get() {
        Some(Missing) => {
            NEXT.take();
            return false;
        }
        Some(Peer) => pages[2].objects[1].rect[0] += 1,
        Some(SequenceArt) => pages[0].paper ^= 0xff,
        Some(Position) => {
            let seq = &mut pages[0].sequence.as_mut().unwrap().pages;
            let i = seq.iter().position(|&n| n == 8).unwrap();
            seq.swap(i, (i + 1) % 9);
        }
        _ => return true,
    }
    NEXT.take();
    true
}

pub(in crate::book) fn pushed(b: &mut Book) -> R<()> {
    let Some(f) = NEXT.get() else { return Ok(()) };
    let undo = &mut b.work.art.stacks[0];
    let step = undo.last_mut().unwrap();
    assert!(step.before.sequence != step.after.sequence && step.growth.is_none());
    match f {
        Lookup => {
            b.work.live.slots.pop().unwrap();
        }
        DuplicatePeer => {
            let page = b.work.doc.pages[4].clone();
            step.peers = vec![(page.clone(), page); 2];
        }
        OlderMatch => {
            // Substitute a stored entry, identical down to the sequence and page ID.
            *step = ok(serde_json::from_slice(&ok(serde_json::to_vec(step))?))?;
        }
        Mixed => step.frames = Some(vec![]),
        PreAttached => step.growth = Some(b.work.live.growth(8, 2)?),
        StaleBefore => {
            step.before.sequence = Some(step.before.sequence.clone().unwrap_or_default());
        }
        Extra => {
            let other = step.clone();
            undo.push(other);
        }
        _ => return Ok(()),
    }
    NEXT.take();
    Ok(())
}

pub(in crate::book) fn growth(mut g: native::Growth) -> R<native::Growth> {
    let key = match NEXT.get() {
        Some(PageId) => "page",
        Some(Owner) => "owner",
        Some(After) => "after",
        Some(Slot) => "slot",
        _ => return Ok(g),
    };
    let mut value = ok(serde_json::to_value(&g))?;
    value[key] = 0.into();
    g = ok(serde_json::from_value(value))?;
    NEXT.take();
    Ok(g)
}

pub(in crate::book) fn attached(b: &mut Book) -> R<()> {
    let Some(f) = NEXT.take() else { return Ok(()) };
    let step = b.work.art.stacks[0].last_mut().unwrap();
    assert!(step.growth.is_some());
    match f {
        Attach => return Err("Interrupted Add attachment".into()),
        Display => b.work.paging.order.swap(2, 3),
        Blank => {
            b.work.doc.pages.last_mut().unwrap().paper ^= 0xff;
            b.work.art.observed.clone_from(&b.work.doc.pages);
        }
        Mapping => b.work.live.slots.swap(2, 3),
        Folio => b.work.doc.stories.last_mut().unwrap().frames[0].page = 0,
        SilentPeer => {
            b.work.doc.pages[2].paper ^= 0xff;
            b.work.art.observed.clone_from(&b.work.doc.pages);
        }
        LostGrowth => step.growth = None,
        _ => unreachable!(),
    }
    Ok(())
}

// At the last check before a manual entry is accepted.
pub(in crate::book) fn manual(b: &mut Book) -> R<()> {
    let Some(f) = NEXT.take() else { return Ok(()) };
    let undo = &mut b.work.art.stacks[0];
    let step = undo.last_mut().unwrap();
    match f {
        CopyStop => return Err("Interrupted manual copy".into()),
        Dropped => {
            undo.pop();
        }
        ManualPeer => {
            let p = b.work.doc.pages[4].clone();
            step.peers.push((p.clone(), p));
        }
        OlderMatch => *step = ok(serde_json::from_slice(&ok(serde_json::to_vec(step))?))?,
        Direction => {
            let mut m = ok(serde_json::to_value(step.movement.as_ref().unwrap()))?;
            m["after"] = (!m["after"].as_bool().unwrap()).into();
            step.movement = Some(ok(serde_json::from_value(m))?);
        }
        Misplaced => b.work.live.slots.swap(2, 3),
        Remap => {
            b.work.doc.pages.last_mut().unwrap().objects[1].id = uid();
            b.work.art.observed.clone_from(&b.work.doc.pages);
        }
        LostReference => step.peers.clear(),
        OtherOrder => {
            let seq = b.work.doc.pages[0].sequence.as_mut().unwrap();
            seq.pages.swap(0, 1);
            step.after.clone_from(&b.work.doc.pages[0]);
            b.work.art.observed.clone_from(&b.work.doc.pages);
            b.work.paging.order.swap(0, 1);
        }
        Replacement => {
            b.work.doc.pages.last_mut().unwrap().auto = None;
            b.work.art.observed.clone_from(&b.work.doc.pages);
        }
        _ => unreachable!(),
    }
    Ok(())
}
