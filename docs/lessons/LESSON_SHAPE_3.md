Not fully answered: L113 (export levels unmeasured), L114 (slant near quarter turn), L116 (window).

# Lesson card Shape 3: matrices built and taken apart

Date: 2026-12-05

Repository read: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there.

## What I read

- Earlier answers: card C (`LESSON_NUMBERS_C.md`, L27 to L30) and card H
  (`LESSON_DOCUMENT_H.md`, L49 to L52). They are cited, not searched again.
- Older system (pubapp): `pubapp-doc/src/transform.rs`, `pubapp-doc/tests/transform.rs`,
  `pubapp-doc/src/state_hash.rs` (`float`), `pubapp-doc/src/command/service.rs`
  (`scalar_bits`), `pubapp-doc/src/placement/resolve.rs`, `pubapp-doc/src/trims.rs`,
  `pubapp-doc/src/constraints.rs`, `pubapp-doc/src/preflight.rs`,
  `pubapp-doc/src/template/measure.rs`; `pubapp-vocabulary/src/frame.rs`, `request.rs`,
  `layout.rs`; `pubapp-validation/src/typst_adapter.rs`;
  `pubapp-import/src/idml.rs`, `idml/spread.rs`, `idml/apply.rs`, `pdf/content.rs`,
  `pdf/graphics.rs`, `pdf/objects.rs`, `pdf/lexer.rs`, `pdf/form_tests.rs`;
  `pubapp-harness/src/pdf_audit.rs` (`concat`, `rendered_height`).
- Older system's browser window: `pubapp-harness/web/pen.js` (`rotateNodes`,
  `snapToTargets`), `booleans.js`, `grid.js`, `canvas-view.js`, `paint.js`,
  `workspaces/design.js`, `engine.js`, `harness.test.mjs` (read at HEAD).
- Newer engine (verity): `verity-shell/src/idml_recovery.rs`, `idml_recovery/polar.rs`,
  `verity-shell/tests/idml_recovery.rs`; `verity-shell/src/pdf_import.rs`,
  `pdf_import/paint.rs`, `pdf_import/spacing.rs`, `pdf_import/audit/rebuild.rs`;
  `verity-shell/src/native/pdf_export.rs`, `native/source_import.rs`, `native/view.rs`,
  `native/window.rs`; `verity-engine/src/length.rs`, `picture_rotation.rs`,
  `verity-engine/tests/length.rs`; `verity-package/src/source_import.rs`.
- Notes: `docs/adr/0006-geometry-precision-contract.md`;
  `archive/PUBAPP_LEDGERS_FULL_2026-08-31.md` (DC-11, DC-21); `PUBAPP_OPEN_FINDINGS.md`
  searched for matrix, ctm, transform, epsilon, tolerance, slack, nan, infinite, negative
  zero, RotatedSpan, turned or sheared, MAX_ENTRY, MIN_DETERMINANT; the saved ledger sweep
  output for status.

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test; [note] a comment, document,
ledger row or commit message.

Units: "units" are the newer engine's length units, 50,800 to the point. Older figures held in
points are given in points and then in units. A "double" is a 64-bit float; a "single" is a
32-bit float.

Old words met in this card:

- "CTM": the current transformation matrix of a PDF page, the product of every matrix set so
  far [note].
- "then": the older `Transform`'s name for joining two matrices; "a then b" means a is applied
  first [code].
- "canonical": the one stored spelling of a value [note].
- "polar": the newer shell's name for splitting a matrix into a turn-or-mirror part and a
  stretch [code].
- "turned or sheared": the newer engine's refusal words for a matrix that is not upright [code].
- "slack": the older PDF importer's word for a tolerance in points [code].

## L113. Combining levels: order, number type, kept or made afresh, drift, the bound

### Older system, the matrix type (`Transform`, used only by its own tests; card C, L27)

- Order: `then` applies the receiver first and the argument second; written as a product, the
  argument's matrix stands on the left [code]. A turn about a centre is built as three levels:
  move the centre to the origin, turn, move back [code: `rotation_about`].
- Type: nine doubles, every product summed in plain double arithmetic [code].
- Kept: each join returns a new matrix made through the one constructor, which divides by the
  last entry, folds minus zero and checks the bounds; that combined matrix is what is kept
  [code]. No caller outside the test file (card H, L49).
