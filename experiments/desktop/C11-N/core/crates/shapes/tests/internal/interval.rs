//! Exact witnesses at the limits of interval arithmetic.
//! Used by: cargo test.
use super::{Band, remainder, round, trig};
use crate::Failure;
use verity_numbers::{length::Length, rounding::Direction};

fn bits(a: Band) -> (u64, u64) {
    (a.0.to_bits(), a.1.to_bits())
}

#[test]
fn half_ulp_is_not_an_exact_integer() {
    let large = Band(9_007_199_254_740_992.0, 9_007_199_254_740_992.0);
    let next = Band(large.0, large.1.next_up());
    for result in [large.plus(Band::ONE), Band::ONE.plus(large)] {
        assert_eq!(bits(result), bits(next));
    }
    for result in [
        large.neg().plus(Band::ONE.neg()),
        Band::ONE.neg().plus(large.neg()),
    ] {
        assert_eq!(bits(result), bits(next.neg()));
    }
    assert_eq!(bits(large.plus(large.neg())), bits(Band::ZERO));
}

#[test]
fn both_ends_must_be_in_range() {
    for b in [Band(-1e151, 0.0), Band(0.0, 1e151), Band(1.0, 0.0)] {
        assert!(b.check().is_err());
    }
    assert!(Band(-1e150, 1e150).check().is_ok());
}

#[test]
fn exact_factors_need_two_equal_endpoints() {
    let pair = Band(2.0, 4.0);
    for (factor, want) in [
        (Band::ZERO, Band::ZERO),
        (Band::ONE, pair),
        (Band::ONE.neg(), pair.neg()),
    ] {
        assert_eq!(bits(factor.mul(pair)), bits(want));
        assert_eq!(bits(pair.mul(factor)), bits(want));
    }
    for (factor, want) in [
        (Band(0.0, 1.0), Band(0.0, 4.0)),
        (Band(-1.0, 0.0), Band(-4.0, 0.0)),
        (Band(-1.0, 1.0), Band(-4.0, 4.0)),
    ] {
        assert!(want.within(factor.mul(pair)));
        assert!(want.within(pair.mul(factor)));
    }
}

#[test]
fn large_local_distance_cancels_the_origin() -> Result<(), Failure> {
    let origin = Length::new(-9_007_199_254_740_991)?;
    assert_eq!(
        round(9_007_199_254_740_994.0, origin, Direction::Nearest)?,
        Length::new(3)?
    );
    Ok(())
}

#[test]
fn second_quadrant_and_symmetric_tail() {
    assert!(Band::ZERO.within(remainder()));
    let (sine, cosine) = trig(150_000_000_000);
    assert!(Band(0.5, 0.5).within(sine));
    assert!(cosine.1 < -0.86 && cosine.0 > -0.87);
}

#[test]
fn dyadic_fast_path_needs_exact_operands() -> Result<(), Failure> {
    use verity_numbers::ratio::Ratio;
    let third = Band::ratio(Ratio::new(1, 3)?);
    assert!(third.0 < third.1);
    let half = Band::ratio(Ratio::new(1, 2)?);
    let three = Band(3.0, 3.0);
    let exact = Band(1.5, 1.5);
    assert_eq!(bits(half.mul(three)), bits(exact));
    assert_eq!(bits(three.mul(half)), bits(exact));
    let spread = Band(3.0, 4.0);
    let expected = Band(1.5, 2.0);
    assert!(expected.within(half.mul(spread)));
    assert!(expected.within(spread.mul(half)));
    assert!(!super::power(0.0));
    assert!(!super::power(3.0));
    assert!(super::power(-2.0));
    Ok(())
}
