//! Whole-document checks applied after assembling all rows and writes.
//!
//! Used by: `Document::open` and `Document::replay`.

use crate::{Broken, Finding, Identity, IdentityCounter, LiveRow, Own};
use std::collections::{BTreeMap, BTreeSet};

type Findings = BTreeSet<Finding>;

fn add(found: &mut Findings, kind: Broken, things: &[Identity]) {
    found.insert(Finding {
        part: "document",
        kind,
        things: things.to_vec(),
    });
}

fn wrong_kind(found: &mut Findings, source: Identity, target: Identity) {
    let mut pair = [source, target];
    pair.sort_unstable();
    add(found, Broken::PointsToWrongKind, &pair);
}

pub(crate) fn check(counter: u64, rows: &[&LiveRow]) -> Vec<Finding> {
    let mut found = Findings::new();
    let mut index = BTreeMap::new();
    let mut competing = BTreeMap::new();
    let mut names = BTreeMap::<(u8, &str), Vec<Identity>>::new();
    let mut assets = BTreeMap::<[u8; 32], Vec<Identity>>::new();
    for &row in rows {
        let kinds = index.entry(row.id).or_insert(0);
        if *kinds != 0 {
            competing.insert(row.id, None);
            add(&mut found, Broken::IdentityTwice, &[row.id]);
        }
        *kinds |= kind(&row.own);
        check_row(counter, row, &mut found);
        match &row.own {
            Own::Docket(docket) => names
                .entry((DOCKET, &docket.name))
                .or_default()
                .push(row.id),
            Own::Style(style) => names.entry((STYLE, &style.name)).or_default().push(row.id),
            Own::Asset { fingerprint, .. } => assets.entry(*fingerprint).or_default().push(row.id),
            Own::Project(_) | Own::Page(_) | Own::Original { .. } | Own::Format { .. } => {}
        }
    }
    for ids in names.values_mut() {
        duplicate_values(ids, Broken::NameTwice, &mut found);
    }
    for ids in assets.values_mut() {
        duplicate_values(ids, Broken::BytesAlreadyHeld, &mut found);
    }
    if IdentityCounter::from_saved(counter).is_none() || !index.contains_key(&Identity::PROJECT) {
        add(&mut found, Broken::IdentityOutOfRange, &[Identity::PROJECT]);
    }
    if index
        .get(&Identity::BASE_STYLE)
        .is_none_or(|kinds| kinds & STYLE == 0)
    {
        add(&mut found, Broken::NoBaseStyle, &[Identity::PROJECT]);
    }
    check_edges(rows, &index, competing, &mut found);
    found.into_iter().collect()
}

fn duplicate_values(ids: &mut Vec<Identity>, kind: Broken, found: &mut Findings) {
    ids.sort_unstable();
    // Equal names compare row occurrences. Shared fingerprints compare distinct assets.
    for occurrences in ids.chunk_by(|left, right| left == right) {
        if let [id, _, ..] = occurrences
            && kind == Broken::NameTwice
        {
            add(found, kind, &[*id, *id]);
        }
    }
    ids.dedup();
    for (place, id) in ids.iter().enumerate() {
        for other in ids.iter().take(place) {
            add(found, kind, &[*other, *id]);
        }
    }
}

fn check_row(counter: u64, row: &LiveRow, found: &mut Findings) {
    let id = row.id;
    if id.value() > counter
        || (id == Identity::PROJECT) != matches!(row.own, Own::Project(_))
        || (id == Identity::STARTING_DOCKET && !matches!(row.own, Own::Docket(_)))
    {
        add(found, Broken::IdentityOutOfRange, &[id]);
    }
    if matches!(row.own, Own::Style(_)) && id != Identity::BASE_STYLE {
        add(found, Broken::BasisNotAllowed, &[id]);
    }
    if !matches!(row.own, Own::Project(_) | Own::Docket(_)) && row.members.len() != 0 {
        add(found, Broken::DataNotOfType, &[id]);
    }
    for kind in row.own.broken_values() {
        add(found, kind, &[id]);
    }
}

// A candidate mask keeps every kind seen at a number, including conflicting duplicates.
const PROJECT: u8 = 1;
const DOCKET: u8 = 2;
const STYLE: u8 = 4;
const PAGE: u8 = 8;
const ASSET: u8 = 16;
const ORIGINAL: u8 = 32;
const FORMAT: u8 = 64;

