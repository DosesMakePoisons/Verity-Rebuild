//! Public boundary cases for the author's metadata, reservations and journal number.
use super::{
    ATLAS, AppendOutcome, Folder, Identity, PRESENT, PilotBoundary, SourceName, TitleEdit,
    append_title, edit,
};
use std::fs;
use std::num::NonZeroU8;
use verity_record::Cause;
use verity_record::test_support::{AppendProbe, with_append_probe};

fn check(edit: TitleEdit, probe: AppendProbe, expected: &str) {
    let folder = Folder::new("append-limits");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("starting bytes");
    let result = with_append_probe(probe, || append_title(&path, edit));
    let tag = match result {
        Ok(AppendOutcome::Accepted { .. }) => "accepted",
        Ok(AppendOutcome::InspectionOnly { reason, .. }) => match reason {
            PilotBoundary::MetadataOutsideReader => "metadata",
            PilotBoundary::CheckpointOutsidePilot => "checkpoint",
            PilotBoundary::StartingFileRequired | PilotBoundary::UnprovedHistory { .. } => {
                "unexpected boundary"
            }
        },
        Err(error) => {
            let words = match error.refusal.name {
                "given_not_allowed" => "Something given with this change is too large or misnamed.",
                "name_not_found" => "This change names a source that is not in the document.",
                "journal_full" => "This project can hold no more records.",
                "record_too_large" => "This is too large to save as one step.",
                "state_too_large" => "This would make the document too large.",
                other => unreachable!("unexpected author refusal {other}"),
            };
            assert_eq!(error.refusal.sentence, words);
            if let Cause::Limit(limit) = error.refusal.cause {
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

#[test]
fn metadata_limits_preserve_the_file_at_the_exact_boundary() {
    for (count, expected) in [(63, "metadata"), (64, "metadata"), (65, "given_items")] {
        let mut request = edit(PRESENT.0, PRESENT.1);
        request.given = (0..count).map(|i| (i.to_string(), vec![])).collect();
        check(request, AppendProbe::default(), expected);
    }
    for (size, expected) in [
        (3, "metadata"),
        (16_777_216, "checkpoint"),
        (16_777_217, "given_bytes"),
    ] {
        let mut request = edit(PRESENT.0, PRESENT.1);
        request.given = vec![("proof".into(), vec![0; size])];
        check(request, AppendProbe::default(), expected);
    }
    for labels in [vec![""], vec!["same", "same"]] {
        let mut request = edit(PRESENT.0, PRESENT.1);
        request.given = labels.into_iter().map(|s| (s.into(), vec![])).collect();
        check(request, AppendProbe::default(), "label");
    }
}

#[test]
fn snapshot_and_journal_number_admit_equality() {
    for (bytes, number, expected) in [
        (912, 3, "record_bytes"),
        (913, 2, "record_number"),
        (913, 3, "accepted"),
        (914, 4, "accepted"),
    ] {
        check(
            edit(PRESENT.0, PRESENT.1),
            AppendProbe {
                record_limit: Some(bytes),
                number_limit: Some(number),
                ..AppendProbe::default()
            },
            expected,
        );
    }
}

#[test]
fn change_reservation_is_checked_before_snapshot_size() {
    let mut request = edit(PRESENT.0, PRESENT.1);
    request.given = vec![("input".into(), vec![0; 1024])];
    check(
        request,
        AppendProbe {
            record_limit: Some(913),
            ..AppendProbe::default()
        },
        "record_bytes",
    );
}

#[test]
fn explicit_list_names_are_resolved_before_the_metadata_boundary() {
    for (id, number, expected) in [
        (Identity::PROJECT, 1, "accepted"),
        (Identity::PROJECT, 2, "name_not_found"),
        (Identity::STARTING_DOCKET, 1, "metadata"),
        (Identity::STARTING_DOCKET, 2, "metadata"),
        (Identity::BASE_STYLE, 1, "name_not_found"),
    ] {
        let mut request = edit(PRESENT.0, PRESENT.1);
        request.worked_from.push(SourceName::List(
            id,
            NonZeroU8::new(number).expect("positive list number"),
        ));
        check(request, AppendProbe::default(), expected);
    }
}

#[test]
fn rec_8_reserves_exactly_seventeen_bytes_for_undo() {
    // The frozen change has a 336-byte body. A one-letter given item adds
    // 28 bytes of framing and label, then 1,024 bytes of data. Both snapshots fit.
    for (limit, expected) in [(1_404, "record_bytes"), (1_405, "metadata")] {
        let mut request = edit(PRESENT.0, PRESENT.1);
        request.given = vec![("x".into(), vec![0; 1_024])];
        check(
            request,
            AppendProbe {
                record_limit: Some(limit),
                ..AppendProbe::default()
            },
            expected,
        );
    }
}

#[test]
fn snp_4_counts_the_whole_part_at_the_snapshot_interval() {
    // The frozen change part is 389 bytes. The given item costs 28 plus its data.
    for (size, expected) in [(65_118, "metadata"), (65_119, "checkpoint")] {
        let mut request = edit(PRESENT.0, PRESENT.1);
        request.given = vec![("x".into(), vec![0; size])];
        check(request, AppendProbe::default(), expected);
    }
}
