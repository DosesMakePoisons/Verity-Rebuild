//! Ruling 9 removes simulated limits. Exercise both sides of the actual Rec 8 limits.
//! Used by: the Record library test target.
use super::{InTheWay, RecordRefusal, change_size, check_snapshot};

#[test] // Rec 8
fn change_reserves_exactly_seventeen_bytes_for_undo() {
    assert_eq!(change_size(Some(1_073_741_807)), Ok(1_073_741_807));
    for size in [Some(1_073_741_808), Some(u64::MAX), None] {
        assert_eq!(
            change_size(size),
            Err((
                RecordRefusal::RecordTooLarge,
                InTheWay::Limit("record_bytes")
            ))
        );
    }
}

#[test] // Rec 8
fn snapshot_admits_the_full_limit_without_an_undo_reservation() {
    assert_eq!(check_snapshot(Some(1_073_741_823)), Ok(()));
    assert_eq!(check_snapshot(Some(1_073_741_824)), Ok(()));
    for size in [Some(1_073_741_825), None] {
        assert_eq!(
            check_snapshot(size),
            Err((
                RecordRefusal::StateTooLarge,
                InTheWay::Limit("record_bytes")
            ))
        );
    }
}
