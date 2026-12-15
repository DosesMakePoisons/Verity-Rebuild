//! Public boundary cases for the author's metadata, reservations and journal number.
use super::{
    ATLAS, AppendOutcome, Folder, Identity, NotYetBuilt, PRESENT, SourceName, TitleEdit,
    append_title, edit,
};
use crate::cases::table::Table;
use std::fs;
use std::num::NonZeroU8;
use verity_record::InTheWay;

fn check(edit: TitleEdit, expected: &str) {
    let folder = Folder::new("append-limits");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("starting bytes");
    let result = append_title(&path, edit);
    let tag = match result {
        Ok(AppendOutcome::Accepted { .. }) => "accepted",
        Ok(AppendOutcome::InspectionOnly { reason, .. }) => match reason {
            NotYetBuilt::MetadataOutsideReader => "metadata",
            NotYetBuilt::CheckpointOutsidePilot => "checkpoint",
            NotYetBuilt::AssetRegistration
            | NotYetBuilt::StartingFileRequired
            | NotYetBuilt::UnprovedHistory { .. } => "unexpected boundary",
        },
        Err(error) => {
            let words = match error.refusal.name {
                "given_not_allowed" => "Something given with this change is too large or misnamed.",
                "name_not_found" => "This change names a source that is not in the document.",
                other => unreachable!("unexpected author refusal {other}"),
            };
            assert_eq!(error.refusal.sentence, words);
            if let InTheWay::Limit(limit) = error.refusal.cause {
                limit
            } else {
                error.refusal.name
            }
        }
        Ok(AppendOutcome::NothingToAdd { .. }) => "no change",
    };
    assert_eq!(tag, expected);
    let bytes = fs::read(path).expect("closed file");
    assert_eq!(bytes, if tag == "accepted" { PRESENT.2 } else { ATLAS });
}

#[test] // Add 4
fn metadata_limits_preserve_the_file_at_the_exact_boundary() -> Result<(), String> {
    let mut rows = Table::default();
    for (count, expected) in [(63, "metadata"), (64, "metadata"), (65, "given_items")] {
        rows.check(format!("{count} given items"), || {
            let mut request = edit(PRESENT.0, PRESENT.1);
            request.given = (0..count).map(|i| (i.to_string(), vec![])).collect();
            check(request, expected);
        });
    }
    for (size, expected) in [
        (3, "metadata"),
        (16_777_216, "checkpoint"),
        (16_777_217, "given_bytes"),
    ] {
        rows.check(format!("{size} given bytes"), || {
            let mut request = edit(PRESENT.0, PRESENT.1);
            request.given = vec![("proof".into(), vec![0; size])];
            check(request, expected);
        });
    }
    for labels in [vec![""], vec!["same", "same"]] {
        rows.check(format!("labels {labels:?}"), || {
            let mut request = edit(PRESENT.0, PRESENT.1);
            request.given = labels.into_iter().map(|s| (s.into(), vec![])).collect();
            check(request, "label");
        });
    }
    rows.finish()
}

#[test] // Rec 7
fn ordinary_append_accepts_record_three() {
    // Ruling 9 and section 7 defer journal_full until later snapshots are supported.
    // The pilot always writes number 3. The fixed refusal is checked in refusals.rs.
    check(edit(PRESENT.0, PRESENT.1), "accepted");
}

#[test] // Add 5
fn explicit_list_names_are_resolved_before_the_metadata_boundary() -> Result<(), String> {
    let mut rows = Table::default();
    for (id, number, expected) in [
        (Identity::PROJECT, 1, "accepted"),
        (Identity::PROJECT, 2, "name_not_found"),
        (Identity::STARTING_DOCKET, 1, "metadata"),
        (Identity::STARTING_DOCKET, 2, "metadata"),
        (Identity::BASE_STYLE, 1, "name_not_found"),
    ] {
        rows.check(format!("owner {id:?}, list {number}"), || {
            let mut request = edit(PRESENT.0, PRESENT.1);
            request.worked_from.push(SourceName::List(
                id,
                NonZeroU8::new(number).expect("positive list number"),
            ));
            check(request, expected);
        });
    }
    rows.finish()
}

#[test] // Add 4
fn given_item_that_fits_reaches_the_metadata_boundary() -> Result<(), String> {
    let mut rows = Table::default();
    // Ruling 9 removes the artificial ceiling. record_limits.rs exercises the real one.
    for label in ["x", "input"] {
        rows.check(label, || {
            let mut request = edit(PRESENT.0, PRESENT.1);
            request.given = vec![(label.into(), vec![0; 1_024])];
            check(request, "metadata");
        });
    }
    rows.finish()
}

#[test] // Snp 4
fn snp_4_counts_the_whole_part_at_the_snapshot_interval() -> Result<(), String> {
    let mut rows = Table::default();
    // The frozen change part is 389 bytes. The given item costs 28 plus its data.
    for (size, expected) in [(65_118, "metadata"), (65_119, "checkpoint")] {
        rows.check(format!("{size} bytes before framing"), || {
            let mut request = edit(PRESENT.0, PRESENT.1);
            request.given = vec![("x".into(), vec![0; size])];
            check(request, expected);
        });
    }
    rows.finish()
}
