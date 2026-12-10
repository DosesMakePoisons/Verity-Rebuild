Not fully answered: L117 (no outer box from true extremes, no curve length and no true crossing
of two curves exists: not found); L118 (no measured widest gap from the true curve: not found).

# Lesson card Shape 4: curves

Date: 2026-12-05

Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Read only, through `git show HEAD:` and
`git grep ... HEAD`. Nothing was changed there.

## What I read

- Earlier answer: card G (`LESSON_DOCUMENT_G.md`), L47.
- Older system, Rust: `pubapp-doc/src/model/path.rs` (PathPoint, PathSegment, Subpath),
  `pubapp-doc/src/render/shape.rs` (path_d, ShapeEdge, the rx and ry of a rounded rectangle),
  `pubapp-doc/src/render.rs` (radius tests), `pubapp-harness/src/pdf_shading.rs` (lay_edge),
  `pubapp-harness/src/pdf_raster.rs` (draw), `pubapp-harness/src/routes/export.rs`
  (registration targets, BuiltObject, the svg2pdf route), `pubapp-harness/src/tests.rs`
  (the outline wire test), `pubapp-import/src/pdf/graphics.rs`, `pubapp-import/src/idml/spread.rs`,
  `pubapp-import/src/loss.rs`. Searched `pubapp-validation/src` (emit, typst_adapter) and
  `pubapp-validation/tests` for circle, ellipse, arc, curve and cubic.
- Older system's browser window: `pubapp-harness/web/shapes.js` (ellipseOutline, outlinePath),
  `pen.js` (penOutline, subdivideSegment, segmentAtPx, pointOnSegment, parameterAtDistance,
  bevelVertex, faceAtPx, vertexAtPx, envelopeCage, deformNodes), `booleans.js`, `chrome.js`
  (where a boolean result is announced), `frame-drag.js` (frameAtPx), and the tests in
  `pubapp-harness/web/harness.test.mjs`.
- Newer engine: searched every `verity-*` folder for circle, ellipse, cubic, bezier and curve;
  read `verity-engine/src/chains.rs` (Rectangle), `verity-shell/src/native/words.rs`
  (letter_path, extent), `verity-shell/src/native/pdf_export.rs`,
  `verity-shell/src/pdf_import/paint.rs`, `verity-shell/src/pdf_import/audit.rs`.
- Ledger: `PUBAPP_OPEN_FINDINGS.md` rows DEBT-8, P8-89, P8-589, P8-774, P8-775; the saved sweep
  output for their status.
- Searched the whole tree (outside `docs/audit` copies and JSON) for the constants 0.552...,
  0.5523, "kappa", and for any measured gap from a circle.

This card holds no old code.

Sources: [code] read from code; [test] read from a test; [note] read from a comment, a document,
a ledger row or a commit message. Units: 50,800 to the point. "Window" means the older system's
browser window (`pubapp-harness/web` JS). Every JS number is a double.

## L117. Workings on a curve

Old words, once each: a "bow" is one cubic segment (booleans.js); a "run" is one subpath being
edited by the pen; "settle" means round to a fixed count of decimals; "keyline" is an open run.

### Newer engine

- No curve exists in a document. Shapes, frames, pictures and tables are rectangles only;
  "other shapes, such as a circle ... come later" [code + note: `Rectangle` in `chains.rs`;
  card G, L47]. So no outer box, point, split, length, nearest point or crossing of a shape
  curve exists: **not found** (searched all `verity-*` folders for cubic, bezier, curve, circle,
  ellipse).
- The only curves are letter outlines read from fonts (straight, quadratic and cubic steps)
  [code: `OutlineStep` in `words.rs`].
  - Outer box: from the control points, not the true extremes. The function `extent` takes every
    end point and every control point (single-precision font units), folds them into a
    left, bottom, right, top box held as doubles, and gives nothing if any point is not a
    finite number [code: `extent` in `words.rs`].
  - Drawing: the steps are scaled and flipped into device pixels, control points mapped the
    same way, then handed to the outside drawing library tiny-skia, which does any flattening;
    its method and step count are not in this tree [code: `letter_path`]. Test:
    `a_triangle_with_a_curve_is_scaled_and_flipped_to_device_pixels` (`words.rs`) [test].
  - Split, length, nearest point, crossing for letters: **not found** (same search).

### Older system (Rust)

- The stored outline holds lines and cubics only, points as doubles from 0 to 1 of the
  shape's box, at most 4,096 points (card G, L47).