fn kind(own: &Own) -> u8 {
    match own {
        Own::Project(_) => PROJECT,
        Own::Docket(_) => DOCKET,
        Own::Style(_) => STYLE,
        Own::Page(_) => PAGE,
        Own::Asset { .. } => ASSET,
        Own::Original { .. } => ORIGINAL,
        Own::Format { .. } => FORMAT,
    }
}

#[derive(Clone, Copy)]
enum Membership {
    Impossible,
    Possible,
    Definite,
}

fn check_target(
    ends: (Identity, Identity),
    allowed: u8,
    index: &BTreeMap<Identity, u8>,
    found: &mut Findings,
) -> Membership {
    let (source, target) = ends;
    match index.get(&target) {
        None => {
            add(found, Broken::PointsToNothing, &[source]);
            Membership::Impossible
        }
        Some(kinds) if kinds & allowed == 0 => {
            wrong_kind(found, source, target);
            Membership::Impossible
        }
        Some(&kinds) if kinds == allowed => Membership::Definite,
        Some(_) => Membership::Possible,
    }
}

type Counts = BTreeMap<Identity, usize>;

struct Edges<'check> {
    index: &'check BTreeMap<Identity, u8>,
    found: &'check mut Findings,
    possible: BTreeSet<(Identity, u8)>,
}

impl Edges<'_> {
    fn check_owner(&mut self, owner: &LiveRow, definite: &mut Counts) {
        let allowed = match &owner.own {
            Own::Project(_) => DOCKET,
            Own::Docket(_) => PAGE,
            Own::Style(_)
            | Own::Page(_)
            | Own::Asset { .. }
            | Own::Original { .. }
            | Own::Format { .. } => return,
        };
        for target in owner.order() {
            self.check_member((owner.id, target), allowed, definite);
        }
    }

    fn check_member(&mut self, ends: (Identity, Identity), allowed: u8, definite: &mut Counts) {
        let (owner, target) = ends;
        let membership = check_target(ends, allowed, self.index, self.found);
        if matches!(membership, Membership::Impossible)
            || (allowed == DOCKET && owner != Identity::PROJECT)
        {
            return;
        }
        self.possible.insert((target, allowed));
        if matches!(membership, Membership::Definite) {
            let count = definite.entry(target).or_default();
            *count = count.saturating_add(1);
        }
    }

    fn check_format_link(&mut self, owner: &LiveRow) {
        let link = match &owner.own {
            Own::Page(page) => page.working.map(|id| (id, FORMAT)),
            Own::Original { asset, .. } => Some((*asset, ASSET)),
            Own::Format { original, .. } => original.map(|id| (id, ORIGINAL)),
            Own::Project(_) | Own::Docket(_) | Own::Style(_) | Own::Asset { .. } => None,
        };
        if let Some((target, required)) = link {
            check_target((owner.id, target), required, self.index, self.found);
        }
    }
}

fn check_edges(
    rows: &[&LiveRow],
    index: &BTreeMap<Identity, u8>,
    mut competing: BTreeMap<Identity, Option<Counts>>,
    found: &mut Findings,
) {
    let mut edges = Edges {
        index,
        found,
        possible: BTreeSet::new(),
    };
    let mut definite = Counts::new();
    for &owner in rows {
        if let Some(minimum) = competing.get_mut(&owner.id) {
            let mut alternative = Counts::new();
            edges.check_owner(owner, &mut alternative);
            intersect_counts(minimum, alternative);
        } else {
            edges.check_owner(owner, &mut definite);
        }
        edges.check_format_link(owner);
    }
    for minimum in competing.into_values().flatten() {
        for (id, count) in minimum {
            let total = definite.entry(id).or_default();
            *total = total.saturating_add(count);
        }
    }
    for (id, count) in definite {
        if count > 1 {
            add(edges.found, Broken::InTwoLists, &[id]);
        }
    }
    if !edges.possible.iter().any(|&(_, member)| member == DOCKET) {
        add(edges.found, Broken::NoDocket, &[Identity::PROJECT]);
    }
    for &row in rows {
        if matches!(row.own, Own::Page(_) | Own::Docket(_))
            && !edges.possible.contains(&(row.id, kind(&row.own)))
        {
            add(edges.found, Broken::InNoList, &[row.id]);
        }
    }
}

// A duplicated owner proves only the occurrences present in every one of its candidate lists.
fn intersect_counts(minimum: &mut Option<Counts>, alternative: Counts) {
    let Some(shared) = minimum else {
        *minimum = Some(alternative);
        return;
    };
    shared.retain(|id, count| {
        if let Some(&other) = alternative.get(id) {
            *count = (*count).min(other);
            return true;
        }
        false
    });
}
