//! Finish an already accepted input. Live acceptance runs synchronously
//! until interrupted. Only the isolated step tests snapshot every operation. No saved-state authority.
use super::acceptance::{Pass, Session};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    Positions,
    Shared,
    Drain,
    Capture,
    Destinations,
    Paginate,
    Final,
    SecondDrain,
    Fields,
    Dirty,
    Deliver,
    Done,
}
use Next::*;

/// A checkpoint describes the result of the last completed operation, including
/// queued invalidations. A drain must validate the entire queue before mutation.
pub(crate) trait Checked: Session {
    type Basis;
    fn basis(&self) -> Self::Basis;
    fn matches(&self, basis: &Self::Basis) -> bool;
    fn validate_queue(&self) -> Result<(), String>;
    fn queued(&self) -> bool;
}

pub(crate) struct Completion<B> {
    basis: Option<Box<B>>,
    next: Next,
    linked: bool,
    text: bool,
}

impl<B> Completion<B> {
    /// Called once at successful first sync. No yield between retiring the
    /// first refusal, accounting for history and owning the remaining work.
    #[cfg(test)]
    pub(crate) fn accepted(s: &mut impl Checked<Basis = B>, linked: bool, synced: bool) -> Self {
        let mut cursor = Self::begin(s, linked, synced);
        cursor.basis = Some(Box::new(s.basis()));
        cursor
    }

    pub(crate) fn begin(s: &mut impl Checked<Basis = B>, linked: bool, synced: bool) -> Self {
        let text = linked || synced;
        s.clear();
        s.text_history(text);
        Self {
            basis: None,
            next: if text { Positions } else { Drain },
            linked,
            text,
        }
    }

    #[cfg(test)]
    pub(crate) fn next(&self) -> Next {
        self.next
    }

    fn verify(&self, s: &impl Checked<Basis = B>) -> Result<(), String> {
        if self.next == Done || self.basis.as_ref().is_some_and(|basis| !s.matches(basis)) {
            return Err("Cannot verify unfinished input".into());
        }
        Ok(())
    }

    /// A failed position rebuild may drop derived destinations. Authored
    /// changes are never retried here. Final sync must fail before installation.
    pub(crate) fn step(&mut self, s: &mut impl Checked<Basis = B>) -> Result<(), String> {
        self.verify(s)?;
        #[cfg(test)]
        interrupt(self.next)?;
        let next = match self.next {
            Positions => {
                s.refresh_positions()?;
                Shared
            }
            Shared => {
                s.invalidate_shared_text();
                Drain
            }
            Drain | SecondDrain => {
                s.validate_queue()?;
                s.drain_previews();
                self.after_drain(s)
            }
            Capture => self.after_capture(s.capture_artwork()),
            Destinations => {
                s.discard_destinations();
                Paginate
            }
            Paginate => {
                s.paginate();
                Final
            }
            Final => {
                s.sync(Pass::Final)?;
                Self::after_sync(s.queued())
            }
            Fields => {
                s.invalidate_fields();
                Dirty
            }
            Dirty => {
                s.reconcile_dirty();
                Deliver
            }
            Deliver | Done => return Err("No remaining editing operation".into()),
        };
        if self.basis.is_some() {
            self.basis = Some(Box::new(s.basis()));
        }
        self.next = next;
        Ok(())
    }

    fn after_drain(&self, s: &impl Session) -> Next {
        if self.next == SecondDrain {
            Fields
        } else if s.gesture_active() {
            self.after_capture(false)
        } else {
            Capture
        }
    }
    fn after_capture(&self, artwork: bool) -> Next {
        if artwork || self.text {
            Destinations
        } else {
            Dirty
        }
    }
    fn after_sync(queued: bool) -> Next {
        if queued { SecondDrain } else { Fields }
    }

    /// A failed delivery leaves only advisory review to recompute. No review
    /// result or authority to remove a page survives the interrupted call.
    pub(crate) fn finish<S: Checked<Basis = B>>(
        &mut self,
        s: &mut S,
        deliver: impl FnOnce(S::Review) -> Result<S::Review, String>,
    ) -> Result<S::Review, String> {
        while self.next != Deliver {
            self.step(s)?;
        }
        self.verify(s)?;
        if s.queued() {
            return Err("Preview work remains".into());
        }
        let advice = if self.linked {
            #[cfg(test)]
            interrupt(Deliver)?;
            s.review()
        } else {
            S::Review::default()
        };
        let answer = deliver(advice)?;
        self.next = Done;
        Ok(answer)
    }
}

#[cfg(test)]
fn interrupt(next: Next) -> Result<(), String> {
    use super::interruption::{Point as P, at};
    at(match next {
        Positions => P::Positions,
        Shared => P::Shared,
        Drain | SecondDrain => P::Drain,
        Capture => P::Capture,
        Destinations => P::Destinations,
        Paginate => P::Paginate,
        Fields => P::Fields,
        Dirty => P::Dirty,
        Deliver => P::Review,
        Final | Done => return Ok(()),
    })
}
