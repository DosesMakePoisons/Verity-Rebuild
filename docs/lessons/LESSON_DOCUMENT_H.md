# Lesson card H: transforms as stored and combined

Date: 2026-12-04

Repository read: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there.

## What I read

- Older system (pubapp): `pubapp-doc/src/model/shape.rs` (Shape, Rotation),
  `model/path.rs` (PathPoint), `model/grouping.rs` (Container), `model/paint.rs`
  (ImageFill), `model/publication_read.rs` (container_reaches), `asset.rs` (AssetRecipe),
  `asset_edits.rs` (AssetOperation, AssetEditStack, AssetTurn), `kinds/asset_edits.rs`,
  `kinds/containers.rs`, `header.rs` (Orientation), `placement/resolve.rs` (PictureRect,
  cover_window), `collision.rs`, `render/shape.rs`, `render.rs` (its rotate test),
  `transform.rs`, `command/mod.rs` (aspects), `command/commands/` set_shape_rotation,
  set_shape_geometry, set_shape_wrap, adopt_child, `persistence/command_wire.rs`.
- `pubapp-vocabulary/src/frame.rs` (FrameRect and its inward rounding).
- `pubapp-harness/src/derivatives.rs` (apply_recipe), `pubapp-harness/web/chrome.js`
  (Group, Ungroup, align and distribute).
- `pubapp-import/src/idml.rs`, `idml/spread.rs`, `idml/apply.rs`, `idml/tests.rs`,
  `loss.rs`, `pdf/content.rs`.
- Tests: `pubapp-doc/tests/exact_units.rs`, `tests/transform.rs`,
  `tests/which_parts_move.rs`.
- Newer engine (verity): `verity-engine/src/pictures.rs`, `picture_rotation.rs`,
  `shapes.rs`, `chains.rs` (Rectangle), `project.rs` (edit_picture), `action.rs`;
  `verity-engine/tests/picture_fit.rs`; `verity-journal/src/seal_form.rs`;
  `verity-witness/src/page_diary.rs`; `verity-shell/src/native/pdf_export.rs`,
  `native/picture_panel.rs`, `native/source_import.rs`, `native/render.rs`;
  `verity-shell/src/pdf_import.rs`, `pdf_import/paint.rs`, `verity-shell/src/idml_recovery.rs`,
  `idml_recovery/polar.rs`.
- Notes: `docs/adr/0006-geometry-precision-contract.md`; `PUBAPP_OPEN_FINDINGS.md` rows
  P8-199, P8-357, P8-487, P8-541, P8-553, P8-583, P8-595, P8-596, P8-680, P8-746, P6-9;
  `HEAD:proposals/platform/VERITY_STAGE8_FOUNDATIONS_PLAN_PROPOSAL.md`;
  `archive/VERITY_CODE_MANUAL.md`; commit messages of 249e60501, 1785c7ad7, 096d0e08d.

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test; [note] a comment, document,
ledger row or commit message.

Units used here: older lengths in LayoutUnit (1/65,536 pt) or in points where the old type held
points; newer lengths in Length units (50,800 per pt at this commit). Angles are given in the
old unit and in nanodegrees (ndeg).

Old words met in this card:

- "turn" and "rotation": the old code's words for a rotation; "posture" is used once for a
  shape's rotation as opposed to its paint [note].
- "container": the older system's word for a group (DC-58); "group is not a second kind" [note].
- "fit": the newer engine's word for where a whole image sits against its frame, carrying the
  image's offset, size and mirroring [code].
- "mirror" or "flip": a reflection; "flip-h" mirrors left to right, "flip-v" top to bottom
  [code].
- "sheared": the newer engine's word for a skew, used only in refusals [code].
- "settled rotation": the newer engine's rotation evaluated to an outer box on its grid [code].

## L49. What was stored for each object, in what order applied, about which point

### Older system (pubapp)

