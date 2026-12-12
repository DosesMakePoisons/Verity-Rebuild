//! One-shot disk fault points for exercising the public file operations.
//! Used by: Record I/O calls and the opt-in fault tests.
use std::io;

/// Storage operation where an opt-in case may interrupt a single call.
/// Used by: `faults::at`, `storage_faults::fault`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(feature = "io-fault-tests"),
    allow(
        unreachable_pub,
        reason = "The same enum becomes public only for opt-in test instrumentation."
    )
)]
pub enum IoPoint {
    /// After the temporary file is locked, before any bytes are written.
    /// Used by: `write::publish`.
    BeforeWrite,
    /// After all bytes are written, before the file finish succeeds.
    /// Used by: `write::publish`.
    FileFinish,
    /// Fail publication after finishing the temporary file.
    /// Used by: `write::publish`.
    Link,
    /// Fail the metadata check after an uncertain link result.
    /// Used by: `write::failed_link`.
    TargetLookup,
    /// After publication but before the temporary handle is closed.
    /// Used by: `write::publish`.
    AfterLink,
    /// When confirming cleanup after a target collision.
    /// Used by: `write::collision`.
    CollisionCleanup,
    /// When finishing the target directory after publication.
    /// Used by: `write::publish`.
    DirectoryFinish,
    /// When confirming the directory finish after rollback.
    /// Used by: `write::abandon`.
    RollbackFinish,
    /// Truncating the candidate-owned tail after a failed append.
    /// Used by: `append_io::rollback`.
    RollbackTruncate,
    /// Opening a fresh read handle after an uncertain rollback.
    /// Used by: `append_io::rebuild`.
    RecoveryOpen,
    /// A read whose extent contains this byte in the captured file.
    /// Used by: `faults::reading`.
    #[cfg(feature = "io-fault-tests")]
    ReadAt(u64),
    /// Reject the first read that exceeds the remaining total byte allowance.
    /// Used by: `faults::reading`.
    #[cfg(feature = "io-fault-tests")]
    ReadBudget(u64),
}
#[cfg(feature = "io-fault-tests")]
mod active {
    use super::IoPoint;
    use std::{cell::RefCell, io};

    /// One operating-system error to deliver when the named operation is reached.
    /// Used by: `with_io_faults`, `storage_faults::fault`.
    #[derive(Clone, Debug)]
    pub struct IoFault {
        /// Operation interrupted once.
        /// Used by: `faults::active::check`.
        pub point: IoPoint,
        /// Words delivered in the underlying I/O error.
        /// Used by: `faults::active::check`.
        pub message: String,
    }
    thread_local! {static FAULTS:RefCell<Vec<IoFault>>=const{RefCell::new(Vec::new())};}

    struct Restore(Vec<IoFault>);
    impl Drop for Restore {
        fn drop(&mut self) {
            FAULTS.set(std::mem::take(&mut self.0));
        }
    }
    /// Runs normal public operations with the requested faults on the current thread.
    /// Nested calls and unwinding restore the preceding fault scope.
    /// Used by: `storage_faults::interrupted_create`.
    pub fn with_io_faults<T>(faults: Vec<IoFault>, run: impl FnOnce() -> T) -> T {
        let _restore = Restore(FAULTS.replace(faults));
        run()
    }
    pub(super) fn check(mut matches: impl FnMut(&mut IoPoint) -> bool) -> io::Result<()> {
        FAULTS.with_borrow_mut(|faults| {
            let index = faults.iter_mut().position(|f| matches(&mut f.point));
            index.map_or(Ok(()), |i| Err(io::Error::other(faults.remove(i).message)))
        })
    }
}
#[cfg(feature = "io-fault-tests")]
pub use active::{IoFault, with_io_faults};

#[cfg(feature = "io-fault-tests")]
pub(crate) fn at(point: IoPoint) -> io::Result<()> {
    active::check(|candidate| *candidate == point)
}
#[cfg(feature = "io-fault-tests")]
pub(crate) fn reading(start: u64, length: u64) -> io::Result<()> {
    let range = start..start.saturating_add(length);
    active::check(|point| {
        if let IoPoint::ReadBudget(left) = point {
            let exceeded = length > *left;
            *left = left.saturating_sub(length);
            return exceeded;
        }
        matches!(point, IoPoint::ReadAt(byte) if range.contains(byte))
    })
}

#[cfg(not(feature = "io-fault-tests"))]
#[allow(
    clippy::unnecessary_wraps,
    reason = "The production build has no fault state and shares the caller's I/O result type."
)]
pub(crate) const fn at(_point: IoPoint) -> io::Result<()> {
    Ok(())
}
#[cfg(not(feature = "io-fault-tests"))]
#[allow(
    clippy::unnecessary_wraps,
    reason = "The production build has no fault state and shares the caller's I/O result type."
)]
pub(crate) const fn reading(_start: u64, _length: u64) -> io::Result<()> {
    Ok(())
}
