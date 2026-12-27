//! Rebuild an editor from stored story text over a page binding. A placement
//! that leaves a remainder is refused and no editor is returned.
use super::binding::{Binding, restore_actions};
use super::publication::restore_plan;
use super::tools::Tools;
use super::{Editor, ok};
use crate::{
    book::Text,
    font::Fonts,
    publication_format::{IndentSteps, PublicationFormat},
};
use std::num::NonZeroU32;
#[cfg(test)]
use verity_door::story::Identity;
use verity_door::{
    Capture,
    story::{
        Story,
        measure::Length,
        placement::{Plan, Point},
    },
};
use verity_window::{Camera, Interaction};

impl<'a> Editor<'a> {
    /// Temporary measurement without native artwork slots.
    pub fn restore(cap: &'a Capture, t: &Text) -> Result<Self, String> {
        let binding = Binding::temporary(cap, t)?;
        Self::restore_bound(cap, t, &binding, PublicationFormat::BUILT_IN.indent)
    }
    // An invalid binding or story is an error. Only a measured remainder
    // means the proposed contents rows do not fit this frame.
    pub(crate) fn contents_fit(cap: &'a Capture, t: &Text) -> Result<bool, String> {
        let binding = Binding::temporary(cap, t)?;
        let (story, plan) = prepare_story(cap, t, &binding)?;
        let font = Fonts::load()?;
        let ui = ok(Interaction::new(&story, &plan, &font))?;
        Ok(ui.layout().remainder().is_none())
    }

    #[cfg(test)]
    pub(super) fn restore_for(
        cap: &'a Capture,
        t: &Text,
        slot: impl Fn(usize) -> Result<Identity, String>,
    ) -> Result<Self, String> {
        let binding = Binding::new(
            cap.publication_base(),
            (0..t.frames.len()).map(slot).collect::<Result<_, _>>()?,
        )?;
        Self::restore_bound(cap, t, &binding, PublicationFormat::BUILT_IN.indent)
    }
    pub(crate) fn restore_bound(
        cap: &'a Capture,
        t: &Text,
        binding: &Binding,
        indent: IndentSteps,
    ) -> Result<Self, String> {
        let (story, plan) = prepare_story(cap, t, binding)?;
        let font = Fonts::load()?;
        let ui = ok(Interaction::new(&story, &plan, &font))?;
        if ui.layout().remainder().is_some() {
            return Err(format!("Overflow at {:?}", ui.layout().remainder()));
        }
        let first = ui.focus();
        drop(ui);
        Ok(Editor {
            flow: None,
            slots: binding.slots.clone(),
            story,
            font,
            pending: None,
            plan,
            page: binding.page(0)?,
            camera: Camera {
                size: crate::paper::SIZE,
                step: NonZeroU32::MIN,
                origin: Point::new(Length::ZERO, Length::ZERO),
            },
            magazine: true,
            indent,
            preferred: first.point.x,
            selection: (first, first),
            tools: Tools::default(),
            proxy: None,
            resizing: None,
            revision: 0,
            cached: Default::default(),
            undo: vec![],
            redo: vec![],
        })
    }
}
fn prepare_story<'a>(
    cap: &'a Capture,
    t: &Text,
    binding: &Binding,
) -> Result<(Story<'a>, Plan<'static>), String> {
    let slot = |i| binding.page(i);
    let plan = restore_plan(t, slot)?;
    let mut story = ok(cap.publication_story(
        binding.doc.clone(),
        binding.docket,
        &t.paragraphs
            .iter()
            .map(|p| p.text.as_str())
            .collect::<String>(),
    ))?;
    let actions = restore_actions(t)?;
    let edit = ok(story.preview(&story.stamp(), actions))?;
    ok(story.accept(edit))?;
    Ok((story, plan))
}