- Shape (`Shape`): stored a rect (`FrameRect`: x, y, width, height), an optional outline, and a
  rotation (`Rotation`), each as its own field. No stored scale, no flip, no skew [code].
  - Position and size are folded into the rect only; there is no separate scale. Resizing is a
    new rect sent by `SetShapeGeometry` [code].
  - An outline is stored as points that are fractions (0 to 1) of the shape's own rect, so a new
    rect resizes the outline with no rewrite; the note says the rect "stays authoritative" and
    absolute points would be "two sources of truth for one fact" [code, note].
  - Rotation is tenths of a degree, 0 to 3599 (0 to 359,900,000,000 ndeg), clockwise, set whole by
    `SetShapeRotation` (the new value replaces the old; two turns are never added) [code].
  - Order when painted to SVG: the paints, then a blend group, then one rotate wrapping all of
    them, opacity group included [code: render/shape.rs]. The turn is about the rect's centre,
    computed at paint as x plus half the width and y plus half the height, written with three
    decimals; the centre is not stored [code]. The canvas uses CSS rotate with its default
    centre origin, said to mean the same [note].
  - A turn is classed as a geometry edit (it "moves where the shape IS") for locks [note].
  - The rotation command checks only that the shape exists; the within-page check of
    `SetShapeGeometry` is made on the unturned rect, so a turned rect's corners are not judged
    [code]. `collision.rs` reads rects only and has no reference to rotation [code].
- Shape image fill (`ImageFill`): stored an asset, a crop mode and an optional focal point; no
  offset, scale, turn or flip of its own [code]. Its window is computed by `cover_window` in
  box-relative points each time, and it turns with the shape [code, note].
- Text frame: a `FrameRect` only; no rotation, scale, flip or skew field found [code: frame.rs].
- Figure (picture in text): stored intent (named size, crop mode, focal point); its picture
  rectangle (`PictureRect`) is derived, relative to the reserved box's top-left [code].
- Asset recipe (`AssetRecipe`, a derived asset): crop in the unit square, then a quarter turn
  (90, 180 or 270 degrees: 90,000,000,000 / 180,000,000,000 / 270,000,000,000 ndeg), then one
  optional flip ('h' or 'v'), "applied in exactly that order" [code, note]. The derivation
  pipeline first applies the file's EXIF orientation, then crop, turn and flip [code:
  derivatives.rs].
- Asset edit stack (`AssetEditStack`): an ordered list of up to 32 operations (flip-h, flip-v,
  crop, turn, and colour operations), applied in list order; the order is kept and hashed [code,
  test: a_legal_stack_keeps_its_order].
- Transform (`Transform`, 3x3 matrix): stored a combined matrix by design but used by no code
  outside its own test file (established earlier). Its scale acts about the page origin; its
  rotation_about builds translate, turn, translate back about a given centre [code].
- Skew, older system:
  - Stored objects: none (no skew in Shape, frames, figures or assets) [code].
  - The unused Transform's skew constructor takes two angles in tenths: the first fills the
    entry that shifts x in proportion to y (a horizontal slant), the second the entry that
    shifts y in proportion to x (a vertical slant). Any whole tenth is admitted except where the
    tangent is infinite: 900 and 2700 tenths (90,000,000,000 and 270,000,000,000 ndeg) are an
    error, NotFinite [code, test: a_quarter_turn_of_skew_is_refused_by_name]. Every entry is
    also bounded at 1,000,000 [code].
  - IDML importer: any ItemTransform whose first four numbers are not exactly 1 0 0 1 is
    dropped as the loss ItemRotatedOrScaled ("its box is not its rect"), so skew, turn, scale
    and mirror are all dropped alike [code, test:
    a_rotated_item_is_dropped_by_name_rather_than_carried_as_its_bounding_box]. A placed
    picture's own transform inside its frame is not carried and is counted as the loss
    PictureFitting (IL36) [code].
  - PDF importer: text is read through the product of its text matrix and the current matrix;
    when either off-diagonal entry exceeds 1e-6 (about 57,296 ndeg for a matrix of scale one) the
    loss RotatedSpan is counted and the text is "carried in stream order, its position
    approximated" from the translation [code, note]. A page's /Rotate is a loss and the page is
    read unrotated [code].
  - Exporters: the SVG writer writes only rotate; no skew writer found [code: render/shape.rs].

