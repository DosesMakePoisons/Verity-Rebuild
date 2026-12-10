Not fully answered: L123 (no measured gap for a flattened, inset or re-rounded outline);
L124 (a self-crossing input to the window's combining is held by no test and no note).

# Lesson card Shape 6: baking, tests and faults

Date: 2026-12-05

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. Files were read at HEAD
(`git show` / `git grep HEAD`); no other worktree or branch was read.

## What I read

- Older system's browser window (pubapp-harness/web): `booleans.js` (whole), `pen.js` (the
  outline, inset, extrude, rotate, envelope, bevel and sampling functions), `chrome.js` (the
  four boolean buttons), `workspaces/design.js` (where Points-mode edits are posted),
  `paint.js` (stroke on an outline), `shapes.js` (rounding sites), `harness.test.mjs` (the
  booleans, topology, envelope, modal and bevel tests).
- Older system (pubapp-*): `pubapp-doc/src/model/path.rs`, `pubapp-vocabulary/src/ratio.rs`,
  `pubapp-doc/src/render.rs` (stroke tests), `pubapp-doc/src/kinds/shapes.rs`, the command
  list `pubapp-doc/src/command/commands/`, `pubapp-harness/src/gesture_routes.rs`
  (`p6_shape_outline_reply`, `path_of`), `pubapp-harness/src/pdf_text.rs`,
  `pubapp-harness/src/routes/export.rs` (the export reply), `pubapp-import/src/loss.rs`,
  `pubapp-doc/tests/model.rs`, `pubapp-doc/tests/transform.rs`,
  `pubapp-doc/tests/exact_units.rs`.
- Newer engine (verity-*): `verity-engine/src/text_wrap.rs`, `verity-engine/tests/text_wrap.rs`,
  `verity-shell/src/pdf_import.rs` (its `length` and tests), `verity-shell/src/pdf_import/paint.rs`
  (`shape_of`, `Preview::image`), `verity-shell/src/pdf_import/audit.rs`,
  `verity-shell/src/native/pdf_export.rs`, `verity-shell/src/native/new_engine.rs` (letter
  outlines), `verity-shell/tests/idml_recovery_gate.rs`; a search of `verity-engine`,
  `verity-layout`, `verity-package`, `verity-journal` for flatten, polygon, cubic, union,
  stroke and offset.
- Notes: `PUBAPP_OPEN_FINDINGS.md` rows DEBT-8, P8-142, P8-143, P8-226, P8-237, P8-309,
  P8-356, P8-391, P8-426, P8-589, P8-659; `docs/audit/workers/FALS-BROWSER.md`; the ledger
  sweep output saved for this work.
- Earlier answers: cards C (`LESSON_NUMBERS_C.md`), G (`LESSON_DOCUMENT_G.md`) and H
  (`LESSON_DOCUMENT_H.md`).

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test; [note] a comment, document,
ledger row or commit message. Units: 50,800 to the point. "Old step": the older system's grid,
65,536 to the point (card G). A count of points follows the older outline's own rule: one per
subpath start, one per straight segment, three per cubic segment [code: `path.rs`].

Old words met in this card:

- "bow": the browser's word for one cubic curve segment [code: `booleans.js`].
- "settle": round to a fixed number of decimals before posting [code: `pen.js`, `booleans.js`].
- "keyline": an outline whose run is not closed [code: `booleans.js`].
- "consume": delete the second shape of a boolean in the same request [code: `chrome.js`].
- "Points mode", "node", "face": the browser's editor of an outline's points; a node is one
  on-curve point with its two handles; a face is the closed run of nodes [code: `pen.js`].
- "inset" / "outset": the browser's path offset, inward or outward [code: `pen.js`].

## L122. Every act that replaced an instruction by finished points

### Older system's browser window

