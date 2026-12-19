//! C8a inspects a detached revision after frame release. It never issues a deletion.
use super::{
    Allocation, Fit, LinkedRun,
    allocation::{coverage, linked_source},
};
use std::collections::BTreeSet;
use verity_document::{Contraction, Document, Identity, PageRole, Refusal, publication::Story};

/// An independent reason for the host to keep a page.
/// Used by: the surplus page review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostUse {
    /// Independently authored page furniture or artwork survives.
    Artwork,
    /// A persistent reference addresses the page itself.
    PageTarget,
    /// Another host resource depends on this page.
    Dependency,
}

/// What the host knows about the page on this exact draft.
/// Used by: read-only contraction review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// All checks completed. References following surviving content do not pin a page.
    Clear,
    /// A known resource needs the page.
    Blocked(HostUse),
    /// At least one external dependency could not be checked.
    Incomplete,
}

/// Why an otherwise surplus page must remain.
/// Used by: `Decision::Retain`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// The effective contraction setting keeps generated space.
    Policy,
    /// The page has become authored.
    Authored,
    /// Even a reservation assigned to this generator survives.
    Reserved,
    /// Another generator owns the page.
    OtherOwner,
    /// The page has a surviving frame, including an empty one.
    Frame,
    /// The host reported a specific dependency.
    Host(HostUse),
}

/// Missing or stale evidence. None of these outcomes authorize removal.
/// Used by: `Decision::Unresolved`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unknown {
    /// The story or docket cannot be resolved.
    Run,
    /// The page disappeared or left this docket.
    Page,
    /// A placement is unverified, incomplete, duplicated or still in use.
    Allocation,
    /// The host could not check every external resource.
    Host,
}

/// Advisory only. A future removal must recheck the final draft and history.
/// Used by: `Allocation::review_surplus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// An empty continuation belonging to this run passed all checks.
    Eligible,
    /// There is a known reason to keep the page.
    Retain(Keep),
    /// Resolve the missing evidence before considering this page.
    Unresolved(Unknown),
}

impl Allocation {
    /// Recheck candidates in allocation order on the draft after all frame edits.
    /// The host must inspect that draft and return `Evidence::Incomplete` if any evidence is missing.
    /// Remeasure after source edits. Valid byte boundaries alone cannot prove the layout is current.
    /// Used by: desktop linked-frame release and Studio contraction tests.
    pub fn review_surplus(
        &self,
        draft: &Document,
        run: LinkedRun,
        mut inspect: impl FnMut(&Document, Identity) -> Evidence,
    ) -> Vec<(Identity, Decision)> {
        if self.surplus.is_empty() {
            return Vec::new();
        }
        let mut seen = BTreeSet::new();
        let mut blocked: BTreeSet<_> = self.fragments.iter().map(|f| f.page).collect();
        blocked.extend(
            self.surplus
                .iter()
                .copied()
                .filter(|page| !seen.insert(*page)),
        );
        let review = linked_source(draft, run)
            .map(|(story, policy)| (policy.contraction, self.covered(draft, run, story)));
        let invalid = Decision::Unresolved(Unknown::Allocation);
        let mut result = Vec::with_capacity(self.surplus.len());
        for &page in &self.surplus {
            let decision = match review {
                Err(_) => Decision::Unresolved(Unknown::Run),
                Ok((_, false)) => invalid,
                Ok(_) if blocked.contains(&page) => invalid,
                Ok((current, true)) => decide(draft, (run, current), page, &mut inspect),
            };
            result.push((page, decision));
        }
        result
    }

    // Reuse the allocator's ordering and source boundary checks after release.
    // A contradictory or unfinished allocation cannot clear any surplus page.
    fn covered(&self, draft: &Document, run: LinkedRun, story: &Story) -> bool {
        if self.unplaced > 0 || self.fragments.iter().any(|f| f.owner != run.owner) {
            return false;
        }
        let (pages, ends): (Vec<_>, Vec<_>) =
            self.fragments.iter().map(|f| (f.page, f.end)).unzip();
        let fit = Fit {
            pages,
            ends,
            remainder: None,
        };
        let demand = super::Demand {
            owner: run.owner,
            docket: run.docket,
            start: None,
            ends: &fit.ends,
        };
        super::measured_fragments(draft, demand, &fit.pages).is_ok()
            && coverage(draft, story, &fit).is_ok()
    }
}

fn decide(
    doc: &Document,
    (run, policy): (LinkedRun, Contraction),
    page: Identity,
    inspect: &mut impl FnMut(&Document, Identity) -> Evidence,
) -> Decision {
    if !doc.page_place(page).is_ok_and(|p| p.docket == run.docket) {
        return Decision::Unresolved(Unknown::Page);
    }
    match doc.page_facts(page).map(|p| &p.role) {
        Ok(PageRole::Continuation { owner }) if *owner == run.owner => {}
        Ok(PageRole::Continuation { .. }) => return Decision::Retain(Keep::OtherOwner),
        Ok(PageRole::Authored) => return Decision::Retain(Keep::Authored),
        Ok(PageRole::Reserved { .. }) => return Decision::Retain(Keep::Reserved),
        Err(_) => return Decision::Unresolved(Unknown::Page),
    }
    if policy != Contraction::Remove {
        return Decision::Retain(Keep::Policy);
    }
    match doc.check_page_frames(page, None) {
        Ok(()) => {}
        Err(Refusal::PageOccupied(_)) => return Decision::Retain(Keep::Frame),
        Err(_) => return Decision::Unresolved(Unknown::Page),
    }
    match inspect(doc, page) {
        Evidence::Clear => Decision::Eligible,
        Evidence::Blocked(why) => Decision::Retain(Keep::Host(why)),
        Evidence::Incomplete => Decision::Unresolved(Unknown::Host),
    }
}
