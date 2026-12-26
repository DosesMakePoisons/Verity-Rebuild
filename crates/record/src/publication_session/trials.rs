//! Optional, thread-local single-attempt test controls. No filesystem simulation.
use std::{cell::Cell, io};

/// A single interruption on a real disposable file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    /// Empty backup claimed.
    Created,
    /// Stop partway through a backup.
    MirrorPartial,
    /// Refuse the backup flush.
    MirrorSync,
    /// Miss the mirror readback.
    MirrorRead,
    /// Refuse the last name query.
    Name,
    /// Before the primary write.
    Before,
    /// Stop after the first byte.
    First,
    /// Stop midway through the change.
    Partial,
    /// Refuse primary flush.
    Sync,
    /// Miss primary readback.
    Read,
    /// Miss final length observation.
    Length,
    /// Refuse the recovery inspection.
    Inspect,
}

thread_local! {
    static WRITES: Cell<[usize;2]> = const { Cell::new([0,0]) };
    static NEXT: Cell<(Option<Fault>, Option<Fault>)> = const { Cell::new((None,None)) };
}

/// Calls reaching the primary and backup write boundaries on this thread.
pub fn writes() -> [usize; 2] {
    WRITES.get()
}
pub(super) fn count_write(mirror: bool) {
    let [main, backup] = writes();
    WRITES.set(if mirror {
        [main, backup.saturating_add(1)]
    } else {
        [main.saturating_add(1), backup]
    });
}

/// Run one synchronous test call with an interruption. Always disarm on return.
pub fn during<T>(point: Fault, call: impl FnOnce() -> T) -> T {
    sequence(point, None, call)
}

/// Interrupt an operation and, independently, its following inspection.
pub fn sequence<T>(point: Fault, next: Option<Fault>, call: impl FnOnce() -> T) -> T {
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            NEXT.set((None, None));
        }
    }
    let _clear = Clear;
    NEXT.set((Some(point), next));
    call()
}
pub(super) fn hit(point: Fault) -> io::Result<()> {
    let (first, second) = NEXT.get();
    if first == Some(point) {
        NEXT.set((second, None));
        return Err(io::Error::other("journal test interruption"));
    }
    Ok(())
}
