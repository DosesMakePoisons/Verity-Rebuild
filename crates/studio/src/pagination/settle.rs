//! Fixed point detection over exact revisions and owner feedback.
use super::{Error, Input, Layout, Limits, Pass};
use std::collections::{BTreeMap, BTreeSet};
use verity_document::{Change, Document, Identity, Outcome, Own};

fn counts(doc: &Document) -> Result<BTreeMap<Identity, usize>, Error> {
    doc.dockets()
        .map(|id| Ok((id, doc.page_count(id)?)))
        .collect()
}

fn changed(
    previous: &BTreeMap<Identity, usize>,
    current: &BTreeMap<Identity, usize>,
) -> BTreeSet<Identity> {
    previous
        .keys()
        .chain(current.keys())
        .copied()
        .filter(|id| previous.get(id) != current.get(id))
        .collect()
}

fn trial(
    base: &Document,
    edits: &[Change],
    extra: &[Change],
    limits: Limits,
) -> Result<Outcome, Error> {
    let commands = edits.iter().chain(extra);
    if commands
        .clone()
        .filter(|c| matches!(c, Change::AddPage(..)))
        .count()
        > limits.pages
    {
        return Err(Error::PageLimit);
    }
    Ok(base.apply_group(commands.cloned())?)
}

fn revision<'a>(base: &'a Document, result: &'a Outcome) -> &'a Document {
    match result {
        Outcome::NothingToDo => base,
        Outcome::Done(doc, ..) => doc,
    }
}

fn validate(doc: &Document, layout: &Layout) -> Result<(), Error> {
    for &id in layout
        .references
        .keys()
        .chain(layout.continuations.keys())
        .chain(layout.fragments.iter().map(|f| &f.owner))
    {
        if doc.row(id).is_none() {
            return Err(Error::InvalidPlacement(id));
        }
    }
    for (&(story, docket), &count) in &layout.unplaced {
        if count == 0 || !matches!(doc.row(story).map(|r| &r.own), Some(Own::Story(_))) {
            return Err(Error::InvalidPlacement(story));
        }
        doc.page_count(docket)?;
    }
    for (&key, &verity_document::story::Position(i, byte)) in &layout.remainders {
        let Some(Own::Story(s)) = doc.row(key.0).map(|r| &r.own) else {
            return Err(Error::InvalidPlacement(key.0));
        };
        let paragraph = s.paragraphs.get(i).and_then(|&id| doc.row(id));
        if !layout.unplaced.contains_key(&key)
            || !matches!(paragraph.map(|r|&r.own),Some(Own::Paragraph(p)) if p.text.is_char_boundary(byte))
        {
            return Err(Error::InvalidPlacement(key.0));
        }
    }
    let hosts = layout
        .fragments
        .iter()
        .map(|f| f.page)
        .chain(layout.references.values().map(|r| r.page));
    for id in hosts {
        if !matches!(doc.row(id).map(|r| &r.own), Some(Own::Page(_))) {
            return Err(Error::InvalidPlacement(id));
        }
    }
    let mut blanks = BTreeSet::new();
    for &id in &layout.blanks {
        if !blanks.insert(id) || !matches!(doc.page_count(id), Ok(n) if n > 0) {
            return Err(Error::InvalidPlacement(id));
        }
    }
    Ok(())
}

#[derive(PartialEq, Eq)]
struct State {
    doc: Document,
    layout: Layout,
}

fn differing<K: Copy + Ord, V: Eq>(a: &BTreeMap<K, V>, b: &BTreeMap<K, V>) -> Option<K> {
    a.keys()
        .chain(b.keys())
        .find(|id| a.get(id) != b.get(id))
        .copied()
}