- Drift: the law that joining three levels in either grouping lands a point at the same place
  is checked over 7 cubed (343) triples at six probe points, with a relative tolerance of
  0.000000001 (the difference may be at most that times the larger of the two values or one)
  [test: `composition_is_associative_over_the_grid`]. At the probe (612, 792) points this
  allows about 0.04 units. A turn about a centre must leave the centre where it was within the
  same tolerance, at every 7.5 degrees [test: `a_turn_about_a_centre_fixes_that_centre`]. No
  test records the largest drift actually seen. Four exact quarter turns joined give the
  identity bit for bit (card C, L29).
- The bound: every entry, after the division by the last entry, may be at most 1000000.0 in
  size, else the error `AboveBound` names the entry [code]. The comment's reason: a finite but
  absurd value becomes a hang inside a later consumer rather than a layout outcome (the same
  reasoning as DC-11's page edge); after the division the translation column is in page points
  and the other four entries are ratios, so one bound covers both, a hundred metres of points
  and a scale of the same order being past anything a document means [note: `MAX_ENTRY`].
  DC-11 itself bounds a page edge at 10,000 points, 8.2 times the largest offered format [note].
- What the bound costs: of the 343 triples, those whose join passes the bound are skipped and
  counted; one entry reached about 1,810,000.0 [note in the test]. The test fails only when the
  skipped reach four times the checked. Two scales of 500000.0 each join to an error, not a
  panic [test: `composing_two_large_transforms_refuses_rather_than_panicking`].

### Older system, the importers

- IDML (`pubapp-import`): levels are not combined. Groups are counted and never descended,
  because in the files measured the children carry spread-wide places; adding a group's move
  put a child at -708 points (card H, L51) [code, note: `walk_items`]. An item's place is its
  own move plus the box of its path points, less its page's place [code: `item_rect`]. A
  page's own transform is read for its move only; its four other numbers are not looked at
  [code: `translation` called from the spread walk, third value ignored]. A picture's own
  transform inside its frame is compared with the identity, exactly, and counted as the loss
  PictureFitting (card H) [code].
- PDF text and paint (`pubapp-import/src/pdf`): two separate running matrices are kept, one in
  the text walk (`content.rs`) and one in the paint reader (`graphics.rs`), both joined by the
  one function `multiply` on six doubles [code].
  - Order: a new `cm` matrix, a form's own matrix, and a text matrix are each put on the left
    of the matrix in force, so the newer level acts first on a point, as the PDF format states
    [code]. Text is placed through its text matrix (with the rise applied before it) and then
    the page matrix [code: `show`, `source_show`].
  - Saved and restored as a stack by the save and restore operators; a form's content cannot
    reach the page's saved states, and the page's state comes back whole after the form
    [code: `enter`, `enter_form`, `leave_form`].
  - Kept: each paint record keeps the joined matrix in force when it was painted, and each text
    show keeps its joined matrix [code: `PdfGraphic`, `PdfTextShow`]. The newer engine stores
    these records as doubles in its source-import record, whose validity check requires them
    finite [code: `verity-package` `valid_paint`].
  - A difference between the two stacks: in the paint reader a `cm` whose operands are not six
    numbers marks the state unsupported and its paints are not recorded; in the text walk a
    missing or non-number operand is read as 0.0 [code: `graphics.rs` `cm`; `content.rs`
    `num`]. No ledger row found.
  - Drift: tests check exact places. A form moved 10 across and 20 up, drawn under a page move
    of 5 across, puts its text at 115 points across and 550 down (5,842,000 and 27,940,000
    units) [test: `a_forms_matrix_and_the_pages_matrix_both_move_what_it_draws`]; a form under
    a page move of 7 that restores twice puts its word at 107 points [test:
    `what_the_page_saved_is_out_of_a_forms_reach`]; a rectangle a form fills carries the
    form's matrix [test: `a_rectangle_a_form_fills_is_found_under_the_forms_matrix`].
- Export audit (`pubapp-harness/src/pdf_audit.rs`): its paint walk keeps its own CTM in singles,
  not doubles, joined the same way and carried into forms; a glyph's drawn height is the font
  size times the length of the joined matrix's second column [code: `concat`,
  `rendered_height`]. Before P8-544 it carried no matrix at all (closed 2026-09-23 per the row
  text; caught by
  `rich_black_small_type_is_judged_at_its_drawn_size_and_black_ink_alone_is_not_named`;
  a mutation that compared the size before the CTM, and one that drew a form without its own
  matrix, each failed it) [note].
