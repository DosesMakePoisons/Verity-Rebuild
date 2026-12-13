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