- Outer box: the shape's box is the outer box, by rule, from the control points. Every point,
  control points included, must lie in the unit square; since a cubic lies inside the hull of
  its four points, the painted curve is held inside the box "as a theorem"; the note says the
  box can be "slightly looser than the tightest possible bound" [note + code: `PathPoint` in
  `path.rs`]. Collision and the window ask the box, never the curve [note: `path.rs`].
- No Rust code evaluates, splits, measures or crosses a curve: the only matches for cubic in
  `pubapp-doc`, `pubapp-import`, `pubapp-validation`, `pubapp-vocabulary` and
  `pubapp-harness/src` are the model, the save form, the wire and the writers [code: search].
  Ledger DEBT-8 (open per the sweep, with a code signal): outline editing (subdivide, delete,
  bevel) is done in the window and posted as the points it produced, "567 lines of curve
  maths" in the browser; accepted deliberately on 2026-08-14 [note].
- Writing a curve out: the SVG door writes each outline as page points with three decimals,
  so each point is rounded to 0.001 pt (50.8 units) [code: `path_d` in `render/shape.rs`].
  The PDF door's wash and picture-clip paths read that same text back [code: `lay_edge`].

### Older system's browser window

1. **Outer box of a pen run** (penOutline) [code: `pen.js`]:
   1. Collect the start point, every end point and both control points of every cubic.
   2. Refuse if any is not a finite number.
   3. Take the least and greatest x and y. Width and height each get a floor of 1 pt
      (50,800 units) so a flat run still has a box.
   4. Express each point as a fraction of that box, held to 0 to 1, settled to four decimals.
   The note says "the box bounds the control polygon, not the curve" and may be looser than
   the curve [note]. The boolean result is boxed the same way (normalizeSubpathsPt), settled to
   four decimals: the box edge to 0.0001 pt (5.08 units); a result under 1 pt wide or high is
   refused [code: `booleans.js`]. The envelope cage boxes every point and every handle the same
   way and refuses a box under 1 pt [code: `envelopeCage`]. Outer box from true extremes:
   **not found** (searched `pubapp-harness/web` for extremes, derivative, getBBox).
2. **Point along a cubic** (pointOnSegment; also inside segmentAtPx and flattenSubpathPt):
   the four-term weighted sum in the parameter t, in doubles [code: `pen.js`, `booleans.js`].
3. **Split** (subdivideSegment) [code: `pen.js`]: De Casteljau at a given t, in doubles.
   1. Take the three straight midpoints at t between the four points.
   2. Take the two midpoints at t between those.
   3. Take the one point at t between those: the new end point.
   4. The first point's outgoing handle, the new point's two handles and the last point's
      incoming handle come from steps 1 and 2.
   A line is split at t into two lines. No tolerance or step count. Test
   `vertices: subdividing a curve inserts a point without moving the curve` (harness.test.mjs)
   checks a split at one half lands exactly on the evaluated point and the expected handles
   [test].
4. **Length**: **not found**. The bevel needs a distance along an edge and uses the straight
   distance from the end point instead, by search (parameterAtDistance) [code: `pen.js`]:
   1. Start with the parameter range 0 to 1.
   2. Sample 33 evenly spaced parameters (32 steps) across the range; at each, the gap is how
      far the straight distance from the chosen end differs from the wanted distance.
   3. Keep the best; narrow the range to one step either side of it, held inside 0 to 1.
   4. Repeat for 4 rounds in all. The note says this reaches "about 1e-6 of the parameter".
   The note records a measured error of the earlier one-pass method of 64 samples: a 20 pt bevel
   on a 100 pt edge landed at 79.69 instead of 80, that is 0.31 pt (15,748 units) [note]. Caught
   by `bevel: a right-angled corner is cut back by the radius on both edges`, which now holds
   each cut point within 0.01 pt (508 units) [test]. No ledger row for it was found.
   The clamp of a bevel radius to half the shorter edge also measures the straight chord, not
   the curve ("a curve is longer than its chord") [note + code: `bevelVertex`].
5. **Nearest point to a click** [code: `pen.js`]:
   - On a segment (segmentAtPx): sample 33 parameters (32 steps) per segment, measure in screen
     pixels at the current zoom, keep the nearest within 10 pixels. The note says the true
     answer needs a fifth-degree root and samples are enough to pick the segment; only where
     the click lands is approximate, the split after it is exact [note]. Test
     `vertices: hit-testing is in pixels and finds points before segments` holds the found
     parameter within 0.05 of the true one on a line [test].
   - On a point (vertexAtPx): straight distance in pixels, within 10 pixels [code].
   - Inside a face (faceAtPx): even-odd ray cast over the polygon of the end points only, the
     handles ignored, "the straight-edge approximation of the curve" [note + code].
   - Picking a whole frame or shape by a press works on boxes (frameAtPx) [code: `frame-drag.js`].
     No selection test against the curve itself was found (searched `pubapp-harness/web` for
     isPointInPath, isPointInStroke, pointInPolygon).
