//! An exact boundary contact does not require a contour walk.
//! Used by: cargo test.
use super::{Length, Run, disjoint};
#[test]
fn touching_edges_skip_the_walk() -> Result<(), verity_numbers::refusal::Refusal> {
    let band = Run {
        left: Length::new(1)?,
        right: Length::new(2)?,
    };
    let upper = Run {
        left: Length::ZERO,
        right: band.left,
    };
    assert!(disjoint(upper, band));
    assert!(disjoint(band, upper));
    assert!(!disjoint(band, band));
    Ok(())
}
