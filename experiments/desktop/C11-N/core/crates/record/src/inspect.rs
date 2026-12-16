//! Captured-extent read-only inspection of a native alpha save.
//! Used by: open callers, verified asset lookup and failed-publication recovery.
mod assets;
mod chain;
mod parts;
mod recovery;
mod state;
use crate::RecordRefusal;
use crate::digest::Fingerprint;
use crate::disk::{Disk, LocalDisk};
use crate::journal::Joined;
use std::io::{Read, Seek};
mod versions;
use crate::types::{InTheWay, ProjectId, SealedRecord, finding};
use crate::wire::{self, Part};
use crate::{Actor, Coverage, RecordError, Report};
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
    pub(crate) remaining: Option<u64>,
    pub(crate) file: File,
    assets: BTreeMap<Fingerprint, Vec<Part>>,
    asset_neighbors: assets::Neighbors,
    captured_end: u64,
}
/// Only asset rows require a stored body. Other rows add no lookup to the opening scan.
/// Used by: `inspect::finish`.
fn asset_hash(own: &Own) -> Option<Fingerprint> {
    if let Own::Asset { fingerprint, .. } = own {
        Some(*fingerprint)
    } else {
        None
    }
}
/// Return the last checked revision and its evidence. Refuse a missing project, record or
/// readable snapshot. Report absent assets without discarding the document.
/// Used by: `inspect_handle`.
fn finish(
    file: File,
    project: Option<ProjectId>,
    replay: state::Replay,
    mut evidence: recovery::Evidence,
) -> Result<Inspection, RecordError> {
    if evidence.report.captured_len == 0 {
        evidence.report.findings.push(finding(
            RecordRefusal::HeaderUnsound,
            (0, 0),
            (None, None),
            InTheWay::None,
        ));
    }
    evidence.report.warning = evidence.recovery_warning();
    // Opn 3 and Dmg 5: a header alone supplies no record, even if it identifies the project.
    let project = project.filter(|_| evidence.has_record()).ok_or_else(|| {
        RecordError::record(RecordRefusal::NotASave, InTheWay::None).reported(&evidence.report)
    })?;
    let (replayed_document, first, time, journal) = replay.finish();
    let document = replayed_document.ok_or_else(|| {
        RecordError::record(RecordRefusal::NoSnapshotReadable, InTheWay::None)
            .reported(&evidence.report)
    })?;
    let missing: Vec<_> = journal
        .changes
        .asset_ids()
        .filter_map(|id| document.row(id))
        .filter_map(|row| asset_hash(&row.own))
        .filter(|hash| !evidence.assets.contains_key(hash))
        .collect();
    let coverage = if evidence.report.first_unapplied.is_none() {
        Coverage::Current
    } else {
        Coverage::Prefix
    };
    let remaining = journal.remaining(&evidence.report);
    let mut view = Inspection {
        remaining,
        starting_snapshot: journal.starting_snapshot.ok_or_else(|| {
            RecordError::record(RecordRefusal::WorkingFault, InTheWay::None)
                .reported(&evidence.report)
        })?,
        last_change: journal.last_change,
        unsupported: journal.unsupported,
        coverage,
        project,
        document,
        snapshot_time: time,
        roll: first.into_iter().collect(),
        captured_end: evidence.report.captured_len,
        report: evidence.report,
        file,
        assets: evidence.assets,
        asset_neighbors: evidence.neighbors,
    };
    for hash in missing {
        view.missing(hash);
    }
    Ok(view)
}

/// Reject malformed or foreign records before checking the link. Only joined records reach replay.
/// Used by: `scan`.
fn decide(
    source: &mut versions::Source,
    chain: &mut chain::Chain,
    replay: &mut state::Replay,
    input: (Part, &crate::FieldValue),
) -> Option<recovery::Decision> {
    let (part, fields) = input;
    let record = source.record(fields)?;
    let entry = Joined {
        record: &record,
        head: SealedRecord {
            number: record.number,
            seal: part.seal,
        },
        extent: (part.offset, part.end.saturating_sub(part.offset)),
    };
    let link = chain.advance(source.header_seal, entry);
    let outcome = if matches!(link, Some(chain::Link::Joined)) {
        replay.advance(entry)
    } else {
        state::Outcome::Unchanged
    };
    Some(recovery::Decision {
        head: entry.head,
        link,
        outcome,
    })
}