fn owner(a: &State, b: &State) -> Option<Identity> {
    let left = &a.layout;
    let right = &b.layout;
    left.placements
        .changed(&right.placements)
        .or_else(|| differing(&left.continuations, &right.continuations))
        .or_else(|| differing(&left.remainders, &right.remainders).map(|(owner, _)| owner))
        .or_else(|| differing(&left.unplaced, &right.unplaced).map(|(owner, _)| owner))
        .or_else(|| first_change(&left.fragments, &right.fragments).map(|f| f.owner))
        .or_else(|| first_change(&left.blanks, &right.blanks).copied())
        .or_else(|| {
            a.doc
                .dockets()
                .chain(b.doc.dockets())
                .find(|&id| a.doc.row(id) != b.doc.row(id))
        })
}

fn first_change<'a, T: Eq>(a: &'a [T], b: &'a [T]) -> Option<&'a T> {
    let same = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    a.get(same).or_else(|| b.get(same))
}

fn cycle(states: &[State]) -> Error {
    let mut fallback = None;
    for pair in states.windows(2) {
        let [a, b] = pair else { continue };
        if let Some(id) = differing(&a.layout.references, &b.layout.references) {
            let mut folios: Vec<_> = states
                .iter()
                .filter_map(|s| s.layout.references.get(&id).map(|r| r.folio))
                .collect();
            folios.dedup();
            return Error::Cycle {
                target: Some(id),
                folios,
            };
        }
        fallback = fallback.or_else(|| owner(a, b));
    }
    Error::Cycle {
        target: fallback,
        folios: vec![],
    }
}

/// Confirm a private page order against the preceding measured revision.
/// Used by the desktop archive rehearsal. The first pass sees every docket
/// whose count changed. Further passes must agree on this exact proposal.
/// The caller receives layout feedback only, with no way to apply the draft.
///
/// # Errors
/// Returns measurement, placement, cycle or pass limit errors from C4.
pub fn confirm_projection(
    previous: &Document,
    proposal: &Document,
    passes: usize,
    mut measure: impl FnMut(Input<'_>) -> Result<(Layout, bool), Error>,
) -> Result<Layout, Error> {
    let limits = Limits { passes, pages: 0 };
    let (_, layout) = settle((proposal, previous), &[], limits, |input| {
        let (layout, pending) = measure(input)?;
        Ok(Pass {
            layout,
            pending,
            changes: vec![],
        })
    })?;
    Ok(layout)
}

pub(super) fn settle(
    (base, previous): (&Document, &Document),
    edits: &[Change],
    limits: Limits,
    mut measure: impl FnMut(Input<'_>) -> Result<Pass, Error>,
) -> Result<(Outcome, Layout), Error> {
    let mut outcome = trial(base, edits, &[], limits)?;
    let source = revision(base, &outcome).clone();
    let added = edits
        .iter()
        .filter(|c| matches!(c, Change::AddPage(..)))
        .count();
    let available = Limits {
        pages: limits.pages.saturating_sub(added),
        ..limits
    };
    let mut proposed = Vec::new();
    let mut prior = counts(previous)?;
    let mut seen = Vec::new();
    for _ in 0..limits.passes {
        let candidate = revision(base, &outcome);
        let current = counts(candidate)?;
        let pass = measure(Input {
            limits: available,
            source: &source,
            candidate,
            page_count_changed: &changed(&prior, &current),
        })?;
        let state = State {
            doc: candidate.clone(),
            layout: pass.layout,
        };
        if proposed != pass.changes {
            outcome = trial(base, edits, &pass.changes, limits)?;
            proposed = pass.changes;
        }
        let repeated = seen.last() == Some(&state);
        if repeated && !pass.pending && revision(base, &outcome) == &state.doc {
            validate(&state.doc, &state.layout)?;
            return Ok((outcome, state.layout));
        }
        if !repeated && let Some(start) = seen.iter().position(|old| old == &state) {
            return Err(cycle(seen.get(start..).ok_or(Error::PassLimit)?));
        }
        seen.push(state);
        prior = current;
    }
    Err(Error::PassLimit)
}
