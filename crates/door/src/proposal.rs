//! Review whole suggestions by replaying their commands on a fresh private draft.
//! Used by: trusted hosts showing proposed edits before confirmation.

use super::{Capture, Draft, DraftError, Group, Input, Member, Preview, ReadError, group::Opening};
use std::collections::BTreeMap;
use verity_document::{Change, Identity};

/// A contiguous set of members chosen together. The first starts at member one.
/// Used by: hosts attaching labels and prerequisite choices to a preview.
#[derive(Debug, PartialEq, Eq)]
pub struct Choice {
    /// Display text only. Never executed, parsed or used as identity.
    pub label: String,
    /// Last member included, one-based and inclusive.
    pub through: usize,
    /// Earlier one-based choices required even without a direct item reference.
    pub requires: Vec<usize>,
}

/// Member and choice numbers refer to the offer. A raw Document cause uses the rebuilt draft.
/// Used by: hosts explaining why a new private reconstruction is needed.
#[derive(Debug, PartialEq, Eq)]
pub enum ReviewError {
    /// Choices must cover the group once, with only earlier prerequisites.
    InvalidChoices,
    /// Supply one decision for every offered choice.
    SelectionLength,
    /// A saved group needs its capture. A new project must start from defaults.
    WrongOpening,
    /// The current capture cannot reproduce the saved base.
    Base(ReadError),
    /// The seal matches but the inspection evidence changed.
    ChangedReport,
    /// External inputs differ in count, order or contents.
    ChangedOutside,
    /// An explicit prerequisite is missing.
    MissingChoice {
        /// One-based selected choice.
        choice: usize,
        /// One-based prerequisite.
        required: usize,
    },
    /// The referenced creation was omitted. Numeric coincidence grants no fallback.
    MissingCreator {
        /// Member that needs the omitted item.
        member: usize,
        /// Identity in the original offer.
        item: Identity,
    },
    /// Document refused a selected member in the new context.
    Member {
        /// One-based member in the original offer.
        number: usize,
        /// Item to highlight in the original offer when the refusal identifies one.
        offered_item: Option<Identity>,
        /// Original refusal, with any identity local to the rebuilt draft.
        cause: DraftError,
    },
    /// Reconstruction disagreed with the offer's creation count or full results.
    Inconsistent,
}

/// Immutable suggestions with a single exact base and shared decision inputs.
/// Used by: hosts trying alternate selections without mutating the original.
#[must_use]
pub struct Proposal {
    preview: Preview,
    choices: Vec<Choice>,
}

impl Preview {
    /// Partition this preview into complete, ordered suggestions.
    ///
    /// # Errors
    /// Rejects empty ranges, uncovered members and unknown or forward prerequisites.
    /// Used by: callers grouping related commands into one user decision.
    pub fn propose(self, choices: Vec<Choice>) -> Result<Proposal, ReviewError> {
        check_choices(&choices, self.members().len())?;
        Ok(Proposal {
            preview: self,
            choices,
        })
    }
}

impl Proposal {
    /// Ordered choices supplied by the host.
    /// Used by: callers showing labels and requirements.
    pub fn choices(&self) -> &[Choice] {
        &self.choices
    }

    /// The exact effects and inputs the choices refer to.
    /// Used by: callers inspecting the complete original proposal.
    pub fn preview(&self) -> &Preview {
        &self.preview
    }

    /// Rebuild a selection for inspection. The host supplies the current capture for
    /// saved projects and all outside inputs in their original order. Return a fresh
    /// private group. Positions and effects can change, so review the new result.
    ///
    /// # Errors
    /// Rejects changed inputs, missing prerequisites and invalid selected commands.
    /// Used by: trusted hosts preparing a user confirmation.
    pub fn select(
        &self,
        current: Option<&Capture>,
        outside: &[&[u8]],
        selected: &[bool],
    ) -> Result<Group, ReviewError> {
        if selected.len() != self.choices.len() {
            return Err(ReviewError::SelectionLength);
        }
        let opening = self.restart(current, outside)?;
        let group = rebuild(opening, self.preview.members(), &self.choices, selected)?;
        if selected.iter().all(|&take| take) && group.members() != self.preview.members() {
            return Err(ReviewError::Inconsistent);
        }
        Ok(group)
    }