/// Search rejected bytes for nested parts. Return no replay when the project identity
/// requires a second pass. A newer version or a read error ends the scan.
/// Used by: `inspect_handle`.
fn scan(
    file: &mut (impl Read + Seek),
    budget: &mut parts::Budget,
    evidence: &mut recovery::Evidence,
    source: &mut versions::Source,
) -> Result<Option<state::Replay>, RecordError> {
    let mut chain = chain::Chain::default();
    let mut replay = state::Replay::default();
    let mut start = 0;
    let mut search = start;
    while let Some((part, contents)) = parts::next_part(file, search, budget)? {
        search = part.offset.saturating_add(1);
        let decision = match contents {
            parts::Contents::Record(bytes) => {
                source.check_form(&bytes)?;
                wire::decode(&bytes)?
                    .and_then(|fields| decide(source, &mut chain, &mut replay, (part, &fields)))
            }
            parts::Contents::Header(bytes) if !source.accept_header(part, &bytes)? => continue,
            parts::Contents::Header(_) | parts::Contents::Opaque => None,
            parts::Contents::Asset => {
                evidence.asset(part);
                None
            }
        };
        match decision {
            Some(result) => evidence.record(start, part, result),
            None if part.kind == Some(wire::PartKind::Record) => continue,
            None => {
                evidence.part(start, part, None);
                evidence.verified(part);
            }
        }
        start = part.end;
        if source.take_rescan_request() {
            return Ok(None);
        }
        search = start;
    }
    evidence.run(start, budget.end, None);
    evidence.trailing_damage();
    Ok(Some(replay))
}
/// Opens one read-only handle and checks its captured extent, including later version evidence.
/// # Errors
/// Refuses a newer version, a read failure, an unusable starting document or an alpha
/// reading limit (64 MiB per metadata body, one million decoded items per body and
/// eight file lengths plus 16 MiB of candidate metadata reads per opening). The error
/// carries the report when inspection has gathered evidence.
/// Used by: `native_file::support::checked`, `title_append::check_reopen`.
pub fn open_file(path: &Path) -> Result<Inspection, RecordError> {
    open_on(&mut LocalDisk, path)
}

/// Open through the caller's disk, including a fresh inspection after a failed save.
/// Used by: `open_file`, `write::recovery`.
pub(crate) fn open_on(disk: &mut impl Disk, path: &Path) -> Result<Inspection, RecordError> {
    let file = disk.open_read(path).map_err(RecordError::read)?;
    inspect_handle(disk, file)
}

/// A retry sees the original extent and continues to use the same disk and file.
/// Used by: `open_on`, `append::append_on`, `append_io::rebuild`.
pub(crate) fn inspect_handle(
    disk: &mut impl Disk,
    mut file: File,
) -> Result<Inspection, RecordError> {
    let captured_len = file.metadata().map_err(RecordError::read)?.len();
    // Opn 4. The first record may establish the project for a single second pass.
    let mut source = versions::Source::default();
    let mut budget = parts::Budget::new(captured_len);
    for _ in 0..2 {
        let mut evidence = recovery::Evidence::new(captured_len);
        let result = scan(
            &mut disk.reader(&mut file),
            &mut budget,
            &mut evidence,
            &mut source,
        )
        .map_err(|error| error.reported(&evidence.report))?;
        if let Some(replay) = result {
            return finish(file, source.project, replay, evidence);
        }
    }
    Err(RecordError::record(
        RecordRefusal::WorkingFault,
        InTheWay::None,
    ))
}
