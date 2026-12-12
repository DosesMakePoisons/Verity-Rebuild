//! Captured-extent read-only inspection of a native alpha save.
//! Used by: open callers, verified asset lookup and failed-publication recovery.
mod assets;
mod chain;
mod parts;
mod recovery;
mod state;
use crate::RecordRefusal;
use crate::digest::Fingerprint;
use crate::journal::Joined;
mod versions;
use crate::snapshot;
use crate::types::{InTheWay, ProjectId, SealedRecord, finding};
use crate::wire::{self, Part};
use crate::{Actor, Coverage, FileFailure, Report, fingerprint};
pub use assets::AssetBytes;
use std::{collections::BTreeMap, fs::File, path::Path};
use verity_document::{Document, Own};

/// Read-only view backed by one open file and a captured extent.
/// Used by: `open_file`, `native_file::assets::read_asset`.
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
    /// Snapshot from which replay began.
    /// Used by: `append::split`.
    pub starting_snapshot: SealedRecord,
    /// Latest applied single project title write.
    /// Used by: `title_append::check_reopen`.
    pub last_change: Option<crate::AppliedTitle>,
    /// First joined record outside replay coverage.
    /// Used by: `append::split`.
    pub unsupported: Option<crate::UnsupportedRecord>,
    pub(crate) file: File,
    assets: BTreeMap<Fingerprint, Vec<Part>>,
    asset_neighbors: assets::Neighbors,
}
fn asset_hash(own: &Own) -> Option<Fingerprint> {
    if let Own::Asset { fingerprint, .. } = own {
        Some(*fingerprint)
    } else {
        None
    }
}
#[derive(Default)]
struct Walk {
    replay: state::Replay,
    project: Option<ProjectId>,
    chain: chain::Chain,
    header_seal: Option<Fingerprint>,
    header_present: bool,
    assets: BTreeMap<Fingerprint, Vec<Part>>,
    evidence: recovery::Evidence,
    unbound_version: bool,
}
impl Walk {
    fn new(captured_len: u64) -> Self {
        Self {
            evidence: recovery::Evidence::new(captured_len),
            ..Self::default()
        }
    }
    fn record(&mut self, start: u64, part: Part, bytes: &[u8]) -> Result<bool, FileFailure> {
        self.check_form(bytes)?;
        let Some(fields) = wire::decode(bytes) else {
            return Ok(false);
        };
        let Some(record) = snapshot::record(&fields, crate::grammar::writes) else {
            return Ok(false);
        };
        if self.project.is_some_and(|p| record.project != p) {
            return Ok(false);
        }
        if self.project.is_none() {
            self.project = Some(record.project);
            let mut header = Vec::new();
            wire::encode(&wire::header(&record.project), &mut header);
            self.header_seal = Some(fingerprint(&header));
        }
        let entry = Joined {
            record: &record,
            head: SealedRecord {
                number: record.number,
                seal: part.seal,
            },
            extent: (part.offset, part.end.saturating_sub(part.offset)),
        };
        let link = self.chain.advance(self.header_seal, entry);
        let outcome = if matches!(link, Some(chain::Link::Joined)) {
            self.replay.advance(entry, self.header_present)
        } else {
            state::Outcome::Unchanged
        };
        self.evidence.record(
            start,
            part,
            recovery::Decision {
                head: entry.head,
                link,
                outcome,
            },
        );
        Ok(true)
    }
    fn note_asset(&mut self, part: Part) {
        self.evidence.neighbors.asset(part.seal);
        self.assets.entry(part.seal).or_default().push(part);
    }
    /// A record is sound only after checking its project and grammar (Opn 2 and 3).
    fn accept(
        &mut self,
        start: u64,
        part: Part,
        contents: parts::Contents,
    ) -> Result<bool, FileFailure> {
        match contents {
            parts::Contents::Record(bytes) => return self.record(start, part, &bytes),
            parts::Contents::Header(bytes) if !self.header(part, &bytes)? => return Ok(false),
            parts::Contents::Header(_) => self.header_present = true,
            parts::Contents::Opaque => {}
            parts::Contents::Asset => self.note_asset(part),
        }
        self.evidence.part(start, part, None);
        self.evidence.verified(part);
        Ok(true)
    }
    fn finish(mut self, file: File) -> Result<Inspection, FileFailure> {
        if self.evidence.report.captured_len == 0 {
            self.evidence.report.findings.push(finding(
                RecordRefusal::HeaderUnsound,
                (0, 0),
                (None, None),
                InTheWay::None,
            ));
        }
        self.evidence.report.warning = self.evidence.recovery_warning();
        // Opn 3 and Dmg 5: a header alone supplies no record, even if it identifies the project.
        let project = self
            .project
            .filter(|_| self.evidence.has_record())
            .ok_or_else(|| {
                FileFailure::record(RecordRefusal::NotASave, InTheWay::None)
                    .reported(&self.evidence.report)
            })?;
        let (doc, first, time, journal) = self.replay.finish();
        let document = doc.ok_or_else(|| {
            FileFailure::record(RecordRefusal::NoSnapshotReadable, InTheWay::None)
                .reported(&self.evidence.report)
        })?;
        let missing: Vec<_> = document
            .snapshot()
            .rows
            .into_iter()
            .filter_map(|r| asset_hash(&r.own))
            .filter(|f| !self.assets.contains_key(f))
            .collect();
        let coverage = if self.evidence.report.first_unapplied.is_none() {
            Coverage::Current
        } else {
            Coverage::Prefix
        };
        let mut view = Inspection {
            starting_snapshot: journal.starting_snapshot.ok_or_else(|| {
                FileFailure::record(RecordRefusal::WorkingFault, InTheWay::None)
                    .reported(&self.evidence.report)
            })?,
            last_change: journal.last_change,
            unsupported: journal.unsupported,
            coverage,
            project,
            document,
            snapshot_time: time,
            roll: first.into_iter().collect(),
            report: self.evidence.report,
            file,
            assets: self.assets,
            asset_neighbors: self.evidence.neighbors,
        };
        for hash in missing {
            view.missing(hash);
        }
        Ok(view)
    }
}
/// The start of each search is also the start of any damage before its result.
fn scan(walk: &mut Walk, file: &mut File) -> Result<(), FileFailure> {
    let end = walk.evidence.report.captured_len;
    let mut start = 0;
    let mut search = start;
    while let Some((part, contents)) = parts::next(file, search, end)? {
        if !walk.accept(start, part, contents)? {
            search = part.offset.saturating_add(1);
            continue;
        }
        start = walk.next_version_offset(part.end);
        search = start;
    }
    walk.evidence.run(start, end, None);
    walk.evidence.trailing_damage();
    Ok(())
}
/// Opens one read-only handle and checks its captured extent, including later version evidence.
/// # Errors
/// Returns a version refusal, a read error, or a report when no first Document can be built.
/// Used by: `write::recovery`, `native_file::support::checked`.
pub fn open_file(path: &Path) -> Result<Inspection, FileFailure> {
    inspect_handle(File::open(path).map_err(FileFailure::read)?)
}
pub(crate) fn inspect_handle(mut file: File) -> Result<Inspection, FileFailure> {
    let captured_len = file.metadata().map_err(FileFailure::read)?.len();
    let mut walk = Walk::new(captured_len);
    if let Err(failure) = scan(&mut walk, &mut file) {
        return Err(failure.reported(&walk.evidence.report));
    }
    walk.finish(file)
}
