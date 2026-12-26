//! Show a provisional resize. The gesture counts as changed only after the preview succeeds.
use super::{CANCEL_PENDING, Caret, Editor, Plan, View, geometry, make, ok, remap_caret};

impl Editor<'_> {
    pub fn preview_resize(&mut self, v: View, p: (i64, i64)) -> Result<(), String> {
        if self
            .flow
            .as_ref()
            .is_some_and(crate::book::FlowHost::uninstalled)
        {
            return Err("Publish the linked edit before resizing".into());
        }
        let Some(g) = self.resizing.as_mut() else {
            return Ok(());
        };
        if g.cancelling {
            return Err(CANCEL_PENDING.into());
        }
        let (frames, changed) = geometry::drag(g, &mut self.tools, v, p)?;
        let plan = make(frames, !self.magazine)?;
        if let Some(proxy) = &mut self.proxy {
            preview_title(proxy, plan)?;
            proxy.tools.guides = self.tools.guides;
            g.changed = changed;
            return Ok(());
        }
        if let Some(host) = &mut self.flow {
            let mut text = host.template.clone();
            let change = ok(self.story.preview(&self.story.stamp(), []))?;
            Self::snapshot_version(&plan, change.proposed(), &mut text)?;
            #[cfg(test)]
            crate::editor::resize_fault::stop(crate::editor::resize_fault::Fault::Measure)?;
            let trial = ok(self.story.reflow(&change, &self.font))?;
            let range = (g.selection.0.source, g.selection.1.source);
            let (preview, stage) = host.project_preview(text, &trial, (range, g.selection))?;
            let sel = preview.selection;
            #[cfg(test)]
            crate::editor::resize_fault::stop(crate::editor::resize_fault::Fault::Preview)?;
            let hosts = g.hosts.as_mut().ok_or("Missing resize basis")?;
            ok(hosts.show(&mut self.story, preview.story))?;
            host.show_preview(stage);
            self.slots = preview.slots;
            self.plan = preview.plan;
            self.selection = sel;
            self.preferred = sel.1.point.x;
            g.changed = changed;
            return Ok(());
        }
        let placed = ok(self.story.place(&self.story.stamp(), &plan, &self.font))?;
        if let Some(pos) = placed.remainder() {
            return Err(match pos.0 {
                0 => "The headline needs more room.",
                _ => "The body text needs more room.",
            }
            .into());
        }
        let lookup = |c: Caret| -> Result<Caret, String> {
            let stops = ok(placed.carets(c.source))?;
            remap_caret(&stops, c)
        };
        let sel = (lookup(g.selection.0)?, lookup(g.selection.1)?);
        self.plan = plan;
        self.selection = sel;
        self.preferred = sel.1.point.x;
        g.changed = changed;
        Ok(())
    }
}
fn preview_title(proxy: &mut Editor<'_>, plan: Plan<'static>) -> Result<(), String> {
    let old = std::mem::replace(&mut proxy.plan, plan);
    if let Err(reason) = proxy.title_size(None) {
        proxy.plan = old;
        return Err(reason);
    }
    Ok(())
}
