//! Views of the public Record diagnostics used by the native file cases.
use super::support::{InTheWay, Notice};
use verity_record::{FileFinding, FileRefusal, InTheWay as FileCause};

fn detail(cause: &FileCause) -> InTheWay<'_> {
    match cause {
        FileCause::Version { found, supported } => InTheWay::Version {
            found: *found,
            supported: *supported,
        },
        FileCause::System(words) => InTheWay::System(words),
        FileCause::Document(origin) => InTheWay::Document(*origin),
        FileCause::Findings(rows) => InTheWay::Findings(rows),
        FileCause::Fingerprint(bytes) => InTheWay::Fingerprint(*bytes),
        FileCause::Change { .. }
        | FileCause::Actor(_)
        | FileCause::Source(_)
        | FileCause::MalformedField { .. }
        | FileCause::Field { .. }
        | FileCause::None
        | FileCause::Limit(_) => InTheWay::Other,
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
        part: finding.refusal.part,
        name: finding.refusal.name,
        sentence: finding.refusal.sentence,
        cause: detail(&finding.refusal.cause),
    };
    (note, finding.byte_count)
}
