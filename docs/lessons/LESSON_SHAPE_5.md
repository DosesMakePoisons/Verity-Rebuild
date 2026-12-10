Not fully answered: L121 (the worst pass over the true box: the tree bounds only the rounding part).

# Lesson card Shape 5: outer boxes and their rounding

Date: 2026-12-05

Repository read: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. Searches used
`git grep ... HEAD` over tracked files only, so worktrees and branches were not read.

## What I read

- Earlier answers: card C (`LESSON_NUMBERS_C.md`, L28 to L30) and card H
  (`LESSON_DOCUMENT_H.md`, L49 to L52).
- Newer engine: `verity-engine/src/picture_rotation.rs` (all of it, with its two tests),
  `verity-engine/src/length.rs` (the Length limit), `verity-engine/src/project.rs` (the Rotate
  and Set edits, the integrity check, `add_text_frame`), `verity-engine/src/pictures.rs`
  (fit validity), `verity-engine/src/text_wrap.rs`, `verity-layout/src/wrapped.rs`,
  `verity-view/src/view.rs` (`picture_at`), `verity-view/tests/view.rs`,
  `verity-shell/src/native/pictures.rs`, `native/picture_panel.rs`, `native/pdf_export.rs`,
  `native/new_engine.rs` (one test), `native/source_import.rs` (one test),
  `verity-witness/src/page_diary.rs`; commit message of 249e60501.
- Older system: `pubapp-doc/src/collision.rs`, `model/path.rs`, `model/shape.rs` (WrapMode,
  TextWrap, Shape), `model/publication_write.rs` (`rect_leaves_page`), `project.rs`
  (`refuse_uncomposed_shape_wrap`), `command/commands/` add_shape, set_shape_geometry,
  set_shape_rotation, set_page_geometry, `render/shape.rs`, `render.rs` (its rotate test),
  `pubapp-vocabulary/src/frame.rs` (FrameRect predicates), `pubapp-import/src/idml.rs`
  (`path_box`), `idml/apply.rs` (trim to page), `idml/spread.rs` (`page_for`),
  `pubapp-harness/src/routes/export.rs` (shape objects), `pubapp-doc/tests/model.rs` (one test).
- Older system's browser window: `pubapp-harness/web/paint.js` (`shapeBoxesPx`, the shape
  box's style), `frame-drag.js` (`handleAtPx`, `frameAtPx`), `shapes.js` (`marqueeHits`,
  `unionBox`, `shapeRotationBody`), `pen.js` (`penOutline`, `envelopeCage`),
  `workspaces/design.js` (callers), `app.css`; `pubapp-harness/src/tests.rs` (one test).
- Notes: `PUBAPP_OPEN_FINDINGS.md` (searched for bounding, bbox, wrap, rotat, turn, turned,
  off page, hit, hit box, shapeBoxesPx, path_box, direction handle); rows P8-191, P8-229,
  P8-541, P8-746; `archive/PUBAPP_ASSET_TREATMENT_PROPOSAL.md` (item C1);
  `docs/adr/0006-geometry-precision-contract.md`; the saved ledger sweep output.

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test; [note] a comment, document,
ledger row or commit message. "Arithmetic" marks a difference I worked from a test's own
inputs; it is not stated in the tree.

Units: newer lengths in units of 1/50,800 pt. The old word "qEMU" (quarter-EMU) names that
unit [code: picture_rotation.rs, picture_panel.rs]. Older lengths in points (pt), held as
doubles on a grid of 1/65,536 pt (card H, L50). Angles in nanodegrees.

Old words met: "settled" rotation or map: the newer engine's turn worked out in whole numbers
and fixed for good [code]; "evaluator": the newer method that works it out, numbered
[code]; "edges": the outer box's left, top, right and bottom [code]; "unjudged": an older
item with no rect, reported rather than tested [code]; "wrap obstacle" or "exclusion": a
thing text must flow round [code].

## L119. Which objects had an outer box, from what, rounded how, used by whom

### Newer engine

- Turned picture: the only outer box worked from a turn (card H, L52) [code]. Signed 64-bit
  whole units, worked in signed 128-bit numbers; left and top rounded down, right and bottom
  rounded up [code: `place`]. Users: the hit test (`contains`, which rejects a point outside
  the edges before its exact check) [code]; the native window's choice of which pictures
  touch the visible canvas [code: native/pictures.rs]; the picture panel, which shows
  "Settled bounds in qEMU" [code]; the page diary, which stores the four edges beside the
  evaluator number and reports "settled rotation changed" on reopen [code, test:
  `native_picture_rotation_picks_paints_and_reopens_the_same_geometry`]. The PDF writer does
  not use the edges; it draws from the corners as doubles [code: pdf_export.rs].
