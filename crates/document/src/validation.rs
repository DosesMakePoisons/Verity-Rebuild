//! Whole-document checks applied after assembling all rows and writes.
//!
//! Used by: `Document::open` and `Document::replay`.

use crate::counts::Counts as Occurrences;
use crate::{
    BaseStyle, Broken, DocketFacts, Document, Finding, Identity, IdentityCounter, LiveRow, Own,
    PageFacts, PageFormat, PageSize, ProjectFacts, Write,
};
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
    let mut keys = BTreeMap::<Key<'_>, Vec<Identity>>::new();
    for &row in rows {
        let kinds = index.entry(row.id).or_insert(0);
        if *kinds != 0 {
            competing.insert(row.id, None);
            add(&mut found, Broken::IdentityTwice, &[row.id]);
        }
        *kinds |= kind(&row.own);
        check_row(counter, row, &mut found);
        if let Some(key) = facts(&row.own).key {
            keys.entry(key).or_default().push(row.id);
        }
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
    if index.values().any(|k| k & CONTENT != 0) {
        for id in crate::publication::invalid(rows) {
            add(&mut found, Broken::DataNotOfType, &[id]);
        }
    }
    check_edges(rows, &index, competing, &mut found);
    let mut findings: Vec<_> = found.into_iter().collect();
    // Different repeated values can have identical holders in a damaged snapshot.
    // Keep one finding per key even when their published identity lists coincide.
    for (key, ids) in keys {
        if let Some(group) = duplicate_group(&key, ids) {
            findings.push(group);
        }
    }
    findings.sort_unstable();
    findings
}

fn duplicate_group(key: &Key<'_>, mut ids: Vec<Identity>) -> Option<Finding> {
    ids.sort_unstable();
    let kind = match key {
        Key::Name(..) => Broken::NameTwice,
        Key::Bytes(_) => {
            // A repeated row alone does not establish that two assets share bytes.
            ids.dedup();
            Broken::BytesAlreadyHeld
        }
    };
    (ids.len() >= 2).then_some(Finding {
        part: "document",
        kind,
        things: ids,
    })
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
const CONTENT: u8 = 128;

fn kind(own: &Own) -> u8 {
    match own {
        Own::Story(_) | Own::Paragraph(_) | Own::Frame(_) => CONTENT,
        Own::Project(_) => PROJECT,
        Own::Docket(_) => DOCKET,
        Own::Style(_) => STYLE,
        Own::Page(_) => PAGE,
        Own::Asset { .. } => ASSET,
        Own::Original { .. } => ORIGINAL,
        Own::Format { .. } => FORMAT,
    }
}

/// Owned uniqueness key stored in `Document`'s maintained structural index.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum OwnedKey {
    Name(u8, String),
    Bytes([u8; 32]),
}

/// Maintained copy-on-write structural integrity index kept in sync with `Document::rows`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct StructuralIndex {
    content: usize,
    keys: Occurrences<OwnedKey>,
    incoming_links: Occurrences<Identity>,
}
impl StructuralIndex {
    fn adjust(&mut self, own: &Own, add: bool) {
        let Facts { key, link } = facts(own);
        if let Some(k) = key {
            self.keys.adjust(&k.to_owned(), add);
        }
        if let Some((target, _)) = link {
            self.incoming_links.adjust(&target, add);
        }
    }
    pub(crate) fn insert_row(&mut self, _id: Identity, own: &Own) {
        if kind(own) == CONTENT {
            self.content = self.content.strict_add(1);
        }
        self.adjust(own, true);
    }
    pub(crate) fn remove_row(&mut self, _id: Identity, own: &Own) {
        if kind(own) == CONTENT {
            self.content = self.content.strict_sub(1);
        }
        self.adjust(own, false);
    }
    pub(crate) fn replace_own(&mut self, _id: Identity, before: &Own, after: &Own) {
        let old = facts(before);
        let new = facts(after);
        if old.key != new.key || old.link != new.link {
            self.adjust(before, false);
            self.adjust(after, true);
        }
    }
    fn is_unique(&self, key: &Key<'_>) -> bool {
        self.keys.get(&key.to_owned()) == 1
    }
    fn incoming_count(&self, id: Identity) -> usize {
        self.incoming_links.get(&id)
    }
}

/// A value that no other row may share.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Key<'row> {
    Name(u8, &'row str),
    Bytes([u8; 32]),
}

impl Key<'_> {
    fn to_owned(&self) -> OwnedKey {
        match self {
            Self::Name(k, s) => OwnedKey::Name(*k, (*s).to_owned()),
            Self::Bytes(b) => OwnedKey::Bytes(*b),
        }
    }
}

/// What the rest of the document must satisfy for one row.
struct Facts<'row> {
    key: Option<Key<'row>>,
    link: Option<(Identity, u8)>,
}

// Whether a link may name this kind. `check_format_link` finds a link to any other kind broken.
fn is_linkable(kind: u8) -> bool {
    matches!(kind, ASSET | ORIGINAL | FORMAT)
}

// Every field the shortcut can accept is named, nested ones too, so a new one does not compile
// until its author says whether other rows bear on it. A style name has a distinct uniqueness namespace. `Own::problems` checks values that stand alone.
fn facts(own: &Own) -> Facts<'_> {
    let (key, link) = match own {
        Own::Story(_)
        | Own::Paragraph(_)
        | Own::Frame(_)
        | Own::Project(ProjectFacts {
            title: _,
            author: _,
            language: _,
        }) => (None, None),
        Own::Docket(DocketFacts {
            name,
            facing: _,
            first_number: _,
        }) => (Some(Key::Name(DOCKET, name)), None),
        Own::Style(BaseStyle { name, formats: _ }) => (Some(Key::Name(STYLE, name)), None),
        Own::Page(PageFacts {
            size: PageSize {
                width: _,
                height: _,
            },
            working,
        }) => (None, working.map(|id| (id, FORMAT))),
        Own::Asset {
            fingerprint,
            label: _,
        } => (Some(Key::Bytes(*fingerprint)), None),
        Own::Original { asset, hidden: _ } => (None, Some((*asset, ASSET))),
        Own::Format {
            original,
            definition: PageFormat { border_width: _ },
        } => (None, original.map(|id| (id, ORIGINAL))),
    };
    Facts { key, link }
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
            Own::Story(_)
            | Own::Frame(_)
            | Own::Paragraph(_)
            | Own::Style(_)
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
        let Some((target, required)) = facts(&owner.own).link else {
            return;
        };
        let allowed = if is_linkable(required) { required } else { 0 };
        check_target((owner.id, target), allowed, self.index, self.found);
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

// Finds a live row right on its own, its link right, and its uniqueness key uncontested.
fn is_sound_alone(trial: &Document, row: &LiveRow) -> bool {
    let mut found = Findings::new();
    check_row(trial.counter.value(), row, &mut found);
    let Facts { key, link } = facts(&row.own);
    let is_linked = link.is_none_or(|(target, required)| {
        trial
            .row(target)
            .is_some_and(|held| kind(&held.own) == required)
    });
    let is_unique = key.as_ref().is_none_or(|k| trial.index.is_unique(k));
    found.is_empty() && is_unique && is_linked
}
