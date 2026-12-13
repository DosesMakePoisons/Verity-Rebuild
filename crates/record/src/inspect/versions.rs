//! Authenticated version evidence on a captured file.
//! Used by: `inspect::scan` and `inspect::decide`.
use crate::RecordRefusal;
use crate::digest::Fingerprint;
use crate::grammar::RecordKind;
use crate::snapshot::{self, Record};
use crate::types::MAX_NUMBER;
use crate::types::ProjectId;
use crate::wire::{self, Part};
use crate::{FieldValue, InTheWay, RecordError};

/// Sea 5's first five fields, after their whole part's fingerprint was checked.
/// Used by: `Source::check_form`.
fn newer_form(bytes: &[u8]) -> Option<(ProjectId, i64)> {
    let [form, project, number, seal, kind] = wire::prefix(bytes)?;
    let found = form.whole().filter(|version| *version > 1)?;
    let claimed = project.bytes()?.try_into().ok()?;
    ((1..=MAX_NUMBER).contains(&number.whole()?)
        && seal.bytes()?.len() == crate::digest::FINGERPRINT_BYTES
        && RecordKind::parse(kind.whole()?).is_some())
    .then_some((claimed, found))
}
/// Project and version evidence is private to physical recognition.
#[derive(Default)]
pub(super) struct Source {
    pub(super) project: Option<ProjectId>,
    pub(super) header_seal: Option<Fingerprint>,
    pub(super) header_present: bool,
    unbound_version: bool,
}
impl Source {
    /// The first admitted record can establish the project even without the header.
    /// Used by: `inspect::decide`.
    pub(super) fn record<'a>(&mut self, fields: &'a FieldValue) -> Option<Record<'a>> {
        let record = snapshot::parse_record(fields, crate::grammar::has_write_shapes)?;
        if self
            .project
            .is_some_and(|project| record.project != project)
        {
            return None;
        }
        if self.project.is_none() {
            self.project = Some(record.project);
            let mut header = Vec::new();
            wire::encode(&wire::header(&record.project), &mut header);
            self.header_seal = Some(crate::fingerprint(&header));
        }
        Some(record)
    }

    /// Refuse a newer form belonging to this project. If the project is still unknown, remember
    /// that the prefix needs a second look.
    /// Used by: `inspect::scan`.
    pub(super) fn check_form(&mut self, bytes: &[u8]) -> Result<(), RecordError> {
        let Some((claimed, found)) = newer_form(bytes) else {
            return Ok(());
        };
        if self.project == Some(claimed) {
            return Err(Self::version(RecordRefusal::NewerForm, found));
        }
        self.unbound_version |= self.project.is_none();
        Ok(())
    }
    /// Revisit earlier authenticated prefixes once the project becomes known.
    /// Used by: `inspect::scan`.
    pub(super) fn take_rescan_request(&mut self) -> bool {
        if self.project.is_none() {
            return false;
        }
        std::mem::take(&mut self.unbound_version)
    }
    /// Report the claimed version alongside the one this reader understands.
    /// Used by: `Source::accept_header`, `Source::check_form`.
    fn version(name: RecordRefusal, found: i64) -> RecordError {
        RecordError::record(
            name,
            InTheWay::Version {
                found,
                supported: 1,
            },
        )
    }
    /// Only a complete version-one header at byte zero sets the project. Refuse a recognized
    /// newer layout even if its remaining fields cannot be read.
    /// Used by: `inspect::scan`.
    pub(super) fn accept_header(&mut self, part: Part, bytes: &[u8]) -> Result<bool, RecordError> {
        if part.offset != 0 {
            return Ok(false);
        }
        let Some([label, version]) = wire::prefix(bytes) else {
            return Ok(false);
        };
        if label.text() != Some("Verity save") {
            return Ok(false);
        }
        if let Some(found) = version.whole().filter(|number| *number > 1) {
            return Err(Self::version(RecordRefusal::NewerLayout, found));
        }
        let Some(FieldValue::Group(fields)) = wire::decode(bytes) else {
            return Ok(false);
        };
        let [_, FieldValue::Whole(1), identity] = fields.as_slice() else {
            return Ok(false);
        };
        let Some(project) = identity.bytes().and_then(|bytes| bytes.try_into().ok()) else {
            return Ok(false);
        };
        self.project = Some(project);
        self.header_seal = Some(part.seal);
        self.header_present = true;
        Ok(true)
    }
}