- Faults in joining levels: P8-509 (closed 2026-09-21 per the row text): a re-written form
  dropped its `/Matrix`, which on a real form is about a hundredth, so the object would draw
  about a hundred times too large; the whole colour suite stayed green under that mutation;
  now caught by `a_replacement_form_carries_the_originals_geometry_and_its_group` [note].
  P8-772 (open per the sweep): the SVG walker in the test
  `every_frame_is_drawn_where_its_text_layer_stands`
  pushes on every opening group and pops on every closing one but does not handle a
  self-closing group, so an empty picture group leaves its transform stack wrong; found by an
  outside review, none caught it [note].

### Older system's browser window

- No matrix type and no product of matrices found [code: search of `pubapp-harness/web` for
  matrix, DOMMatrix, getCTM, setTransform]. A shape's turn is written as a CSS rotate in
  degrees (tenths divided by ten), and the browser joins it with the page's placing [code:
  `paint.js`]. Zoom multiplies each point value as a style is written; nothing zoomed is
  stored (DC-21, observed 2026-08-05) [note].
- Turning points in the outline editor: each pointer move turns the snapshot taken at the
  start by the whole angle so far, with the machine's sine and cosine on doubles; turns are not
  added step by step [code: `rotateNodes`, `workspaces/design.js`]. A quarter turn of a 100 by
  100 point square lands within 0.000000001 points (0.0000508 units) of the exact corners [test:
  `modal: rotate turns nodes and handles rigidly about the pivot`].

### Newer engine

- No matrix type and no product in Verity's own code [code: search of `verity-*` sources for
  six- and nine-double arrays]. A picture has one level: its stored turn about its frame's
  centre; the turned outer box is made afresh from the rectangle each time in whole numbers
  (card H, L52).
- PDF export (`pdf_export.rs`): levels are written as separate `cm` operators and the PDF
  reader multiplies them [code]. A fitted picture: the turn about the frame's centre (from
  doubles made from the whole-number cosine and sine), then a clip, then the image's place;
  a picture kept from a source PDF: the turn, then a rescale to its new frame, then the
  source's own joined matrix [code: `turn`, `fitted_picture`, `source_picture`,
  `source_graphic`]. Places are written from whole units with nine decimals of a point,
  rounded half away from zero [code: `Points`]; one unit right is written 10.000019685 points
  [test: `an_image_one_length_unit_to_the_right_is_written_one_unit_to_the_right`]. A third
  path joins the turn and the place into one matrix: the four turned corners as doubles in
  units, divided by 50,800 and written with twelve decimals [code: `picture`].
  The order of the two levels is checked by line order only [test:
  `a_turned_picture_is_written_with_its_turn_before_its_image`]. **Not found**: any test that
  multiplies the written levels and measures where a point lands (searched the tests in
  `pdf_export.rs` and `verity-shell/tests`).
- PDF import (`pdf_import/paint.rs`): uses the older reader's joined matrix as it stands; an
  image or rectangle is taken only when the two off-diagonal entries are exactly zero; edges are
  rounded to the nearest unit once each [code: `own_image`, `shape_of`, `length`].
- Drift measured: the import audit compares each imported picture's frame and image edges, in
  units, with the edges the source matrix gives, and passes when every edge is within 0.5 plus
  0.000001 units; the comment says half a unit is the most that rounding to the grid can move an
  edge and the sliver is for the audit's own arithmetic [code, note: `place_errors`,
  `pictures` in `audit/rebuild.rs`].

## L114. Taking a matrix apart

### Newer engine: `decompose` (`verity-shell/src/idml_recovery/polar.rs`)

Read-only; it describes an IDML item's four linear numbers and stores nothing (card H, L49)
[code]. It is reached from `ItemTransform::polar` and from `review_item` when the four numbers
changed between two packages [code]. Steps, in order [code]:

1. If any of the four entries is not finite, refuse (`NonFinite`). A token that does not parse
   as a double is refused the same way.
2. Take the largest entry by size. If it is zero, refuse (`SingularOrIllConditioned`).
3. Divide all four entries by it.
4. From the divided entries take the determinant and the sum of the four squares. If the
   determinant's size is at most 16 times the double's machine epsilon times that sum
   (0.000000000000003552713678800501 times the sum), refuse (`SingularOrIllConditioned`). The
   comment says this cutoff only limits a descriptive factoring and is not a round-trip
   envelope.
