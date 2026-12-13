//! Verified access to original asset bytes in one captured file.
//! Used by: Record's inspection path and callers reading saved assets.
use super::Inspection;
use crate::RecordRefusal;
use crate::digest::Fingerprint;
use crate::types::finding;
use crate::{InTheWay, RecordError, wire};
use std::collections::BTreeMap;
use std::io::{Seek, SeekFrom};

pub use crate::asset_stream::AssetBytes;

type Sides = (Option<u64>, Option<u64>);

/// The Change reader locates a failed lookup at the last copy, or EOF if none exists.
/// Keep only the latest pair for each fingerprint, even on a long journal.
#[derive(Debug, Default)]
pub(super) struct Neighbors {
    preceding: Option<u64>,
    pending: Vec<Fingerprint>,
    copies: BTreeMap<Fingerprint, Sides>,
}

impl Neighbors {
    /// Remember the preceding record for this copy until a following record arrives.
    /// Used by: `Evidence::asset`.
    pub(super) fn asset(&mut self, hash: Fingerprint) {
        self.copies.insert(hash, (self.preceding, None));
        self.pending.push(hash);
    }

    /// Close the gap around every asset since the preceding record, then start the next gap.
    /// Used by: `Evidence::part`.
    pub(super) fn record(&mut self, number: u64) {
        for hash in self.pending.drain(..) {
            self.copies.insert(hash, (self.preceding, Some(number)));
        }
        self.preceding = Some(number);
    }

    /// Use the latest copy's neighbors. An absent body belongs at the captured end, after the
    /// last record seen.
    /// Used by: `Inspection::missing`.
    fn sides(&self, hash: &Fingerprint) -> Sides {
        self.copies
            .get(hash)
            .copied()
            .unwrap_or((self.preceding, None))
    }
}

impl Inspection {
    /// Finds the newest verified copy of these original bytes and reads only its captured extent.
    /// # Errors
    /// Records missing or corrupt copies, or preserves an I/O error within the captured extent.
    /// Used by: `native_file::assets::read_asset`.
    pub fn asset_bytes(&mut self, hash: Fingerprint) -> Result<AssetBytes<'_>, RecordError> {
        self.asset_on(&mut crate::disk::LocalDisk, hash)
    }

    /// Check the captured copies through the disk before lending out the file.
    /// Used by: `Inspection::asset_bytes`.
    pub(crate) fn asset_on(
        &mut self,
        disk: &mut impl crate::disk::Disk,
        hash: Fingerprint,
    ) -> Result<AssetBytes<'_>, RecordError> {
        let copies = self.assets.get(&hash).map_or(&[][..], Vec::as_slice);
        let found = wire::verified_copy(&mut disk.reader(&mut self.file), copies, hash)
            .map_err(|error| RecordError::read(error).reported(&self.report))?;
        if let Some(verified) = found {
            self.file
                .seek(SeekFrom::Start(verified.part.body))
                .map_err(RecordError::read)?;
            return Ok(AssetBytes::new(
                &mut self.file,
                verified.part.length,
                verified.chunks,
            ));
        }
        self.missing(hash);
        Err(RecordError::record(
            RecordRefusal::AssetBytesMissing,
            InTheWay::Fingerprint(hash),
        )
        .reported(&self.report))
    }
    /// Insert one finding per fingerprint in byte order, at the last copy or at the captured
    /// end if there was none.
    /// Used by: `inspect::finish`, `Inspection::asset_on`.
    pub(super) fn missing(&mut self, hash: Fingerprint) {
        let cause = InTheWay::Fingerprint(hash);
        if self
            .report
            .findings
            .iter()
            .any(|finding| finding.refusal.cause == cause)
        {
            return;
        }
        let part = self.assets.get(&hash).and_then(|copies| copies.last());
        let offset = part.map_or(self.report.captured_len, |part| part.offset);
        let length = part.map_or(0, |part| part.end.saturating_sub(part.offset));
        let findings = &mut self.report.findings;
        let position = findings.partition_point(|finding| finding.offset <= offset);
        let sides = self.asset_neighbors.sides(&hash);
        let entry = finding(
            RecordRefusal::AssetBytesMissing,
            (offset, length),
            sides,
            cause,
        );
        findings.insert(position, entry);
    }
}