- Unturned picture, shape, text frame: no box worked out; the stored rectangle is the box,
  in whole units [code]. The hit test of an unturned picture is the rectangle, left and top
  inside, right and bottom outside [code: `picture_at`].
- Stroke width, shadow, a holder's turn: none taken in; the newer engine has no stroke, no
  shadow and no groups on pictures or shapes [code; card H, L49 and L51].
- Text wrap: a module works, per line band, the left and right extent of a straight-edged
  outline (a simple polygon of at least three points) or of a rectangle [code: text_wrap.rs].
  The outline's top and bottom are its points' least and greatest heights; across a band,
  each edge's crossing is worked in 128-bit whole numbers, left rounded down and right
  rounded up; a square clearance is added on all four sides [code]. No turn is taken in. No
  program code builds an exclusion: only tests do (`verity-engine/tests/text_wrap.rs`,
  `verity-layout/tests/settled.rs`) [code].
- On-page check: **not found**. A frame's corner "may be anywhere, on the page or off it"
  [note: `add_text_frame`]; a picture's rectangle may have a negative corner (card H, L50).
  The only bound is the Length range (see L121).
- Export clip: the PDF writer turns about the frame centre and clips a fitted picture to its
  frame inside that turn, in doubles (card H, L49) [code]. No clip to the outer box [code].
- The native window's culling box: the edges are turned into points as doubles, multiplied
  by the scale, then rounded down (left, top) and up (right, bottom) to whole pixels; an
  unturned picture's box is rounded to the nearest pixel instead [code: native/pictures.rs].

### Older system (pubapp)

- Shape: its stored rect is its box (card H, L52) [code]. An outline's points, control points
  included, are held between 0 and 1 of the rect, so "the rect is the bounding box" is "a
  theorem instead of a convention"; the cost is a rect "slightly looser" than the curve
  [note: model/path.rs]. So the box comes from the control polygon, not the curve's true
  extremes [note].
- Stroke: a rect shape's stroke is drawn inside the rect, inset half its width [code, note:
  render/shape.rs]. An outline's stroke is drawn "straddling the edge", so half the stroke
  width lies outside the rect; this is disclosed as an approximation [note: render/shape.rs].
  The rect is not widened for it [code]. Shadow: **not found** (searched `pubapp-doc/src/model`
  for shadow).
- Turn: not taken in. The rect is the unturned rect; the turn wraps all the shape's markup,
  clip included, in one rotate group about the rect centre, written to three decimals (card
  H, L49) [code]. A turned shape's separate picture rect and picture clip are dropped and the
  shape is drawn whole [code: render/shape.rs].
- Container (group): its box is the union of its descendants' rects, in doubles, absent when
  none has one [code: collision.rs `union`]. A holder's turn: containers have none (card H).
- Text frame: its bounds (FrameRect) or none, meaning the page's text area, whose rectangle
  the model does not hold; such an item is "unjudged" [code, note: collision.rs].
- FrameRect rounding: inward to the 1/65,536 pt grid, left and top up, right and bottom down
  (card H, L50) [code].
- Users of the rect:
  - On-page check: a shape is refused (`ShapeOutsidePage`) when its right edge passes the
    page width or its bottom passes the page height, compared as doubles; the rect's own
    constructor refuses a negative corner [code: `rect_leaves_page`; card H]. Used when a
    shape is added, moved or sized, and when a page is resized [code]. Turning a shape checks
    only that it exists [code: set_shape_rotation.rs].
  - Collision: pairs whose rects share interior; touching edges do not overlap [code:
    collision.rs, FrameRect `overlaps`]. Served to the window by `page_collisions` [code].
  - Server hit test: `item_at` and `items_at`, rect half-open (left and top inside); reachable
    from no route, on purpose, because the window hit-tests itself [note: collision.rs;
    P8-229, not in the open section per the sweep; its row text says closed 2026-08-18].
  - Text wrap: a shape may store a wrap mode (its bounding rect, or its own outline stepped per
    line) and a standoff of at most one inch [code: model/shape.rs]. Every composition is
    refused while any shape holds a wrap, `ShapeWrapNotComposed` [code; test:
    `authored_shape_wrap_is_refused_until_the_compositor_can_apply_it`]. So no wrap was
    computed against a rect or an outline at this commit [code].
  - Export: the SVG writer writes the rect and the rotate group; the press export draws a
    turned shape whole [code: routes/export.rs].