5. Take the sign of the determinant.
6. Form two numbers: the first entry plus the fourth, and the second less the third; when the
   sign is negative, the fourth is subtracted and the third added instead.
7. Divide both by the length of the pair (the hypotenuse function). These are the cosine-like
   and sine-like numbers of the turn-or-mirror part; with a negative sign that part holds a
   mirror.
8. The stretch is the turn-or-mirror part's transpose times the divided matrix; its two
   off-diagonal entries are averaged into one, so it is symmetric; it is then multiplied back
   by the largest entry.
9. Rebuild: multiply the turn-or-mirror part by the divided stretch and take the largest
   difference from the divided input.
10. Refuse (`RecompositionUnverified`) if that difference is not finite or exceeds 64 times
    machine epsilon (0.000000000000014210854715202004), if any stretch entry is not finite, if
    either diagonal stretch entry is zero or below, or if the stretch's determinant is zero or
    below.
11. Return the turn-or-mirror part, the stretch, a mark "reflected" set when the determinant was
    negative, and the difference as the relative residual.

What it gives [test:
`polar_describes_stretched_rotation_and_reflection_and_refuses_ill_conditioned_input`]:

- A stretched quarter turn (-0.3, 2.0, -3.0, 0.3) gives the turn (0.0, 1.0, -1.0, 0.0) exactly
  and a stretch within 0.00000000000001 of (2.0, 0.3, 0.3, 3.0); not reflected.
- A mirror (2.0, -0.3, 0.3, -3.0) gives (1.0, 0.0, 0.0, -1.0) exactly, reflected.
- A scale of zero: all four zero is refused at step 2 [code]; (1.0, 0.0, 0.0,
  0.00000000000000000001) is refused as ill-conditioned [test].
- A flat matrix (1.0, 2.0, 2.0, 4.0), determinant exactly zero, is refused [test].
- Huge entries (ten to the power 180 on the diagonal) are taken apart, because of step 3 [test].
- Three entries at the smallest positive double fail the rebuild check [test].
- Slant: there is no separate slant answer; a slant shows only as the stretch's off-diagonal
  entry [code]. **Not found**: any slant near a quarter turn put through it (searched
  `verity-shell/tests/idml_recovery.rs`, `idml_recovery_gate.rs`, `idml_retained_identity.rs`).
- One answer per matrix: it is a fixed sequence with no branch but the sign, so one input gives
  one output [code]. Two inputs differing by a positive factor are not tested for one answer
  [not found, same files].
- Rebuilt and compared: yes, step 9, relative to the largest entry, at most
  0.000000000000014210854715202004; no distance in points or units is given [code].

### Older system

- `Transform` has no method that takes a matrix apart; it has an inverse made from the
  adjugate, and a pointer test that maps back without storing an inverse [code: `inverse`,
  `unapply`]. A stored inverse of a thin matrix fails the entry bound while the pointer path
  still works [test: `a_nearly_singular_transform_refuses_a_stored_inverse_rather_than_panicking`].
  A point mapped and mapped back must land within the relative 0.000000001 [test:
  `unapply_recovers_every_probe_across_the_grid_including_the_projective_one`].
- The IDML import's note says a turn, once read, "decomposes to tenth-degrees here"; it is not
  built: every carried panel's turn is set to none [note, code: `idml/apply.rs`].
- Partial take-aparts in the PDF importer [code: `content.rs`]:
  1. An image's width is the length of the joined matrix's first column and its height the
     length of the second; its place is the translation, read as the bottom-left corner. The
     signs are not read, so a mirror is not recorded here [code: `xobject`].
  2. A text span's size is the font size times the larger of the sizes of the fourth and
     second entries [code: `show`].
  3. A text span is "rotated" when either off-diagonal entry exceeds 0.000001 in size; it is
     then counted as the loss RotatedSpan and placed by its translation only [code].
- Export audit: a glyph's drawn height is the length of the joined matrix's second column, in
  singles [code: `rendered_height`].

### Older system's browser window

- **Not found**: any take-apart of a matrix. The only angle read back is the pointer's angle
  about the pivot, by the machine's arc tangent [code: `workspaces/design.js`].