1. **Combining shapes (union, subtract, intersect, combine)** [code: `booleans.js`, `chrome.js`].
   Runs in the browser, in doubles, in page points. Combine always keeps curves; union,
   subtract and intersect keep curves where one outline holds or misses the other, and on a
   partial overlap flatten every cubic to 12 samples and clip the polygons (card G, L47). The
   result is stored: the first shape receives the result's box and outline, the second shape
   is deleted, in one request since P8-589 (card G). The instruction (which operation, which
   two shapes, their first outlines) is not kept beside it: the request carries only the
   shape, the box, the outline and the shape to consume [code: `chrome.js`]. A loss is
   reported to the person only: the announcement says "(approximate)" and "bows flattened at
   12 samples each", or that corner radii do not survive [code]. The note and the exact flag
   are not sent to the server [code].
   The shape's turn is not read: the window builds each operand from its box and outline
   only, and reads no rotation field [code: `shapeSubpathsPt`]. No test or ledger row about a
   turned operand was found (searched `harness.test.mjs` and the ledger for boolean near turn
   or rotation).
2. **Points-mode edits** [code: `pen.js`, `workspaces/design.js`; note: DEBT-8]. Subdivide,
   delete a node, bevel (cut or rounded), move an edge, extrude an edge, move a face, inset
   or outset a face, turn chosen nodes, and the four-corner envelope bend all run in the
   browser, in doubles, in page points. On commit the nodes are turned back into an outline
   and posted; the server stores the points it is sent. DEBT-8 says the document "records the
   result and never the operation" [note]. No loss is reported for these edits, except that
   the inset's comment calls it "approximate along bows" [note: `insetFace`]. DEBT-8 is open
   per the sweep (listed, with a closure signal in code).
3. **Flattening a turn or a scale into points**. A shape's own turn and size are kept as
   instructions: the turn as tenths of a degree, the size as the box, with the outline in
   fractions of the box (card H, L49). The only acts that bake a turn or a scale into points
   are in Points mode: turning chosen nodes about a pivot uses the machine's own sine and
   cosine on doubles, in steps of 5 degrees with the modifier key [code: `rotateNodes`,
   `ROTATE_SNAP_DEG`], and the envelope maps every node and handle through a bilinear surface
   set by four dragged corners [code: `deformNodes`]. Both results are stored as points;
   neither instruction is kept [code].
4. **Offsetting a path**: the inset and outset of a face (step 9 pt, 457,200 units) and the
   edge extrude (12 pt, 609,600 units) [code: `FACE_INSET_PT`, `EDGE_EXTRUDE_PT`]. Stored as
   points, as item 2.
5. **Outlining a stroke: does not exist.** A stroke is stored as a width and a colour and is
   drawn as a stroke [code: `render.rs`, `paint.js`]. On an outline the stroke cannot be
   inside-aligned, so it is drawn straddling the curve and the exported SVG says it
   "approximates the inside-aligned stroke as centred" [test:
   `a_stroked_outline_discloses_that_its_inside_alignment_is_approximated`, `render.rs`].
6. **Ellipse and polygon buttons**: store cubic or straight points from the first (card G).

### Older system (server, export, importers)

- **Combining, offsetting, stroke outlining: none.** The command list holds `SetShapePath`
  and `SetShapeGeometry` and no command that combines, offsets or outlines [code:
  `command/commands/`]. The outline route stores what it is sent after checking each point
  and the point limit; it does not check that the box bounds the outline [code; note:
  `FALS-BROWSER.md`].
- **Text to outlines: at export only, not stored** [note + code: `pdf_text.rs`, P8-309].
  The composer's SVG draws every letter as an outline path. Per page, the PDF export strips
  those outlines and writes real letters through the embedded font subset when the page's
  letters are one colour and every letter sits on the pen; otherwise the page keeps its
  outlined letters with the words written over them invisibly (rendering mode 3). The export
  reply counts the pages drawn as text and the pages that kept outlines [code: `export.rs`,
  fields `drawn_as_text` and `kept_outlines`]. P8-309 is not in the open section per the
  sweep; its row says closed 2026-11-12.
- **Importers folding a matrix into a box**: IDML keeps only an upright, unscaled item and
  makes Oval, Polygon and GraphicLine a rectangle over their anchor points, reported as a loss
  (cards G L47, H L49 and L52). The older PDF importer does not read vector paths; it reports
  the loss "vector paths, fills and rules: not read" [code: `loss.rs`, `VectorArt`].

### Newer engine

