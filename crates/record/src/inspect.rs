//! Captured-extent read-only inspection of a native alpha save.
//! Used by: open callers, verified asset lookup and failed-publication recovery.
mod assets;
mod recovery;
use crate::RecordRefusal;
use crate::changes::{Declarations, History, SavedGroup};
use crate::digest::Fingerprint;
use crate::grammar::{RecordKind, SnapshotReason};
use crate::journal::{Issue, Joined, Progress};
mod versions;
use crate::snapshot::{self, Record};
use crate::types::{InTheWay, ProjectId, SealedRecord, finding};
use crate::wire::{self, Part, PartKind};
use crate::{Actor, Coverage, FieldValue, FileFailure, Report, fingerprint};
pub use assets::AssetBytes;
use std::{collections::BTreeMap, fs::File, path::Path};
use verity_document::{Document, Own};

/// Read-only view backed by one open file and a captured extent.
/// Used by: `inspect_first_file`, `native_file::assets::read_asset`.
#[derive(Debug)]
pub struct Inspection {
    /// Whether the checked state reaches the captured end.
    /// Used by: `tests/native_file/publication.rs`.
    pub coverage: Coverage,
    /// Project from the verified header or record.
    /// Used by: `write::recovery`.
    pub project: ProjectId,
    /// Checked roll in identity order.
    /// Used by: `tests/native_file/publication.rs`.
    pub roll: Vec<Actor>,
    /// Checked Document revision.
    /// Used by: `tests/native_file/publication.rs`.
    pub document: Document,
    /// Time supplied by its snapshot.
    /// Used by: `tests/native_file/publication.rs`.
    pub snapshot_time: Option<i64>,
    /// Captured inspection evidence.
    /// Used by: `write::recovery`.
    pub report: Report,
    pub(crate) file: File,
    assets: BTreeMap<Fingerprint, Vec<Part>>,
    asset_neighbors: Option<assets::Neighbors>,
}
fn asset_hash(own: &Own) -> Option<Fingerprint> {
    if let Own::Asset { fingerprint, .. } = own {
        Some(*fingerprint)
    } else {
        None
    }
}
fn decoded<'a>(
    fields: &'a FieldValue,
    history: Option<&History>,
    declarations: &mut Declarations,
) -> Option<(Record<'a>, Option<SavedGroup>)> {
    let Some(history) = history else {
        return Some((snapshot::record(fields, crate::grammar::writes)?, None));
    };
    let mut saved = None;
    let record = snapshot::record(fields, |writes| {
        saved = history.decode(writes, declarations);
        saved.is_some()
    })?;
    Some((record, saved))
}
#[derive(Default)]
struct Walk<'a> {
    journal: Option<&'a mut Progress>,
    project: Option<ProjectId>,
    previous: Option<SealedRecord>,
    header_seal: Option<Fingerprint>,
    first: Option<Actor>,
    time: Option<i64>,
    doc: Option<Document>,
    assets: BTreeMap<Fingerprint, Vec<Part>>,
    asset_neighbors: Option<assets::Neighbors>,
    report: Report,
    bad_start: Option<u64>,
    numbered_findings: usize,
    record_finding: Option<usize>,
    unbound_version: bool,
    chain_broken: bool,
}
impl<'a> Walk<'a> {
    fn new(captured_len: u64, journal: Option<&'a mut Progress>) -> Self {
        Self {
            asset_neighbors: journal
                .as_ref()
                .is_some_and(|p| p.changes.is_some())
                .then(assets::Neighbors::default),
            journal,
            report: Report {
                captured_len,
                ..Report::default()
            },
            ..Self::default()
        }
    }
    fn state(&mut self, record: &Record<'_>, head: SealedRecord) -> Result<(), Issue> {
        match (record.number, record.kind) {
            (1, RecordKind::Roll) => {
                self.first = Some(
                    snapshot::first_actor(record)
                        .ok_or((RecordRefusal::NotByTheRules, InTheWay::None))?,
                );
                self.time = record.time;
            }
            (2, RecordKind::Snapshot) => self.start_snapshot(record, head)?,
            _ => return Err((RecordRefusal::NotByTheRules, InTheWay::None)),
        }
        Ok(())
    }
    fn start_snapshot(&mut self, record: &Record<'_>, head: SealedRecord) -> Result<(), Issue> {
        let first = self
            .first
            .as_ref()
            .ok_or((RecordRefusal::SnapshotUnreadable, InTheWay::None))?;
        let doc = snapshot::checked(record, first, self.time)?;
        self.report.state_at = Some(head);
        if let Some(history) = self.journal.as_mut().and_then(|p| p.changes.as_mut()) {
            history.start(&doc);
        }
        if let Some(journal) = &mut self.journal {
            journal.starting_snapshot = Some(head);
            journal.clean_initial = self.report.findings.is_empty()
                && record.content.first().and_then(SnapshotReason::parse)
                    == Some(SnapshotReason::First);
        }
        self.doc = Some(doc);
        Ok(())
    }
    fn apply(&mut self, part: Part, record: &Record<'_>, saved: Option<SavedGroup>) {
        let extent = (part.offset, part.end.saturating_sub(part.offset));
        let previous_number = self.previous.map_or(0, |p| p.number);
        if record.number <= previous_number {
            self.chain_broken = true;
            self.problem(
                extent,
                record.number,
                (RecordRefusal::RecordOutOfTurn, InTheWay::None),
            );
            return;
        }
        let previous = self.previous.map(|p| p.seal).or(self.header_seal);
        if record.number != previous_number.saturating_add(1) {
            self.chain_broken = true;
            self.problem(
                (part.offset, 0),
                record.number,
                (RecordRefusal::RecordMissing, InTheWay::None),
            );
        } else if previous != Some(record.previous) {
            self.chain_broken = true;
            self.problem(
                (part.offset, 0),
                record.number,
                (RecordRefusal::DoesNotJoin, InTheWay::None),
            );
        }
        let head = SealedRecord {
            number: record.number,
            seal: part.seal,
        };
        if matches!(saved, Some(SavedGroup::UnknownKind)) {
            self.chain_broken = true;
        }
        if self.report.first_unapplied.is_none() {
            self.apply_joined(Joined {
                record,
                head,
                extent,
                saved,
            });
        }
        if !self.chain_broken {
            self.report.last_joined = Some(head);
        }
        self.previous = Some(head);
    }
    fn apply_joined(&mut self, joined: Joined<'_>) {
        if joined.record.number > 2 {
            self.continue_journal(joined);
            return;
        }
        if let Err(issue) = self.state(joined.record, joined.head) {
            // The physical grammar checked this joined record before state application.
            self.problem(joined.extent, joined.head.number, issue);
        }
    }
    fn continue_journal(&mut self, joined: Joined<'_>) {
        let (head, extent) = (joined.head, joined.extent);
        let (Some(journal), Some(document), Some(first)) =
            (&mut self.journal, &self.doc, &self.first)
        else {
            self.stop(extent.0, Some(head.number));
            return;
        };
        match journal.apply(joined, first, document) {
            Ok(Some(next)) => {
                self.doc = Some(next);
                self.report.state_at = Some(head);
            }
            Ok(None) => self.stop(extent.0, Some(head.number)),
            Err(issue) => self.problem(extent, head.number, issue),
        }
    }
    fn record(&mut self, part: Part, bytes: &[u8]) -> Result<bool, FileFailure> {
        self.check_form(bytes)?;
        let Some(fields) = wire::decode(bytes) else {
            return Ok(false);
        };
        let history = self.journal.as_ref().and_then(|p| p.changes.as_ref());
        let mut declarations = Declarations::default();
        let Some((record, saved)) = decoded(&fields, history, &mut declarations) else {
            return Ok(false);
        };
        if self.project.is_some_and(|p| record.project != p) {
            return Ok(false);
        }
        if let Some(neighbors) = &mut self.asset_neighbors {
            neighbors.record(record.number);
        }
        if let Some(finding) = self
            .record_finding
            .take()
            .and_then(|i| self.report.findings.get_mut(i))
        {
            finding.after = Some(record.number);
        }
        if self.project.is_none() {
            self.project = Some(record.project);
            let mut header = Vec::new();
            wire::encode(&wire::header(&record.project), &mut header);
            self.header_seal = Some(fingerprint(&header));
        }
        // A sound asset or opaque part ends a damaged byte range but supplies no record number.
        let gaps = self.report.findings.iter_mut().skip(self.numbered_findings);
        for gap in gaps.filter(|f| {
            f.after.is_none()
                && [
                    RecordRefusal::UnsoundRun.name(),
                    RecordRefusal::HeaderUnsound.name(),
                ]
                .contains(&f.name)
        }) {
            gap.after = Some(record.number);
        }
        self.run(part.offset, Some(record.number));
        self.numbered_findings = self.report.findings.len();
        let already_stopped = self.report.first_unapplied.is_some();
        self.apply(part, &record, saved);
        if !self.chain_broken
            && let Some(journal) = self.journal.as_mut()
            && (already_stopped || journal.unsupported.is_some())
            && let Some(history) = journal.changes.as_mut()
        {
            history.scan_kinds.observe(declarations, &record);
        }
        Ok(true)
    }
    fn note_asset(&mut self, part: Part) {
        if let Some(neighbors) = &mut self.asset_neighbors {
            neighbors.asset(part.seal);
        }
        self.assets.entry(part.seal).or_default().push(part);
    }
    fn accept(&mut self, file: &mut File, part: Part) -> Result<bool, FileFailure> {
        match part.kind {
            Some(PartKind::Header | PartKind::Record) => self.metadata_part(file, part),
            Some(PartKind::Asset) => {
                self.note_asset(part);
                Ok(true)
            }
            Some(PartKind::Mark) => Ok(false),
            None => Ok(true),
        }
    }
    fn metadata_part(&mut self, file: &mut File, part: Part) -> Result<bool, FileFailure> {
        let bytes = wire::read_body(file, part).map_err(FileFailure::read)?;
        if fingerprint(&bytes) != part.seal {
            return Ok(false);
        }
        if part.kind == Some(PartKind::Header) {
            self.header(part, &bytes)
        } else {
            self.record(part, &bytes)
        }
    }
    fn advance(&mut self, file: &mut File, offset: u64) -> Result<u64, FileFailure> {
        let extent = self.report.captured_len;
        if let Some(part) = wire::part_at(file, offset, extent).map_err(FileFailure::read)?
            && self.accept(file, part)?
        {
            self.check_missing_header(part);
            self.run(offset, None);
            self.update_verified_end(part);
            return Ok(part.end);
        }
        self.bad_start.get_or_insert(offset);
        wire::next_marker(file, offset.saturating_add(1), extent).map_err(FileFailure::read)
    }
    fn check_missing_header(&mut self, part: Part) {
        if part.offset == 0 && part.kind != Some(PartKind::Header) {
            self.report.findings.insert(
                0,
                finding(
                    RecordRefusal::HeaderUnsound,
                    (0, 0),
                    (None, self.previous.map(|p| p.number)),
                    InTheWay::None,
                ),
            );
        }
    }
    fn update_verified_end(&mut self, part: Part) {
        // A reconstructed header can anchor a record chain but cannot fill a byte gap.
        if !self.chain_broken && self.report.verified_end == part.offset {
            self.report.verified_end = part.end;
        }
    }
    fn scan(&mut self, file: &mut File) -> Result<(), FileFailure> {
        let mut offset = 0;
        while offset < self.report.captured_len {
            offset = self.advance(file, offset)?;
            offset = self.next_version_offset(offset);
        }
        self.run(self.report.captured_len, None);
        Ok(())
    }
    fn finish(mut self, file: File) -> Result<Inspection, FileFailure> {
        if self.report.captured_len == 0 {
            self.report.findings.push(finding(
                RecordRefusal::HeaderUnsound,
                (0, 0),
                (None, None),
                InTheWay::None,
            ));
        }
        self.report.warning = self.recovery_warning();
        let project = self.project.ok_or_else(|| {
            FileFailure::record(RecordRefusal::NotASave, InTheWay::None).reported(&self.report)
        })?;
        let document = self.doc.ok_or_else(|| {
            FileFailure::record(RecordRefusal::NoSnapshotReadable, InTheWay::None)
                .reported(&self.report)
        })?;
        let missing: Vec<_> = document
            .snapshot()
            .rows
            .into_iter()
            .filter_map(|r| asset_hash(&r.own))
            .filter(|f| !self.assets.contains_key(f))
            .collect();
        let coverage = if self.report.first_unapplied.is_none() {
            Coverage::Current
        } else {
            Coverage::Prefix
        };
        let mut view = Inspection {
            coverage,
            project,
            document,
            snapshot_time: self.time,
            roll: self.first.into_iter().collect(),
            report: self.report,
            file,
            assets: self.assets,
            asset_neighbors: self.asset_neighbors,
        };
        for hash in missing {
            view.missing(hash);
        }
        Ok(view)
    }
}
/// Opens one read-only handle and checks its captured extent, including later version evidence.
/// # Errors
/// Returns a version refusal, a read error, or a report when no first Document can be built.
/// Used by: `write::recovery`, `native_file::support::checked`.
pub fn inspect_first_file(path: &Path) -> Result<Inspection, FileFailure> {
    inspect(path, None)
}
pub(crate) fn inspect(
    path: &Path,
    journal: Option<&mut Progress>,
) -> Result<Inspection, FileFailure> {
    inspect_handle(File::open(path).map_err(FileFailure::read)?, journal)
}
pub(crate) fn inspect_handle(
    mut file: File,
    journal: Option<&mut Progress>,
) -> Result<Inspection, FileFailure> {
    let captured_len = file.metadata().map_err(FileFailure::read)?.len();
    let mut walk = Walk::new(captured_len, journal);
    if let Err(failure) = walk.scan(&mut file) {
        return Err(failure.reported(&walk.report));
    }
    walk.finish(file)
}
