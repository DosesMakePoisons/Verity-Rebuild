//! Stop one host operation without changing the input or the trial.
use super::*;
use std::cell::Cell;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    Prepare,
    Measure,
    Project,
    Preview,
    Rebuild,
    Adopt,
    BeforeGrowth,
    AfterGrowth,
    Display,
}
thread_local! {
 static FAULT:Cell<Option<Fault>>=const{Cell::new(None)};
 static HITS:Cell<usize>=const{Cell::new(0)};
}
pub(crate) fn arm(f: Option<Fault>) {
    FAULT.set(f);
    HITS.set(0);
}
pub(crate) fn hits() -> usize {
    HITS.get()
}
pub(crate) fn stop(f: Fault) -> Result<(), String> {
    if FAULT.get() == Some(f) {
        HITS.set(hits() + 1);
        return Err(format!("Resize interrupted at {f:?}"));
    }
    Ok(())
}
impl Editor<'_> {
    pub(crate) fn range21(&mut self, reverse: bool) -> Result<(), String> {
        self.show_slot(0)?;
        self.select_all()?;
        if reverse {
            self.selection = (self.selection.1, self.selection.0);
        }
        self.preferred = len(37)?;
        assert_ne!(self.preferred, self.selection.1.point.x);
        Ok(())
    }
    pub(crate) fn state21(&self) -> (Selection, Identity, Length, [usize; 2]) {
        (
            self.selection,
            self.page,
            self.preferred,
            [self.undo.len(), self.redo.len()],
        )
    }
    pub(crate) fn drag21(&mut self) -> Result<(), String> {
        self.begin_transform(0, (0, 1), (0, 0))?;
        self.tools.bypass = true;
        Ok(())
    }
    pub(crate) fn move21(&mut self, dy: i64) -> Result<(), String> {
        self.preview_resize(View::portrait((676, 876)), (0, dy))
    }
}
