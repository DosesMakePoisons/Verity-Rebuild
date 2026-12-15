//! Retain exact project changes without copying unchanged strings per edit.
//! Used by: Group and Member.
use std::sync::{Arc, OnceLock};
use verity_document::{Identity, Own, ProjectFacts, Write};

#[derive(Debug, PartialEq, Eq)]
struct Fields {
    title: Arc<str>,
    author: Arc<str>,
    language: Arc<str>,
}

impl Fields {
    /// Reuse an equal value in the preceding version of the same field.
    /// Used by: capture.
    fn from_facts(facts: &ProjectFacts, prior: Option<&Self>) -> Arc<Self> {
        let ProjectFacts {
            title,
            author,
            language,
        } = facts;
        Arc::new(Self {
            title: share(title, prior.map(|v| &v.title)),
            author: share(author, prior.map(|v| &v.author)),
            language: share(language, prior.map(|v| &v.language)),
        })
    }

    /// Used by: capture.
    fn matches(&self, facts: &ProjectFacts) -> bool {
        let ProjectFacts {
            title,
            author,
            language,
        } = facts;
        self.title.as_ref() == title
            && self.author.as_ref() == author
            && self.language.as_ref() == language
    }

    /// Used by: expansion for a caller borrowing a Document write.
    fn own(&self) -> Own {
        Own::Project(ProjectFacts {
            title: self.title.to_string(),
            author: self.author.to_string(),
            language: self.language.to_string(),
        })
    }
}

/// Used by: `Fields::from_facts`.
fn share(value: &str, prior: Option<&Arc<str>>) -> Arc<str> {
    match prior {
        Some(text) if text.as_ref() == value => Arc::clone(text),
        _ => Arc::from(value),
    }
}

/// One previous project state suffices even across edits to other rows.
/// Used by: Group.
#[derive(Default)]
pub(super) struct ProjectText(Option<Arc<Fields>>);

impl ProjectText {
    /// Internal compression applies only to an exact, single project replacement.
    /// Used by: `Group::record`.
    pub(super) fn capture(&mut self, writes: Vec<Write>) -> Evidence {
        let [
            Write::Own {
                id: Identity::PROJECT,
                earlier: Own::Project(before),
                new: Own::Project(after),
            },
        ] = writes.as_slice()
        else {
            return Evidence::Direct(writes);
        };
        let earlier = self
            .0
            .take()
            .filter(|old| old.matches(before))
            .unwrap_or_else(|| Fields::from_facts(before, None));
        let new = Fields::from_facts(after, Some(&earlier));
        self.0 = Some(Arc::clone(&new));
        Evidence::Project(ProjectWrite {
            earlier,
            new,
            expanded: OnceLock::new(),
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Evidence {
    Direct(Vec<Write>),
    Project(ProjectWrite),
}

#[derive(Debug)]
pub(super) struct ProjectWrite {
    earlier: Arc<Fields>,
    new: Arc<Fields>,
    expanded: OnceLock<Box<Write>>,
}

/// Reading a member must never change its equality with a rebuilt member.
/// Used by: full proposal selection.
impl PartialEq for ProjectWrite {
    fn eq(&self, other: &Self) -> bool {
        self.earlier == other.earlier && self.new == other.new
    }
}
impl Eq for ProjectWrite {}

impl ProjectWrite {
    /// Used by: `Evidence::slice`.
    fn expand(&self) -> Write {
        Write::Own {
            id: Identity::PROJECT,
            earlier: self.earlier.own(),
            new: self.new.own(),
        }
    }
}

impl Evidence {
    /// Keep the borrowed API stable, including across threads.
    /// Used by: `Member::writes`.
    pub(super) fn slice(&self) -> &[Write] {
        match self {
            Self::Direct(writes) => writes,
            Self::Project(pair) => std::slice::from_ref(
                pair.expanded
                    .get_or_init(|| Box::new(pair.expand()))
                    .as_ref(),
            ),
        }
    }
}

#[cfg(test)]
#[path = "../tests/cases/memory.rs"]
mod tests;
