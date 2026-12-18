//! Local proof for reversible groups on a previously valid Document.
//! Used by: Document replay before the full validation fallback.
use super::{
    ASSET, DOCKET, FORMAT, Facts, Findings, ORIGINAL, PAGE, STYLE, check_row, facts, kind,
};
use crate::{Document, Identity, LiveRow, Own, Write};
use std::collections::BTreeSet;

/// Whether the writes alone show that `trial` is still valid. Every write must already fit, in
/// either direction, a trial begun from a valid document. `false` proves nothing: the complete
/// check then decides and names every finding.
pub(crate) fn holds_locally(before: &Document, trial: &Document, writes: &[Write]) -> bool {
    // A replacement of a paragraph or frame preserves identity and membership.
    // A changed page reference must resolve in the final document. Every
    // operation that could change ownership or remove a target takes full replay.
    if before.index.content != 0 || trial.index.content != 0 {
        return writes.iter().all(|w| local_content(before, trial, w));
    }
    // Track page-list and docket-list conservation independently (symmetric under forward/backward).
    let mut pages_listed = Vec::new();
    let mut pages_owed = Vec::new();
    let mut dockets_listed = Vec::new();
    let mut dockets_owed = Vec::new();
    let mut written = BTreeSet::new();
    for write in writes {
        match write {
            Write::Own { id, .. } => {
                written.insert(*id);
            }
            Write::List {
                id,
                list: 1,
                earlier,
                new,
                ..
            } if trial.row(*id).is_some_and(|row| kind(&row.own) == DOCKET) => {
                pages_listed.extend_from_slice(new);
                pages_owed.extend_from_slice(earlier);
            }
            Write::List {
                id,
                list: 1,
                earlier,
                new,
                ..
            } if *id == Identity::PROJECT => {
                dockets_listed.extend_from_slice(new);
                dockets_owed.extend_from_slice(earlier);
            }
            Write::Made(row) if account(row, &mut pages_owed, &mut dockets_owed) => {
                written.insert(row.id);
            }
            Write::Removed(row) if account(row, &mut pages_listed, &mut dockets_listed) => {
                written.insert(row.id);
            }
            Write::Made(_) | Write::Removed(_) | Write::List { .. } => return false,
        }
    }
    pages_listed.sort_unstable();
    pages_owed.sort_unstable();
    dockets_listed.sort_unstable();
    dockets_owed.sort_unstable();
    pages_listed == pages_owed
        && dockets_listed == dockets_owed
        && links_hold(before, trial, written)
}
fn links_hold(before: &Document, trial: &Document, written: BTreeSet<Identity>) -> bool {
    // Any row removed or changed in kind must have zero incoming links in the final document.
    let links_intact = written.iter().all(|&id| {
        let old_kind = before.row(id).map(|r| kind(&r.own));
        let new_kind = trial.row(id).map(|r| kind(&r.own));
        old_kind == new_kind || trial.index.incoming_count(id) == 0
    });
    // Project must still have at least one docket.
    let has_docket = trial
        .row(Identity::PROJECT)
        .is_some_and(|project| project.members.len() > 0);
    links_intact
        && has_docket
        && written
            .into_iter()
            .filter_map(|id| trial.row(id))
            .all(|row| is_sound_alone(trial, row))
}

fn local_content(before: &Document, trial: &Document, w: &Write) -> bool {
    let Write::Own { id, .. } = w else {
        return false;
    };
    match (
        before.row(*id).map(|r| &r.own),
        trial.row(*id).map(|r| &r.own),
    ) {
        (Some(Own::Paragraph(_)), Some(Own::Paragraph(p))) => p.valid(),
        (Some(Own::Frame(_)), Some(Own::Frame(f))) => {
            f.valid() && matches!(trial.row(f.page).map(|r| &r.own), Some(Own::Page(_)))
        }
        _ => false,
    }
}
fn account(row: &crate::Row, pages: &mut Vec<Identity>, dockets: &mut Vec<Identity>) -> bool {
    if !row.order.is_empty() || row.id == Identity::PROJECT || row.id == Identity::BASE_STYLE {
        return false;
    }
    match kind(&row.own) {
        PAGE => pages.push(row.id),
        DOCKET => dockets.push(row.id),
        ASSET | ORIGINAL | FORMAT | STYLE => {}
        _ => return false,
    }
    true
}

// Finds a live row right on its own, all its links right, and its uniqueness key uncontested.
fn is_sound_alone(trial: &Document, row: &LiveRow) -> bool {
    let mut found = Findings::new();
    check_row(trial.counter.value(), row, &mut found);
    let Facts { key, link } = facts(&row.own);
    let is_linked = link.into_iter().flatten().all(|(target, required)| {
        trial
            .row(target)
            .is_some_and(|held| kind(&held.own) == required)
    });
    let is_unique = key.as_ref().is_none_or(|k| trial.index.is_unique(k));
    found.is_empty() && is_unique && is_linked
}