### Newer engine (verity)

- Picture (`Picture`): stored a frame rectangle (`Rectangle`: x, y, width, height in Length),
  a crop in whole source pixels after orientation, the pixel size, an optional fit
  (`PictureFit`), and a rotation (`PictureRotation`), each as its own field [code].
  - The fit holds the image's left and top offsets from the frame's top-left, the image's
    width and height, and two mirror marks, flip_x and flip_y (added by commit 1785c7ad7,
    2026-11-21) [code, note]. Scale is folded into the fit's width and height; there is no
    scale number [code].
  - Rotation is signed nanodegrees, -180,000,000,000 to 179,999,999,999, clockwise, set whole
    by the Rotate edit; turns are not added [code, test:
    nanodegree_rotation_preserves_the_angle_and_its_qemu_bounds].
  - Order in the PDF writer: turn the frame about its own centre, then clip to the frame where
    the image overhangs it, then draw the image at the fit's offset and size, mirrored inside
    its own box when flip_x or flip_y is set [code: pdf_export.rs].
  - The turn is about the frame rectangle's exact centre, computed from the stored rectangle
    each time (`place`); the centre is not stored [code].
- Shape (`Shape`): a rectangle and a fill only; no rotation, flip, scale or skew [code].
- Text frame: a rectangle only; no rotation, flip, scale or skew found [code: chains.rs].
- Skew, newer engine:
  - Stored: none [code].
  - PDF importer: an image whose matrix has either off-diagonal entry not exactly zero is
    refused, "the image is turned or sheared"; so is a clip whose matrix does; text so drawn is
    refused, "its text is turned or sheared"; a sheared rectangle is not made a shape [code,
    test: a_sheared_rectangle_is_not_made_a_shape]. Route replay names it TurnedOrSheared
    [code].
  - IDML recovery (`idml_recovery`): read-only; reads each item's six numbers and its ancestor
    transforms and can split the linear part into a turn-or-mirror part and a symmetric
    stretch, with a reflected mark; nothing is stored into a document [code: polar.rs].
  - Exporter: the PDF writer writes a turn and a mirrored image matrix only; no skew [code].

## L50. How a flip was stored, two spellings of one look, and zero or negative sizes

### How a flip was stored

- Older Shape and frames: no flip at all [code].
- Older asset recipe: one mark, 'h' or 'v', after the turn [code]. Older asset edit stack:
  operations FlipH and FlipV in an ordered list [code].
- Older Transform (unused): a negative scale; its note says a half turn and a scale of -1, -1
  "are the same picture" and are the same nine numbers [note, test:
  the_cardinal_turns_are_exact_matrices].
- Newer picture: two marks, flip_x and flip_y, in the fit [code]. The PDF importer sets flip_x
  when the image matrix's first entry is negative and flip_y when its fourth is negative [code,
  tests: an_image_drawn_right_to_left_is_imported_mirrored_left_to_right,
  an_image_drawn_top_to_bottom_is_imported_mirrored_top_to_bottom]. So a source image drawn
  under a half turn with no off-diagonal entries arrives as both mirrors, not as a rotation
  [code]. This contradicts the earlier card's "no flip" for the newer engine; the flip marks
  exist at this commit, on fitted pictures only.

### One look stored two ways

- Older Rotation: one spelling per turn; 3600 and above is refused and there is no negative, so
  -90 must be written 2700 [code, test: a_rotation_is_exact_tenths_and_owns_one_canonical_turn].
- Older asset recipe: a quarter turn of 90 with flip h and a turn of 270 with flip v give one
  look; both are admitted and written as different canonical strings; no rule that folds them
  was found in `AssetRecipe::new` [code].
