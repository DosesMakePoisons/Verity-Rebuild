//! Per-thread controls for running the actual append pipeline under bounded I/O faults.
//! Used by: `append_title`, `append::judge`, `append_io::commit`.
#[derive(Clone, Default, Debug)]
#[cfg_attr(
    not(feature = "io-fault-tests"),
    allow(
        unreachable_pub,
        reason = "The same struct becomes public only for opt-in test instrumentation."
    )
)]
/// Overrides available in instrumented builds.
/// Used by: `with_append_probe`, `append::judge`, `append_io::commit`.
pub struct AppendProbe {
    /// Synchronization callback after writer admission, before inspecting its handle.
    /// Used by: `append_title`.
    #[cfg(feature = "io-fault-tests")]
    pub on_locked: Option<fn(&std::path::Path)>,
    /// Override the single Rec 8 seal-form limit.
    /// Used by: `append::judge`.
    pub record_limit: Option<u64>,
    /// Override the last available journal number.
    /// Used by: `append::judge`.
    pub number_limit: Option<u64>,
    /// Maximum bytes per successful OS write call.
    /// Used by: `append_io::write_bytes`.
    pub write_chunk: Option<usize>,
    /// Simulate a write error at this candidate-relative byte offset.
    /// Used by: `append_io::write_bytes`.
    pub fail_write_after: Option<usize>,
    /// Foreign tail introduced immediately before the length guard.
    /// Used by: `append_io::commit`.
    #[cfg(feature = "io-fault-tests")]
    pub intervening_bytes: Vec<u8>,
}
#[cfg(feature = "io-fault-tests")]
thread_local! {static ACTIVE:std::cell::RefCell<AppendProbe>=std::cell::RefCell::default();}
#[cfg(feature = "io-fault-tests")]
/// Invoke public operations with overrides local to the current thread.
/// Used by: `tests/cases/title_append.rs`.
pub fn with_append_probe<T>(probe: AppendProbe, f: impl FnOnce() -> T) -> T {
    struct Restore(AppendProbe);
    impl Drop for Restore {
        fn drop(&mut self) {
            ACTIVE.set(std::mem::take(&mut self.0));
        }
    }
    let _restore = Restore(ACTIVE.replace(probe));
    f()
}
pub(crate) fn current() -> AppendProbe {
    #[cfg(feature = "io-fault-tests")]
    {
        ACTIVE.with_borrow(Clone::clone)
    }
    #[cfg(not(feature = "io-fault-tests"))]
    {
        AppendProbe::default()
    }
}
