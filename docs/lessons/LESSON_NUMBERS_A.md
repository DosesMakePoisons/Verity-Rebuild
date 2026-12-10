# Lesson card A: the old `Length`, `Fraction` and `Rounding`

Date: 2026-12-04. Seer card for the Verity rebuild, Numbers part. Facts only; no design advice.
This card holds no old code: types, tests and files are named and described in words.

## What I read

- Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
  `a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9` (2026-11-27). Nothing was changed there.
- The main line's current versions: `verity-engine/src/length.rs`, `fraction.rs`,
  `rounding.rs`, `typed.rs` (the typed-text doors), `shown.rs` (showing a value back),
  `spacing.rs` (its own exact ratio type `Exact`, and `Share`, `Widening`).
- Their tests: `verity-engine/tests/length.rs`, `fraction.rs`, `division.rs`, `repeating.rs`,
  `typed.rs`, `shown.rs`, `spacing.rs`.
- Callers: grep of every `verity-*` crate for roundings and casts to whole numbers;
  `verity-witness/src/length_text.rs`; `verity-fonts/src/width.rs`.
- History of the three files: commits `c8e892ac8` (2026-11-17, first version),
  `67d42e8f5` (2026-11-17, review corrections), `2629da342` (2026-11-19, grid change),
  `217da93bf` (2026-11-21, rounding overflow repair). Commit messages count as notes here.
- Worktrees and branches hold other copies; none were read. Everything is the main line.
- The older system in the same repository (`pubapp-*` crates) has its own length type,
  `LayoutUnit` in `pubapp-vocabulary/src/unit.rs`. It is not the `Length` asked about; it is
  noted only where it differs, marked "older `LayoutUnit`".

Sources are marked: [code] read from code, [test] read from a test, [note] read from a
comment, document or commit message.

## L1. Grid step and storage

- Grid step: 50,800 units to one point, a quarter of an EMU [code: `UNITS_PER_POINT`].
  This is the same as the 50,800 asked for, so one count serves for both.
- Held in a signed 64-bit whole number [code]. The type wraps it with the field private.
- Allowed range: from minus 2^53 to plus 2^53 units inclusive, that is
  9,007,199,254,740,992 units, about 177,307,071,943.72 points [code: `MAX_UNITS`]. The
  comment gives the reason as the unit count fitting exactly in a double [note].
