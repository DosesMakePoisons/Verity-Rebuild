//! Whole-document checks applied after assembling all rows and writes.
//!
//! Used by: `Document::open` and `Document::replay`.

use crate::counts::Counts as Occurrences;
use crate::{
    BaseStyle, Broken, DocketFacts, Finding, Identity, IdentityCounter, LiveRow, Own, PageFacts,
    PageFormat, PageSize, ProjectFacts,
};
use std::collections::{BTreeMap, BTreeSet};

mod local;
pub(crate) use local::holds_locally;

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
    if index.values().any(|k| k & (CONTENT | STORY) != 0) {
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
const PROJECT: u16 = 1;
const DOCKET: u16 = 2;
const STYLE: u16 = 4;
const PAGE: u16 = 8;
const ASSET: u16 = 16;
const ORIGINAL: u16 = 32;
const FORMAT: u16 = 64;
const CONTENT: u16 = 128;
const STORY: u16 = 256;

fn kind(own: &Own) -> u16 {
    match own {
        Own::Story(_) => STORY,
        Own::Paragraph(_) | Own::Frame(_) => CONTENT,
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
    Name(u16, String),
    Bytes([u8; 32]),
}

/// Maintained copy-on-write structural integrity index kept in sync with `Document::rows`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct StructuralIndex {
    pub(crate) content: usize,
    keys: Occurrences<OwnedKey>,
    incoming_links: Occurrences<Identity>,
}
impl StructuralIndex {
    fn adjust(&mut self, own: &Own, add: bool) {
        let Facts { key, link } = facts(own);
        if let Some(k) = key {
            self.keys.adjust(&k.to_owned(), add);
        }
        for (target, _) in link.into_iter().flatten() {
            self.incoming_links.adjust(&target, add);
        }
    }
    pub(crate) fn insert_row(&mut self, _id: Identity, own: &Own) {
        if matches!(kind(own), CONTENT | STORY) {
            self.content = self.content.strict_add(1);
        }
        self.adjust(own, true);
    }
    pub(crate) fn remove_row(&mut self, _id: Identity, own: &Own) {
        if matches!(kind(own), CONTENT | STORY) {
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
    Name(u16, &'row str),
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
    link: [Option<(Identity, u16)>; 2],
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
        Own::Docket(DocketFacts { name, pagination }) => {
            return Facts {
                key: Some(Key::Name(DOCKET, name)),
                link: pagination
                    .links()
                    .map(|id| id.map(|target| (target, FORMAT))),
            };
        }
        Own::Style(BaseStyle { name, formats: _ }) => (Some(Key::Name(STYLE, name)), None),
        Own::Page(PageFacts {
            size: PageSize {
                width: _,
                height: _,
            },
            working,
            role,
        }) => {
            return Facts {
                key: None,
                link: [
                    working.map(|id| (id, FORMAT)),
                    role.generator().map(|id| (id, STORY)),
                ],
            };
        }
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
    Facts {
        key,
        link: [link, None],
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
    allowed: u16,
    index: &BTreeMap<Identity, u16>,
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
    index: &'check BTreeMap<Identity, u16>,
    found: &'check mut Findings,
    possible: BTreeSet<(Identity, u16)>,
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

    fn check_member(&mut self, ends: (Identity, Identity), allowed: u16, definite: &mut Counts) {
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

    fn check_links(&mut self, owner: &LiveRow) {
        for (target, required) in facts(&owner.own).link.into_iter().flatten() {
            check_target((owner.id, target), required, self.index, self.found);
        }
    }
}

fn check_edges(
    rows: &[&LiveRow],
    index: &BTreeMap<Identity, u16>,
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
        edges.check_links(owner);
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