### Newer engine, other take-aparts

- PDF import: an image or rectangle whose off-diagonal entries are exactly zero is split into a
  size and two mirror marks, the left-to-right mark when the first entry is negative and the
  top-to-bottom mark when the fourth is (card H, L50) [code: `own_image`]. A first or fourth
  entry of exactly zero is refused, "the image is turned or sheared" [code].

## L115. Tolerances

Distances are given in points and then in units.

### Newer engine

- exact zero: an image, clip, rectangle or text is upright (both off-diagonal entries);
  `pdf_import/paint.rs`, `spacing.rs`, `native/source_import.rs` [code]
- exact zero: an image's first or fourth entry is zero, so refused; `paint.rs`, `audit/rebuild.rs`
  [code]
- 0.00000001 pt (0.000508 units): two text shows stand on one baseline; `spacing.rs`,
  `native/source_import.rs` [code]
- 0.000001 times the size (or times 1.0 below 1 pt): two shows have one size; `spacing.rs` [code]
- 0.5 plus 0.000001 units: an imported picture's edge matches its source; `audit/rebuild.rs` [code]
- 16 machine epsilons times the sum of squares: a matrix is too near flat to take apart; `polar.rs`
  [code]
- 64 machine epsilons, relative: a take-apart rebuilds its input; `polar.rs` [code]
- 0.000000001: the next zoom step is above or below the present zoom; `native/view.rs` [code]
- 0.000001 of a notch: a scroll wheel has turned a whole notch; `native/window.rs` [code]

Points become units with no tolerance: the double is read exactly and rounded once by a named
rule; a result beyond 2^53 units is refused [code: `from_points_rounded`]. The turned outer box
is whole-number arithmetic with no tolerance (card C, L29).

### Older system

- exact zero after division: a matrix entry is zero; minus zero folded; `transform.rs` [code]
- exact equality: a matrix is the identity; a matrix has no perspective row; `transform.rs` [code]
- 0.000000001: a matrix's determinant is large enough to invert; `transform.rs` [code]
- 1000000.0: an entry is in range; `transform.rs` [code]
- 0.000000001, relative: two points agree in the matrix tests; `tests/transform.rs` [test]
- 0.0000000000001: the sine table agrees with the machine's; `tests/transform.rs` [test]
- exact 1, 0, 0, 1: an IDML item is upright; `idml.rs` `translation` [code]
- exact six numbers: a placed picture has no transform of its own; `idml/spread.rs` [code]
- 0.000001: a page margin, frame inset or bleed is not zero; `idml.rs`, `idml/spread.rs` [code]
- 0.000001 (in size): a PDF text span is turned; `pdf/content.rs` `show` [code]
- exact zero: a PDF text show is recorded for replay; `pdf/content.rs` `source_show` [code]
- exact zero; 0.000001 pt (0.0508 units): a form's box is upright and covers the page;
  `pdf/content.rs` `covers_page` [code]
- 0.000001: a page's /Rotate is a whole turn; its UserUnit is one; `pdf/objects.rs` [code]
- 0.000001: horizontal scale is 100, rise and render mode are zero; `pdf/content.rs` [code]
- 0.000000000001: a cover picture is cropped at all; `placement/resolve.rs` [code]
- 0.0001 pt (5.08 units): a figure's placement matches what was asked; `preflight.rs` [code]
- 0.0001 pt, two named constants: a figure is extracted and a figure fits; `typst_adapter.rs` [code]
- 0.0001 pt: the cause of overset; `pubapp-vocabulary/src/layout.rs` [code]
- 0.5 pt (25,400 units): a line fits its frame; `layout.rs` [code]
- a millionth of a point: lines are keyed to one height; `layout.rs` (rounding a key) [code]
- 0.001 pt (50.8 units): two captured measures agree; `template/measure.rs` [code]
- 0.05 pt (2,540 units): a constraint is off; `constraints.rs` [code]
- 0.42519685039370075 pt (21,600 units): a trim matches a named size (0.15 mm); `trims.rs` [code]
- canonical bits (minus zero folded): a value is unchanged, for the hash and no-op; `state_hash.rs`,
  `service.rs` [code]

The precision contract says each tolerance must name the operation and errors it covers and
must not be inherited from a nearby one [note: ADR 0006, section 11].

### Older system's browser window