- History: until 2026-11-19 the step was 65,536 units to the point [note: commit
  `2629da342`, "Use quarter-EMU lengths in the new engine"]. The change was made so typed
  physical sizes land exactly: one millimetre is exactly 144,000 units at 50,800 [worked from
  the code's millimetre ratio of 360/127 points]. At 65,536 it never lands exactly.
- Older `LayoutUnit`: signed 64-bit, 65,536 units to the point, same 2^53 bound [code].
  Its top, 2^53 units, is 137,438,953,472 points, which is 6,981,898,836,377,600 units at
  50,800.

## L2. Add, subtract, negate, absolute value at the limits

- Add and subtract: checked. A result past plus or minus 2^53 comes back as "no value"
  (an empty option), not as a wrap and not as a stop at the limit [code: `checked_add`,
  `checked_sub`]. The sum is formed in 64 bits first; with both sides at most 2^53 it cannot
  overflow 64 bits [note]. Answer: **came back as an error** (no value).
- Tested at the edges: largest plus one, smallest minus one, largest plus largest, largest
  minus smallest all give no value; largest plus smallest gives zero [test: `add_or_subtract`
  cases in `tests/length.rs`].
- Negate: never fails, because the range is the same on both sides of zero [code: `negate`].
  Negating the largest gives the smallest and back [test: `negates_to` cases].
- Absolute value: **not found**. `Length` has no absolute-value operation. Looked in
  `length.rs`, `shown.rs`, `typed.rs`, and the tests named above.
- Older `LayoutUnit`: add and subtract are checked the same way and also give no value
  [code: `pubapp-vocabulary/src/unit.rs`].

## L3. Multiply and divide

- Multiply by a whole number: **not found**. No such operation on `Length`.
- Scale by a `Fraction` (`scale`): the unit count times the fraction's step count is formed
  in a signed 128-bit number, then divided by 2^32 with the named rounding [code]. The
  fraction is never above one, so the result is never further from zero than the length and
  always fits. A result too large cannot occur; there is no check because none is needed
  [note].
- Divide into equal parts (`divide_evenly`, by an unsigned 64-bit count): worked on the
  unsigned 64-bit size. No rounding: the first parts take one unit more, so the parts add back
  to exactly the whole and differ by at most one unit [code; test: `tests/division.rs`]. A
  count of zero is refused with its own error, `NoParts` [code; test:
  `a_count_of_nought_is_refused`].
- The typed-text door multiplies in signed 128 bits, every step checked; an overflow comes
  back as an error ("unreadable") rather than wrapping [code: `typed.rs`].
- `spacing.rs` `Exact` (a ratio of two signed 128-bit numbers): its multiply and add are
  checked and give no value on overflow [code]. Turning an `Exact` into a `Length` gives no
  value when it is past the `Length` range [code: `rounded`, `rounded_down`].

## L4. Fraction: top, bottom, sign, zero, zero bottom

- The old `Fraction` is **not** a top over a stored bottom. It is one unsigned 64-bit count
  of steps, where one step is 1/2^32 of a whole; the bottom is always 2^32 and is a constant,
  not stored [code: `STEPS_PER_WHOLE`].
- Range: 0 to 2^32 steps inclusive, that is nothing to the whole [code]. A larger count is
  refused [code; test: `steps_range`].
- Sign: none. It cannot be below zero [code].
- Zero: a step count of 0 [code: `ZERO`]. Minus zero given as a decimal becomes plain zero
  [test: `comes_to_nothing` cases].
- Zero bottom: cannot be asked of `Fraction` itself. Typed text with a zero bottom, such as
  one over nought, is refused as unreadable [code: `read_number` in `typed.rs`].
- Ratios that do store a top and a bottom live elsewhere, in `spacing.rs`:
  `Exact` (signed 128-bit top and bottom), `Share` and `Widening` (signed 64-bit top and
  bottom). In all three the sign is on the top, the bottom is above zero, zero is top 0 over
  bottom 1, and a bottom of zero or below gives no value [code].

## L5. Lowest terms

- `Fraction`: not applicable; its bottom is fixed at 2^32 and only the step count is kept.
  The field is private; outside code makes one only through checked constructors
  (`from_steps`, `from_decimal`, `from_decimal_rounded`, `from_typed`) [code].
- `spacing.rs` `Exact`: always in lowest terms. Common factors are cancelled when it is made,
  and every operation builds its answer through the same constructor, so after each
  operation too. Multiplying also cancels across before multiplying [code: `checked_times`].
  Fields private [code].
- `Share` and `Widening`: cancelled when made; fields private [code].
- The witness writes a length as a reduced ratio of points and refuses to read one that is
  not reduced [code: `verity-witness/src/length_text.rs`].

## L6. Fraction operations and what happens when a result does not fit

- Made from a step count: refused (error) above the whole.
- Made from a decimal exactly: refused with its own error when off a step, out of range,
  or not finite [code; tests: `exact_door_refuses_off_a_step`, `decimal_out_of_range`].
- Made from a decimal with a named rounding: rounded, then the range is checked; outside it
  is an error [code; test: `rounded_door_refuses_out_of_range`].
- Made from typed text: rounded once to the nearest step; out of range is an error; more than
  28 digits is an error of its own [code].
- Share of a whole count (`share_of`, count up to 2^32 - 1): signed 128-bit product, named
  rounding, result never above the count [code; test: `never_exceeds_the_count`].
- To a decimal: exact [code; test: `converts_to_a_decimal_and_back`].
- Shown back as text: shortest decimal of up to ten places, flagged exact or not [code].
- Compare, sort, equal, hash: by step count [code].
- Add, subtract, multiply or divide two fractions: **not found**. No such operations.
- No operation wraps, panics or hands back a nearby fraction without saying so. Every
  out-of-fit case found is an error.

## L7. Rounding directions

Three, by name [code: `Rounding`]: `Nearest`, `Down`, `Up`. There is no default value.

- `Nearest`: to the closer whole step; exactly halfway goes **away from zero** on either side.
- `Down`: toward minus infinity on either side of zero.
- `Up`: toward plus infinity on either side of zero.

Halfway examples [test: `halfway_scaling` cases scale 3 and minus 3 units by one half;
`lands_where_it_says` cases use one thirty-second of a point, which is 1,587.5 units]:

- 1.5 units: Nearest 2, Down 1, Up 2.
- minus 1.5 units: Nearest minus 2, Down minus 2, Up minus 1.
- 1,587.5 units: Nearest 1,588, Down 1,587.
- minus 1,587.5 units: Nearest minus 1,588, Up minus 1,587.
- minus 0.5 unit: Down minus 1, Up 0 [test: `minus_half_a_unit_up_is_zero`].

## L8. Does a rounding say what was lost and why?

Yes. Every named rounding hands back a `Rounded` record holding three things [code]:

- the rounded value;
- the amount rounded off: the result minus the value given, in the value's own steps, as a
  double; positive when moved up, zero when nothing was lost;
- the cause: a fixed text naming the code that asked, given by the caller.

The double is exact for `scale` and `share_of` (a whole count of steps over 2^32) [note]. For
the typed door it is the closest double to the exact amount, found by long division in base
two [code: `closest_f64`]. For a decimal-in-points door it is "reported to the precision of an
f64" [note]. The typed doors also keep a note of the text, its form, its unit, the unit's
ratio and the direction [code: `LengthNote`, `FractionNote`].

A separate record, `Drift`, compares a length handed out with a double that came back; it
holds the cause, the length, the double and the distance in units as a double [code].

## L9. Roundings with no direction named by the caller

- Typed-text doors (`Length::from_typed`, `Fraction::from_typed`): always Nearest, half away
  from zero, by their own stated rule; the cause is still named [code; note in `rounding.rs`].
- Showing back (`to_shown_text` for both types): Nearest, inside the search for the shortest
  decimal [code: `shown.rs`].
- `Length::to_points` (to a double for drawing): a plain division, rounded by the hardware's
  rule, round to nearest with ties to even; nothing is reported [code]. Two different lengths
  can become the same double: 2^53 and 2^53 - 1 units do [test:
  `adjacent_lengths_can_project_to_the_same_points_near_the_storage_limit`].
- Named constants that fix a direction for every caller [code]: `ADVANCE_ROUNDING` Nearest
  (`spacing.rs`, used by `Exact::rounded`); `TAB_STOP_ROUNDING` Down and
  `LINE_HEIGHT_ROUNDING` Up (`distributor.rs`); `WIDTH_ROUNDING` Nearest
  (`verity-fonts/src/width.rs`, which holds its own copy of the whole-number division).
  - "Every caller" of the line height rounded up is the distributor alone, the engine's own line
    breaker. The main path, where Typst breaks the lines, works its line box in `line_box`
    (`verity-layout/src/pour.rs`): four fifths and seven fifths of the largest size, each rounded
    to the Nearest unit through `Exact::rounded` (corrected 2026-12-10 by cross-check) [code].
- `Exact::rounded_down`: always Down [code].
- Outward rounding with floor and ceiling written by hand, not through `Rounding`:
  wrap contours in `text_wrap.rs` (left edge down, right edge up) and the rotated picture
  bounds in `picture_rotation.rs` [code].
- Callers that turn a double into units with the language's own round, half away from zero,
  and a plain cast, outside `Rounding` and with no record [code]:
  - `verity-shell/src/native/panel.rs`, the indent fields of the paragraph panel;
  - `verity-shell/src/native/picture_panel.rs`, degrees typed into nanodegrees;
  - `verity-shell/src/native/words.rs`, quarter pixels for drawing;
  - test-only helpers: `pdf_import/spacing.rs` tests, `route_census.rs` publication cases,
    `verity-layout/src/pour/continuation_fixture.rs`.
  - One test helper in `words.rs` turns points into units by a plain cast, which cuts toward
    zero; its comment says every number it gets is exact.
- Callers that name a direction: all found name Nearest (layout, frame drag, table
  selection, PDF import positions, page boxes, baselines) [code].
- Older `LayoutUnit`: three named doors, nearest, floor, ceiling; no conversion from a double
  without one [code].

## L10. Conversions

- Whole number in: from a signed 64-bit count, refused outside the range [code].
- Whole number out: the signed 64-bit count, exact [code].
- Double in, exact door: refused unless finite, in range and exactly on a unit [code]. The
  double is taken apart into its bits and worked exactly in 128 bits [code].
- Double in, rounding door: named direction and cause [code].
- Double out (`to_points`): **can lose value silently** (see L9). At 50,800 a unit is not a
  power-of-two part of a point, so most counts are not exact as doubles; counts that are
  multiples of 3,175 (one sixteenth of a point) are [test: `converts_to_points_and_back`].
  Lengths within ten thousand points still come back by Nearest [test:
  `single_tick_differences_round_back_at_page_scale`, plus or minus 508,000,001 units].
- Text in: the typed door (named unit, rounded once) and the witness reader (exact reduced
  ratio only) [code].
- Text out: exact point text (`to_points_text`, a decimal of up to four places or a reduced
  ratio such as one over 50,800); the shortest decimal (`to_shown_text`, flagged when not
  exact); the witness's reduced ratio [code].
- `Fraction`: steps in and out exact; decimal in exact or by named rounding; decimal out
  exact for every value [code; note]; share of a count out as a 32-bit whole number.
- Silent losses found: `to_points`; the shell casts in L9; the double carried in `Drift`
  and in `rounded_off` for the decimal-in-points door. Rust's cast from a double to a whole
  number stops at the type's limit and turns not-a-number into zero; the panel cast feeds the
  range check of `from_units`, so a huge entry is dropped, not stored [code].

## L11. Doubles inside the three types

- `Length`: the double doors read a double but decide by whole-number work on its bits
  [code]. Doubles are formed only for the amount rounded off, for `to_points`, and in
  `check_drift` (subtract and multiply) [code]. One branch, for a value whose binary
  exponent is very small, works the amount rounded off as a double product [code].
- `Fraction`: `from_decimal` multiplies by 2^32 as a double, exact because it is a power of
  two, and tests the fraction part [code]. `from_decimal_rounded` rounds the double with the
  double floor, ceiling or round [code]. `to_decimal` divides as a double [code].
- `Rounding`: has a double rounding (`apply`, used only by the `Fraction` decimal door) and a
  whole-number division (`divide`, used everywhere else) [code]. The record's amount is a
  double.

## L12. Faults traced to these types

1. **Nearest overflowed on very large divisors.** `Rounding`'s Nearest doubled the remainder
   to compare with the divisor; with a divisor above 2^126 the doubled remainder passed the
   largest 128-bit number [note: commit `217da93bf`, 2026-11-21, found by a blinded review].
   Repaired by comparing the remainder with what is left of the divisor. Caught by [test]
   `rounds_to` cases in `tests/spacing.rs`: 2^126 over the largest 128-bit number rounds to 1;
   one less than that rounds to 0; the largest less one over the largest rounds to 1; minus
   one over the largest rounds to 0. The commit says it was not gated and mutation checks were
   still to run [note]. `verity-fonts/src/width.rs` holds a copy with the same repair [code].
2. **A share of a count rounded with no direction named.** `share_of` first always rounded
   to nearest, half up, and reported nothing [note: commit `67d42e8f5`]. It now takes a
   direction and cause and reports the amount. Caught by review, not by a test; the tests
   added after are `share_of`, `share_reports_what_it_rounded_off` and
   `the_share_of_a_count_carries_the_cause_given` [test].
3. **Too many digits had no refusal of its own.** Typed text over 28 digits was refused as
   unreadable [note: commit `67d42e8f5`]. It now has `TooManyDigits` [code]. Found by review.
4. **The grid did not hold typed metric sizes.** At 65,536 to the point a typed millimetre
   could not be exact; changed to 50,800 [note: commit `2629da342`]. Test that pins the
   result: `every_whole_millimetre_to_three_hundred_lands_nearest_and_climbs` [test].
   A cost of the change, stated by a test: two adjacent lengths at the top of the range now
   become one double [test, named in L9].
- No open row in `PUBAPP_OPEN_FINDINGS.md` names `Length`, `Fraction` or `Rounding`
  (grep for the type names, 50,800, 65,536 and `STEPS_PER_WHOLE`).

## L13. Repeated operations ending away from the start

- For these types: **not found**. The repeat tests all end where exact arithmetic says, with
  the reported amounts accounting for every change [test]:
  - a tenth of a point (5,080 units) added 10,000 times is exactly 50,800,000 units;
    `a_tenth_of_a_point_added_ten_thousand_times_is_exact`;
  - 4,000 mixed moves in five orders give one total; `same_total_in_any_order`;
  - split into a share and the rest and joined again, 300 rounds; `parts_and_complement`;
  - scaled two or three times; `repeated_scaling`;
  - moves done then undone return home exactly;
    `moves_only_return_home_with_nothing_rounded_off`.
- Scaling up and back: **not found**; no operation scales a `Length` above one.
- The contrast in the same test: adding 0.1 as a double 10,000 times does not give 1,000
  [test]; the test does not state by how much.
- One-step drift is shown by `hundredths_round_trip_is_drift` [test]: a length that comes
  back rounded to hundredths of a point moves, for example 12,703 units back as 12,700
  (3 units), and 635,001 back as 635,000 (1 unit).

## L14. Largest values in tests

- `Length`: the limit itself, 2^53 = 9,007,199,254,740,992 units, is accepted; one more is
  refused [test: `unit_count_range`]. The largest double that is exact, 177,307,071,943.6875
  points, is 9,007,199,254,739,325 units, 1,667 units under the limit [test].
- `Fraction`: the whole, 2^32 = 4,294,967,296 steps, at its limit; one more refused [test].
  Its bottom is always 2^32.
- Typed text: 28-digit numbers [test: `long_text_reports_the_closest_amount`], for example a
  bottom of 10^28. Times 2^32 that is 42,949,672,960,000,000,000,000,000,000,000,000,000,
  about a quarter of the largest signed 128-bit number [code note: "within about four times"].
- `spacing.rs` `Exact` and the whole-number rounding: the largest signed 128-bit number as a
  divisor, which is the limit [test].
- Fixtures (sample documents): not surveyed for their largest length.