- Older asset edit stack: FlipH then FlipV, and a Turn of 180, give one look; both are admitted;
  the stack compares as an ordered list and the state hash writes each operation's word in
  order, so they are different documents to compare, undo and save [code: kinds/asset_edits.rs].
  A pair that cancels, such as FlipH twice, is not refused: the "edits nothing" rule is per
  operation [code]. A test treats going from FlipH to FlipH plus FlipV as a real change [test:
  changing_an_existing_pictures_edit_stack in which_parts_move.rs].
- Older Transform (unused): multiples of one matrix are normalised by its last entry; exact for
  binary scalars only, so a non-binary rescaled copy can still be a hash-distinct twin; the test
  records this as a limit [test:
  the_scalar_freedom_is_quotiented_out_only_within_rounding_for_other_scalars].
- Newer picture: both mirrors with no rotation, and a rotation of -180 degrees
  (-180,000,000,000 ndeg) with no mirror, can show one look when the image is centred on its
  frame; no rule that folds them was found [code]. The journal seal treats each mirror mark as a
  difference [test: an_image_mirrored_left_to_right_seals_apart,
  an_image_mirrored_top_to_bottom_seals_apart]; the page diary compares the marks and the
  rotation field by field on reopen [code]. +180 degrees is refused, so the half turn has one
  rotation spelling [code, test].

### Zero or negative size or scale

- Older FrameRect: width or height at or below zero is an error (NotPositive); a negative x or y
  is an error (Negative); a value above 10,000 pt (655,360,000 LayoutUnits) is an error
  (AboveBound); a non-finite value is an error [code]. Edges are rounded inward to the
  1/65,536 pt grid (left and top up, right and bottom down), and a positive size that would
  collapse to nothing is repaired to one unit [code]. Negative zero in x or y is folded to zero
  (P8-199) [code, note].
- Older Rotation: 3600 tenths or more is an error (OutOfRange), on command and on read [code].
- Older outline points: outside 0 to 1 is an error (OutsideUnitSquare) [code].
- Older asset recipe: a crop width or height of 0.005 or less is an error; a turn other than 90,
  180 or 270 is an error [code]. Asset crop operation: zero width or height is an error [code].
- Older Transform (unused): a scale of zero on either axis is an error (Singular, determinant
  below 1e-9 in size); a negative scale is allowed [code, test:
  a_zero_scale_on_either_axis_is_refused_as_singular].
- Newer Rectangle (picture, shape): width and height must be above zero, else the edit is an
  error (InvalidPicture, InvalidShape); x and y may be negative [code].
- Newer fit: the image's width and height must be above zero and some part must fall inside
  the frame, else an error; offsets may be negative [code, test:
  a_change_to_a_fit_that_shows_nothing_is_refused_and_the_picture_kept].
- Newer rotation: outside its range it is refused (no value is made); a rotation whose outer box
  leaves the Length range is an error (InvalidPictureRotation) [code, test:
  rotation_snaps_outward_and_picks_inside_the_shape].
- Newer scale: there is no scale number, so no scale limit [code].

## L51. Members of a group, a picture in its frame

### Measured from where

- Older shapes, also when grouped: page points from the page's top-left corner [code: FrameRect
  note]. A container stores no geometry of its own: id, page, name, children, component role
  [code]. Its rect is derived as the union of its descendants' rects, and absent when none has
  one [note: collision.rs].
- Older figure picture: relative to the reserved box's top-left [code]. Older shape image fill:
  box-relative points [code].
- Newer picture: frame from the page's top-left; the fit's offsets from the frame's top-left
  [code]. The newer engine has no group at all; the only "group" word in it names a docket of
  pages [code: project.rs, action.rs].
- Older IDML importer: groups are counted and never descended; children are read as
  spread-absolute, and their rect becomes page-relative by subtracting the page's place [code].
  The note gives the measurement: in one template a child read as-is lands on its page, and
  with the group's translation added it lands at x = -708 pt, off the pasteboard [note]. A first
  reader that both recursed and scanned flat imported 30 picture frames as 38 photos [note; no
  ledger row found]. Held by [test: a_grouped_item_is_carried_once_and_at_its_own_position,
  a_doubly_nested_item_is_still_carried_once].
