//! Keep the accepted binding and drag together until restoration succeeds.
use super::*;

impl<'a> Editor<'a> {
    pub(in crate::editor) fn trial_removed_slot(&self, slot: usize) -> bool {
        self.resizing
            .as_ref()
            .is_some_and(|g| slot < g.original.frames().len())
    }
    pub(crate) fn cancel_pending(&self) -> bool {
        self.resizing.as_ref().is_some_and(|g| g.cancelling)
    }

    pub(crate) fn frame_conflict(&self) -> bool {
        self.resizing.as_ref().is_some_and(|g| g.conflict)
    }
    pub(crate) fn frame_warning(&self) -> &'static str {
        if self.resizing.as_ref().is_some_and(|g| g.conflict) {
            "The story or its pages changed. Compare and recover layouts (F7). Your work is still open."
        } else {
            CANCEL_PENDING
        }
    }

    pub(crate) fn check_frame_basis(
        &mut self,
        book: Option<&crate::book::Book>,
    ) -> Result<(), String> {
        let Some(g) = &mut self.resizing else {
            return Ok(());
        };
        // An untouched drag displaced no hosts. Older unpublished typing
        // can still own this flow and its own verified recovery checkpoint.
        if !g.hosts.as_ref().is_some_and(|trial| trial.changed()) {
            return Ok(());
        }
        g.conflict = !book.is_some_and(|b| {
            self.flow
                .as_ref()
                .is_some_and(|host| host.can_restore(b, self.revision))
        });
        if g.conflict {
            g.cancelling = true;
            return Err(self.frame_warning().into());
        }
        Ok(())
    }

    pub(crate) fn sync_origin(&self) -> Option<usize> {
        self.flow.as_ref()?.resize_origin()
    }

    pub(crate) fn guard_sync(&self) -> Result<(), String> {
        if self.sync_origin().is_some() {
            return Err("Unsaved resize. Retry Sync (F5).".into());
        }
        Ok(())
    }

    pub(crate) fn guard_cancel(&self) -> Result<(), String> {
        if self.cancel_pending() {
            return Err(self.frame_warning().into());
        }
        Ok(())
    }

    pub(crate) fn resize_changed(&self) -> bool {
        self.resizing.as_ref().is_some_and(|g| g.changed)
    }

    pub(super) fn end_frame(&mut self) -> Option<Gesture<'a>> {
        self.tools.guides = [None, None];
        self.tools.lock = 0;
        self.tools.modal = false;
        self.resizing.take()
    }

    pub(crate) fn return_to_frame(&mut self) -> Result<(), String> {
        if self.cancel_pending() {
            self.restore_frame(true)?;
        }
        Ok(())
    }

    pub(super) fn restore_frame(&mut self, retained: bool) -> Result<(), String> {
        if self.resizing.as_ref().is_some_and(|g| g.conflict) {
            return Err(self.frame_warning().into());
        }
        if let Some(g) = &mut self.resizing {
            g.cancelling = true;
        }
        self.restore_hosts(retained)
            .map_err(|_| CANCEL_PENDING.to_owned())?;
        if let Some(g) = self.end_frame() {
            self.proxy = None;
            self.plan = g.original;
            self.slots = g.slots;
            self.selection = g.selection;
            self.preferred = g.preferred;
            self.page = g.page;
        }
        Ok(())
    }

    fn restore_hosts(&mut self, retained: bool) -> Result<(), String> {
        let Some(trial) = self.resizing.as_mut().and_then(|g| g.hosts.as_mut()) else {
            return Ok(());
        };
        if !trial.changed() {
            return Ok(());
        }
        let host = self.flow.as_mut().ok_or("Missing resize host")?;
        if retained {
            ok(trial.restore(&mut self.story))?;
        } else {
            let original = host.original_hosts()?;
            #[cfg(test)]
            crate::editor::resize_fault::stop(crate::editor::resize_fault::Fault::Adopt)?;
            ok(trial.show(&mut self.story, original))?;
        }
        host.discard();
        Ok(())
    }
}