    /// Recheck all opening evidence before executing the first selected command.
    /// Used by: each selection attempt.
    fn restart(&self, current: Option<&Capture>, outside: &[&[u8]]) -> Result<Group, ReviewError> {
        let expected = self
            .preview
            .inputs()
            .iter()
            .filter_map(|input| match input {
                Input::Outside(digest) => Some(*digest),
                Input::Title
                | Input::Places(_)
                | Input::FormatUsers { .. }
                | Input::FormatCount { .. }
                | Input::AssetSources { .. } => None,
            });
        if !expected.eq(outside
            .iter()
            .map(|bytes| verity_record::fingerprint(bytes)))
        {
            return Err(ReviewError::ChangedOutside);
        }
        restart_group(&self.preview.opening, current, outside)
    }
}

/// Verify that every offered member belongs to exactly one choice.
/// Used by: preview partitioning.
fn check_choices(choices: &[Choice], count: usize) -> Result<(), ReviewError> {
    let mut previous = 0;
    for (earlier, choice) in choices.iter().enumerate() {
        if choice.through <= previous || choice.requires.iter().any(|&n| n == 0 || n > earlier) {
            return Err(ReviewError::InvalidChoices);
        }
        previous = choice.through;
    }
    if previous != count {
        return Err(ReviewError::InvalidChoices);
    }
    Ok(())
}

/// Recreate the original opening and inputs without retaining the previous draft.
/// Used by: proposal selection.
fn restart_group(
    opening: &Opening,
    current: Option<&Capture>,
    outside: &[&[u8]],
) -> Result<Group, ReviewError> {
    match (opening, current) {
        (Opening::New(start, _), None) => {
            let mut group =
                Group::new(start.as_ref().clone()).map_err(|_| ReviewError::Inconsistent)?;
            for bytes in outside {
                group.use_outside(bytes);
            }
            Ok(group)
        }
        (Opening::Saved(decision, report), Some(capture)) => {
            decision.check(capture).map_err(ReviewError::Base)?;
            if capture.report() != report.as_ref() {
                return Err(ReviewError::ChangedReport);
            }
            capture.group(decision.clone()).map_err(ReviewError::Base)
        }
        _ => Err(ReviewError::WrongOpening),
    }
}

/// Reapply whole selected ranges, retaining the offered member numbers on error.
/// Used by: proposal selection.
fn rebuild(
    mut group: Group,
    members: &[Member],
    choices: &[Choice],
    selected: &[bool],
) -> Result<Group, ReviewError> {
    let mut ids = BTreeMap::new();
    let mut start = 0;
    for (index, (choice, &take)) in choices.iter().zip(selected).enumerate() {
        let range = start..choice.through;
        start = choice.through;
        if !take {
            continue;
        }
        check_required(index, choice, selected)?;
        for pos in range {
            let member = members.get(pos).ok_or(ReviewError::Inconsistent)?;
            group = replay(group, member, pos.saturating_add(1), &mut ids)?;
        }
    }
    Ok(group)
}

/// Check semantic prerequisites, including dependencies invisible in numeric targets.
/// Used by: the selection loop.
fn check_required(index: usize, choice: &Choice, selected: &[bool]) -> Result<(), ReviewError> {
    for &required in &choice.requires {
        if required.checked_sub(1).and_then(|n| selected.get(n)) != Some(&true) {
            return Err(ReviewError::MissingChoice {
                choice: index.saturating_add(1),
                required,
            });
        }
    }
    Ok(())
}

