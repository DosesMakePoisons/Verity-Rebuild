Not fully answered: L109 (neither generating program, nor the precision of the newer method's
constants, is in the tree; neither method's worst error against the true value is in the tree).

# Lesson card Shape 2: sine, cosine and the other functions

Date: 2026-12-05

Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there.

## What I read

- Earlier cards: `LESSON_NUMBERS_C.md` (card C, L27 to L30), and the summary of card G (L47) and
  card H (L49 to L52) in `SHAPE_WORK_LOOKBACKS.md`.
- Older system: `pubapp-doc/src/transform.rs`, `pubapp-doc/src/transform_table.rs` (its header
  and the shape of its array; no number is copied here), `pubapp-doc/tests/transform.rs`,
  `pubapp-doc/src/model/shape.rs` (`Rotation`), `pubapp-doc/src/render/shape.rs`,
  `pubapp-doc/src/render/paint.rs` and its test in `pubapp-doc/src/render.rs`,
  `pubapp-doc/src/model/colour.rs`, `pubapp-import/src/pdf/content.rs` and
  `pubapp-import/src/pdf/tests.rs`, `pubapp-harness/src/pdf_audit.rs`,
  `pubapp-harness/src/routes/export.rs` (the svg2pdf step), `pubapp-wrap/src/shape.rs` and
  `pubapp-wrap/tests/available.rs`, `pubapp-vocabulary/src/ratio.rs`.
- Older system's browser window: `pubapp-harness/web/shapes.js`, `pen.js`, `booleans.js`,
  `paint.js`, `workspaces/design.js`, and `harness.test.mjs`.
- Newer engine: `verity-engine/src/picture_rotation.rs` and its tests,
  `verity-shell/src/native/pdf_export.rs` (picture writing, the turn, and its tests),
  `verity-shell/src/native/pictures.rs` (`draw`), `verity-shell/src/native/words.rs`
  (`rotated_picture`, `fitted_picture`), `verity-shell/src/native/picture_panel.rs`,
  `verity-shell/src/native/new_engine.rs` (test of picture rotation), `verity-view/src/view.rs`
  and `verity-view/tests/view.rs`, `verity-shell/src/idml_recovery.rs`,
  `verity-shell/src/idml_recovery/polar.rs`, `verity-shell/tests/idml_recovery.rs`,
  `verity-shell/src/native/pixels.rs` and `gpu.rs`.
- Searches (git grep at HEAD): every call of sine, cosine, tangent, arc tangent, square root,
  hypotenuse, power and degree/radian conversion in all `pubapp-*` and `verity-*` sources and in
  `pubapp-harness/web` (built bundles under `web/dist` left out); "Taylor", "60-digit",
  "SIN_QUARTER", "CORDIC", "inverse gain" and the starting value across the whole tree including
  `tools/`, `docs/` and `archive/`; the commit messages of `40edd1f14` (2026-08-29, which added
  the table) and `249e60501` (2026-11-20, which added the newer method).
- `PUBAPP_OPEN_FINDINGS.md`, and the saved ledger sweep output for row status.

This card holds no old code.

Sources: [code] read in source; [test] read in a test; [note] a comment, document, ledger row or
commit message. One degree is 1,000,000,000 nanodegrees. "Units of
2^-60" means the newer method's whole-number scale, where 2^60 stands for one.

## L109. How the table, the 59 constants and the starting value were made; checks; worst error

### Older system: the table of 901 doubles (`SIN_QUARTER` in `transform_table.rs`)

- How made: the file's header says it was generated once by a Taylor series worked in 60-digit
  decimal against a literal pi, then rounded once to a double, so the values are the correctly
  rounded ones and owe nothing to the generating machine's math library [note]. It says
  regenerating is no part of any build, the file is frozen input, and changing a value would
  move every rotated document's hash [note].
- Which program: **not found**. The commit that added it, `40edd1f14`, added only four files
  (`lib.rs`, `transform.rs`, `transform_table.rs`, `tests/transform.rs`) and names no generator
  [note]. A search of `tools/` and the whole tree for a generator (Taylor, decimal precision,
  the table's name) found none. How many digits the "literal pi" had is not written.
- One lint is switched off for the file because the linter recognises the 45-degree entry as
  one over root two; the note says the generated literal was kept so the generator would still
  reproduce the file [note].
- The test against a value known to more places: **none**. The only accuracy test,
  `the_frozen_table_agrees_with_the_platform_libm_to_within_one_ulp`, walks all 3,600 tenths
  (0 to 359,900,000,000 nanodegrees, steps of 100,000,000) through the public builder and holds
  sine and cosine against the machine's own sine and cosine, to a tolerance of 10^-13 [test].
  Its comment gives the measured worst as 1.51 times 10^-15 and says most of it is the test's
  own angle being rounded once more than the generator's was, not the table [note]. The
  tolerance is set to catch a wrong digit (an error of 10^-3 or more), not an ulp [note].
  `the_sine_is_monotone_across_the_stored_quarter` checks order, not value (see L110) [test].
- Worst error against the true value: **not found** in the tree. Looked in the header of
  `transform_table.rs`, every test and comment in `pubapp-doc/tests/transform.rs` and
  `transform.rs`, commit `40edd1f14`, and a tree-wide search for the table's name. The header
  claims only that the values are correctly rounded [note]; no figure is given. The other three
  quarters are found by exact index arithmetic and negation, and cosine is the sine a quarter
  turn on [code], so whatever the stored quarter's error is, it is the whole turn's.

### Newer engine: the 59 constants and the starting value (`picture_rotation.rs`)

- How made: a comment says the constants are the nearest whole numbers to the arc tangent of
  2 to the minus step, times 2^60, divided by a full turn in radians (so a full turn is 2^60),
  and that the starting value is the inverse of the method's gain [note]. Nothing more is
  written: **not found** is the program, the precision used, and the number of terms in the
  gain. The commit `249e60501` has a one-line message [note]. No search hit for CORDIC, the
  starting value or "inverse gain" outside this file.
- The starting value is 700,114,967,507,363,238 units of 2^-60 [code].
- The method, in steps [code: `coefficients`]:
  1. Round the angle to the nearest quarter turn (ties go up); the rest is a remainder between
     minus 45 degrees inclusive and plus 45 degrees exclusive.
  2. If the remainder is zero, the pair is exactly one and zero. Otherwise start with the
     starting value and zero, and turn the remainder into a fraction of a whole turn scaled by
     2^60, by a division that drops the fraction toward zero.
  3. For each of 59 steps, numbered 0 to 58: if what is left of the turn is zero or more, turn
     forward by shifting the other value right by the step number (add and subtract), and take
     that step's constant off what is left; otherwise turn back and add the constant on.
  4. Swap and negate the pair by the quarter found in step 1.
  All of this is in signed 128-bit whole numbers; no double is used.
- The test against a value known to more places: **none**. The tests pin outer-box edges and
  the exact quarter-turn pair, not the pair itself (see L110) [test].
- Worst error against the true value: **not found** in the tree. Looked in
  `picture_rotation.rs` (comments and both tests), its callers' tests in `verity-shell`,
  `verity-view`, `verity-package` and `verity-journal`, commit `249e60501`, and a tree-wide
  search for CORDIC, the starting value and "inverse gain".

## L110. Exact facts the tests held besides quarter turns

### Older system (`Transform`, `pubapp-doc/tests/transform.rs`)

Held by a test:
- Strict rise of the sine across the stored quarter: 901 angles, 0 to 90 degrees by tenths,
  each larger than the last, ending at exactly one [test:
  `the_sine_is_monotone_across_the_stored_quarter`].
- An angle plus whole turns gives the same nine doubles bit for bit: every 37th tenth from 0
  (98 angles) each with minus 3, minus 1, 1, 2 and 5 turns added, so 490 pairs, negative
  inputs included [test: `an_unnormalised_angle_is_byte_identical_to_its_normalised_twin`].
- A full turn is exactly the identity [test: `a_full_turn_is_exactly_the_identity`].
- Agreement with the machine's own sine and cosine within 10^-13 over 3,600 angles; measured
  worst 1.51 times 10^-15 [test; note] (L109).

Held by construction, not by a named test [code: `sin_tenths`, `cos_tenths`]: the sine of a
negative angle is the negated sine (the fold into one turn and the quarter reflections are whole
number steps and negation); an angle and its mirror in each quarter take the same table entry;
cosine is exactly the sine a quarter turn on. No test names these.

Not tested: the two squares summing to one: **not found** in `tests/transform.rs`, nor any
note of whether or by how much it fails (looked in `transform.rs` and `transform_table.rs`).

### Older system: gradient angle (machine sine)

- `a_diagonal_gradient_paints_its_angle_whatever_the_box_aspect` checks 4 angles (30, 45, 200
  and 315 degrees) on 3 boxes: the painted direction matches the wanted one within 10^-9
  degrees, and the line runs through the centre within 10^-9 [test]. It compares the machine's
  sine with the machine's sine, so it holds the box aspect, not the sine [code].

### Older system's browser window

- A regular hexagon's six vertices lie on the circle within 10^-6 (they are stored rounded to
  six decimals) [test: `primitives: a polygon is regular, top-first, and refuses fewer than
  three sides` in `harness.test.mjs`; code: `polygonOutline`].
- Turning nodes by a quarter turn and a half turn lands within 10^-9 of the exact points [test:
  `modal: rotate turns nodes and handles rigidly about the pivot`]. Only these two angles.
- No test of a negative angle, of the squares, or of mirrors: **not found** in
  `harness.test.mjs`.

### Newer engine (`picture_rotation.rs` and callers)

Held by a test:
- The quarter turn's drawing pair is exactly zero and one [test:
  `rotation_snaps_outward_and_picks_inside_the_shape`].
