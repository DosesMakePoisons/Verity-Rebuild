//! One-shot interruptions inside the insert checkpoint.
use super::*;
use Fault::*;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::book) enum Fault {
    Removed,
    Image,
    Metadata,
    Asset,
    Placed,
    Capture,
    Push,
    Lookup,
    Group,
    OtherPage,
    MissingPeer,
    Duplicate,
    Unexpected,
    WrongBefore,
    WrongAfter,
    Older,
    Extra,
    Detached,
    Frames,
    Focus,
    Selection,
    Predecessor,
    Owner,
    Lost,
    Collision,
    WrongPreview,
    Order,
    Story,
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
pub(in crate::book) fn take(f: Fault) -> bool {
    if NEXT.get() != Some(f) {
        return false;
    }
    NEXT.take();
    true
}
pub(in crate::book) fn stop(f: Fault) -> R<()> {
    if take(f) {
        return Err(format!("Interrupted insert at {f:?}"));
    }
    Ok(())
}
pub(in crate::book) fn key() -> String {
    if take(Collision) {
        "occupied".into()
    } else {
        uid()
    }
}
pub(in crate::book) fn placed(b: &mut Book, key: &str) -> R<()> {
    if take(WrongPreview) {
        b.pictures.images.get_mut(key).unwrap().as_mut()[0] ^= 1;
    }
    if take(OtherPage) {
        b.work.doc.pages[4].paper ^= 1;
    }
    stop(Placed)
}
pub(in crate::book) fn pushed(b: &mut Book) -> R<()> {
    let Some(f) = NEXT.get() else { return Ok(()) };
    let undo = &mut b.work.art.stacks[0];
    let step = undo.last_mut().unwrap();
    match f {
        Push => return stop(Push),
        Lookup => {
            b.work.live.slots.pop();
        }
        MissingPeer => {
            step.peers.pop().unwrap();
        }
        Duplicate => step.peers.push(step.peers[0].clone()),
        Unexpected => {
            let p = b.work.doc.pages[5].clone();
            step.peers.push((p.clone(), p));
        }
        WrongBefore => step.before.paper ^= 1,
        WrongAfter => step.after.paper ^= 1,
        Older => *step = ok(serde_json::from_slice(&ok(serde_json::to_vec(step))?))?,
        Extra => {
            let copy = step.clone();
            undo.push(copy);
        }
        Detached => step.detached.push((uid(), uid())),
        Frames => step.frames = Some(vec![]),
        Order => b.work.paging.order.swap(4, 5),
        Story => b.work.doc.stories[0].frames[0].rect[0] += 1,
        _ => return Ok(()),
    }
    NEXT.take();
    Ok(())
}
pub(in crate::book) fn grouped(b: &mut Book) -> R<()> {
    stop(Group)?;
    let Some(f) = NEXT.get() else { return Ok(()) };
    let step = b.work.art.stacks[0].last_mut().unwrap();
    let mut v = ok(serde_json::to_value(&*step))?;
    match f {
        Focus => v["insert"]["focus"] = 5.into(),
        Selection => v["insert"]["selection"][1] = uid().into(),
        Predecessor => v["insert"]["pages"][1]["after"] = 1.into(),
        Owner => v["insert"]["pages"][0]["owner"] = 0.into(),
        Lost => v["insert"] = serde_json::Value::Null,
        _ => return Ok(()),
    }
    step.insert = ok(serde_json::from_value(v["insert"].clone()))?;
    NEXT.take();
    Ok(())
}