- 0.000000001: two edges are parallel; a crossing is at an end; `booleans.js` [code]
- 0.000001 pt: a flattened outline's last point is its first; `booleans.js` [code]
- four decimals of a point: every combined shape's numbers are rounded; `booleans.js` [code]
- below 1 pt: a combined shape is too thin and refused; `booleans.js` [code]
- 0.000001 pt: two outline points are one; `pen.js` [code]
- 0.000000001 pt: two snap targets are equally near; `pen.js` [code]
- 0.000000001: an edge or face is too small to extrude or inset; `pen.js` [code]
- 0.000000001 lines: the text area holds a whole number of lines; `grid.js` [code]
- 0.000000001: the next zoom step; `canvas-view.js` [code]

### Faults from a tolerance

1. P8-142 (window; closed 2026-08-08 per the row text, not in the open section). The "snap to
   47 lines" button posted the margin rounded to two decimals of a millimetre, 0.0045 mm more
   than asked; the area became 570.614 points where 47 lines need 570.627, so the floor with
   its 0.000000001 margin landed on 46 and the area did not fit. The row says the epsilon was
   three orders too small for the 0.0142 point error and that the fit test of 0.05 forgives
   only one direction. Found by an audit, not a test; now held by
   `the_snap_button_posts_the_unrounded_suggestion` and a node case [note].
2. P8-140 (window and server; closed 2026-08-08 per the row text). The window turned points to
   millimetres by a rounded reciprocal and the server by the written expression; over 601 whole
   millimetre page edges they disagreed on 116, and a 360.0 point width came back as
   359.99999999999994, so a change of columns alone moved the document's hash. Respelling both
   sides alike still left 22 percent of 200,000 values drifting; the fix stopped untouched
   fields from making the round trip [note].
3. P4-13 (closed `8412d28` per the row text): one figure tolerance had two meanings; now two
   named constants, and a real 0.001 point excess is refused [note].
4. P8-357 (closed): a crop width just above 0.005 was admitted and written at four decimals as
   0.0050, then refused on reading (card H, L52).
5. One question, two answers, no ledger row found: whether a PDF matrix is upright is judged by
   0.000001 in the older text walk and by exact zero in the older replay record and in every
   newer importer [code]; card H, L49 already notes the two. An IDML page's linear numbers are
   not judged at all while an item's are judged exactly [code].
6. Minus zero as a tolerance of zero: P8-199, P8-226 and P8-237 (L116).

## L116. Doubles with two forms or no meaning

### Minus zero

- Older system, folded to one form:
  - `Transform`: every entry, and every mapped point, is folded [code]; held by
    `no_negative_zero_reaches_a_stored_entry` and
    `a_zero_last_entry_is_refused_as_the_origin_at_infinity`
    (both zeros) [test].
  - Rects, outline points, gradient angle, crop: folded at the constructor (card H, L50; card C,
    L28) [code]; held by `negative_zero_is_folded_so_one_outline_has_one_spelling` [test].
  - The state hash folds every double; `scalar_bits` makes no-op tests read the same [code].
- Faults:
  - P8-199 (closed at `98e1594` per the row text): a move from x 0.0 to -0.0 spent a revision,
    a journal record and an undo step while the hash stood still; the no-op compared raw bits.
    Raised by the full-code audit of 2026-08-13, observed and measured [note: ledger row
    P8-199] (corrected 2026-12-05 by cross-check).
  - P8-226 (closed 2026-08-16, work at `c2c55b3`, per the row text): two `same_geometry`
    functions in one file disagreed; the slot one compared raw bits, so a -0.0 gutter split one
    run into two compositions while the hash called them one document. Found by audit; held by
    `the_signed_zero_fold_covers_gutter_width_and_height` (`pubapp-vocabulary/src/frame.rs`)
    [note, test].
  - P8-237 (closed 2026-08-16 at `993094f` per the row text): the composition-input hash read
    eleven doubles raw; five could hold -0.0 (four margins and the gutter, since a test for
    "not below zero" admits it). Held by
    `a_negative_zero_is_the_same_composition_input_as_a_positive_one`
    [note, test].
  - P8-234 (closed 2026-08-16 per the row text): the census meant to keep every hashed double
    behind one door read one file while 33 of 36 call sites were elsewhere [note].
