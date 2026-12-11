# Numbers: the review by the other model family

**ChatGPT's reply to `docs/handoffs/NUMBERS_REVIEW.md`, pasted by the owner on 2026-12-10. Saved
by the lead as pasted, with symbols written in plain characters, lines wrapped, and the
reviewer's links to files left out. Each finding goes to its own finding checker; nothing here
is confirmed or ruled.**

**I found no public input that returns `working_fault`, and no wrong numerical result in the
joined build.** I checked the bounds in all 27 functions that directly name `WorkingFault`. I
also compared the compiled crate with independent exact-fraction arithmetic on **42,000
inputs**, with no differences in the results checked.

I did find three changes that each passed all 50 tests in a temporary copy. One refused a valid
ratio product as `working_fault`, one refused a valid skew, and one exposed an unrounded
coordinate's numerator. I would fix those gaps and the incorrect written bounds before relying
on the review as evidence for merging. The joined worktree was unchanged.

## Findings, highest harm first

**1. The `working_fault` sample misses half the ordered ratio pairs it claims to exercise.** C16
and Rat 3 are ruled. In `edge_draws`, the first ratio index is `i+j` and the second is `i+3j`,
both modulo 16. Their difference is always even. The generator reaches **128 of 256** ordered
pairs. The decimal indices have a similar problem: their difference is `4j` modulo 12, so they
reach **36 of 144** pairs. (`tests/cases/fault_draws.rs`, line 117.)

- **Failing case for the proof.** Multiply `(2^63-1)/1` by `1/2`, in that order. The joined
  build correctly returns `9223372036854775807/2`. The numerator is odd, the result is already
  reduced, and both fields fit. I changed `Ratio::multiply` in a temporary copy to return
  `working_fault` on exactly this pair. **All 50 tests passed.** (`src/ratio.rs`, line 84.)
- **Harm.** A regression can refuse a valid scale and blame an internal fault. No saved-value
  corruption was observed. Generate each operation's boundary pairs directly and assert the
  number of distinct pairs exercised. The fixed-seed sample can stay.

**2. The skew-from-bits cases miss the last legal nanodegree reached by directed rounding.**
Ruled Dbl 1 and decision 16 require the range check **after rounding in the caller's
direction**. The test suite catches a skew of exactly 90 degrees, but a build that also checks
the nearest result first passes. (`src/double.rs`, line 107, `skew_from_bits`;
`tests/cases/double_cases.rs`, line 70, `double_cases`.)

- **Failing case for the proof.** Bits `0x4234F46B03FF8000`, measure `1/1`, direction `Down`,
  cause `Typed`. The input is exactly `89,999,999,999.5` nanodegrees. The joined build returns
  `89,999,999,999`, loss `-1/2`, cause `Typed`. Nearest gives the forbidden `90,000,000,000`. I
  inserted a preliminary range check of the nearest result. The changed build returns
  `skew_range` for this input and **all 50 tests passed**.
- **Harm.** A legal imported or authored skew could be refused. Add this case and its mirror:
  bits `0xC234F46B03FF8000`, `Up`, expected `-89,999,999,999`, loss `+1/2`.

**3. The compile-failure case probes a field the implementation does not have.** Ruled Chi 9
keeps the unrounded fraction private. The test tries to read `.top` on `UnroundedLength`. The
actual path is `.place.top`. The existing probe therefore still fails to compile if both actual
fields become public. (`tests/cases/build_failure_cases.rs`, line 56, the `unrounded_field_read`
fixture; `src/unrounded.rs`, line 27, `UnroundedLength`.)

- **Failing case for the proof.** Start with one unit and scale it by `1/3`. An external caller
  attempting `place.place.top` should fail to compile. In a temporary copy I exposed
  `UnroundedLength::place`, the `Fraction` type and `Fraction::top`. That path then exposes the
  numerator `1`; the existing `.top` probe still fails for a missing field. **All 50 tests
  passed.**
- **Harm.** A later crate could depend on or persist a working representation that Chi 9
  reserves for calculation. The joined build keeps the fields private. Add a probe for the
  actual field path, or check that the public interface exposes no fields on either unrounded
  type.

**4. Two decimal bounds in the brief and plan are smaller than values the build actually
forms.** Ruled Gen 7 requires the written bound beside an operation to cover its working values.
Both examples below still fit signed 128 bits and the implementation gives the right public
answer. (`src/decimal.rs`, line 149, `multiply_to_places`; line 379, `recounted`; line 323,
`times_measure`.)

- **4a.** `10,000,000,000 x 10,000,000,000`, both at zero places, requested at 18 places. Actual
  and required result: `decimal_range`. The coefficient would be `10^20 x 10^18 = 10^38`.
  `recounted` successfully forms `10^38` before refusing the 39-digit coefficient. This exceeds
  the stated Dec 3 to 5 bound of `2 x 10^36`. Distinguish the exact product from its rescaled
  coefficient and give the latter's checked-multiplication argument.
- **4b.** Decimal digits `1`, places `18`, converted to a length with measure `1/(2^63-1)`,
  nearest. Result: zero, loss `-1/[10^18 x (2^63-1)]`. The Dec 7 table gives
  `(10^18-1) x (2^63-1)` for both fields. `10^18-1` bounds the digits. The denominator uses
  `10^18`. The implementation comment's **123-bit** bound is correct.

