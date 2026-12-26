//! A refusal owns its evidence until acceptance. The caller supplies opaque
//! publication and editor identities. No document or editor is constructed here.
use super::permission::Reason;
use std::sync::Arc;

/// Identifies one in-memory refusal, even if a later edit has identical evidence.
/// Keeping the allocation alive prevents reuse while a receipt is outstanding.
pub(crate) struct Receipt(Arc<()>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    Unadopted,
    Partial,
    Uncertain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Work {
    Clean,
    Ordinary,
    Stopped(Scope),
}

pub(crate) fn work(scope: Option<Scope>, changed: bool) -> Work {
    match (scope, changed) {
        (Some(scope), _) => Work::Stopped(scope),
        (None, true) => Work::Ordinary,
        (None, false) => Work::Clean,
    }
}

pub(crate) struct Draft<T> {
    pub(crate) evidence: T,
    words: Result<String, String>,
}
impl<T> Draft<T> {
    pub(crate) fn words(&self) -> &str {
        self.words.as_deref().unwrap_or("Story unavailable")
    }
    pub(crate) fn new(evidence: T, words: Result<String, String>) -> Self {
        Self { evidence, words }
    }
}

pub(crate) enum Composition<'a> {
    Preedit(&'a str),
    Commit(&'a str),
}

#[derive(Default)]
pub(crate) struct Feedback {
    pub(crate) changed_target: bool,
    pub(crate) add_refused: bool,
    pub(crate) copied: bool,
    pub(crate) composed: String,
    pub(crate) preedit: String,
}
impl Feedback {
    pub(crate) fn has_composition(&self) -> bool {
        !self.composed.is_empty() || !self.preedit.is_empty()
    }
    pub(crate) fn update(&mut self, event: Composition) {
        match event {
            Composition::Preedit(s) => self.preedit = s.into(),
            Composition::Commit(s) => {
                self.preedit.clear();
                self.composed.push_str(s);
            }
        }
    }
    // The exclusive borrow ties acknowledgement to the exact synchronous
    // request. Neither the draft nor uninserted text is consumed on error.
    pub(crate) fn retrieve<T>(
        &mut self,
        drafts: &[Draft<T>],
        deliver: impl FnOnce(&str) -> Result<(), String>,
    ) -> Result<(), String> {
        if self.has_composition() {
            deliver(&format!("{}{}", self.composed, self.preedit))?;
            self.composed.clear();
            self.preedit.clear();
        } else {
            let words = drafts
                .iter()
                .map(|d| d.words.as_deref().map_err(Clone::clone))
                .collect::<Result<Vec<_>, _>>()?;
            deliver(&words.join("\r\n\r\n"))?;
        }
        self.copied = true;
        Ok(())
    }
}

pub(crate) struct Refusal<B, T> {
    identity: Arc<()>,
    accepted: B,
    drafts: Vec<Draft<T>>,
    pub(crate) cause: String,
    feedback: Feedback,
}
impl<B: PartialEq, T> Refusal<B, T> {
    pub(crate) fn new(accepted: B, drafts: Vec<Draft<T>>, cause: &str) -> Self {
        Self {
            identity: Arc::new(()),
            accepted,
            drafts,
            cause: cause.into(),
            feedback: Feedback::default(),
        }
    }
    pub(super) fn receipt(&self) -> Receipt {
        Receipt(Arc::clone(&self.identity))
    }
    pub(crate) fn install(self, slot: &mut Option<Self>) -> Receipt {
        let receipt = self.receipt();
        *slot = Some(self);
        receipt
    }
    pub(super) fn withdraw(slot: &mut Option<Self>, receipt: Option<&Receipt>) {
        if let Some(receipt) = receipt {
            slot.take_if(|r| Arc::ptr_eq(&r.identity, &receipt.0));
        }
    }
    pub(crate) fn drafts(&self) -> &[Draft<T>] {
        &self.drafts
    }
    pub(crate) fn feedback(&self) -> &Feedback {
        &self.feedback
    }
    pub(crate) fn note_add(&mut self) {
        self.feedback.add_refused = true;
    }
    pub(crate) fn update(&mut self, event: Composition) {
        self.feedback.update(event);
    }
    pub(crate) fn retrieve(
        &mut self,
        deliver: impl FnOnce(&str) -> Result<(), String>,
    ) -> Result<(), String> {
        self.feedback.retrieve(&self.drafts, deliver)
    }
    pub(crate) fn retry(
        &self,
        basis: &B,
        matches: impl FnOnce(&[Draft<T>]) -> bool,
    ) -> Result<(), Reason> {
        if self.feedback.has_composition() {
            return Err(Reason::Composition);
        }
        if basis != &self.accepted || !matches(&self.drafts) {
            return Err(Reason::Changed);
        }
        Ok(())
    }
    pub(crate) fn note_changed_target(&mut self) {
        self.feedback.changed_target = true;
    }
}