- **Combining, offsetting, stroke outlining, text to outlines: none.** No curve or outline
  type is stored (card G, L47); the search of `verity-engine`, `verity-layout`,
  `verity-package` and `verity-journal` found no flatten, union or offset. The PDF writer
  writes letters as text through an embedded subset, not as outlines [code: `pdf_export.rs`].
  Letter outlines are read from the font only to draw a page on screen or in a check [code:
  `new_engine.rs`].
- **Turn**: kept as an instruction; the outer box is derived (cards C and H).
- **PDF import folding a matrix into a box** [code: `shape_of` in `pdf_import/paint.rs`]. A
  filled rectangle with no clip and both off-diagonal matrix entries exactly zero becomes a
  shape: its edges are worked in doubles from the matrix and the rectangle, each edge rounded
  to the nearest unit once, width and height taken between rounded edges. The amount rounded
  off is returned by the rounding and dropped for shapes; only the page size's is used [code:
  `length` and its callers in `pdf_import.rs`]. The matrix and the source graphic are kept
  beside the document in the import record (card G, L48).
- **PDF import rasterising curves** (card G, L47). Any other vector graphic is drawn by an
  outside program at 144 dots to the inch (halved again while the page would pass 16,000,000
  pixels) and stored as a picture; its box is the box of the inked pixels [code:
  `Preview::image`]. One pixel at 144 dots to the inch is half a point, 25,400 units. The
  source graphic is kept in the import record and used by a replay export (card G). No report
  line naming a graphic as rasterised was found (searched the strings of `pdf_import.rs` and
  `pdf_import/audit.rs`).

## L123. What was lost, the rounding, the gap, the way back, and the 4,096-point limit

### Older system's browser window (the rounding happens here)

- **Rounding.** The boolean result's box (in points) and every outline coordinate (a fraction
  0 to 1 of the box) are rounded to four decimals [code: `normalizeSubpathsPt`]. Points-mode
  and pen outlines are rounded to four decimals and then held inside 0 to 1 [code:
  `PEN_DECIMALS`, `penOutline`]. The ellipse and polygon buttons round to six decimals (card
  G). Each Points-mode commit reads the stored outline back into page points and rounds every
  point again, and the box is made afresh from the control points, not the curve [code:
  `outlineNodes`, `penOutline`]. The box can therefore be wider than the curve [note:
  `penOutline`].
- **What a boolean loses**: on a partial overlap, every curve of both operands (replaced by 12
  straight pieces each); a corner radius (the outline is the box); the second shape; the
  operation itself [code]. No measured gap from the true shape was found: the tests compare
  areas of squares only (L125), and no note gives a flattening error. Searched
  `harness.test.mjs`, `booleans.js`, the ledger and `docs/` for flatten, samples and chord.
- **What a Points-mode edit loses**: the operation (DEBT-8 [note]). A bevel "cannot be
  re-parameterised" [note: DEBT-8]. The inset moves handles rigidly with their node, so it is
  exact only on straight corners [note: `insetFace`]. Measured gap: one note gives a bevel cut
  at 79.69 pt where 80 pt was asked, before the search was narrowed in four rounds of 32
  samples: a gap of 0.31 pt, 15,748 units [note: `parameterAtDistance`]. No other measured
  gap was found.

### Older system (server)

- **Rounding**: none to the points. A point is admitted as given if finite and from 0 to 1,
  with minus zero folded to zero [code: `RatioUnit::from_stored`; test:
  `path_points_are_exact_ratios_not_page_lengths`, `pubapp-doc/tests/exact_units.rs`]. The box
  is rounded inward to the old step on admission (card G, L44), so a box posted at four
  decimals of a point moves each edge inward by less than one old step (less than one unit),
  while the fractions stay as sent [code].
- **Export rounding**: the SVG writes outline points at three decimals of a point [test:
  `an_outline_paints_as_a_path_denormalised_against_its_own_rect`, `render.rs`], so a written
  point is within half a thousandth of a point (25.4 units) of the stored one.