/// Pair creations by original member and result order, including two-result imports.
/// Used by: proposal reconstruction.
fn replay(
    group: Group,
    offered: &Member,
    number: usize,
    ids: &mut BTreeMap<Identity, Identity>,
) -> Result<Group, ReviewError> {
    let command = rebind(offered.command(), group.draft(), ids, number)?;
    let group = group.record(command).map_err(|e| ReviewError::Member {
        number,
        offered_item: offered_item(&e.cause, ids),
        cause: e.cause,
    })?;
    let actual = group.members().last().ok_or(ReviewError::Inconsistent)?;
    let mut results = actual.creations();
    for before in offered.creations() {
        let after = results.next().ok_or(ReviewError::Inconsistent)?;
        ids.insert(before, after);
    }
    if results.count() != 0 {
        return Err(ReviewError::Inconsistent);
    }
    Ok(group)
}

/// Look up the offered identity only on failure. Opening rows keep their identities.
/// Used by: review diagnostics after a partial selection.
fn offered_item(cause: &DraftError, ids: &BTreeMap<Identity, Identity>) -> Option<Identity> {
    let DraftError::Document(reason) = cause else {
        return None;
    };
    let current = reason.thing()?;
    let offered = ids
        .iter()
        .find_map(|(&before, &after)| (after == current).then_some(before));
    Some(offered.unwrap_or(current))
}

/// Resolve every operand against the opening or an earlier retained creation.
/// Used by: selection replay before Document validates the result.
fn rebind(
    original: &Change,
    draft: &Draft,
    ids: &BTreeMap<Identity, Identity>,
    member: usize,
) -> Result<Change, ReviewError> {
    let bind = |item: Identity| {
        if draft.at_opening(item) {
            return Ok(item);
        }
        ids.get(&item)
            .copied()
            .ok_or(ReviewError::MissingCreator { member, item })
    };
    let pages = |items: Vec<Identity>| items.into_iter().map(bind).collect::<Result<Vec<_>, _>>();
    let policy = |mut p: verity_document::DocketPagination| -> Result<_, ReviewError> {
        p.opening_format = p.opening_format.map(bind).transpose()?;
        p.continuation_format = p.continuation_format.map(bind).transpose()?;
        Ok(p)
    };
    let command = match original.clone() {
        Change::SetPagination(id, p) => Change::SetPagination(bind(id)?, policy(p)?),
        Change::AddDocket(mut facts, at) => {
            facts.pagination = policy(facts.pagination)?;
            Change::AddDocket(facts, at)
        }
        c @ (Change::SetTitle(_)
        | Change::SetAuthor(_)
        | Change::SetLanguage(_)
        | Change::MakeFormat(_)) => c,
        Change::SetParagraph(id, text) => Change::SetParagraph(bind(id)?, text),
        Change::AttachFrame(owner, at, mut frame) => {
            frame.page = bind(frame.page)?;
            Change::AttachFrame(bind(owner)?, at, frame)
        }
        Change::AddPage(d, p, s) => Change::AddPage(bind(d)?, p, s),
        Change::SetPageRole(id, mut role) => {
            use verity_document::PageRole;
            match &mut role {
                PageRole::Authored => {}
                PageRole::Continuation { owner } => *owner = bind(*owner)?,
                PageRole::Reserved { allowed_owner, .. } => {
                    *allowed_owner = allowed_owner.map(bind).transpose()?;
                }
            }
            Change::SetPageRole(bind(id)?, role)
        }
        Change::MovePage(id, p) => Change::MovePage(bind(id)?, p),
        Change::DeletePage(id) => Change::DeletePage(bind(id)?),
        Change::RenameDocket(id, n) => Change::RenameDocket(bind(id)?, n),
        Change::MoveDocket(id, p) => Change::MoveDocket(bind(id)?, p),
        Change::DeleteDocket(id) => Change::DeleteDocket(bind(id)?),
        Change::ImportFormat(id, f) => Change::ImportFormat(bind(id)?, f),
        Change::SetFormat(id, f) => Change::SetFormat(bind(id)?, f),
        Change::HideOriginal(id, h) => Change::HideOriginal(bind(id)?, h),
        Change::LinkFormat(items, format) => {
            Change::LinkFormat(pages(items)?, format.map(bind).transpose()?)
        }
        Change::VaryFormat(id, items, f) => Change::VaryFormat(bind(id)?, pages(items)?, f),
        Change::AddAsset(..) => return Err(ReviewError::Inconsistent),
    };
    Ok(command)
}