- Importers: the IDML importer boxes a path from its anchor points only, skipping direction
  handles, adds the item's translation, places the item on the page holding the box's centre
  (else the page it overlaps most), and trims the rect to that page; less than 4 pt left on
  either side is refused, `NothingLeftAfterTrim` [code: idml.rs `path_box`, spread.rs
  `page_for`, apply.rs]. An item with a turned or scaled matrix is dropped, not carried as
  its box (card H, L49) [test:
  `a_rotated_item_is_dropped_by_name_rather_than_carried_as_its_bounding_box`].

### Older system's browser window (pubapp-harness/web)

- Shape hit and drag box: each shape's unturned rect, in canvas pixels (points times zoom),
  as doubles, not rounded, topmost first [code: `shapeBoxesPx`]. A press is inside when it
  lies within the box, both edges included, or within a 13 pixel square on a handle [code:
  `handleAtPx`, `frameAtPx`]. Frames are hit the same way [code].
- Marquee selection: a shape is taken when its unturned rect overlaps the band, touching not
  counted [code: `marqueeHits`]. The multi-selection box is the union of unturned rects
  [code: `unionBox`].
- The painted shape element is turned by CSS about its centre and takes no pointer events
  [code: paint.js]. Its comment says "the hit box ride[s] the same element, so both turn with
  the shape" while "the DRAG grammar stays on the unrotated rect" [note]. The hit test above
  is geometric on the unturned rect [code]; the note and the code disagree on the hit box.
- Pen tool: the new shape's rect is the box of every node and every control point, "the
  control polygon, not the curve"; a flat run gets a 1 pt floor; the rect is settled to 4
  decimals of a point by nearest rounding [code, note: pen.js `penOutline`]. The envelope
  cage is the same box over positions and handles [code: `envelopeCage`].
- Wrap: the window once computed wrap bands itself; a test now holds that none of those names
  is left [test: `the_browser_has_no_wrap_compositor_or_output_feedback_loop`].

## L120. Faults from an unturned box used where the turned one was needed

Older system and its window. **No ledger row found** for this class. Searched
`PUBAPP_OPEN_FINDINGS.md` for bounding, bbox, unturned, unrotated, rotated rect, turned
shape, ignores the turn, off page, hit test, hit box, shapeBoxesPx and every row naming
rotation or a turn. None caught it: no test turns a shape and then checks the page edge, a
collision, a hit or a marquee against its turned corners (searched `pubapp-doc/tests` and
`pubapp-harness` tests for `SetShapeRotation`; the one rotate test checks only the SVG
`rotate(45 ...)` text, `a_turned_shape_carries_one_rotate_about_its_centre`).

Places where the code uses the unturned rect for a question about the turned shape, each with
no row and no catching test:

1. On-page check: a turned shape's corners may leave the page; the check reads the unturned
   rect and the turn command checks nothing (card H, L49) [code]. Numbers: **not found**.
2. Collision: overlap is judged on unturned rects [code: collision.rs]. Numbers: **not
   found**.
3. Window hit, drag and marquee: on unturned rects, while the drawn shape is turned [code];
   the paint.js comment says the hit box turns [note]. Numbers: **not found**.
4. Container union: built from unturned member rects [code]. Numbers: **not found**.

Faults near this class, not an unturned box:

- P8-541 (open per the sweep): a turn makes a shape one group, so a declared overprint is
  written knocking out; held as a named loss by
  `a_shape_drawn_whole_is_written_knocking_out_and_the_knockout_is_named` [note].
- P8-746 (open per the sweep; signal: one commit subject): an EXIF turn not applied in the
  PDF, into a place fitted to the turned shape (stored 1200 by 800 pixels, orientation 6,
  placed as 800 by 1200); card H, L52 [note].
- P8-191 (open per the sweep; signal: code): an IDML wrap obstacle (`BoundingBoxTextWrap`) is
  imported as an ordinary panel; now counted as `text_wraps_lost`, 3 in `m1-magazine.idml`;
  the wrap is still not carried [note].
- A note records the conflict before any free turn existed: a turned picture's "bounds exceed
  its own rect", so the box must grow or the picture overflows; quarter turns exempt [note:
  `archive/PUBAPP_ASSET_TREATMENT_PROPOSAL.md`, item C1].