- **The way back**: undo only. The journal holds the commands that wrote the result
  (geometry, path and the delete), not the operation [note: P8-589's row; card G]. No other
  way back was found.
- **Past 4,096 points**: an error, at the request and on reading a saved file. The count is
  one per subpath start, one per straight segment, three per cubic segment [code: `path.rs`].
  Building the outline fails with "an outline of N points is past the 4096-point bound"
  [code]; the outline route returns it as a malformed request before the transaction opens,
  so nothing is written and the second operand is not consumed [code: `path_of`,
  `p6_shape_outline_reply`]. A saved outline is read through the same builder [code:
  `kinds/shapes.rs`]. Test:
  `an_outline_past_the_point_ceiling_is_refused_by_a_message_naming_the_bound`
  (`pubapp-doc/tests/model.rs`) builds 4,097 points and checks the message names 4096 [test].
  No test at exactly 4,096 points was found.
- **How a boolean nears the limit**: a stored cubic counts 3; after flattening it becomes 12
  straight segments, which count 12 [code]. The browser counts nothing before posting [code:
  no count in `booleans.js` or `chrome.js`]. No test drives a boolean past the limit.

### Newer engine

- **Rectangle from a PDF**: edges rounded to the nearest unit; the rounding is not reported
  [code, see L122]. Test:
  `a_filled_rectangle_is_imported_as_a_shape_at_its_exact_edges_in_its_own_colour`
  (`verity-shell/src/pdf_import.rs`) checks the units 0, 0, 36,576,000, 5,230,368 exactly;
  `each_edge_is_rounded_once_and_a_shared_edge_stays_shared` checks a picture's edge at
  378,155 units and a fit offset of minus 28 [test].
- **Rasterised graphic**: the vector form is lost from the document; the box is within one
  pixel (25,400 units) of the ink [code]. The source graphic stays in the import record; an
  edit that changes the picture's sealed input stops the replay from using it (card G, L48).
- **4,096-point limit**: not applicable; the newer engine stores no outline.

## L124. Inputs that failed, and how

### Older system's browser window: combining shapes [code: `booleans.js`]

Refusals, in the window's own words:

- Missing operand: "a boolean needs two shapes".
- Shapes on two pages: "the shapes sit on different pages" [test, below].
- A shape with no finite box: "shape N has no rect to place its outline in".
- An open run: "a keyline has no area; close the run before a boolean".
- An outline with more than one subpath, for any operation but combine: "an outline holding
  windows takes Combine only in this slice".
- Disjoint, intersect: "the shapes do not overlap; intersecting them would leave nothing";
  disjoint, subtract: "the shapes do not overlap; there is nothing to subtract"; first inside
  second, subtract: "the first shape is inside the second; subtracting leaves nothing" [test
  for the first two, below].
- **Sliver**: a result narrower or shorter than 1 pt (50,800 units): "the result is too thin
  to be a shape". A clipped polygon of fewer than 3 points is dropped; if none is left: "the
  result would be empty". No test of either was found.
- **Touching or coincident edges**: two edges whose cross product is below 1e-9 (in square
  points) give no crossing; a crossing within 1e-9 of either end of either edge (as a fraction
  of the edge) is not counted [code]. So edges that lie along each other, and corners or
  vertices that touch, give no crossing. With no crossing at all the answer is chosen by
  whether each operand's first point lies inside the other [code]. With an odd number of
  crossings: "the boundary case defeated the clipper; nudge a shape a hair" [code].
- **No end**: the boundary walk stops after four times the total number of nodes and gives
  the same refusal [code]. No test drives either refusal.
- **A path crossing itself**: no check. The clipper's comment says it works over "two simple
  polygons" [note]; no test or note says what a self-crossing input gives.
- **Sharp corner**: no special handling found.
- Since P8-589 a refusal from the server consumes nothing (card G).

### Older system's browser window: offsetting a path [code: `insetFace`, `extrudeEdge`]

- Open run: "an open run has no face to inset"; fewer than three nodes: "a face needs at least
  three points"; area below 1e-9 square points: "this face encloses no area to inset" [code;
  test for the first and third, below].
- Two coincident nodes (an edge shorter than 1e-9 pt): that edge gives no direction and the
  neighbouring edge's is used; with none the node does not move [code].
- A hairpin, where the two edge directions cancel: the node moves along one edge's normal
  [code].
- **Sharp corner**: the corner factor is capped at 4 times the amount, so a needle corner
  moves at most 4 times the inset [code].
- **A result crossing itself** (an inset deeper than the face): no check found; the result is
  posted as points. No test or note found.
