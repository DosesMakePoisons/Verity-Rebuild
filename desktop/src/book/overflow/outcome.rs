//! Only an independently repeated contents problem may accompany a blank.
//! A failed measurement, allocation or registration never supplies that proof.
use super::*;
use verity_document::Identity;

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Problem {
    Structural(String),
    Zero {
        source: String,
        story: String,
        paragraph: Option<u64>,
    },
    Unsettled,
}

impl From<String> for Problem {
    fn from(reason: String) -> Self {
        Self::Structural(reason)
    }
}
impl From<Problem> for String {
    fn from(problem: Problem) -> Self {
        match problem {
            Problem::Structural(reason) => reason,
            Problem::Zero { .. } => {
                "A contents entry cannot fit on a blank page. Shorten its heading.".into()
            }
            Problem::Unsettled => {
                "Contents page numbers did not stabilize. Resize the contents frame.".into()
            }
        }
    }
}

// Compare the generators and the identities and coverage of the entries,
// independent of page numbers printed after an insertion.
#[derive(Clone, PartialEq)]
struct Evidence {
    inputs: Inputs,
    pages: Vec<(String, Identity, Option<Auto>)>,
    entries: Vec<(String, Option<u64>)>,
    ranges: Vec<(String, std::ops::Range<usize>)>,
}

fn coverage(b: &Book, problem: &Problem) -> Option<Vec<(String, std::ops::Range<usize>)>> {
    let mut used = std::collections::BTreeSet::new();
    let mut tails = BTreeMap::new();
    let mut ranges = vec![];
    for i in leads(b) {
        let t = &b.work.doc.stories[i];
        let flow = measure(b, i).ok()?;
        let affected = matches!(problem,Problem::Zero{source,..} if source==&t.id);
        if (flow.start < flow.lines.len()) != affected {
            return None;
        }
        for (&index, range) in &flow.ranges {
            ranges.push((b.work.doc.stories[index].id.clone(), range.clone()));
        }
        let tail = collect_pages(b, flow, &mut used, t.frames[0].page);
        tails.insert(t.id.clone(), tail);
    }
    (!tails.is_empty() && arrange_pages(b, used, tails) == b.work.paging.order).then_some(ranges)
}

fn evidence(b: &Book, problem: &Problem) -> Option<Evidence> {
    if matches!(problem, Problem::Structural(_)) {
        return None;
    }
    let mut inputs = b.work.pagination_inputs()?;
    let ranges = coverage(b, problem)?;
    let mut pages = vec![];
    for (i, p) in b.work.doc.pages.iter().enumerate() {
        if p.auto.is_some()
            || inputs.frames.iter().any(|f| f.page == i)
            || inputs.rows.iter().any(|r| r.2 == i)
        {
            pages.push((p.id.clone(), *b.work.live.slots.get(i)?, p.auto.clone()));
        }
    }
    // A blank adds an uncustomized manual slot, never a contents input.
    inputs.custom.truncate(
        b.work
            .doc
            .pages
            .iter()
            .rposition(|p| p.auto.is_some())
            .map_or(0, |n| n + 1),
    );
    let entries = inputs
        .rows
        .iter()
        .map(|(Dest(i, j), ..)| {
            let t = &b.work.doc.stories[*i];
            (t.id.clone(), j.map(|n| t.paragraphs[n].serial))
        })
        .collect();
    Some(Evidence {
        inputs,
        pages,
        entries,
        ranges,
    })
}

#[derive(Clone, PartialEq)]
pub(in crate::book) struct Diagnostic {
    problem: Problem,
    evidence: Option<Box<Evidence>>,
}
impl std::fmt::Debug for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.problem.fmt(f)
    }
}
impl Diagnostic {
    pub(super) fn record(b: &Book, problem: Problem) -> Self {
        Self {
            evidence: evidence(b, &problem).map(Box::new),
            problem,
        }
    }
    pub(super) fn message(&self) -> String {
        self.problem.clone().into()
    }
}

// Nothing is carried in the book between commands. Inserts always require
// settled contents, including a pass during final publication.
pub(in crate::book) struct Standing {
    warning: Diagnostic,
    expected: Vec<usize>,
}

impl Book<'_> {
    // Rebuild from the new manual sequence using exactly the previously
    // visible automatic siblings. Repeated evidence must still prove their
    // content, placement and coverage independently.
    pub(in crate::book) fn standing_sequence(&self) -> Option<Standing> {
        let warning = self.work.paging.overflow_error.as_ref()?;
        warning.evidence.as_ref()?;
        let mut tails = BTreeMap::new();
        let mut used = self.work.paging.order.iter().copied().collect();
        for i in leads(self) {
            let t = &self.work.doc.stories[i];
            let tail = collect_pages(self, self.flow(t).ok()?, &mut used, t.frames[0].page);
            tails.insert(t.id.clone(), tail);
        }
        Some(Standing {
            warning: warning.clone(),
            expected: arrange_pages(self, used, tails),
        })
    }

    pub(in crate::book) fn verify_contents_order(&self, first: usize) -> R<()> {
        const CHANGED: &str = "Could not verify the contents pages after the page change";
        let mut complete = true;
        let mut used = std::collections::BTreeSet::new();
        let mut tails = BTreeMap::new();
        for i in leads(self) {
            let t = &self.work.doc.stories[i];
            let flow = self.flow(t)?;
            complete &= flow.start == flow.lines.len();
            let tail = collect_pages(self, flow, &mut used, t.frames[0].page);
            tails.insert(t.id.clone(), tail);
        }
        let valid = (first..self.work.doc.pages.len()).all(|n| {
            used.contains(&n)
                && !self.work.customized(n)
                && self.work.doc.pages[n]
                    .auto
                    .as_ref()
                    .is_some_and(|a| self.work.live.assigned_to(n, &a.source))
        });
        if (!complete && self.work.paging.overflow_error.is_none())
            || !valid
            || arrange_pages(self, used, tails) != self.work.paging.order
        {
            return Err(CHANGED.into());
        }
        Ok(())
    }

    pub(in crate::book) fn reset_candidate(&mut self, standing: Option<&Standing>) -> R<()> {
        self.work.paging.order = page_order::initial(&self.work.doc)?;
        if let Some(s) = standing {
            self.work.paging.order.clone_from(&s.expected);
        }
        self.invalidate_page_order();
        self.check_candidate(standing)
    }

    pub(in crate::book) fn check_candidate(&mut self, standing: Option<&Standing>) -> R<()> {
        // The enclosing page/insert trial owns rollback, including earlier
        // candidate appends and changes to already existing pages.
        let count = self.work.doc.pages.len();
        self.work.paging.overflow_error = match settle(self) {
            Ok(()) => None,
            Err(problem) => Some(repeated(self, standing, count, problem)?),
        };
        self.work.paging.inputs = self.work.pagination_inputs();
        if self
            .viewing
            .browse
            .is_some_and(|p| !self.work.paging.order.contains(&p))
        {
            self.viewing.browse = None;
        }
        Ok(())
    }
}

fn repeated(
    b: &Book,
    standing: Option<&Standing>,
    count: usize,
    problem: Problem,
) -> R<Diagnostic> {
    let Some(prior) = standing else {
        return Err(problem.into());
    };
    let warning = Diagnostic::record(b, problem);
    if count != b.work.doc.pages.len()
        || b.work.paging.order != prior.expected
        || warning != prior.warning
    {
        return Err(warning.message());
    }
    Ok(warning)
}