Newer engine: no fault row found (card C, L30, item 6). It works the turned box for the
hit test and the diary (L119); text wrap takes no turned picture (L119).

## L121. How far the newer rounded box could pass the true box; the uneven box; refusals

Newer engine only.

- Rounding part: each edge is worked exactly from the engine's own coefficients (whole
  numbers scaled by 2^60, card C, L29), then rounded outward once to a whole unit [code:
  `place`]. So each edge passes the box of the engine's own turned rectangle by at least 0
  and less than 1 unit [code]. The note says bounds "refer to its emitted affine map" [note:
  picture_rotation.rs], that is, to the engine's coefficients, not the true sine and cosine.
- Coefficient part: **not found**. No note or test bounds the error of the 59-step method
  against the true sine and cosine, so no worst pass over the true box is stated (searched
  picture_rotation.rs, its tests and commit 249e60501, whose message is a title only).
- Pinned cases [test], with the pass over the exact edge [arithmetic]:
  - 10 by 10 square at -5, -5, turned 45,000,000,000 nanodegrees: edges -8, -8, 8, 8; exact
    edges about -7.071 and 7.071, so about 0.929 units on each side
    (`rotation_snaps_outward_and_picks_inside_the_shape`).
  - 9 by 10 rectangle at -5, -5, turned 90,000,000,000 nanodegrees: edges -6, -5, 5, 5 (card
    C, L29); exact edges -5.5, -4.5, 4.5, 4.5, so 0.5 units on each side (same test).
  - 4,000,000,000,000 by 2,000,000,000,000 rectangle at 0, 0, turned 1 nanodegree: edges -18,
    -35, 4,000,000,000,018, 2,000,000,000,035
    (`nanodegree_rotation_preserves_the_angle_and_its_qemu_bounds`); exact left about -17.453
    and top about -34.907, so about 0.547 and 0.093 units.
  - Two more edge sets are pinned without a true box: a 45,000,000,001 nanodegree picture,
    2,385,923, 1,115,923, 7,774,077, 6,504,077 units
    (`native_picture_rotation_picks_paints_and_reopens_the_same_geometry`); a quarter turn
    giving 15, 5, 25, 25 pt (`picture_transform_registry_and_docket_rollup_follow_the_placements`).
- Every drawn point inside the box: **no test proves it**. The tests check edges and a few
  points: `contains` holds 7, 0 and refuses 6, 6 for the 45 degree square; after a quarter
  turn of the 10 by 10 square it holds 5, 0 and refuses -5, 0 [test]. The shell test checks
  one pixel inside (72, 47) and one outside (56, 96) [test]. The drawn corners
  (`drawing_corners`, doubles) are compared with the edges by no test (searched all tracked
  `verity-*` files for `drawing_corners` and for tests building a `PictureRotation`).
- Cause of the uneven quarter-turn box: the notes give only "floor/ceil its extremal corners"
  and "The authored left and top edges are inclusive" [note: picture_rotation.rs]; no note
  names -6, -5, 5, 5 (searched tracked `.md` files and the commit message). From the code: the
  centre is held doubled so a half unit is exact; the 9 by 10 rectangle's centre is at -0.5,
  0, its turned edges fall on half units, and rounding left down and right up adds half a
  unit on each side, making the box 11 by 10 and off-centre [code; arithmetic].
- Refusal for size: no angle is refused for its box; any angle in range is admitted [code].
  A turn is refused when a rounded edge lies more than 9,007,199,254,740,992 units (2^53, the
  Length limit, marked "for now") from the page origin [code: `place`, length.rs]. It is an
  error, not wrapped and not stopped at the limit: `InvalidPictureRotation`, "The rotated
  picture exceeds the page coordinate range." on the Rotate or Set edit [code: project.rs];
  `InvalidPicture` from the integrity check [code]; the picture panel disables Apply [code];
  the PDF writer refuses "the settled placement is out of range" [code]. Test: a 10 by 10
  picture at x 2^53 turned a quarter turn is refused
  (`rotation_snaps_outward_and_picks_inside_the_shape`). With inputs under 2^53 the 128-bit
  working stays far inside its range, and the narrowing to 64 bits happens before the Length
  check, on values that fit [code]. An unturned picture skips this check [code: project.rs].
- Page edge: **not found**. No page-edge limit on a turned picture's box (searched
  project.rs, pictures.rs, shapes.rs for page-edge words).
