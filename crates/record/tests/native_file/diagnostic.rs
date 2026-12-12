//! Views of the public Record diagnostics used by the native file cases.
use super::support::{Cause, Notice};
use verity_record::{Cause as FileCause, FileFinding, FileRefusal};

fn detail(cause: &FileCause) -> Cause<'_> {
    match cause {
        FileCause::Version { found, supported } => Cause::Version {
            found: *found,
            supported: *supported,
        },
        FileCause::System(words) => Cause::System(words),
        FileCause::Document(origin) => Cause::Document(*origin),
        FileCause::Findings(rows) => Cause::Findings(rows),
        FileCause::Fingerprint(bytes) => Cause::Fingerprint(*bytes),
        FileCause::Change { .. }
        | FileCause::Actor(_)
        | FileCause::Source(_)
        | FileCause::Field { .. }
        | FileCause::None
        | FileCause::Limit(_) => Cause::Other,
    }
}

pub(super) fn refusal(file: &FileRefusal) -> Notice<'_> {
    Notice {
        part: file.part,
        name: file.name,
        sentence: file.sentence,
        cause: detail(&file.cause),
    }
}

pub(super) fn evidence(finding: &FileFinding) -> (Notice<'_>, u64) {
    let note = Notice {
        part: finding.part,
        name: finding.name,
        sentence: finding.sentence,
        cause: detail(&finding.cause),
    };
    (note, finding.byte_count)
}