- Newer engine: a double of -0.0 becomes the length zero; there is no minus zero in a whole
  number [code: `points_in_units`]; held by `exact_door_takes_minus_zero_as_zero`,
  `zero_and_minus_zero_are_one_length` and the minus-zero rounding cases in
  `verity-engine/tests/length.rs` [test]. The export's point writer prints no minus sign on a
  value that rounds to zero [code: `Points`]. The turn matrix is written from doubles by a
  plain writer with no fold of minus zero [code: `matrix` in `pdf_export.rs`]. The polar
  take-apart has no fold [code].
- Window: **not found**. Searched `pubapp-harness/web` for Object.is, negative zero and -0.

### Not-a-number and infinity

- Older `Transform`: refused on entry, naming the entry (`NotFinite`), checked before the
  division and again after it; all 27 cases of three bad values in nine places are tested
  [test: `every_entry_position_refuses_every_non_finite_value`]. A skew of a quarter turn is an
  infinity and refused (card C, L30). A last entry of zero (origin at infinity) is refused
  [code]. A point that maps to infinity gives no answer rather than an error [code, test:
  `a_point_on_the_vanishing_line_maps_to_nothing_finite`]. The four-corner builder refuses a
  not-a-number corner [test: `from_unit_quad_refuses_a_non_finite_corner`].
- The state hash's comment says not-a-number cannot reach it because every constructor whose
  value is hashed refuses it [note: `float`].
- PDF importer: the lexer reads a number as sign, digits and points only, so the words for
  not-a-number or infinity are not numbers [code: `number`]. The paint reader drops a paint
  whose matrix is not finite, and array readers take finite numbers only [code: `graphics.rs`,
  `numbers_of`]. The text walk's `cm` does not check finiteness; a text show for replay is
  dropped when its matrix is not finite [code: `source_show`]. No test found that feeds a
  non-finite matrix (searched `pdf/form_tests.rs` and `pdf_import.rs` tests for infinity, nan).
- Export audit: parses its matrices as singles; no finiteness check found [code: `matrix_of`].
- Newer engine: a length from a double refuses not-a-number and both infinities by every
  rounding door [test: the twelve `refused_as_not_finite` cases in `verity-engine/tests/length.rs`].
  The polar take-apart refuses them (`NonFinite`) [test]. The source-import record is valid only
  if every stored matrix, clip, rectangle and fill is finite [code: `valid_paint`].
- Window: field readers refuse a value that is not finite by name [code: `shapes.js`,
  `frames.js`, `pen.js`, `booleans.js`]. P8-592 (closed 2026-10-03 at `3eba979` per the row
  text): a mistyped number became not-a-number, was sent as null, and was read as clearing the
  field; the wire writer now refuses any non-finite number in a body [note].
- A related fault: P8-532 (closed 2026-09-22 per the row text): a repeated colour boundary was
  moved by one single-precision step, about 1.4 times ten to the minus 45, a subnormal the PDF
  format does not admit, and the order check accepted it; the check now refuses
  subnormals and non-finite values [note].

### A matrix times a constant

- Older `Transform`: a homogeneous matrix and any non-zero multiple of it are one picture, so
  every entry is divided by the last [code]. Exact for scalars that are powers of two (tested
  with 2.0, 4.0, 0.5, 0.25, -1.0, -2.0, -0.5, 1024.0) [test:
  `the_scalar_freedom_is_quotiented_out_exactly_for_dyadic_scalars`]; within rounding for 3.0,
  7.0, 0.1, -1.3, 100000.0, where at least one rebuilt matrix still differs and the test
  asserts that it does (card C, L30) [test]. Bounds are judged after the division, so a
  thousand-million times the identity is the identity [test:
  `the_bound_is_judged_after_normalisation_not_before`].
- PDF and IDML matrices in both systems are six-number affine matrices; a multiple is a
  different matrix there, not a second spelling [code].
- Newer polar take-apart: divides by the largest entry first, so its stretch scales with the
  input [code]; not tested for one answer under a multiple (L114).

### Other two-form cases

- A half turn and a scale of -1, -1 are one matrix in `Transform` (card H, L50); a newer
  picture with both mirror marks and one with a -180 degree turn can show one look (card H,
  L50).

No contradiction with cards C or H was found. This card adds to card H, L49: the older PDF
importer also judges uprightness by exact zero, for its replay record (`source_show`), beside
the 0.000001 used for counting RotatedSpan.