- A proposal records the opposite reading of InDesign as witnessed on 2026-09-23 (children
  group-local) and marks the convention "Open; needed before B5 captures any group" [note:
  VERITY_STAGE8_FOUNDATIONS_PLAN_PROPOSAL.md].

### Groups inside groups, how deep

- Older: yes, a container may hold containers "from v1" (DC-58) [note, code]. A cycle is an
  error on adopt (ContainerCycle) and refused on read [code]. No depth limit was found: the
  reach check recurses with no bound; only a child count per container is policed on read
  [code: publication_read.rs, kinds/containers.rs]. The browser Ungroup refuses a group that
  holds a group ("release it there first") [code: chrome.js].
- Newer: no groups [code].

### Holder moved, scaled or turned

- Older: no command moves, scales or turns a container; the command list holds no container
  geometry command [code: command/commands/]. The multi-shape moves found (align, distribute)
  send one SetShapeGeometry per member, rewriting each member's rect [code: chrome.js]. A
  group drag in the browser shell: not found (searched `pubapp-harness/web` for container with
  drag, move, nudge, resize).
- Newer: no groups, so not applicable. Rotating a picture does not rewrite its rectangle or its
  fit [code: project.rs].

### Back to the first numbers

- Older group then ungroup: members carry page-absolute rects and the container none, so the
  numbers are untouched by both; ungroup releases each child into the container's slot so it
  "moves nothing on the page" [code, note]. But the toolbar's Group and Ungroup cannot succeed
  against the server (P8-595, open) [note].
- Scale then scale back: no stored scale in either system, so no such path exists [code].
- Older Transform (unused): four quarter turns compose exactly to the identity, 0 drift after 4
  repeats [test: the_cardinal_turns_are_exact_matrices]; an inverse round trip is checked only
  as near [test: a_stored_inverse_round_trips_when_it_is_representable].
- Newer rotation: replaced, never added, and the outer box is recomputed from the stored
  rectangle, so no drift by repeats [code]. No measured drift figure for repeated moves or
  resizes was found in either system.

## L52. Finished results stored and read back; faults traced to transforms and groups

### Stored finished results

- Older shape rect: stored as the bounding box and read as the truth by collision, the
  checkpoint and the wire; the outline is made of fractions of it so the two cannot disagree
  [code, note]. Rotation is not folded into it [code].
- Older container rect, figure picture rectangle and turn centre: derived each time, not stored
  [code]. Figure placements are "disposable" derived facts [note: placement/resolve.rs].
- Older IDML import: the importer adds the item's translation to the box of its path anchors,
  subtracts the page's place, and stores only that page rect; the source matrix is not kept
  [code].
- Older Transform: built to store the combined matrix as the document truth (DC-21) but unused
  [code, note].
