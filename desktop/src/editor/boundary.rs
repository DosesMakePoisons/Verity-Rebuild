//! One provisional edit. The prior plan is already on the Undo stack.
//! Retain only the displaced branch, host binding and editor context.
use super::*;
use crate::book::FlowHost;
#[cfg(test)]
use crate::book::Text;
#[cfg(test)]
use crate::editing::interruption::{Point as Stop, at};

#[derive(PartialEq, Eq)]
pub(crate) struct Context {
    selection: Selection,
    preferred: Length,
    page: Identity,
    pending: Option<Ink>,
    magazine: bool,
    cached: [usize; 2],
}

impl<'a> Editor<'a> {
    pub(crate) fn edit_context(&self) -> Result<Context, String> {
        if self.proxy.is_some() || self.resizing.is_some() || self.tools.adjusting() {
            return Err("Another editor operation is active".into());
        }
        Ok(self.context())
    }

    pub(super) fn context(&self) -> Context {
        Context {
            magazine: self.magazine,
            selection: self.selection,
            preferred: self.preferred,
            page: self.page,
            pending: self.pending,
            cached: self.cached.each_ref().map(|c| c.get()),
        }
    }

    #[cfg(test)]
    pub(crate) fn private_editor(
        &self,
        cap: &'a Capture,
        text: &Text,
        binding: &Binding,
    ) -> Result<Self, String> {
        let context = self.edit_context()?;
        let mut copy = Self::restore_bound(cap, text, binding, self.indent)?;
        let [past, future] = self.entire_history(text)?;
        copy.import_steps((cap, binding), past, future)?;
        copy.reserve_fragments(self.fragment_floor());
        copy.revision = self.revision;
        copy.cached = self.cached.clone();
        copy.magazine = self.magazine;
        copy.camera = self.camera;
        copy.tools = self.tools.clone();
        copy.selection = self.selection;
        copy.preferred = self.preferred;
        copy.page = self.page;
        copy.pending = self.pending;
        copy.current()?;
        let read = |e: &Editor| -> Result<Text, String> {
            let mut result = text.clone();
            e.snapshot(&mut result)?;
            Ok(result)
        };
        if read(self)? != *text
            || read(&copy)? != *text
            || copy.binding() != self.binding()
            || copy.slots != self.slots
            || copy.edit_context()? != context
            || copy.fragment_floor() != self.fragment_floor()
            || copy.entire_history(text)? != self.entire_history(text)?
        {
            return Err("Cannot reproduce accepted editor boundary".into());
        }
        Ok(copy)
    }

    // Zero actions. Measure the editor's existing draft, including its
    // native runs and origins. Neither accept nor record participates.
    pub(crate) fn remeasure_draft(&mut self, mut host: FlowHost<'a>) -> Result<Context, String> {
        let change = ok(self.story.preview(&self.story.stamp(), []))?;
        let mut text = host.template.clone();
        Self::snapshot_version(&self.plan, change.proposed(), &mut text);
        let trial = ok(self.story.reflow(&change, &self.font))?;
        let range = (self.selection.0.source, self.selection.1.source);
        let preview = host.preview(text, &trial, (range, self.selection))?;
        let same = |old: Caret, new: Caret| old.source == new.source && old.frame == new.frame;
        if !same(self.selection.0, preview.selection.0)
            || !same(self.selection.1, preview.selection.1)
            || host.growth() != self.page_step(false)
        {
            return Err("Changed continuation or selection during measurement".into());
        }
        host.reserve_draft()?;
        #[cfg(test)]
        at(Stop::Remeasure)?;
        let prior = self
            .flow
            .as_mut()
            .and_then(|old| old.prior.get_mut().as_mut())
            .ok_or("Missing prior editor")?;
        ok(self.story.bind_pending(&mut prior.group, preview.story))?;
        self.slots = preview.slots;
        self.plan = preview.plan;
        self.restore_selection(preview.selection);
        host.mark_committed(self.story.stamp(), self.revision);
        if let Some(previous) = &mut self.flow {
            host.prior = std::mem::take(&mut previous.prior);
        }
        self.flow = Some(host);
        Ok(self.context())
    }
}

#[cfg(test)]
impl<'a> Editor<'a> {
    // Negative control. Change history alone, without changing the stamp.
    pub(crate) fn with_missing_step(
        &mut self,
        run: impl FnOnce(&mut Editor<'a>) -> Result<(), String>,
    ) -> Result<(), String> {
        let step = self.undo.pop().ok_or("Missing Undo control")?;
        let result = run(self);
        self.undo.push(step);
        result
    }
}

// Exercise both settings without changing the publication constructors.
#[cfg(test)]
impl Editor<'_> {
    pub(crate) fn flip_publication_mode(&mut self) {
        self.magazine = !self.magazine;
    }
}

pub(crate) struct Prior<'a> {
    pub(super) context: Context,
    pub(super) group: verity_door::story::Pending<'a>,
    pub(super) revision: u64,
    pub(super) redo: Vec<Step>,
    pub(super) slots: Vec<Identity>,
}

impl Editor<'_> {
    pub(crate) fn withdraw_linked(&mut self) -> Result<(), String> {
        let host = self.flow.as_mut().ok_or("Missing linked editor")?;
        let prior = host
            .prior
            .get_mut()
            .as_mut()
            .ok_or("Missing previous edit")?;
        if prior.revision.checked_add(1) != Some(self.revision) || !self.redo.is_empty() {
            return Err("Changed history".into());
        }
        let Some(Step::Scaled(plan, _, _)) = self.undo.last_mut() else {
            return Err("Missing previous plan".into());
        };
        ok(self.story.withdraw_pending(&mut prior.group))?;
        std::mem::swap(plan, &mut self.plan);
        self.undo.pop();
        self.redo = std::mem::take(&mut prior.redo);
        self.slots = std::mem::take(&mut prior.slots);
        self.revision = prior.revision;
        self.selection = prior.context.selection;
        self.page = prior.context.page;
        self.preferred = prior.context.preferred;
        self.pending = prior.context.pending;
        self.cached = prior.context.cached.map(std::cell::Cell::new);
        self.flow = None;
        Ok(())
    }
}
