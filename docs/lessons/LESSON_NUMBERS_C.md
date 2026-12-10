# Lesson card C: angles and skews

Date: 2026-12-04. Seer card for the Verity rebuild, Numbers part. Facts only; no design advice.
This card holds no old code: types, tests and files are named and described in words.

## What I read

- Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
  `a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9` (2026-11-27). Nothing was changed there.
- Newer engine (the `verity-*` crates): `verity-engine/src/picture_rotation.rs` and the
  tests inside it; its callers in `verity-shell/src/native/picture_panel.rs`,
  `verity-journal/src/seal_form.rs` and `seal_form/decode.rs`,
  `verity-witness/src/page_diary.rs`; the PDF importers
  `verity-shell/src/native/source_import.rs` and `verity-shell/src/pdf_import/paint.rs`;
  commit `249e60501` (2026-11-20, "Add native picture rotation with nanodegree precision").
- Older system (the `pubapp-*` crates, same main line): `pubapp-doc/src/model/shape.rs`
  (`Rotation`), `pubapp-doc/src/model/gradient.rs` (`GradientAngle`),
  `pubapp-doc/src/asset_edits.rs` (`AssetTurn`), `pubapp-doc/src/transform.rs` and
  `transform_table.rs` (`Transform`), `pubapp-doc/tests/transform.rs`,
  `docs/adr/0006-geometry-precision-contract.md`, and `PUBAPP_OPEN_FINDINGS.md`.
- Worktrees and branches were not read.

Sources are marked: [code], [test], [note] (comment, document, ledger row or commit message).
One degree is 1,000,000,000 nanodegrees. Lengths are in units of 1/50,800 point unless said.

## L27. Type and unit of a stored angle and skew

Newer engine:
- A picture's angle is `PictureRotation`: a signed 64-bit whole number of nanodegrees,
  clockwise [code]. Whole number, not a double. It is the only stored angle found in the
  newer engine.
- The journal writes it as a signed 32-bit count of microdegrees (1,000 nanodegrees) when
  that is exact, and as nanodegrees otherwise; the reader accepts both [code:
  `seal_form.rs`, `decode.rs`]. The witness diary does the same [code: `page_diary.rs`].
- Skew: **not found**; there is no stored skew in the newer engine. Its PDF importers refuse
  text or an image whose matrix is turned or sheared, judged by the two off-diagonal entries
  being exactly zero as doubles [code: `TurnedOrSheared`, "the image is turned or sheared"].

