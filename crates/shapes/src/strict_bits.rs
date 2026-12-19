//! X11, F7. Both profiles check the same ordered stream of binary64 endpoints.
//! Used by: Deep, in debug and release.
use super::{Band, Failure, Level, Matrix, Ratio, trig};
use verity_numbers::{angle::Angle, length::Length, skew::Skew};

// Python Random(20261210), the single-word MT19937 seed from S1.
// Keep the state in twist order so the wrap uses already twisted words.
fn words() -> impl Iterator<Item = u32> {
    let mut state = [0_u32; 624];
    let mut previous = 19_650_218_u32;
    for (entry, index) in state.iter_mut().zip(0_u32..) {
        *entry = previous;
        previous = (previous ^ (previous >> 30))
            .wrapping_mul(1_812_433_253)
            .wrapping_add(index.wrapping_add(1));
    }
    let [first, tail @ ..] = &mut state;
    previous = *first;
    // Mix the key for 624 steps, then the indices for 623 more.
    // Each pass wraps past slot zero and resumes at slot one.
    for entry in &mut *tail {
        let mix = previous ^ (previous >> 30);
        previous = (*entry ^ mix.wrapping_mul(1_664_525)).wrapping_add(20_261_210);
        *entry = previous;
    }
    let [one, rest @ ..] = tail;
    let mix = previous ^ (previous >> 30);
    previous = (*one ^ mix.wrapping_mul(1_664_525)).wrapping_add(20_261_210);
    *one = previous;
    for (entry, index) in rest
        .iter_mut()
        .zip(2_u32..)
        .chain(std::iter::once((one, 1)))
    {
        let mix = previous ^ (previous >> 30);
        previous = (*entry ^ mix.wrapping_mul(1_566_083_941)).wrapping_sub(index);
        *entry = previous;
    }
    *first = 0x8000_0000;
    std::iter::from_fn(move || {
        let [high, low, ..] = state;
        let joined = (high & 0x8000_0000) | (low & 0x7fff_ffff);
        let twist = if joined & 1 == 0 { 0 } else { 0x9908_b0df };
        let mut value = state.get(397)? ^ (joined >> 1) ^ twist;
        state.rotate_left(1);
        *state.last_mut()? = value;
        value ^= value >> 11;
        value ^= (value << 7) & 0x9d2c_5680;
        value ^= (value << 15) & 0xefc6_0000;
        Some(value ^ (value >> 18))
    })
}

// randrange(-180e9, 180e9) rejects out-of-range 39-bit draws.
fn sample() -> impl Iterator<Item = i64> {
    let mut random = words();
    std::iter::from_fn(move || {
        let low = i64::from(random.next()?);
        Some(low | (i64::from(random.next()? >> 25) << 32))
    })
    .filter(|&n| n < 360_000_000_000)
    .map(|n| n.saturating_sub(180_000_000_000))
    .take(10_000)
}

// FNV-1a on little-endian bytes retains the sign bit of zero.
struct Trace(u64);

impl Trace {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn record(&mut self, values: &[Band]) {
        let update = |hash: u64, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        for value in values.iter().flat_map(|v| [v.0, v.1]) {
            assert!(value.is_finite());
            self.0 = value
                .to_bits()
                .to_le_bytes()
                .into_iter()
                .fold(self.0, update);
        }
    }
}

#[test]
fn long_proof_x11_angles() {
    assert_eq!(
        sample().take(3).collect::<Vec<_>>(),
        [124_221_538_422, 83_284_913_312, -44_834_777_346]
    );
    let degrees = (-180_i64..180).map(|d| d.saturating_mul(1_000_000_000));
    let sides = (-4_i64..4).flat_map(|n| {
        let edge = n.saturating_mul(45_000_000_000);
        [
            Angle::new_by_whole_turns(edge.saturating_sub(1)).count(),
            edge.saturating_add(1),
        ]
    });
    let mut trace = Trace::new();
    for count in degrees.chain(sides).chain(1..=1000).chain(sample()) {
        let (sine, cosine) = trig(count);
        trace.record(&[sine, cosine]);
    }
    assert_eq!(trace.0, 18_138_827_137_379_247_364);
}

#[test]
fn long_proof_x11_geometry() -> Result<(), Failure> {
    let mut trace = Trace::new();
    for (n, angle) in (1_i64..).zip(sample().take(1000)) {
        let level = Level {
            x: Ratio::new(n, 128)?,
            y: Ratio::new(-9_007_199_254_740_993, i64::MAX)?,
            angle: Angle::new(angle)?,
            skew: Skew::new(angle.div_euclid(2).clamp(-89_999_999_999, 89_999_999_999))?,
            offset: (Length::new(12345)?, Length::new(-6789)?),
        };
        let (sine, cosine) = trig(level.skew.count());
        trace.record(&[Band::ratio(level.x), Band::ratio(level.y), sine.div(cosine)]);
        let matrix = Matrix::prepare(&[
            level,
            Level {
                x: Ratio::new(-7, 3)?,
                y: Ratio::new(5, 11)?,
                ..level
            },
        ])?;
        trace.record(&[matrix.a, matrix.b, matrix.c, matrix.d, matrix.x, matrix.y]);
        let horizontal = Band::integer(angle);
        let vertical = Band::integer(n);
        let (u, v) = matrix.map(horizontal, vertical)?;
        let (w, h) = matrix.oval(horizontal, vertical, (vertical, Band::integer(999)))?;
        trace.record(&[
            u,
            v,
            w,
            h,
            u.join(v),
            u.mid(v),
            u.mid(w).mid(v.mid(h)),
            w.clipped_radius(h),
        ]);
    }
    assert_eq!(trace.0, 5_879_105_224_603_632_637);
    Ok(())
}

// Exact witnesses independent of the profile traces.
#[test]
fn long_proof_x11_rounding() {
    let bits = |value: Band| (value.0.to_bits(), value.1.to_bits());
    let tiny = f64::from_bits(1);
    assert_eq!(bits(Band(tiny, tiny).half()), (0x8000_0000_0000_0001, 1));
    assert_eq!(bits(Band::ZERO.join(Band::ZERO.neg())), (1 << 63, 0));
    // The exact product (1 + 2^-27)(1 - 2^-27) is 1 - 2^-54.
    // Ties to even gives 1. After outward expansion and subtracting 1,
    // the endpoints are exactly -2^-53 and 2^-52.
    let above = std::hint::black_box(f64::from_bits(0x3ff0_0000_0200_0000));
    let below = std::hint::black_box(f64::from_bits(0x3fef_ffff_fc00_0000));
    let product = Band(above, above).mul(Band(below, below));
    assert_eq!(
        bits(product.plus(Band::ONE.neg())),
        (0xbca0_0000_0000_0000, 0x3cb0_0000_0000_0000)
    );
}
