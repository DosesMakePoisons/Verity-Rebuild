//! Every transition goes through Document on a private revision.
use super::{
    Diagnostic, header,
    parse::{self, Draft, Page},
};
use crate::pages::{
    Row,
    dockets::{DocketEdit, EditError},
};
use std::collections::BTreeSet;
use verity_document::{Change, Document, Identity, LiveRow, Outcome, Own, Refusal, Write};

/// One complete, detached trial. Drop it to discard all changes.
#[derive(Debug)]
pub struct DocketPlan {
    base: Document,
    trial: Document,
    changes: Vec<Change>,
    writes: Vec<Write>,
    reads: Vec<Identity>,
}

impl DocketPlan {
    /// Ordered preview, including explicit removals for omitted pages.
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// Return the complete trial and replay data only for the unchanged opening revision.
    /// This does not publish, append history or edit the caller's document.
    ///
    /// # Errors
    /// A different live revision requires refreshing the draft.
    pub fn checked_outcome(self, current: &Document) -> Result<Outcome, &'static str> {
        if &self.base != current {
            return Err("The document changed. Refresh the draft before applying.");
        }
        if self.writes.is_empty() {
            return Ok(Outcome::NothingToDo);
        }
        Ok(Outcome::Done(self.trial, self.writes, self.reads))
    }

    fn record(&mut self, change: Change, outcome: Outcome) {
        if let Outcome::Done(next, writes, reads) = outcome {
            self.trial = next;
            self.changes.push(change);
            self.writes.extend(writes);
            self.reads.extend(reads);
        }
    }

    fn step(&mut self, change: Change) -> Result<(), &'static str> {
        let outcome = self
            .trial
            .apply(change.clone())
            .map_err(Refusal::sentence)?;
        self.record(change, outcome);
        Ok(())
    }

    fn rename(&mut self, row: &Row<'_>, name: String) -> Result<(), &'static str> {
        let Row::Header { docket, .. } = row else {
            return Err("Expected a docket");
        };
        let outcome = DocketEdit::Rename(name.clone())
            .apply(row, &self.trial)
            .map_err(|e| match e {
                EditError::Unavailable(reason) => reason,
                EditError::Refused(r) => r.sentence(),
            })?;
        self.record(Change::RenameDocket(*docket, name), outcome);
        Ok(())
    }

    fn insert(
        &mut self,
        docket: Identity,
        position: usize,
        page: &Page,
    ) -> Result<Identity, &'static str> {
        self.step(Change::AddPage(docket, position, page.size))?;
        self.trial
            .row(docket)
            .and_then(|r| r.order().nth(position))
            .ok_or("Inserted page is missing")
    }
}

/// Plan one docket with no external proof of page emptiness. Omitted pages need verification.
///
/// # Errors
/// Returns a source diagnostic for invalid, unsupported or unsafe changes.
pub fn plan_docket_edit(
    doc: &Document,
    id: Identity,
    source: &str,
) -> Result<DocketPlan, Diagnostic> {
    plan_with_verified_empty_pages(doc, id, source, &BTreeSet::new())
}

/// Plan against a host-verified set of pages with no external content or incoming links.
/// Verification must cover this revision. Document frame references are checked independently.
///
/// # Errors
/// A refusal discards the entire trial, even if earlier changes succeeded.
pub fn plan_with_verified_empty_pages(
    doc: &Document,
    id: Identity,
    source: &str,
    empty: &BTreeSet<Identity>,
) -> Result<DocketPlan, Diagnostic> {
    let (owner, row) = header(doc, id).map_err(|reason| Diagnostic::at(source, 0..0, reason))?;
    let Row::Header { facts, .. } = &row else {
        return Err(Diagnostic::at(source, 0..0, "Missing header"));
    };
    let draft = parse::parse(source, facts.pagination)?;
    let at = |reason| Diagnostic::at(source, draft.id.span.clone(), reason);
    if draft.id.value != id {
        return Err(at("The header must identify the selected docket"));
    }
    for link in &draft.links {
        check_format(source, doc, link)?;
    }
    let (omitted, same_order) = check_pages(source, &draft, doc, owner)?;
    check_removals(doc, &omitted, empty)
        .map_err(|reason| Diagnostic::at(source, draft.close, reason))?;
    let mut plan = DocketPlan {
        base: doc.clone(),
        trial: doc.clone(),
        changes: vec![],
        writes: vec![],
        reads: vec![],
    };
    plan.rename(&row, draft.name.value)
        .map_err(|e| Diagnostic::at(source, draft.name.span, e))?;
    plan.step(Change::SetPagination(id, draft.policy))
        .map_err(at)?;
    for old in omitted {
        plan.step(Change::DeletePage(old)).map_err(at)?;
    }
    for (position, page) in draft.pages.into_iter().enumerate() {
        let target = match &page.id {
            None => plan
                .insert(id, position, &page)
                .map_err(|e| Diagnostic::at(source, page.keyword, e))?,
            Some(existing) if same_order => existing.value,
            Some(existing) => {
                plan.step(Change::MovePage(existing.value, position))
                    .map_err(|e| Diagnostic::at(source, existing.span.clone(), e))?;
                existing.value
            }
        };
        if plan
            .trial
            .page_format(target)
            .map_err(|r| at(r.sentence()))?
            != page.format.value
        {
            plan.step(Change::LinkFormat(vec![target], page.format.value))
                .map_err(|e| Diagnostic::at(source, page.format.span, e))?;
        }
    }
    Ok(plan)
}