- Extrude: an edge shorter than 1e-9 pt: "that edge is too short to extrude" [code].
- A bevel larger than half the shorter edge is cut back to half, not refused [test, below].

### Outlining a stroke

- Older system and its window: the act does not exist (L122). A stroke wider than half the
  shorter side is painted capped at half by both painters (P8-143, below).
- Newer engine: the act does not exist.

### Newer engine: the one polygon it checks

- Not a combine or offset. The text-wrap contour, a polygon in whole units built only by tests
  at this commit, is refused as `InvalidContour` for fewer than three points, two equal
  neighbours, an edge folding back on the next, or any two edges crossing [code:
  `WrapContour::new`; test: `a_crossing_contour_is_refused`, `verity-engine/tests/text_wrap.rs`].

## L125. Tests bit for bit and nearly, second tools, and faults not in cards C, G and H

### Held bit for bit

- Older system: an outline point keeps the exact bits it was given, and minus zero is stored
  as plus zero [test: `path_points_are_exact_ratios_not_page_lengths` in
  `pubapp-doc/tests/exact_units.rs`; `negative_zero_is_folded_so_one_outline_has_one_spelling`
  in `pubapp-doc/tests/model.rs`]. The SVG outline string is compared whole [test:
  `an_outline_paints_as_a_path_denormalised_against_its_own_rect`].
- Older window: exact equality on squares only: union, intersect and subtract areas of two
  100 pt squares offset by 50 pt are 17,500, 2,500 and 7,500 square points, and the union has
  8 corners [test: "booleans: the clipper answers the three ops with the closed-form areas"];
  the box after a flattened subtract and union [test: "booleans: a partial overlap flattens,
  says so, and lands the right box"]; a flattened run of one line, one cubic and one line has
  2 plus 12 points [test: "booleans: flatten samples every bow and drops the duplicate closing
  point"]; the inset of a 100 pt square by 10 pt in both windings [test: "topology: inset is
  exact on straight corners and reads either winding"]; the envelope's pulled corner [test:
  "envelope: a pulled corner bends the run bilinearly"]. All in
  `pubapp-harness/web/harness.test.mjs`.
- Newer engine: whole-unit equality throughout: the wrap contour's slot at 37 units, width 63,
  in either vertex order [test: `slanted_contour_rounds_outward_in_either_vertex_order`]; the
  PDF import's rectangles (L123); the picture's turned box (cards C and H).

### Held only nearly

- Older window: 1e-9 pt for the rotate modal's quarter and half turns, which use the
  machine's own sine and cosine [test: "modal: rotate turns nodes and handles rigidly about the
  pivot"]; 1e-9 pt for the envelope at its own corners [test: "envelope: the cage bounds the
  handles too, and identity moves nothing"]; 0.01 pt for the bevel's cut point and the round
  bevel's handles [test: "bevel: a right-angled corner is cut back by the radius on both
  edges", "bevel: rounding reaches back toward the corner that was removed"].
- Older system: the unused matrix's laws are checked to a relative 1e-9 over a grid of 7
  matrices and 6 probe points [test: `pubapp-doc/tests/transform.rs`, its `near` helper]; its
  table against the machine to 1e-13 (card C, L29).
- **Seeds: none.** No property-test library is used anywhere (no proptest or quickcheck in
  any `.rs` or `Cargo.toml`), and no geometry test draws random inputs from a seed. Searched
  for seed, splitmix, xorshift and pseudo-random in the `pubapp-*` and `verity-*` sources and
  tests and in `harness.test.mjs`.

### Checked against a second tool

- Newer engine: the PDF import audit draws the source PDF and the re-exported PDF with an
  outside renderer (`pdftoppm`) at 72 and 300 dots to the inch and releases a page only when
  no pixel differs [code: `pdf_import/audit.rs`]. It is a command, not a test in the gate.
- Newer engine: two IDML tests read files exported by InDesign; one checks that an edit moved
  an item by exactly 12,700 units after InDesign wrote it back [test:
  `adobe_reexport_distinguishes_id_reassignment_from_a_visible_edit`, and
  `an_idml_grid_candidate_cannot_supply_its_own_visual_evidence`,
  `verity-shell/tests/idml_recovery_gate.rs`]. Both are ignored unless the outside evidence is
  present [test].
- Older system: export tests read the PDF with Poppler's tools, for text and fonts [test:
  `pubapp-harness/src/tests/acceptance_stage6iib.rs`]. No test checks a combined, inset or
  flattened outline against a second tool.
