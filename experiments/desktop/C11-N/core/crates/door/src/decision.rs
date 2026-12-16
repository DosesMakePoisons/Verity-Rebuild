//! Keep only the answers a host actually uses to decide an edit.
//! Used by: native callers checking a proposal against a fresh capture.

use super::{
    Answer, Capture, DocketCount, DocketUsers, Facts, Question, ReadError, Replay, Revision, Scope,
};
use verity_document::{Identity, Refusal};

/// A dependency identifies a question at the decision's exact base. Lists depend
/// on complete membership and author order, even when the caller used only one
/// row. Zero matches records absence for the given subjects and scope.
/// Used by: hosts inspecting a decision after releasing the read state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// Project title at the base revision.
    /// Used by: title-based decisions.
    Title,
    /// Positions of these pages in project order.
    /// Used by: page selection.
    Places(Vec<Identity>),
    /// Ordered users of these formats, including any with no users.
    /// Used by: edits that depend on the whole selection.
    FormatUsers {
        /// Scope in which the result was exhaustive.
        complete_in: Scope,
        /// Requested formats, including repetitions and unused definitions.
        formats: Vec<Identity>,
        /// Number of rows in the ordered result. Zero records absence.
        matches: usize,
    },
    /// Only the number was returned. No order or identities were observed.
    /// Used by: edits based on a summary.
    FormatCount {
        /// Scope in which the result was exhaustive.
        complete_in: Scope,
        /// Requested formats, including repetitions and unused definitions.
        formats: Vec<Identity>,
        /// Distinct pages in the selected scope.
        count: usize,
    },
    /// Ordered import paths in the project, independent of payload availability.
    /// Used by: provenance decisions.
    AssetSources {
        /// Requested project assets, including those without paths.
        assets: Vec<Identity>,
        /// Number of rows in the ordered result. Zero records absence.
        matches: usize,
    },
    /// SHA-256 of the supplied bytes. No project identity or live path is implied.
    /// Used by: hosts retaining the corresponding immutable outside input.
    Outside([u8; 32]),
}

/// Owned evidence for a trusted host. Holds no capture, grant or file.
/// Browsing never adds an input. Checking a decision gives no authority to write.
/// Used by: hosts preparing an edit without retaining the entire project.
#[derive(Clone, Debug)]
pub struct Decision {
    base: Revision,
    inputs: Vec<Input>,
}

impl Capture {
    /// Start with no dependencies at an explicitly chosen complete revision.
    ///
    /// # Errors
    /// Refuses a different revision or incomplete replay.
    /// Used by: hosts separating inspection from decisions.
    pub fn decision(&self, base: Revision) -> Result<Decision, ReadError> {
        self.check_read(base, Replay::Complete)?;
        Ok(Decision {
            base,
            inputs: Vec::new(),
        })
    }
}

impl Decision {
    /// The exact project and applied seal required by this decision.
    /// Used by: hosts carrying the expected revision to a later write.
    pub fn base(&self) -> Revision {
        self.base
    }

    /// The inputs explicitly used, in the order given.
    /// Used by: callers reviewing why a change was proposed.
    pub fn inputs(&self) -> &[Input] {
        &self.inputs
    }

    /// Check against a host-supplied current capture. No file is reopened.
    /// The writer must still check the base at publication.
    ///
    /// # Errors
    /// Any change, even an unrelated rename, or incomplete replay refuses.
    /// Used by: hosts checking a proposal and adding evidence.
    pub fn check(&self, current: &Capture) -> Result<(), ReadError> {
        current.check_read(self.base, Replay::Complete)
    }

    /// Depend on the answer as a whole, without copying its result rows.
    ///
    /// # Errors
    /// Refuses a different revision, incomplete replay or inconsistent answer.
    /// Used by: trusted callers deciding from project reads.
    pub fn use_answer(&mut self, answer: &Answer<'_>) -> Result<(), ReadError> {
        self.check(answer.capture())?;
        let input = match (answer.question(), answer.facts()) {
            (Question::Title, Facts::Title(_)) => Input::Title,
            (Question::Locate(pages), Facts::Places(_)) => Input::Places(pages.to_vec()),
            (Question::FormatUsers(formats), Facts::Users(users)) => Input::FormatUsers {
                complete_in: Scope::Project,
                formats: formats.to_vec(),
                matches: users.len(),
            },
            (Question::CountFormatUsers(formats), Facts::UserCount(count)) => Input::FormatCount {
                complete_in: Scope::Project,
                formats: formats.to_vec(),
                count: *count,
            },
            (Question::AssetSources(assets), Facts::Sources(paths)) => Input::AssetSources {
                assets: assets.to_vec(),
                matches: paths.len(),
            },
            _ => return Err(ReadError::Document(Refusal::WorkingFault)),
        };
        self.inputs.push(input);
        Ok(())
    }

    /// Depend on ordered membership only where this answer is complete.
    ///
    /// # Errors
    /// Refuses a different revision or incomplete replay.
    /// Used by: hosts accepting a restricted listing.
    pub fn use_users(&mut self, answer: &DocketUsers<'_>) -> Result<(), ReadError> {
        self.check(answer.source())?;
        self.inputs.push(Input::FormatUsers {
            complete_in: answer.complete_in(),
            formats: answer.subjects().to_vec(),
            matches: answer.users().len(),
        });
        Ok(())
    }

    /// Depend on the count within the grant, even when it is zero.
    ///
    /// # Errors
    /// Refuses a different revision or incomplete replay.
    /// Used by: hosts accepting a restricted summary.
    pub fn use_count(&mut self, answer: &DocketCount<'_>) -> Result<(), ReadError> {
        self.check(answer.source())?;
        self.inputs.push(Input::FormatCount {
            complete_in: answer.complete_in(),
            formats: answer.subjects().to_vec(),
            count: answer.count(),
        });
        Ok(())
    }

    /// Name the supplied bytes by content. The host retains the actual input.
    /// Used by: importers and recognition tools working from an immutable snapshot.
    pub fn use_outside(&mut self, bytes: &[u8]) {
        self.inputs
            .push(Input::Outside(verity_record::fingerprint(bytes)));
    }
}