fn check_pages(
    source: &str,
    draft: &Draft,
    doc: &Document,
    owner: &LiveRow,
) -> Result<(Vec<Identity>, bool), Diagnostic> {
    let mut remaining: BTreeSet<_> = owner.order().collect();
    let mut seen = BTreeSet::new();
    for page in &draft.pages {
        check_format(source, doc, &page.format)?;
        let Some(id) = &page.id else { continue };
        let error = |message| Diagnostic::at(source, id.span.clone(), message);
        if !seen.insert(id.value) {
            return Err(error("Duplicate page identity"));
        }
        if !remaining.remove(&id.value) {
            return Err(error(match doc.row(id.value).map(|r| &r.own) {
                None => "Unknown page identity",
                Some(Own::Page(_)) => "Page belongs to another docket",
                Some(_) => "Identity does not name a page",
            }));
        }
        check_size(source, doc, page, id.value)?;
    }
    // An insertion or removal alone cannot change the relative order of survivors.
    let same_order = owner.order().filter(|id| seen.contains(id)).eq(draft
        .pages
        .iter()
        .filter_map(|p| p.id.as_ref().map(|i| i.value)));
    Ok((
        owner.order().filter(|id| remaining.contains(id)).collect(),
        same_order,
    ))
}

fn check_size(source: &str, doc: &Document, page: &Page, id: Identity) -> Result<(), Diagnostic> {
    let Some(Own::Page(stored)) = doc.row(id).map(|r| &r.own) else {
        return Err(Diagnostic::at(source, page.width.clone(), "Missing page"));
    };
    let span = if stored.size.width != page.size.width {
        &page.width
    } else if stored.size.height != page.size.height {
        &page.height
    } else {
        return Ok(());
    };
    Err(Diagnostic::at(
        source,
        span.clone(),
        "Existing page dimensions are read-only",
    ))
}

fn check_removals(
    doc: &Document,
    omitted: &[Identity],
    empty: &BTreeSet<Identity>,
) -> Result<(), String> {
    if omitted.is_empty() {
        return Ok(());
    }
    let occupied: BTreeSet<_> = doc
        .snapshot()
        .rows
        .into_iter()
        .filter_map(|row| {
            let Own::Frame(frame) = row.own else {
                return None;
            };
            Some(frame.page)
        })
        .collect();
    for id in omitted {
        if occupied.contains(id) {
            return Err(format!("Page #p{} contains a text frame", id.value()));
        }
        if !empty.contains(id) {
            return Err(format!(
                "Verify that page #p{} has no artwork or incoming references before deleting it",
                id.value()
            ));
        }
    }
    Ok(())
}

fn check_format(
    source: &str,
    doc: &Document,
    link: &parse::Field<Option<Identity>>,
) -> Result<(), Diagnostic> {
    let Some(format) = link.value else {
        return Ok(());
    };
    let reason = match doc.row(format).map(|r| &r.own) {
        Some(Own::Format { .. }) => return Ok(()),
        Some(_) => "Identity does not name a working format",
        None => "Unknown working format",
    };
    Err(Diagnostic::at(source, link.span.clone(), reason))
}