- Older system: the composer is Typst. One test compares letters with Typst's own outlines
  (corrected 2026-12-10 by cross-check; the first version said none did):
  `the_fixtures_words_render_through_their_font_as_their_own_outlines_and_poppler_is_silent`, in
  the same file. Two pages are exported twice, once as real letters and once as Typst's outlines.
  Poppler draws both, and at most 8 pixels in 1,000 may differ after a slight blur. It passes over
  itself where Poppler is absent [test]. For a drawn shape's outline (pen, combining, inset) no
  such test was found, and Typst does not draw those.

### Faults on geometry not in cards C, G and H

1. **A bevel cut a third of a point short** (older window, no ledger row). A single sampled
   pass of 64 put a 20 pt bevel on a 100 pt edge at 79.69 pt instead of 80 pt, a gap of
   15,748 units, which a test rounding to whole points would have passed. Trap: a sampled
   search whose error was claimed as "a fraction of a point" [note: `parameterAtDistance`].
   Caught and now held by "bevel: a right-angled corner is cut back by the radius on both
   edges" at 0.01 pt [test].
2. **P8-143: one stroke, two shapes** (older system and window). A legal 40 by 20 pt shape
   with a 30 pt stroke exported as a 40 by 20 solid and previewed as 60 by 60, because the
   browser's border grows past half the shorter side. Trap: the cap lived in one painter only.
   Not in the open section per the sweep; its row says closed 2026-08-08, held by
   `the_painted_stroke_width_is_capped_where_both_doors_agree` (`pubapp-doc/src/render.rs`)
   [note].
3. **P8-226 and P8-237: minus zero split one geometry into two** (older system). A frame
   slot's gutter, origin, width or height at minus zero compared unequal by its bits while the
   state hash called it equal, so one hash had two compositions; five of seven slot doubles
   and two of four type doubles could hold minus zero. Not in the open section per the sweep;
   rows say closed 2026-08-16, held by `the_signed_zero_fold_covers_gutter_width_and_height`
   and `a_negative_zero_is_the_same_composition_input_as_a_positive_one` [note].
4. **P8-142: a displayed rounding posted as the value** (older window). "Snap to 47 lines"
   posted a margin rounded to two decimals of a millimetre, 0.0045 mm too large, so the type
   area was 570.614 pt where 47 lines need 570.627 pt and 46 lines fitted. Trap: the label's
   rounding reused as input, with a 1e-9 tolerance far below a 0.0142 pt error. Not in the
   open section per the sweep; row says closed 2026-08-08 [note].
5. **P8-356: an outline cleared from under a contour wrap** (older system). Clearing the path
   is accepted when the shape has a contour wrap, giving a state the wrap command refuses.
   Open per the sweep. None caught it: the wrap test never sends the clearing form [note].
6. **P8-391: three places decide box or curve where a comment says one** (older system,
   `render.rs`). Open per the sweep (accepted debt). Found by an audit; no test [note].
7. **P8-426: the browser was a second compositor** (older window). It worked rectangular and
   contour wrap bands itself and saved frame geometry derived from them. Not in the open
   section per the sweep; row says closed 2026-09-11, held by
   `the_browser_has_no_wrap_compositor_or_output_feedback_loop` [note].
8. **P8-659: a half-drawn pen path became a shape** (older window). Two pen points left
   while switching to Write, then Enter, added a shape on page 0 and swallowed the newline.
   Open per the sweep (with a code signal). None caught it; found by an inventory [note].
9. **DEBT-8: Points-mode results stored without their operation** (older window). Open per
   the sweep; accepted 2026-08-14 [note].
10. **No outline's box is checked against its points** (older system). The outline route
    validates the box and the points but never that the box bounds the outline; a wrong clip
    "cannot be detected" [note: `docs/audit/workers/FALS-BROWSER.md`]. No ledger row found.
- Newer engine: no geometry fault beyond those in cards C, G and H was found in the ledger
  (searched the row titles for outline, path, curve, stroke, round, bound, rect, snap and
  geometry).
