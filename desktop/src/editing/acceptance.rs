//! Sequence one editor acceptance. The caller checks permission and decides
//! whether to use the resulting review. Storage alone confirms saved pages.
#[cfg(test)]
use super::interruption::{Point, at};
use super::pending::{Receipt, Refusal};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pass {
    First,
    Final,
}

pub(crate) trait Session {
    type Review: Default;
    fn flow(&mut self) -> Result<bool, String>;
    fn sync(&mut self, pass: Pass) -> Result<bool, String>;
    fn remember(&mut self, cause: &str) -> Option<Receipt>;
    fn clear(&mut self);
    fn text_history(&mut self, changed: bool);
    fn refresh_positions(&mut self) -> Result<(), String>;
    fn invalidate_shared_text(&mut self);
    fn drain_previews(&mut self);
    fn gesture_active(&self) -> bool;
    // Capturing a change also marks its new history entry dirty.
    fn capture_artwork(&mut self) -> bool;
    fn discard_destinations(&mut self);
    fn paginate(&mut self);
    fn invalidate_fields(&mut self);
    fn reconcile_dirty(&mut self);
    fn review(&self) -> Self::Review;
}

/// Only a recorded first refusal can supply authority to withdraw evidence.
/// Other errors can still follow partial acceptance.
pub(crate) struct Failure {
    pub(crate) cause: String,
    pub(crate) recorded: Option<Receipt>,
}
impl From<String> for Failure {
    fn from(cause: String) -> Self {
        Self {
            cause,
            recorded: None,
        }
    }
}
impl Failure {
    pub(crate) fn withdraw<B: PartialEq, T>(self, slot: &mut Option<Refusal<B, T>>) -> String {
        Refusal::withdraw(slot, self.recorded.as_ref());
        self.cause
    }
}

pub(crate) fn accept<S: Session>(session: &mut S) -> Result<S::Review, Failure> {
    accept_with(session, |s| {
        s.paginate();
        Ok(())
    })
}

// A reversible candidate must be able to refuse layout before final sync.
// Ordinary input still records a diagnostic and completes publication.
pub(crate) fn accept_with<S: Session>(
    session: &mut S,
    paginate: impl FnOnce(&mut S) -> Result<(), String>,
) -> Result<S::Review, Failure> {
    let flowed = session.flow()?;
    #[cfg(test)]
    at(Point::AfterFlow)?;
    let synced = match session.sync(Pass::First) {
        Ok(changed) => changed,
        Err(cause) if !flowed => {
            let recorded = session.remember(&cause);
            return Err(Failure { cause, recorded });
        }
        Err(cause) => return Err(cause.into()),
    };
    #[cfg(test)]
    at(Point::AfterFirst)?;
    // Preserve the first-sync boundary. Later errors cannot assume that the
    // previous draft still exists or that nothing has been adopted.
    session.clear();
    let changed = synced || flowed;
    session.text_history(changed);
    if changed {
        #[cfg(test)]
        at(Point::Positions)?;
        session.refresh_positions()?;
        #[cfg(test)]
        at(Point::Shared)?;
        session.invalidate_shared_text();
    }
    #[cfg(test)]
    at(Point::Drain)?;
    session.drain_previews();
    #[cfg(test)]
    at(Point::Capture)?;
    let pages_changed = !session.gesture_active() && session.capture_artwork();
    if changed || pages_changed {
        #[cfg(test)]
        at(Point::Destinations)?;
        session.discard_destinations();
        #[cfg(test)]
        at(Point::Paginate)?;
        paginate(session)?;
        session.sync(Pass::Final)?;
        #[cfg(test)]
        at(Point::Fields)?;
        session.invalidate_fields();
    }
    #[cfg(test)]
    at(Point::Dirty)?;
    session.reconcile_dirty();
    Ok(if flowed {
        #[cfg(test)]
        at(Point::Review)?;
        session.review()
    } else {
        S::Review::default()
    })
}
