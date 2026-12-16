//! Check termination and strict tightening on both sides of a looping curve.
//! Used by: cargo test.
use super::{Axis, SCALE, Sweep};
fn project(x: Axis, depth: u8) -> Vec<(i128, i128)> {
    let mut out = Vec::new();
    let mut sweep = Sweep {
        top: 0,
        bottom: SCALE.saturating_mul(20),
        out: &mut out,
    };
    sweep.visit(x, Axis::new(2, 3, Some(4), 8), depth);
    out.into_iter().map(|e| (e.lo, e.hi)).collect()
}
#[test]
fn loose_controls_and_work_limits() {
    let curve = Axis::new(0, -80, Some(40), 40);
    assert_eq!(project(curve, 0), [(-80, 40)]);
    assert!(project(curve, 12).iter().all(|x| x.0 > -80));
    let reverse = Axis::new(40, 40, Some(120), 0);
    assert!(project(reverse, 12).iter().all(|x| x.1 < 120));
    assert_eq!(project(Axis::new(0, 10, Some(20), 30), 12), [(0, 30)]);
}
