//! The search's three limits and its count of work (decision 36; the task list, section 4.4).
//!
//! Work is counted, never timed, so two machines stop at the same point. The limit on work
//! is the request's; the limits on pieces and on candidates kept are the program's, and
//! provisional. First fit counts its work and no limit stops it (reading 2).
//!
//! Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.

/// The most pieces the whole-paragraph search takes; first fit takes any number.
///
/// Used by: `search/whole_paragraph.rs`.
pub(crate) const MOST_PIECES: usize = 100_000;
/// The most candidates one try may keep.
const MOST_CANDIDATES: usize = 50_000;

/// A count of work done, in units: one for each end walked, one more for each piece a tab's
/// scan reads, one for each comparison of two candidates, and one for each try after the
/// first.
///
/// Used by: `Budget`, `search/first_fit.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Work {
    done: u64,
}

impl Work {
    /// No work done yet.
    ///
    /// Used by: `Budget::new`, `search/first_fit.rs`.
    pub(crate) fn new() -> Self {
        Self { done: 0 }
    }

    /// Counts `units` more units of work. The count stops at 2^64 - 1, which first fit can
    /// reach only on a paragraph of millions of pieces with tabs; the builder's reading, since
    /// no limit stops first fit and no refusal is ruled for it.
    ///
    /// Used by: `Budget::count`, `search/first_fit.rs`.
    pub(crate) fn count(&mut self, units: u64) {
        self.done = self.done.saturating_add(units);
    }

    /// The work done so far.
    ///
    /// Used by: `Budget`, `search/first_fit.rs`.
    pub(crate) fn done(self) -> u64 {
        self.done
    }
}

/// The whole-paragraph search went past a limit.
///
/// Used by: `Budget`, `search/whole_paragraph.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OutOfBudget;

/// What the whole-paragraph search has used: its work over all its tries, held to the
/// request's limit, and the candidates kept in the present try.
///
/// Used by: `search/whole_paragraph.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Budget {
    work: Work,
    most_work: u64,
    kept: usize,
}

impl Budget {
    /// Nothing used yet, with a limit of `most_work` units of work.
    ///
    /// Used by: `search/whole_paragraph.rs`.
    pub(crate) fn new(most_work: u64) -> Self {
        Self {
            work: Work::new(),
            most_work,
            kept: 0,
        }
    }

    /// Begins try number `attempt`, counted from nought. It keeps one candidate, at the
    /// paragraph's start. Every try after the first costs one unit of work (decision 36).
    ///
    /// # Errors
    ///
    /// `OutOfBudget` when that unit passes the limit.
    ///
    /// Used by: `search/whole_paragraph.rs`.
    pub(crate) fn open_try(&mut self, attempt: usize) -> Result<(), OutOfBudget> {
        self.kept = 1;
        self.count(u64::from(attempt > 0))
    }

    /// Counts `units` more units of work. A search that ends on exactly the limit has kept
    /// within it.
    ///
    /// # Errors
    ///
    /// `OutOfBudget` when the work done passes the limit.
    ///
    /// Used by: `Budget::open_try`, `search/whole_paragraph.rs`.
    pub(crate) fn count(&mut self, units: u64) -> Result<(), OutOfBudget> {
        self.work.count(units);
        if self.work.done() > self.most_work {
            return Err(OutOfBudget);
        }
        Ok(())
    }

    /// Counts one more candidate kept in this try. One that replaces another at its key is
    /// not counted again.
    ///
    /// # Errors
    ///
    /// `OutOfBudget` past 50,000 candidates.
    ///
    /// Used by: `search/whole_paragraph.rs`.
    pub(crate) fn keep_candidate(&mut self) -> Result<(), OutOfBudget> {
        self.kept = self.kept.saturating_add(1);
        if self.kept > MOST_CANDIDATES {
            return Err(OutOfBudget);
        }
        Ok(())
    }

    /// The work done so far.
    ///
    /// Used by: `search/whole_paragraph.rs`.
    pub(crate) fn done(&self) -> u64 {
        self.work.done()
    }
}