**Harm.** No current document error. A later implementation using the published maxima as
cutoffs could reject the second conversion, even though both its length and its exact loss fit.

**5. Three comments used to justify `working_fault` contain false intermediate claims.** C16 and
Gen 7 are ruled. Each claim has a public counterexample. In each case the branch remains
unreachable for a reason that can be stated precisely.

- **5a. `src/double.rs`, line 88, `angle_from_bits`.** Bits `0x433FFFFFFFFFFFFF` and measure
  `(2^63-1)/1`. The binary power is zero, so `without_whole_turns` returns immediately. The
  working numerator is `(2^53-1)(2^63-1)`, **116 bits**, above the claimed `2^102`. The build
  correctly returns `65,158,004,737` nanodegrees and loss `0/1`. Correction: for a positive
  power, modular reduction leaves the numerator below `2^102`. At power zero the original
  numerator is below `2^116`. A negative power goes on the denominator. All three cases exclude
  `TooLarge`.
- **5b. `src/bits.rs`, line 77, `Measured::new`.** Bits `0x0000000000000001`, measure `1/1`,
  nearest. Line 89 computes `0-1075 = -1075`, outside the comment's interval. Line 91 then
  selects `-1074`. The correct length is zero with `just_below`. Correction: the checked
  subtraction ranges from **-1075** to 971. The **selected power** ranges from -1074 to 971.
  Both fit `i32`.
- **5c. `src/working.rs`, line 119, `common_factor`.** `Ratio::new(0,7)` correctly returns
  `0/1`. Its common factor is 7, greater than the magnitude of the first operand, zero.
  Correction: bound the common factor by the **positive denominator** at these call sites. That
  alone proves the conversion back to signed 128 bits succeeds.

**Harm.** No wrong saved value. These comments are the stated protection for branches that
tests cannot reach, so correcting them matters even though the code already returns the right
results.

**6. Two source checks can pass without proving their stated property.**

- **6a. No-double check, ruled Gen 6 and decision 14.** For the text `let value = 1.5;`,
  `names_a_double` returns `false`; Rust infers a double. Conversely, a comment containing the
  word `f64` returns `true`. I found no actual floating-point type or literal in the executable
  Rust source or tests. The hole is in the guard. Check Rust tokens or compiler-inferred types,
  and add an unsuffixed literal as a positive control. A future double in saved-value arithmetic
  could affect reproducibility. (`tests/cases/no_double_cases.rs`, line 13, `names_a_double`.)
- **6b. Refusal-order check, ruled Gen 4 and C16.** The "last of the eleven refusals" assertion
  reads the last entry of the **test's own constant**. Reordering the production enum leaves
  that expression `Some(true)`. If declaration order is part of the promised interface, inspect
  the production order. For precedence, use public calls where two causes coincide. The existing
  `divide_by_zero` versus invalid-places case does test observable behaviour. This assertion
  alone protects no saved value. (`tests/cases/fault_cases.rs`, line 62,
  `working_fault_name_cases`.)

## Coverage of the eight review questions

1. **`working_fault` bounds.** I traced the 27 functions across working division and reduction,
   fraction addition and cancellation, ratios, both grids, decimals, angle wrapping, and
   binary64 decoding. I found no public input reaching `working_fault`. Finding 5 gives the
   counterexamples to the comments.
2. **Wrong answers.** The independent checks comprised 20,000 binary64 conversions, 10,000
   decimal multiplications or divisions to requested places, and 12,000 ratio or unrounded-grid
   calculations. They covered both signs, exact halves, zero, the smallest and largest finite
   doubles, endpoint counts, and origin addition after rounding. All 42,000 matched the
   independent answers for the fields checked.
3. **Refusal names and precedence.** I checked zero ratio denominators, decimal division by zero
   with invalid requested places, nonfinite bits with a zero measure, grid-specific range names,
   and reduced fractions outside the unrounded limit. I found no wrong public refusal in the
   joined build.
4. **128-bit working.** I checked cross-products, decimal rescaling, all-factor cancellation on
   grid changes, the signed-remainder adjustment in unrounded addition, and modular doubling for
   large angles. Finding 4 corrects two maxima. I found no valid result lost solely to an
   oversized intermediate.
5. **Equality and canonical form.** I checked ratio reduction and zero, angle wrapping, the
   intentional distinction between decimal amount and decimal places, and exact losses in lowest
   terms. I found no distinct canonical values comparing equal or equivalent ratios comparing
   unequal.
6. **Doubles.** I checked executable source and test text for float types, suffixed and
   unsuffixed literals, and exponent notation. The decimal examples I found were in comments or
   strings.
7. **Test strength.** The three independently changed builds in findings 1 to 3 each passed all
   50 tests. Those runs used isolated copies of the supplied source and tests. I did not rerun
   the project's Full gate.
8. **Code standard and hygiene.** One additional **no case** documentation finding concerns
   ruled H11. `Direction`'s used-by list omits `Measured::round_too_fine`, which directly takes
   and matches a `Direction`. The missing evidence is an automated check that detects this
   omitted caller. It has no effect on a saved value. (`src/rounding.rs`, line 15, `Direction`;
   `src/bits.rs`, line 204, `round_too_fine`.)
