# Lesson card D: decimals

Date: 2026-12-04. Seer card for the Verity rebuild, Numbers part. Facts only; no design advice.
This card holds no old code: types, tests and files are named and described in words.

## What I read

- Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
  `a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9` (2026-11-27). Nothing was changed there.
- A search of every `.rs` file in the `verity-*` and `pubapp-*` crates for types named with
  Decimal, Fixed, Places, Milli, Hundredth, Money, Currency or Cents. One was found:
  `DecimalPoints` in `verity-shell/src/idml_recovery/grid.rs` (added in commit `ad4ec04ed`,
  2026-11-21, "Checkpoint the source-preserving PDF import work (ungated)"), used by
  `verity-shell/tests/idml_recovery.rs`.
- Decimal text in and out of the number types: `verity-engine/src/typed.rs`, `shown.rs`,
  `length.rs`; the older `pubapp-vocabulary/src/unit.rs` and `pubapp-validation/src/emit.rs`.
- `PUBAPP_OPEN_FINDINGS.md`, searched for decimals, places, trailing zeros and `toFixed`.
- Worktrees and branches were not read.

Sources are marked: [code], [test], [note] (comment, document, ledger row or commit message).

## L31. A number with a fixed count of decimal places?

- A number type with a **fixed** count of places: **not found**. Searched as listed above.
- The one decimal type found is `DecimalPoints` [code]: an exact terminating decimal in
  points, held as a signed 128-bit whole number (the digits) and an unsigned 32-bit count of
  places. The count of places is not fixed; it is whatever the value needs.
- 1.20 and 1.2: **not kept distinct**. Every value is put in a normal form that strips
  trailing zeros from the digits and lowers the count of places to match, and zero is always
  0 with no places [code: `normalized`]. So 1.20 is held as 12 with one place, the same as
  1.2.
- It reads text with an optional sign and an optional power of ten written with e
  (for example 1.5e2) [code: `parse`].
- Where else typed decimals go:
  - The typed-text doors read a decimal exactly as a ratio of whole numbers, then round once
    to a `Length` unit or `Fraction` step [code: `typed.rs`]. The value keeps no count of
    places. The note kept beside it holds the text exactly as typed, with only outer spaces
    removed, so the note of "1.20pt" and the note of "1.2pt" differ, while the lengths are
    equal [code: `LengthNote`, `FractionNote`].
  - Showing back gives the shortest decimal that lands on the same value: up to 5 places for
    a length in points, up to 10 for a fraction; whole numbers get no point; it is flagged
    exact or not [code: `shown.rs`]. A single length unit shows as 0.00002, flagged not exact
    [note].
  - `Length`'s exact point text uses up to 4 places with trailing zeros trimmed, or a reduced
    ratio when 4 places cannot hold it exactly, for example one over 50,800 [code; test:
    `spelled_as` cases, such as 63,500 units spelled 1.25].
  - Older `LayoutUnit` writes its exact decimal with up to 16 places, trailing zeros trimmed;
    every value on its 65,536 grid ends in decimal [code: `decimal_pt`]. Its comment says the
    emitter had written six places, which recovered the unit by nearest but did not write the
    value exactly [note]; the emitter now uses the exact spelling [code: `emit.rs`].

## L32. Places carried by add, multiply, divide; where it rounds; faults

For `DecimalPoints` [code]:
- Add and subtract (one internal routine): both sides are brought to the larger count of
  places by multiplying by a power of ten, added or subtracted, then put in normal form, so
  trailing zeros are dropped again. Exact; **no rounding**.
- Multiply and divide: **not found**. The type has neither.
- Overflow of the 128-bit digits, or of ten to the power of the places, comes back as an
  error, `ArithmeticLimit`; it never wraps and is never rounded onto the grid [code; note:
  "A value or operation outside the checked integer range is unavailable, never rounded"].
- Other operations: absolute difference, larger of two, and turning the decimal into length
  units of 1/50,800 point. That turning is exact or gives "not on the grid"; it does not
  round [code: `exact_qemu`]. When it finds grid points inside a range it rounds the low end
  up and the high end down to whole units, with a ceiling and floor written by hand [code:
  `candidates`].
- Tests: through `known_grid_counts_exact_closed_candidates_on_both_sides_of_zero` and
  `drift_requires_a_measured_envelope_and_ambiguity_stays_visible` in
  `verity-shell/tests/idml_recovery.rs` [test]. No test of `DecimalPoints` on its own was
  found.
- Faults traced to `DecimalPoints`: **not found** (no ledger row names it; its commit says
  the work was not gated).

Faults traced to decimal places elsewhere [note: `PUBAPP_OPEN_FINDINGS.md`]:
- `P8-142`, closed 2026-08-08. The browser's "Snap to N lines" button showed the suggested
  bottom margin rounded to two places and then **posted that two-place text as the value**.
  On the default fixture the exact margin was 20.695475 mm; two places gave 20.70 mm,
  0.0045 mm too much; the type area became 570.614 pt where 47 lines need 570.627 pt, so it
  held 46 lines and the snap failed. Found by an audit, reproduced in node. Repaired by
  posting the unrounded value and keeping two places for the label only. Catching tests: a
  node test that drives the margin sweep through a two-place rendering and asserts it breaks
  at least once, and `the_snap_button_posts_the_unrounded_suggestion` in
  `pubapp-harness/src/tests.rs` [test].
- The older emitter's six places (see L31) is recorded in a comment, not as a ledger row.
