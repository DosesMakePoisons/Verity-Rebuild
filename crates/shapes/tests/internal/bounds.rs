//! The budget limits tightening, without permitting inward cuts.
//! Used by: cargo test.
use super::{Band, curve};

#[test]
fn a_budget_stop_keeps_the_hull() {
    let edge = Band(0.0, 0.0);
    let peak = Band(8.0, 8.0);
    let q = (edge, peak, None, edge);
    for answer in [curve(q, &mut 0, 9), curve(q, &mut 9, 0)] {
        assert!(peak.within(answer));
    }
    let mut left = 9;
    assert!(curve((edge, edge, None, peak), &mut left, 9).within(edge.join(peak)));
    assert_eq!(left, 9);
}
