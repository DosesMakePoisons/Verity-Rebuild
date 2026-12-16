//! Ruling 9 removes simulated limits. Exercise both sides of the actual Rec 8 limits.
//! Used by: the Record library test target.
use super::{InTheWay, RecordRefusal, change_size, check_snapshot};
use crate::cases::table::Table;

/// Check the last admissible change and the first size that would leave undo short.
/// Used by: the Record test target.
#[test] // Rec 8
fn change_reserves_exactly_seventeen_bytes_for_undo() -> Result<(), String> {
    let mut rows = Table::default();
    rows.check("change 1_073_741_807", || {
        assert_eq!(change_size(Some(1_073_741_807)), Ok(1_073_741_807));
    });
    for size in [Some(1_073_741_808), Some(u64::MAX), None] {
        rows.check(format!("change {size:?}"), || {
            assert_eq!(
                change_size(size),
                Err((
                    RecordRefusal::RecordTooLarge,
                    InTheWay::Limit("record_bytes")
                ))
            );
        });
    }
    rows.finish()
}

/// Check that a snapshot may fill the record while excess or unmeasurable sizes fail.
/// Used by: the Record test target.
#[test] // Rec 8
fn snapshot_admits_the_full_limit_without_an_undo_reservation() -> Result<(), String> {
    let mut rows = Table::default();
    rows.check("snapshot 1_073_741_823", || {
        assert_eq!(check_snapshot(Some(1_073_741_823)), Ok(()));
    });
    rows.check("snapshot 1_073_741_824", || {
        assert_eq!(check_snapshot(Some(1_073_741_824)), Ok(()));
    });
    for size in [Some(1_073_741_825), None] {
        rows.check(format!("snapshot {size:?}"), || {
            assert_eq!(
                check_snapshot(size),
                Err((
                    RecordRefusal::StateTooLarge,
                    InTheWay::Limit("record_bytes")
                ))
            );
        });
    }
    rows.finish()
}

/// Rec 8. Compare the title delta to independently re-encoding each revision with a time.
#[test]
fn title_size_tracks_encoded_bytes_across_time_and_text_changes() -> Result<(), String> {
    use crate::{
        append_wire::{timed_size, title_size},
        write::initial_evidence,
    };
    use verity_document::{Change, Outcome};
    let view = crate::open_file(std::path::Path::new("tests/fixtures/atlas.bin"))
        .map_err(|error| error.refusal.name.to_owned())?;
    let actor = view.roll.first().ok_or("no actor")?;
    let body = |time, document: &verity_document::Document| {
        initial_evidence(view.project, time, actor, document)
            .map(|(_, size)| size)
            .ok_or("snapshot body")
    };
    let expected = body(Some(0), &view.document)?;
    for time in [None, Some(0), view.snapshot_time] {
        assert_eq!(
            timed_size(body(time, &view.document)?, time),
            Some(expected)
        );
    }
    for title in [
        "A",
        "e\u{301}",
        "\u{6771}\u{4eac}",
        "A longer \u{1f600} title",
    ] {
        let Ok(Outcome::Done(next, writes, _)) =
            view.document.apply(Change::SetTitle(title.into()))
        else {
            return Err(format!("expected title change to {title}"));
        };
        assert_eq!(
            title_size(Some(expected), &writes),
            Some(body(Some(0), &next)?)
        );
        assert_eq!(title_size(Some(0), &writes), None);
    }
    assert_eq!(timed_size(u64::MAX, None), None);
    assert_eq!(timed_size(0, Some(0)), None);
    assert_eq!(title_size(Some(100), &[]), None);
    Ok(())
}

/// Wri 1. A complete ordinary save has a 905-byte snapshot body, after the header,
/// roll and frame. Either extent and both sealed references are independently required.
#[test]
fn the_first_save_proof_binds_both_extents_and_seals() -> Result<(), String> {
    let view = crate::open_file(std::path::Path::new("tests/fixtures/atlas.bin"))
        .map_err(|error| error.refusal.name.to_owned())?;
    let (_, mut state) = super::split(view);
    assert_eq!(super::ordinary_snapshot_bytes(&state), Some(905));
    assert_eq!(super::find_unsupported_start(&state), Ok(Some(905)));
    state.report.captured_len = 1338;
    assert_eq!(super::ordinary_snapshot_bytes(&state), None);
    state.report.captured_len = 1337;
    state.report.verified_end = 379;
    assert_eq!(super::ordinary_snapshot_bytes(&state), None);
    state.report.verified_end = 1337;
    state.report.last_joined = None;
    assert_eq!(super::ordinary_snapshot_bytes(&state), None);
    state.report.last_joined = Some(state.starting_snapshot);
    state.starting_snapshot.seal = [0; 32];
    assert_eq!(super::ordinary_snapshot_bytes(&state), None);
    Ok(())
}

#[test]
fn checkpoint_interval_counts_both_complete_snapshot_frames() {
    assert_eq!(super::interval(32_714), 65_536);
    assert_eq!(super::interval(32_715), 65_536);
    assert_eq!(super::interval(32_716), 65_538);
}