Older system, four separate angle types [code]:
- `Rotation` (a shape's turn): unsigned 16-bit tenths of a degree, 0 to 3,599. One tenth is
  100,000,000 nanodegrees. Whole number.
- `GradientAngle`: a double, in degrees, any finite value. Not a whole number.
- `AssetTurn` (turning a picture asset): unsigned 16-bit whole degrees, only 90, 180 or 270.
- `Transform`: a 3 by 3 matrix of doubles. Its builders take turns and skews as signed
  32-bit tenths of a degree, but what it keeps is the nine doubles, with the skew stored as
  a tangent [code: `rotation_tenths`, `skew_tenths`]. Outside its own test file, no code in
  the `pubapp-*` or `verity-*` crates uses `Transform` [grep of all `.rs` files].

## L28. Range, and passing a full turn or falling below zero

Newer engine `PictureRotation` [code]:
- Range: minus 180 degrees inclusive to plus 180 degrees exclusive, that is
  minus 180,000,000,000 to 179,999,999,999 nanodegrees.
- A value outside is refused at making: it comes back as **no value** (an error), not
  wrapped and not stopped at the limit [code; test: plus 180 degrees and minus 180 degrees
  less one nanodegree are both refused, in
  `nanodegree_rotation_preserves_the_angle_and_its_qemu_bounds`].
- Sums: **not found**. No operation adds two angles. The picture panel holds degrees as a
  double, limits its field to the range, multiplies by a billion, rounds half away from zero
  and casts to a whole number, then makes the angle; an out-of-range result is dropped
  [code: `picture_panel.rs`].
- The off-axis work folds the angle into a quarter turn plus a remainder by floor division,
  so negative angles fold the same way as positive ones [code: `coefficients`]. The floor
  division is taken after adding half a quarter turn, so the angle goes to the nearest quarter
  turn (ties up) and the remainder runs from minus 45 degrees inclusive to plus 45 exclusive
  [code: `coefficients`] (corrected 2026-12-05 by cross-check; shape card 2, L109).

Older system:
- `Rotation`: 3,600 and above is **refused** with an error naming the value; there is no
  negative form; turning minus 90 degrees into 2,700 tenths is "the asker's job", and the
  note says the browser rail does it [code; note in `shape.rs`].
- `Transform::rotation_tenths`: any signed 32-bit count of tenths is accepted and
  **wrapped** into one turn by a floor-style remainder [code]. A count plus any whole number
  of turns gives the same nine doubles bit for bit [test:
  `an_unnormalised_angle_is_byte_identical_to_its_normalised_twin`, minus 3 to plus 5 turns].
- `GradientAngle`: not folded; a full turn more is kept as a different value; only minus
  zero is turned into zero [code; note].
- `AssetTurn`: anything but 90, 180, 270 is refused with an error [code].

## L29. Right angles, half turns and flips: whole numbers or sine and cosine?

Newer engine [code: `coefficients` in `picture_rotation.rs`]:
- Cosine and sine are whole numbers scaled by 2^60, held in signed 128 bits.
- A multiple of a quarter turn takes no sine or cosine: the pair is exactly (2^60, 0)
  swapped and negated by quadrant. A right angle is worked in whole numbers.
- Other angles are worked by a fixed 59-step shift-and-add method (CORDIC) on whole numbers,
  with a table of 59 constants and a fixed starting value; no double is used [code].
- Picture bounds round outward: left and top by floor, right and bottom by ceiling [code].
  The hit test is worked in whole numbers [code: `contains`]. Doubles appear only for drawing
  [code: `drawing_coefficients`, `drawing_corners`].
- Tests [test, in the same file]: a quarter turn's drawing pair is exactly 0 and 1; a picture
  9 units wide and 10 tall turned a quarter turn has bounds minus 6, minus 5, 5, 5; a 10 by 10
  square at 45 degrees has bounds minus 8 to 8.
- Four quarter turns in a row: **not found** as a test. No operation composes turns; each
  placement is worked from the one stored angle.
- Flips (corrected 2026-12-04; the first version said "not found"): a fitted picture's fit,
  `PictureFit` in `verity-engine/src/pictures.rs`, holds two mirror marks, left to right and
  top to bottom, added by commit `1785c7ad7` (2026-11-21) [code]. The journal writes them as
  two bits of one flags byte [code: `seal_form.rs`, `decode.rs`]. They are marks, not a
  negative size or a turn. Card LESSON_DOCUMENT_H, L50, gives the detail.

Older `Transform` [code; test]:
- Sine and cosine come from a fixed table of 901 doubles for the first quarter turn, by
  whole tenths; the other quadrants are found by whole-number index arithmetic and negation.
  So 0, 90, 180 and 270 degrees give exactly 0 and 1 as doubles.
- Quarter, half and three-quarter turns are exact matrices of 0, 1 and minus 1 [test:
  `the_cardinal_turns_are_exact_matrices`]. Four quarter turns composed give the identity
  exactly [same test]. A full turn is exactly the identity [test:
  `a_full_turn_is_exactly_the_identity`].
- The test notes that with the platform's own sine, 360 degrees gives about
  minus 2.4 times 10^-16, not zero [note in that test].
- The table agrees with the platform's sine and cosine to within 1.51 times 10^-15 at worst
  over all 3,600 tenths [note in
  `the_frozen_table_agrees_with_the_platform_libm_to_within_one_ulp`].
- Every other composition is double multiplication with ordinary rounding.
- A flip is a scale by minus one, held as doubles [code: `scale`].
- Older `AssetTurn` flips and turns are named steps of an asset recipe, not numbers [code].

## L30. Faults traced to angles or skews

1. **One conversion said to be the only one, and there were four.** `P8-402`, ACCEPTABLE
   DEBT, raised 2026-09-01 by an adversarial audit [note: `PUBAPP_OPEN_FINDINGS.md`].
   `Rotation`'s turning of tenths into degrees is documented as the one place it happens,
   so two painters cannot divide by ten differently; four places did it, and the second
   painter did not use the named one. Numbers: one tenth, divided by ten. The row gives a
   grep as its reproduction and names **no catching test**.
2. **Gradient angle direction disagreed between the model and the painter.** `P8-553`,
   raised and closed 2026-09-23 [note]. The model's comment said the CSS rule (0 degrees
   points up, 90 runs left to right); the painter drew 0 degrees left to right and 90 top to
   bottom, a quarter turn away. A wash authored at 90 degrees came out top to bottom. Caught
   by rendering an exported file while building the acceptance corpus, not by a unit test.
   Closed by ruling that the painter's rule is the contract and correcting the comments.
3. **A rescaled matrix is a second spelling.** `Transform` divides every entry by the last to
   remove the scale freedom. For a scale that is not a power of two this is not exact:
   3.0 times 0.1 divided by 3.0 gives 0.10000000000000002 [note in test]. Recorded by
   `the_scalar_freedom_is_quotiented_out_only_within_rounding_for_other_scalars`, which
   asserts at least one difference still occurs. Not repaired.
4. **Composing three page-sized transforms passes the entry bound.** The bound is 10^6; a
   triple in the test grid reached 1.81 times 10^6 [note in test:
   `composition_is_associative_over_the_grid`]. Composition then comes back as an error. The
   test counts and limits the skipped triples. Not repaired.
5. **A quarter turn of skew.** Its tangent is a division by an exact zero, an infinity; it
   comes back as an error naming the entry [code; test:
   `a_quarter_turn_of_skew_is_refused_by_name`]. A guard, not a fault found in use.
6. Newer engine `PictureRotation`: no fault row found in `PUBAPP_OPEN_FINDINGS.md` (grep for
   rotation, nanodegree, microdegree, skew, shear). What its test pins, as drift in units:
   turning a 4,000,000,000,000 by 2,000,000,000,000 unit picture by one nanodegree moves its
   bounds outward by 18 units left and right and by 35 units top and bottom [test:
   `nanodegree_rotation_preserves_the_angle_and_its_qemu_bounds`].
