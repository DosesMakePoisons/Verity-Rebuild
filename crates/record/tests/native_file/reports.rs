//! Prefix boundaries, joined seals and rejected first snapshots (Opn 1/5/7/8, Document 39).

use std::io::{self, Error};

use verity_document::{Broken, Document};
use verity_record::{Coverage, Report, open_file};

use super::diagnostic::{evidence, refusal};
use super::expected::{ATLAS_HEAD, ATLAS_TIME, atlas_start};
use super::support::{InTheWay, Notice};
use super::support::{check_fixture, checked, digest, refused, unexpected, with_fixture};
use crate::cases::table::Table;

fn finding<'a>(report: &'a Report, name: &str, offset: u64, count: u64) -> io::Result<Notice<'a>> {
    report
        .findings
        .iter()
        .find_map(|entry| {
            let (note, length) = evidence(entry);
            (note.part == "record"
                && note.name == name
                && entry.offset == offset
                && length == count)
                .then_some(note)
        })
        .ok_or_else(|| Error::other(format!("Missing {name} at {offset} spanning {count} bytes")))
}

#[test] // Opn 2, Opn 8
fn truncated_snapshot_preserves_the_actor_record_and_reports_unreadable_bytes() -> io::Result<()> {
    with_fixture("cut-head", |path| {
        let failure = refused(open_file(path))?;
        let note = refusal(&failure.refusal);
        assert_eq!(note.part, "record");
        assert_eq!(note.name, "no_snapshot_readable");
        assert_eq!(note.sentence, "The document in this file cannot be built.");
        let report = failure
            .report
            .as_ref()
            .ok_or_else(|| Error::other("Missing cut report"))?;
        assert_eq!(report.captured_len, 382);
        assert_eq!(report.verified_end, 379);
        let seal = digest("1ff48510383a9b464f4fdfc6bb43ed0fbb12bdc9a62c010b090a1dc1f560a294")?;
        assert_eq!(
            report.last_joined.map(|head| (head.number, head.seal)),
            Some((1, seal))
        );
        assert!(report.state_at.is_none());
        assert_eq!(
            report.first_unapplied.map(|p| (p.offset, p.number)),
            Some((379, None))
        );
        assert_eq!(
            finding(report, "unsound_run", 379, 3)?.sentence,
            "Part of this file is unfinished or damaged and was not used."
        );
        Ok(())
    })
}

#[test] // Opn 5, Opn 8
fn broken_record_reports_its_position_and_the_previous_checked_state() -> io::Result<()> {
    let start = atlas_start()?;
    let expected = Document::new(start).map_err(unexpected)?.snapshot();
    let mut table = Table::default();
    for (name, number, diagnostic, count, sentence) in [
        (
            "gap-after-snapshot",
            5,
            "record_missing",
            0,
            "One or more changes are missing from this file.",
        ),
        (
            "wrong-predecessor",
            3,
            "does_not_join",
            0,
            "A change in this file does not follow from the one before it.",
        ),
        (
            "out-of-turn-after-snapshot",
            2,
            "record_out_of_turn",
            958,
            "A change in this file is out of its order and was not used.",
        ),
    ] {
        // Ruling 2 (Opn 5): an out-of-turn record is left out, even at EOF.
        let skipped = diagnostic == "record_out_of_turn";
        let coverage = if skipped {
            Coverage::Current
        } else {
            Coverage::Prefix
        };
        check_fixture(&mut table, name, |path| {
            let file = checked(path)?;
            assert_eq!(file.coverage, coverage, "{name}");
            assert_eq!(file.snapshot_time, Some(ATLAS_TIME), "{name}");
            assert_eq!(file.document.snapshot(), expected, "{name}");
            let report = &file.report;
            assert_eq!(report.captured_len, path.metadata()?.len(), "{name}");
            assert_eq!(report.verified_end, 1337, "{name}");
            assert_eq!(
                report.last_joined.map(|h| (h.number, h.seal)),
                Some((2, digest(ATLAS_HEAD)?)),
                "{name}"
            );
            assert_eq!(report.state_at.map(|h| h.number), Some(2), "{name}");
            assert_eq!(
                report.first_unapplied.map(|p| (p.offset, p.number)),
                (!skipped).then_some((1337, Some(number))),
                "{name}"
            );
            assert_eq!(
                finding(report, diagnostic, 1337, count)?.sentence,
                sentence,
                "{name}"
            );
            Ok(())
        });
    }
    table.finish().map_err(io::Error::other)
}

fn assert_document_findings(
    cause: &InTheWay<'_>,
    expected: &[(Broken, Vec<u64>)],
    name: &str,
) -> io::Result<()> {
    let InTheWay::Findings(rows) = cause else {
        return Err(Error::other("Missing originating Document findings"));
    };
    assert_eq!(rows.len(), expected.len(), "{name}");
    for (row, (kind, things)) in rows.iter().zip(expected) {
        assert_eq!(row.part, "document", "{name}");
        assert_eq!(row.kind, *kind, "{name}");
        assert_eq!(
            row.things.iter().map(|id| id.value()).collect::<Vec<_>>(),
            *things,
            "{name}"
        );
    }
    Ok(())
}

#[test] // Opn 7
fn first_snapshot_retains_its_ordered_document_findings() -> io::Result<()> {
    let mut table = Table::default();
    for (name, offset, count, expected) in [
        (
            "invalid-ceiling",
            379,
            958,
            vec![
                (Broken::IdentityOutOfRange, vec![0]),
                (Broken::IdentityOutOfRange, vec![2]),
            ],
        ),
        (
            "two-assets-one-fingerprint",
            374,
            1740,
            vec![(Broken::BytesAlreadyHeld, vec![6, 16])],
        ),
    ] {
        check_fixture(&mut table, name, |path| {
            let failure = refused(open_file(path))?;
            let note = refusal(&failure.refusal);
            assert_eq!(note.part, "record", "{name}");
            assert_eq!(note.name, "no_snapshot_readable", "{name}");
            let report = failure
                .report
                .as_ref()
                .ok_or_else(|| Error::other("Missing snapshot report"))?;
            assert_eq!(report.captured_len, path.metadata()?.len(), "{name}");
            assert!(report.state_at.is_none(), "{name}");
            let rejected = finding(report, "snapshot_unreadable", offset, count)?;
            assert_eq!(
                rejected.sentence,
                "A whole state saved in this file is broken and was passed over."
            );
            assert_document_findings(&rejected.cause, &expected, name)
        });
    }
    table.finish().map_err(io::Error::other)
}