- Newer picture: stores rectangle and rotation; the turned outer box is derived by `place`,
  snapped outward to the grid, and its evaluator carries a version number, 1, never raised ("Keep
  replay stable") [code]. Numbers: a 45 degree turn of a 10 by 10 unit square at -5, -5 gives
  edges -8, -8, 8, 8; a quarter turn of a 9 by 10 rectangle gives -6, -5, 5, 5 (not centred);
  one nanodegree on a 4e12 by 2e12 unit rectangle widens the box by 18 and 35 units [test:
  rotation_snaps_outward_and_picks_inside_the_shape,
  nanodegree_rotation_preserves_the_angle_and_its_qemu_bounds].
- Newer page diary: stores the outer box edges with the evaluator number, and the fit with its
  mirror marks, and on reopen reports "settled rotation changed" when they differ; it is
  evidence compared, not read back as the document [code: page_diary.rs].
- The journal stores the rotation as microdegrees when exact and as nanodegrees otherwise; the
  outer box is not journalled [code, test:
  picture_rotation_keeps_legacy_bytes_and_seals_finer_angles].

### Faults

- P8-199 (older, closed at 98e1594): a move from x = 0 to x = -0.0 was taken as a change: one
  revision, one journal record and one undo step spent, state hash unmoved. Trap: the no-op
  test compared raw bits while the hash compared canonical bits. Raised by the full-code audit
  of 2026-08-13, observed and measured there; no test caught it before. Now held by
  a_rect_built_at_negative_zero_holds_canonical_zero,
  a_negative_zero_that_bypassed_the_constructor_still_compares_equal and
  a_zero_to_negative_zero_rect_is_the_no_op_the_hash_says_it_is [note: ledger row P8-199]
  (corrected 2026-12-05 by cross-check).
- P8-541 (older, open): a shape with a turn, opacity or blend is drawn as one group, so its
  declared overprint is written knocking out; "a state set around a turned group would reach
  its picture". Held as a named loss by
  a_shape_drawn_whole_is_written_knocking_out_and_the_knockout_is_named [note].
- P8-553 (older, closed): the gradient angle's note said the CSS rule while the renderer
  painted a quarter turn from it, so a wash at 90 (90,000,000,000 ndeg) meant to run left to right
  ran top to bottom. Found by rendering the corpus, not by a test; now held by
  ninety_degrees_paints_top_to_bottom_because_page_space_has_y_downward [note].
- P8-746 (older and newer, open): a JPEG whose EXIF asks for a turn is written into the PDF and
  drawn by the native check unturned, into a place fitted to the turned shape (stored 1200 by
  800, orientation 6, placed as 800 by 1200). Screens repaired, held by
  a_picture_whose_file_asks_for_a_turn_is_embedded_turned_at_every_screen_scale; no test holds
  the PDF half [note].
- P8-357 (older, closed at ad091efe3): a recipe crop width in the band above 0.005 up to
  0.005050 was admitted, written at four decimals as 0.0050, then refused on re-read, so the
  package would not open; 1,570 of 2,814,169 sampled crops (0.056%). Found by audit; now held
  by every_admitted_recipe_survives_its_own_canonical_form [note, test: tests/registry.rs].
- P8-595 (older, open): the toolbar's Group and Ungroup fail at their first request; Ungroup
  read a page key the wire does not publish and sent at = -1. Not caught: the node case passed
  because its fixture invented the key [note].
- P8-596 (older, open): copying furniture with a group of three or more members stops at the
  third adoption (stale revision, 409), leaving a partial group. Found by review; no test
  caught it [note].
- IDML groups (older, no ledger row found): recursing into groups as well as scanning flat
  imported 30 picture frames as 38 photos, and adding a group's translation would put a child
  at x = -708 pt. Found by cross-checking a second tool that shared the mistake [note]; held by
  the two group tests named in L51 [test].
- Native drawer (newer shell, under P8-680): the loss line for an undecodable picture named the
  enclosing group's box, the stored box of the SVG library, not the picture's own place under
  its absolute transform. Found by a blinded review; held by
  a_loss_names_where_the_undecodable_picture_is_placed_on_the_page [note: commit 096d0e08d].
- Nearest stored-result fault found, not a transform: P8-487 (older, closed): a cached
  threaded fragment carried old table column positions (second column at x 52.3825 pt warm
  against 157.6175 pt cold). Held by a_late_cell_table_edit_agrees_warm_and_cold [note].
- P6-9 (older, closed at 8412d28): requested figure boxes were never checked against returned
  placements; now a blocking preflight check, figure-placement-mismatch [note].
- Not found: any ledger row on skew, on a flip of a shape, on nesting depth, or on a stored
  combined matrix read back as truth. Searched `PUBAPP_OPEN_FINDINGS.md` for group, container,
  nest, rotation, turn, flip, mirror, skew, shear, transform, bounding box and crop. The brief's
  example P8-583 is about the journal audit's replay, not layer locks in groups [note].
- One id, two faults. Commit 8b2d0d740 (older system) says in its message that it closes
  P8-583 by making a layer lock reach everything inside a locked group: adopting a shape into
  a group gave it no layer, so the group's content stayed movable under a locked layer
  [note: commit message]. The ledger row P8-583 describes the journal audit's replay instead
  [note: ledger]. The group-lock fault has no ledger row of its own under that id.
