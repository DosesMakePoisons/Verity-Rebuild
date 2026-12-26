//! Recheck the captured target, compose the prints and install
//! them as one trial, or refuse with a reason the dialog can correct or must stop on.
use super::target::Target;
#[cfg(test)]
use super::target::{self, Intent};
#[cfg(not(test))]
use super::typeset;
use super::{Book, Editor, Model, Placement, R, decode};
#[cfg(test)]
use super::{controls, regression};

pub(super) enum Outcome {
    Unchanged,
    Installed(bool),
}
pub(super) enum Refusal {
    Correct(String),
    Stop(String),
}
impl From<String> for Refusal {
    fn from(reason: String) -> Self {
        Self::Correct(reason)
    }
}

impl<'a> Book<'a> {
    pub(super) fn submit(
        &mut self,
        e: &Editor<'a>,
        target: &Target,
        model: &Model,
    ) -> Result<Outcome, Refusal> {
        target.verify(self, e).map_err(Refusal::Stop)?;
        if target.unchanged(model) {
            return Ok(Outcome::Unchanged);
        }
        #[cfg(test)]
        let prints = controls::prints(model)?;
        #[cfg(not(test))]
        let prints = typeset::compose(model)?;
        if prints.is_empty() {
            return Err(Refusal::Correct("The insert produced no pages.".into()));
        }
        let pictures = prints
            .into_iter()
            .map(|p| Ok((decode(&p.png)?, p)))
            .collect::<R<Vec<_>>>()?;
        self.publish(e).map_err(Refusal::Stop)?;
        #[cfg(test)]
        regression::page_baseline::after_input(self, e)?;
        // No product code can change the book between settlement and trial entry.
        #[cfg(test)]
        regression::page_baseline::before_change(self, e)?;
        target.verify(self, e).map_err(Refusal::Stop)?;
        if model.kind == "Table"
            && model.placement == Placement::AfterContents
            && pictures.len() > 1
        {
            target.verify_alternate(self).map_err(Refusal::Stop)?;
        }
        let alternate = model.alternate(self, target.group(), pictures.len())?;
        self.install_trial(e, (model.clone(), target.group().to_owned()), pictures)?;
        Ok(Outcome::Installed(alternate))
    }
}

#[cfg(test)]
impl<'a> Book<'a> {
    pub(in crate::book) fn install(
        &mut self,
        e: &Editor<'a>,
        model: Model,
        group: String,
    ) -> R<()> {
        self.direct(e, model, Intent::New(group))
    }
    pub(in crate::book) fn edit_group(
        &mut self,
        e: &Editor<'a>,
        model: Model,
        group: String,
    ) -> R<()> {
        self.direct(e, model, Intent::Edit(group))
    }
    fn direct(&mut self, e: &Editor<'a>, model: Model, intent: Intent) -> R<()> {
        let target = Target::capture(self, target::requested(self, e, false)?, intent)?;
        self.submit(e, &target, &model)
            .map(drop)
            .map_err(|r| match r {
                Refusal::Correct(reason) | Refusal::Stop(reason) => reason,
            })
    }
}
