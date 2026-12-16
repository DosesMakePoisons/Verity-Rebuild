//! Verified version prefixes and damaged or misplaced controls (Opn 4, Sea 5, Fil 1/3/4).

use std::io;
use verity_document::Document;
use verity_record::open_file;

use super::diagnostic::refusal;
use super::expected::{ATLAS_TIME, atlas_start};
use super::support::InTheWay;
use super::support::{check_fixture, checked, refused, unexpected};
use crate::cases::table::Table;

#[test] // Opn 4
fn evidence_for_a_newer_layout_or_form_refuses_the_entire_open() -> io::Result<()> {
    let layout = "This file is laid out by a newer Verity.";
    let form = "This project was saved by a newer Verity.";
    let mut table = Table::default();
    for (name, diagnostic, found, sentence) in [
        ("layout-seven", "newer_layout", 7, layout),
        ("form-nineteen", "newer_form", 19, form),
        ("form-after-replay-stop", "newer_form", 23, form),
        ("form-after-damaged-run", "newer_form", 29, form),
    ] {
        check_fixture(&mut table, name, |path| {
            let failure = refused(open_file(path))?;
            let note = refusal(&failure.refusal);
            assert_eq!(note.part, "record", "{name}");
            assert_eq!(note.name, diagnostic, "{name}");
            assert_eq!(note.sentence, sentence, "{name}");
            assert_eq!(
                note.cause,
                InTheWay::Version {
                    found,
                    supported: 1
                },
                "{name}"
            );
            Ok(())
        });
    }
    table.finish().map_err(io::Error::other)
}

#[test] // Opn 3, Opn 4
fn damaged_or_incomplete_layout_evidence_does_not_identify_a_save() -> io::Result<()> {
    let mut table = Table::default();
    for name in [
        "layout-head-check",
        "layout-body-fingerprint",
        "layout-short-prefix",
        "layout-zero",
    ] {
        check_fixture(&mut table, name, |path| {
            let failure = refused(open_file(path))?;
            let note = refusal(&failure.refusal);
            assert_eq!(note.part, "record", "{name}");
            assert_eq!(note.name, "not_a_save", "{name}");
            assert!(!note.sentence.is_empty(), "{name}");
            Ok(())
        });
    }
    table.finish().map_err(io::Error::other)
}

#[test] // Opn 4
fn invalid_trailing_version_evidence_preserves_the_checked_snapshot() -> io::Result<()> {
    let start = atlas_start()?;
    let expected = Document::new(start).map_err(unexpected)?.snapshot();
    let mut table = Table::default();
    for name in [
        "layout-misplaced",
        "form-head-check",
        "form-body-fingerprint",
        "form-missing-tail",
        "form-short-prefix",
        "form-wrong-project",
        "form-zero",
    ] {
        check_fixture(&mut table, name, |path| {
            let file = checked(path)?;
            assert_eq!(file.report.captured_len, path.metadata()?.len(), "{name}");
            assert_eq!(
                file.report.state_at.map(|head| head.number),
                Some(2),
                "{name}"
            );
            assert_eq!(file.snapshot_time, Some(ATLAS_TIME), "{name}");
            assert_eq!(file.document.snapshot(), expected, "{name}");
            Ok(())
        });
    }
    table.finish().map_err(io::Error::other)
}
