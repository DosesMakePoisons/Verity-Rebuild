//! Authenticated version evidence on a captured file.
use super::Walk;
use crate::RecordRefusal;
use crate::grammar::RecordKind;
use crate::types::MAX_NUMBER;
use crate::types::ProjectId;
use crate::wire::{self, Part};
use crate::{FieldValue, FileFailure, InTheWay};

/// Sea 5's first five fields, after their whole part's fingerprint was checked.
fn newer_form(bytes: &[u8]) -> Option<(ProjectId, i64)> {
    let [form, project, number, seal, kind] = wire::prefix(bytes)?;
    let found = form.whole().filter(|v| *v > 1)?;
    let claimed = project.bytes()?.try_into().ok()?;
    ((1..=MAX_NUMBER).contains(&number.whole()?)
        && seal.bytes()?.len() == crate::digest::FINGERPRINT_BYTES
        && RecordKind::parse(kind.whole()?).is_some())
    .then_some((claimed, found))
}
impl Walk<'_> {
    pub(super) fn check_form(&mut self, bytes: &[u8]) -> Result<(), FileFailure> {
        let Some((claimed, found)) = newer_form(bytes) else {
            return Ok(());
        };
        if self.project == Some(claimed) {
            return Err(self.version(RecordRefusal::NewerForm, found));
        }
        self.unbound_version |= self.project.is_none();
        Ok(())
    }
    pub(super) fn next_version_offset(&mut self, next: u64) -> u64 {
        if !self.unbound_version || self.project.is_none() {
            return next;
        }
        // A sound form-one record now identifies the project. Rewalk once to judge any
        // earlier version prefixes in file order without retaining a table of strangers.
        *self = Self {
            project: self.project,
            header_seal: self.header_seal,
            ..Self::new(self.report.captured_len, self.journal.take())
        };
        0
    }
    fn version(&self, name: RecordRefusal, found: i64) -> FileFailure {
        FileFailure::record(
            name,
            InTheWay::Version {
                found,
                supported: 1,
            },
        )
        .reported(&self.report)
    }
    pub(super) fn header(&mut self, part: Part, bytes: &[u8]) -> Result<bool, FileFailure> {
        if part.offset != 0 {
            return Ok(false);
        }
        let Some([label, version]) = wire::prefix(bytes) else {
            return Ok(false);
        };
        if label.text() != Some("Verity save") {
            return Ok(false);
        }
        if let Some(found) = version.whole().filter(|n| *n > 1) {
            return Err(self.version(RecordRefusal::NewerLayout, found));
        }
        let Some(FieldValue::Group(fields)) = wire::decode(bytes) else {
            return Ok(false);
        };
        let [_, FieldValue::Whole(1), identity] = fields.as_slice() else {
            return Ok(false);
        };
        let Some(project) = identity.bytes().and_then(|v| v.try_into().ok()) else {
            return Ok(false);
        };
        self.project = Some(project);
        self.header_seal = Some(part.seal);
        Ok(true)
    }
}