6. **Where two curves cross**: only through the boolean commands, after flattening, never on
   the curves [code: `booleans.js`]:
   1. Each closed outline is placed in page points. Each cubic is flattened to 12 points at
      parameters 1/12 to 12/12 (12 straight pieces); a closing point within 1e-6 pt of the
      start is dropped.
   2. Every edge of one polygon is crossed with every edge of the other; a pair whose
      denominator is under 1e-9 in size (parallel) is skipped, and a crossing with either
      parameter within 1e-9 of 0 or 1 is skipped.
   3. No crossings: the answer comes from containment (even-odd ray cast of one first point in
      the other polygon) and keeps the curves whole ("exact").
   4. An odd count of crossings is refused: "the boundary case defeated the clipper; nudge a
      shape a hair". A walk longer than four times the two node counts is refused the same way.
   5. Otherwise a Greiner-Hormann walk builds the result polygons, stored as straight lines.
   Outlines with more than one subpath take Combine only; an open run is refused [code].
   Tests: `booleans: the clipper answers the three ops with the closed-form areas`,
   `booleans: containment and disjointness resolve exactly, and refusals are named`,
   `booleans: a partial overlap flattens, says so, and lands the right box`,
   `booleans: flatten samples every bow and drops the duplicate closing point` [test].
   Fault P8-589: a refused boolean outline still deleted the second shape when sent as two
   requests; not in the sweep's open section, the row text says closed (card G, L47) [note].
   True crossing of two cubics: **not found**.
7. **Envelope**: positions and handles are moved by one four-corner bilinear map; handles are
   mapped as points [code + note: `deformNodes`]. No test measuring how far the moved curve
   lies from the bent surface was found (searched harness.test.mjs for envelope tests).

## L118. Circles, ellipses, arcs and rounded corners turned into curves or lines

Card G found two constants, 0.5522847498 and 0.5522848. There are more: 0.5523, and 0.5522848
appears in two number types. Every place found is listed. The widest gap from the true curve
was **not measured anywhere**: searched the whole tree outside `docs/audit` copies and JSON for
the constants, "kappa", "radial error", "deviation", "widest gap", and read every test named
below. No gap is reported as a loss anywhere, by any of the three.

### Older system's browser window

- **Ellipse button** (ellipseOutline): one cubic per quarter turn, four in all, from the top
  middle clockwise, closed. Constant 0.5522847498, a double, called "the standard kappa, the
  closest a cubic gets to a quarter circle" [code + note: `shapes.js`]. The handles are at one
  half plus and minus half the constant, settled to six decimals of the box: 0.776142 and
  0.223858 of the box [code]. The ellipse is stored only as these curves (card G, L47).
  Test `primitives: the ellipse is four kappa cubics filling the unit square, closed` checks
  the four ends and one handle against the constant, not the gap [test]. Gap: **not found**.
  Not reported as a loss [code: no note is made].
- **Rounded bevel of the pen** (bevelVertex with round): one cubic per corner, whatever the
  angle. Each handle is pulled from the new point toward the removed corner by 0.5523 of the
  way, a double [code: `ROUND_BEVEL_PULL` in `pen.js`]. The note says this "draws a true quarter
  circle at a right angle and a close approximation elsewhere ... named as an approximation"
  [note]. Test `bevel: rounding reaches back toward the corner that was removed` checks the
  handle places within 0.01 pt (508 units), not the gap [test]. Gap: **not found**. Not
  reported as a loss [code].
- **Booleans**: on a partial overlap every cubic becomes 12 straight pieces (12 samples per
  cubic, at evenly spaced parameters, not evenly spaced along the curve) [code: `FLATTEN_SAMPLES`
  in `booleans.js`]. A rounded corner given as a radius is not turned into curves at all: the
  shape enters as its plain box and the note says "corner radii do not survive a boolean; the
  outline is the rect" [code]. Reported: the result carries an approximate flag and the note
  "bows flattened at 12 samples each", and the window announces it on screen with
  "(approximate)" [code: `booleanOutline`; `chrome.js`]. The note is not stored in the document
  [code]. Gap: **not found**.