- Outer boxes off the axis: 45 degrees on a 10 by 10 square gives minus 8 to 8 [same test]; one
  nanodegree on a 4,000,000,000,000 by 2,000,000,000,000 picture moves the edges 18 and 35
  units out [test: `nanodegree_rotation_preserves_the_angle_and_its_qemu_bounds`];
  45,000,000,001 nanodegrees on a 24 by 12 pixel picture on a 200 point page gives edges
  2,385,923, 1,115,923, 7,774,077 and 6,504,077 units, kept bit for bit across save and reopen
  [test: `native_picture_rotation_picks_paints_and_reopens_the_same_geometry` in
  `new_engine.rs`]. An angle of 89,999,999 microdegrees is classed off the axis [test:
  `verity-view/tests/view.rs`].

Not tested: the pair itself at any angle off the axis, the sine of a negative angle, the
squares, and mirrors: **not found** in the file's two tests or the callers' tests.

How the code treats the squares: the hit test and the screen drawer do not take the squared
length as one; both divide by the sum of the two squares [code: `contains`; `rotated_picture`
and `fitted_picture` in `words.rs`]. The PDF turn uses the pair as it is [code: `turn` in
`pdf_export.rs`].

Cosine is the sine a quarter turn on by construction: step 4 of the method is a swap and
negation by quarter [code: `coefficients`]. Which of the other facts fail, and by how much:
**not found** in the tree (looked in `picture_rotation.rs` and the callers' tests above).

## L111. Other functions where the answer was stored, compared or exported

### Older system

- Tangent: its own, the table's sine divided by the table's cosine; used by `skew_tenths` for
  `Transform` [code]. A quarter turn of skew divides by an exact zero and is refused by name
  [test: `a_quarter_turn_of_skew_is_refused_by_name`] (card C, L30). `Transform` is used by no
  code outside its own test (card C, L27).
- Sine and cosine of a gradient angle: the machine's, after the machine's degree to radian step,
  in `linear_endpoints` (`render/paint.rs`); the endpoints are exported in the page markup
  [code]. Test: L110. Fault: `P8-88`, in the ledger's closed section, closed 2026-08-07: a
  45-degree wash on a 200 by 100 shape showed at 45 degrees in the editor and exported at about
  26.6 degrees, off by about 18,400,000,000 nanodegrees, because the markup scaled the line by
  the box [note]. Caught by an adversarially verified review on 2026-08-06; the catching test
  added at closure is `a_diagonal_gradient_paints_its_angle_whatever_the_box_aspect` [note;
  test].
- A shape's turn (`Rotation`, tenths): the old tree's own code works no sine for it. It writes
  the degrees into the page markup as a turn about the shape's centre [code: `render/shape.rs`];
  the PDF export hands that markup to the svg2pdf library [code: `routes/export.rs`], and the
  browser draws it as a style turn [code: `paint.js`]. Whose sine those use was not read (it is
  in the libraries and the browser).
- Square root and power in the PDF importer: an image's width and height are the square roots of
  the summed squares of the matrix entries (the machine's), written into the import report
  [code: `pubapp-import/src/pdf/content.rs`]; test: an unturned 200 by 100 image reads back as
  200 and 100 exactly [test: `an_image_is_placed_where_its_matrix_draws_it`]. Text advance is
  scaled by the machine's hypotenuse of the first matrix row, which decides measured span widths
  and inferred spaces [code]; no test names that step: **not found** in `pdf/tests.rs`.
- The IDML importer calls no such function [code: grep of `pubapp-import/src/idml`]; it refuses
  a turned item (card H, L49 to L52).
- Hypotenuse in the PDF export audit: the height an em is drawn at, from the machine's
  single-precision hypotenuse, compared by the audit [code: `rendered_height` in
  `pdf_audit.rs`]; no test names it: **not found**.
- Square root in the wrap crate: whole-number square root of 128-bit values (the standard
  library's) for an ellipse's half width, rounded outward by one when not exact [code:
  `ellipse_half_width` in `pubapp-wrap/src/shape.rs`]. Test: an ellipse leaves less room near
  its centre than near its edge [test: `an_ellipse_is_widest_at_its_centre`]; no exact width is
  tested. No other crate lists `pubapp-wrap` as a dependency [code: grep of Cargo files].
- Powers: of two only, in `ratio.rs` tests, exact [test]; and colour transfer curves in
  `model/colour.rs` and picture exposure in `pubapp-harness/src/derivatives.rs` [code]. These
  are colour, not geometry.

### Older system's browser window (all the browser's own `Math` functions)

- Sine and cosine: polygon vertices (`polygonOutline` in `shapes.js`), rounded to six decimals
  and posted as the stored outline [code]; turning outline nodes (`rotateNodes` in `pen.js`)
  [code]. Tests: L110.
- Arc tangent: the turn gesture's angle from the pointer, snapped to steps of 5 degrees with
  Ctrl held, then fed to `rotateNodes` (`workspaces/design.js`) [code]. No test of the gesture:
  **not found** in `harness.test.mjs`.
- Hypotenuse (a square root): edge lengths and normals in extrude, inset and bevel, distance
  along curves, pick distances, and dropping a closing point within 10^-6 in `booleans.js`
  [code]. Tests: extrude, inset and bevel cases in `harness.test.mjs`, the bevel cut held within
  0.01 point [test: `bevel: a right-angled corner is cut back by the radius on both edges`].
- The browser posts the points these produce, so the document stores the result and never the
  operation: ledger `DEBT-8`, in the ledger's non-audit debt section, "accepted deliberately"
  2026-08-14 [note].

### Newer engine

- Tangent, arc tangent, square root, power: **none** in `verity-engine` [code: grep of all
  `verity-*` sources]. The only sine and cosine are the whole-number pair of L109.
- Hypotenuse: the machine's, in the read-only IDML matrix tool `decompose`
  (`idml_recovery/polar.rs`), which splits a matrix into a turn-or-mirror part and a stretch
  (card H). Its answer is compared before and after (an item's linear part changed or not), not
  stored [code: `review_item`]. It refuses near-singular input (determinant at or below 16
  machine epsilons times the summed squares) and any rebuild off by more than 64 machine
  epsilons [code]. Test: two matrices split exactly into a quarter turn and a mirror, stretch
  within 10^-14, and four refusals [test:
  `polar_describes_stretched_rotation_and_reflection_and_refuses_ill_conditioned_input`].
- Powers in `pixels.rs` and `gpu.rs` are colour transfer curves, not geometry [code].
- The newer PDF importers call none of these; they refuse a turned or sheared matrix (card C,
  L27).

## L112. Newer engine: one source of sine and cosine for drawing, export and the outer box?

One source. Every use takes the pair from `coefficients` in `picture_rotation.rs`, through
`place`, which also works the outer box [code]:
- Outer box: worked from the whole-number pair, floor on the left and top, ceiling on the right
  and bottom [code: `place`] (card C, L29).
- Screen: `Pictures::draw` takes the edges for its pixel box and the pair as doubles
  (`drawing_coefficients`, the whole number divided by 2^60) for the inverse map; both
  `rotated_picture` and `fitted_picture` visit only pixels inside that box, so the screen cannot
  paint outside it [code: `pictures.rs`, `words.rs`]. The selection outline in the picture
  panel uses `drawing_corners`, from the same pair [code: `picture_panel.rs`].
- PDF export: a picture placed by rectangle is written with a matrix from `drawing_corners`,
  divided by units per point, printed to 12 decimals [code: `pdf_export.rs`]. A picture placed
  by frame and content gets a turn about the frame's centre from `drawing_coefficients`, worked
  in doubles in points [code: `turn`].
- The page view and the witness diary place the same way [code: `verity-view/src/view.rs`;
  `verity-witness/src/page_diary.rs` names `ROTATION_EVALUATOR`].

Several ways of using the one pair [code]: the hit test works in whole numbers and divides by the
squared length; the screen works in doubles and divides by the squared length; the export uses
the pair as it is.

Faults that put a drawn or exported point outside its outer box: **none found**. Searched
`PUBAPP_OPEN_FINDINGS.md` for turned or rotated pictures, rotation, sine, cosine, tangent and
CORDIC; no row is about this. No test checks that exported corners lie inside the edges: the only
export test of a turn is a quarter turn of minus 90 degrees, checking the order and one line of
the written matrices [test:
`a_turned_picture_is_written_with_its_turn_before_its_image`]. No off-axis angle is exported
in any test: **not found** in `pdf_export.rs` tests.

Nearby, not about sine or cosine: `P8-746` (a picture whose file asks for a turn by its EXIF
orientation is exported as stored, not as shown) is open per the sweep, with a closure signal
(commit `b5a26ffb3`) [note].