- **Rounded corners in the preview**: drawn by the browser's own CSS corner radius; the curve
  is the browser engine's, not in this tree [note: P8-89 cites `paint.js`].

### Older system (Rust)

- **SVG door**: a rounded rectangle is written as a rectangle with rx and ry equal to the
  painted radius, three decimals (0.001 pt, 50.8 units) [code: `render/shape.rs`]. Whatever
  reads the SVG makes the curve. The painted radius is capped at half the smaller edge;
  fault P8-89 (two renderers capped differently: radius 200 on a 100 by 80 box became a full
  ellipse in SVG and a 40 pt rounded rectangle in the preview), closed by C9 per its row text
  and not in the sweep's open section; caught by
  `an_over_large_radius_is_stored_as_asked_and_painted_capped` (`pubapp-doc/src/render.rs`)
  [note + test].
- **PDF door, plain shapes**: each page's SVG is converted by the outside library svg2pdf
  (with usvg) [code + note: `routes/export.rs`]. So a plain rounded rectangle's cubics, their
  count and constant come from that library: **not in this tree**.
- **PDF door, washes and picture clips** (lay_edge): used where a gradient fills a shape and
  where a picture is clipped to its shape [code: `routes/export.rs` Wash; `pdf_raster.rs`
  draw]. A rounded rectangle is four straight runs and one cubic per corner (one per quarter
  turn). Constant 0.5522848 as a double, times the radius capped at half the smaller edge;
  each point is then divided by the page size and written as single precision [code:
  `pdf_shading.rs`]. The note says a quarter meets a circle "to within a rounding step" [note];
  nothing measures it. Gap: **not found**. Not reported as a loss.
  Card G, L47 now agrees (corrected 2026-12-05 by cross-check): the constant serves only
  washes and picture clips, while plain shapes go through svg2pdf (above).
- **PDF door, registration targets** (marks in the margin): each target circle is four cubics,
  one per quarter turn, radius 6 pt (304,800 units), constant 0.5522848 as single precision,
  in single-precision points [code: `routes/export.rs`]. Gap: **not found**.
- **Typst adapter and emit** (`pubapp-validation`): write no circle, ellipse, arc or curve:
  **not found** (searched `pubapp-validation/src` and `pubapp-validation/tests`).
- **IDML import**: an Oval, Polygon or GraphicLine becomes a rectangle over the box of its
  anchor points, reported as the loss ShapeAsRectangle; no curve is made (card G, L47) [code].
  Rounded-corner settings of an IDML item: not read; **not found** (searched `idml/spread.rs`
  for corner).
- **PDF import**: the older import's own reading reports every path paint as the loss
  "vector paths, fills and rules: not read" (`VectorArt`) [code: `pdf/content.rs`, `loss.rs`].
  The paint reader `pubapp-import/src/pdf/graphics.rs` lives in the older crate, but only the
  newer shell asks for its graphics (`read_source_with_graphics`, called from
  `verity-shell/src/pdf_import.rs` and the crate's own tests) [code]. In it, only a path made
  of exactly one rectangle operator becomes a graphic; a path holding a move, a line or any
  curve operator is marked "other" and yields no graphic [code]. No circle or arc is read as
  one: **not found** (corrected 2026-12-05 by cross-check; was "shared by both systems";
  agrees with shape card 6, L122).

### Newer engine

- No circle, ellipse, arc or rounded corner exists, so none is turned into curves or lines
  [code + note: `chains.rs`; card G, L47].
- **PDF import**: confirmed as card G says for forms: a form is kept as a picture made by
  rendering it with the outside program pdftocairo (P8-775, open per the sweep) [note + code:
  `pdf_import/paint.rs`]. Refinement: a curve painted directly in page content is not a
  graphic at all (reader above), so it is neither a shape nor a rendered picture; unpaired path
  paint is reported as "Source decoding omits vector paint" [code: `unpaired_paint` in
  `pdf_import/audit.rs`]. P8-774 (open per the sweep, MUST FIX): text in a form kept as a
  picture is lost unnamed when the form paints no pixel (card G, L47) [note].
- **PDF export**: writes rectangles only (rectangle operator then fill); in a replay export the
  source's own operators are copied back for untouched items, so a source curve leaves as it
  came [code: `pdf_export.rs`; card G, L48]. No constant: **not found**.
- Letter outlines are drawn by tiny-skia (L117); any flattening is the library's.
