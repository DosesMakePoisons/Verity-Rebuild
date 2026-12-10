# Lesson card G: frames, groups, tables, inline objects and shapes

Date: 2026-12-04. Seer card for the Verity rebuild, Document part. Facts only; no design advice.

## What I read

- Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
  `a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. No other worktree or
  branch was read. Files under `proposals/` were read only through `git show HEAD:`.
- Older system (`pubapp-*`):
  - `pubapp-doc/src/model.rs` (Page, Frame, Chain, Story, Publication and its collections).
  - `pubapp-doc/src/model/shape.rs`, `path.rs`, `grouping.rs`, `paint.rs` (corner radius).
  - `pubapp-vocabulary/src/frame.rs` (FrameRect, CanonicalFrameRect, PageExtent, FrameSlot),
    `ratio.rs` (RatioUnit), `content.rs` (CellPlace, CellScope, TableShapeFault),
    `spans.rs` (TextSpan).
  - `pubapp-doc/src/mark.rs` (apparatus marks), `placement.rs` (FigureIntent),
    `command/commands/delete_block.rs`, `insert_figure_at_cursor.rs`,
    `set_frame_bounds.rs`, `set_shape_geometry.rs`, `command/errors.rs`.
  - Wire (save) forms: `pubapp-doc/src/kinds/frames.rs`, `kinds/shapes.rs`,
    `persistence/checkpoint.rs` (FrameRectWire).
  - `pubapp-doc/src/render.rs` (radius test), `pubapp-harness/src/pdf_shading.rs`,
    `pubapp-harness/src/routes/export.rs`, `pubapp-harness/src/pdf_text.rs` (reading order).
  - `pubapp-import/src/idml.rs`, `idml/spread.rs`, `idml/story.rs`, `idml/tests.rs`,
    `loss.rs` (what the IDML import keeps and drops).
  - Browser shell code that writes shapes: `pubapp-harness/web/shapes.js`
    (ellipseOutline, polygonOutline, duplicateShapeBody), `booleans.js`, `pen.js`,
    `chrome.js`, `panels/properties.js` (copy furniture). Read only where the result is
    stored in the document.
  - Tests: `pubapp-doc/tests/tables.rs`, `tests/model.rs`, `tests/persistence.rs`,
    `tests/common/tables_family.rs` (names only where cited).
- Newer engine (`verity-*`):
  - `verity-engine/src/lib.rs`, `project.rs` (Project, Page, page delete), `chains.rs`
    (Rectangle, TextFrame, Chain), `shapes.rs`, `pictures.rs`, `tables.rs`, `text_wrap.rs`,
    `docket_text.rs` (mark kinds), `action.rs` (Action list), `ids.rs` (id limits).
  - `verity-shell/src/native/tables.rs` (row heights shown), `source_import.rs`
    (page_paint_order, seal tests), `pdf_export.rs` (paint order, replay),
    `pdf_import/paint.rs`, `pdf_import/audit.rs`, `new_engine.rs`.
  - `verity-package/src/source_import.rs`, `lib.rs`, `tests.rs`.
- Ledger `PUBAPP_OPEN_FINDINGS.md`: rows P8-568, P8-573, P8-589, P8-596, P8-641, P8-774,
  P8-775, P8-89 (cited inside code).

This card holds no old code.

Sources are marked: [code] read from code, [test] read from a test, [note] read from a
comment, document, ledger row or commit message.

Grid steps used below. Older system: `LayoutUnit`, 65,536 to the point. A count of n old steps
is n times 3,175/4,096 units at 50,800 to the point (0.775146484375 units per old step), so an
old step is not a whole number of units. Newer engine: `Length`, already 50,800 to the point.

## L44. Every kind of object a page could hold

### Older system (pubapp)

- **Page** [code: `Page` in `model.rs`]. Width and height as doubles in points, each rounded on
  admission to the nearest old step by `PageExtent`; margins top, bottom, inside, outside the
  same way. Saved as whole old-step counts (schema 64) [note]. A page may name one parent page
  whose furniture it wears, one level only [code]. Limit: an edge above 10,000 pt
  (655,360,000 old steps; 508,000,000 units), a non-positive or non-finite one is an error
  [code: `PageExtentError`].
- **Spreads (facing pages) are not stored**: derived from page order and binding [note:
  `publication_read.rs`]. Every object below is measured from its own page.
- **Text frame** [code: `Frame`]. Old word "frame" meant the text frame only; the code warns
  the word has two other meanings nearby [note]. Stores: its page, a column count (unsigned
  32-bit), a gutter (double points on the old grid), and an optional rectangle `FrameRect`.
  No rectangle means "the page's text area", not missing data [note].
  - `FrameRect`: x, y, width, height as doubles in points, from the page's top-left corner,
    x to the right, y down [note + code]. On admission the near edges are rounded inward
    (up) and the far edges (x plus width, y plus height) inward (down) to the old grid, as
    edges, so neighbours sharing an edge keep it [code: `CanonicalFrameRect`]. Negative zero
    is folded to zero (fault P8-199) [note].
  - Saved as four signed 64-bit old-step counts [code: `FrameRectWire`].
  - Limits: a negative x or y, a width or height not above zero, any value above 10,000 pt,
    or a non-finite one is an error [code: `FrameRectError`]. A rect that leaves its page is
    an error at the command [code: `BoundsOutsidePage` in `set_frame_bounds.rs`]. Overlap is
    allowed [note: DC-63].
- **Chain** [code: `Chain`]: no place or size; an ordered list of frame ids and at most one
  story. The list order is the slot order [note].
- **Shape** [code: `Shape` in `model/shape.rs`]. Stores its page and a `FrameRect` (same
  type, origin and axes as a frame's), plus an optional outline (`path`, see L47), fill,
  stroke, corner radius, optional picture fill, optional object style, opacity, blend,
  overprint, a turn in tenths of a degree about its centre, and optional text wrap. The rect
  stays the bounding box whatever the turn or outline [note]. A shape outside its page is an
  error at the command [code: `ShapeOutsidePage` in `set_shape_geometry.rs`].
- **Container (group)** [code: `Container` in `model/grouping.rs`]. Old word "container"; a
  group is a container with no layout [note]. Stores its page, a name, an ordered list of
  children (a shape or a nested container), and an optional component role. **It stores no
  place or size of its own**; its shapes keep their own page-measured rects [code]. It is
  never empty: releasing the last child is an error (`ContainerWouldEmpty`) [note].
- **Layer** [code: `Layer`]: document-wide, not per page; name, visible, lock and protect
  sets, and a member list of page items. No geometry and no stacking of its own [note].
- **Figure in the text** [code: `FigureIntent` in `placement.rs`]: a block in a story, not a
  page object. It stores a named size and "intentionally no point dimensions" [note]; its
  place on the page is a composition result. Keyed by (story, block) [code: `figures`].
- **Picture on the page**: a shape holding an `ImageFill` (no separate picture kind) [code].
- **Table**: cells are blocks in a story (L45); no table object on the page [code].
- **Front-to-back order** [code + note]: per page, an ordered list of page items (shape,
  container or frame), first painted first (bottom). "Order IS the z"; there is no number
  field [note: `shape_orders`]. A page with no items has no entry [note]. Inside a container
  the child list order is the order [note]. Layers carry no order [note].
  Held by (file `pubapp-doc/tests/model.rs`)
  `overlapping_bounded_frames_are_admitted_and_the_stack_says_which_is_on_top`
  and by (file `pubapp-doc/tests/persistence.rs`)
  `an_overlapping_frame_stack_survives_the_checkpoint_and_the_reopen` [test].
  Fault P8-641 (closed 2026-11-12): a saved page-item slot naming two kinds was read as the
  first and the other dropped; caught by, in `pubapp-doc/tests/persistence.rs`,
  `a_page_item_slot_stating_a_field_its_arm_lacks_is_refused_by_its_path` and
  `a_journalled_page_item_slot_carrying_a_stray_key_is_refused` [note].
- **Reading order is stored apart from the stack**: it is the story's block order through the
  chain's frame order; the PDF writer builds its structure tree from block order, not
  geometry, and places each figure in reading order by a count the export computes [note:
  `pdf_text.rs`, P8-309]. No separate reading-order field exists [code: none found under
  `pubapp-doc/src`, `pubapp-vocabulary/src`].
- IDML import: InDesign spread coordinates are turned into page coordinates by choosing the
  page that holds the item's centre, else the one it overlaps most [code: `page_for`]. Group
  children were read as spread-absolute and groups are not descended into, as measured on one
  template [note: `walk_items`]. Stacking order of imported panels is not kept: they are
  added kind by kind, and a page with two or more is reported as `StackingOrder` lost
  [code; test `what_the_plan_does_not_hold_is_named_where_the_file_declares_it` in
  `pubapp-import/src/idml/tests.rs`].

### Newer engine (verity)

- **Page** [code: `Page` in `project.rs`]: docket id, width, height as `Length`. Pages are a
  list; the list is the page order [note]. Spreads are not stored (only in `verity-view`).
- **Text frame** [code: `TextFrame`, `Rectangle` in `chains.rs`]: page id, chain id, and a
  `Rectangle` of x, y, width, height as `Length`, from the page's top-left corner, x right, y
  down [note]. x and y may be any length, negative or past the page edge ("tech debt to
  revisit") [note]. Width and height must be above zero; otherwise an error
  (`ChainError::SizeNotPositive`) [code: `check_size`]. That check does not test whether
  the far edge (x plus width) stays in the `Length` range; for shapes it does, and a far
  edge past the range is an error [code: `ShapeInput::valid`]. No column count is stored
  [code].
- **Chain**: docket, its text id, an ordered list of frame ids; never empty [code + note].
- **Shape** [code: `shapes.rs`]: page, docket, a `Rectangle`, an optional fill swatch. "For
  now a shape is a rectangle" [note]. No turn, outline or stroke [code].
- **Picture** [code: `pictures.rs`]: page, docket, asset, a `Rectangle` (the frame), a crop
  in whole source pixels (four unsigned 32-bit numbers), the pixel size, and an optional fit
  (left, top, width, height as `Length` measured from the frame's top-left, y down, plus two
  mirror flags and a mask), and a turn. Details belong to cards H and J.
- **Table** [code: `tables.rs`]: an optional placement (page, x, y as `Length`, the table's
  top-left from the page's top-left), column widths as `Length`; column edges are derived
  from x plus the widths [code: `column_edges`]. No row height is stored: the shell derives
  each row's height from its cells' text, at least 18 pt (914,400 units) [code:
  `verity-shell/src/native/tables.rs`]. A table's placement becomes empty when its page is
  deleted; shapes and pictures on that page are deleted with it [code: `project.rs`].
- **Groups and layers**: not found. `Project` holds dockets, pages, the chain store,
  pictures, shapes, swatches, print settings, a text placement choice and tables, and nothing
  else [code: `Project` in `project.rs`].
- **Front-to-back order: not stored.** Shapes are held "in the order they were drawn" in one
  list [note], pictures and tables in their own lists. With no import record, the painter
  puts shapes under pictures under text frames, and the comment says "The document holds no
  order of its own yet" [note + code: `page_paint_order`]. The PDF writer paints tables after
  the page's frames [code: `pdf_export.rs`]. With a PDF import record, items are sorted by
  the source PDF's paint address kept in that record [code]. No test of the default order was
  found (searched `verity-shell/src` and `verity-engine/tests` for the function's name).
- **Reading order**: frame order within a chain is the order a person gave it, and need not
  follow page order [note]. No reading order apart from that was found.

## L45. Tables

### Older system (pubapp)

- A table is not an object: it is the longest run of adjacent blocks of kind table cell in
  a story's flat block list [note + test `a_table_is_the_run_of_adjacent_cells`,
  `pubapp-doc/tests/tables.rs`].
- **A cell has both**: its own block identity (`BlockId`) and a stated place `CellPlace`
  (row, column, each unsigned 16-bit, counted from one, plus an optional header scope, row or
  column) [code]. The cell's text is the block's own text with its runs [code].
- The sequence must read as a rectangle: open at row 1 column 1, each next cell either the
  next along its row or the first of the next row, and every row followed by another as wide
  as the first [code: `table_shape_fault`]. The last row is deliberately never judged, so a
  ragged last row is allowed [note]. The same walk runs at the command and on reopening a
  file [note]. Breaches are refused as `TableShapeRefused` [code]; held by
  `a_shape_no_table_has_is_refused_at_the_command_door` and
  `a_row_is_held_to_the_width_only_once_another_row_follows_it` (`tests/tables.rs`) [test].
- **Merged cells: not stored.** `CellPlace` has no span "and that absence is the ruling"
  [note]. Ledger P8-568 (open, SHOULD FIX): no command merges cells [note]. HTML row/column
  group scopes also left out for the same reason [note].
- **Adding or deleting a row**: no row command found (the command list under
  `pubapp-doc/src/command/commands/` has none). Cells enter and leave one block at a time.
  Deleting a cell from the middle leaves the cells after it out of reading order and is
  refused; a table can only be taken apart from its last cell backwards [note:
  `delete_block.rs`, `tests/common/tables_family.rs`]. Cell places are absolute numbers, so a
  row inserted in the middle would need every later cell's place restated; no command does
  that [code, by the absence above].
- What points at a cell: things that name a block by id, such as apparatus marks keyed
  (story, block, byte) and figure intents keyed (story, block) [code: `Publication`].
  Deleting a block deletes its marks and its figure intent with it [code + note:
  `delete_block.rs`]. Nothing was found that names a cell by row and column.
- Limits: row and column each from 1 to 1,000; outside is an error
  (`CellPlaceError::OutOfRange`) [code: `CellPlace::LARGEST`].
- IDML import: every `<Table>` is cut out of its story with its cells' text and only counted
  (`TableTextCut`) [code: `idml/story.rs`]; test
  `what_the_model_has_no_kind_for_is_counted_rather_than_swallowed`
  (`pubapp-import/src/idml/tests.rs`) [test]. Ledger P8-573 (open): this drops tables though
  the document has had cells since DC-168 [note].

### Newer engine (verity)

- A table is its own object with its own id, belonging to a docket [code: `Table`].
- **Rows and columns have identities** (`TableRowId`, `TableColumnId`); **a cell has none**.
  A cell is found by (row id, column id): the column id gives a position, and the cell is
  that position in the row's cell list [code: `Table::cell`]. Each row holds one cell per
  column, in column order [code].
- A cell holds its text as `MarkedText` (words with their marks) and a role: data, row
  header or column header [code: `TableCell`]. Its text lives in the cell, not in a docket
  text or chain [code].
- **Merged cells: not stored**; the file calls the tables "rectangular" [note + code].
- Adding a row (`InsertRow` at a position) mints a new row id and fills it with empty cells;
  adding a column inserts an empty cell into every row. Other rows and columns keep their
  ids, so a reference by id still finds the same cell [code]. Deleting a row or column
  removes it; a later edit naming the deleted id is an error (`NoRow`, `NoColumn`) [code].
  No other object was found that points at a table cell.
- Limits [code]: rows times columns must be from 1 to 65,536 (`MAX_CELLS`), else error
  `InvalidGrid`; so the last row or column cannot be deleted (error). `Add` takes its row
  count as an unsigned 16-bit number. An insert position past the end is an error
  (`RowPlace`, `ColumnPlace`). A column width not above zero is an error; a right edge past
  the `Length` range is an error (`OutOfRange`). Id counters at their limit refuse with
  `IdError::Exhausted`, never wrap and never panic [note: `ids.rs`].
- Rows that do not fit on the page are not shown (`overflow_from`); that is derived by the
  shell, not stored [code].
- Test: `authored_table_edges_and_cells_replay_through_edits_and_reopen`
  (`verity-package/src/tests.rs`) inserts and deletes rows and columns and checks that a cell
  is still found by its old row and column ids after save and reopen [test].

## L46. An object in a line of text (inline or anchored object)

- **Older system: not found.** No object sits in a line of text. Searched `pubapp-doc/src`
  and `pubapp-vocabulary/src` for anchored, inline object, inline figure. What exists:
  - A figure is a whole block between paragraphs. Placing one at a cursor splits the
    paragraph in two and puts the figure block between the halves [code:
    `InsertFigureAtCursor`]. It gives no size to a line; its size is a named size [code].
    Deleting its block deletes its figure intent [code]. Moving to another frame happens by
    composition: the block flows with the story through the chain [note: `model.rs`].
  - The nearest "mark in the text pointing to an object" is the apparatus mark: a note
    anchor at a byte inside a block, pointing at the story that holds the note's prose
    [code: `Mark::Note` in `mark.rs`]. It is keyed (story, block, byte); every text splice
    must move or destroy it [note: `marks`]. Deleting the block deletes its marks; replacing
    a block's text drops the anchors inside the replaced text; a split carries anchors to
    the half they fall in, an anchor exactly at the cursor staying with the first half
    [note: `delete_block.rs`, `set_block_text.rs`, `insert_figure_at_cursor.rs`, DC-120].
  - No copy command exists in the command list [code: `command/commands/`].
  - IDML import: an anchored text frame's own story text is cut and counted
    (`AnchoredFrameTextCut`) [code + note: `idml/story.rs`].
- **Newer engine: not found.** The mark kinds are font, size, bold, italic, colour,
  paragraph, spacing, widening, adjustment, line start, ligatures and paragraph settings;
  none names an object [code: `MarkKind` in `docket_text.rs`]. The actions list holds no
  inline object [code: `Action`]. Searched `verity-*/src` for anchor and inline object.
  Pictures are page objects that text may wrap around (`text_wrap.rs`, computed, not
  stored).

## L47. Shapes as stored, and approximations

### Older system (pubapp)

- **Rectangle**: stored as what it is, the shape's `FrameRect` with no outline [code].
- **Rounded corner**: stored as a radius (a double in points, rounded to the old grid; saved
  as a whole old-step count), up to 1,000 pt (65,536,000 old steps; 50,800,000 units), not
  as curves [code: `CornerRadius`, `radius_units`]. The stored radius is the request,
  uncapped; the painted radius is capped at half the smaller edge [note: `painted_radius`].
  Fault P8-89 (closed by C9): radius 200 on a 100 by 80 box exported as a full ellipse in
  SVG and a rounded rectangle in the preview; caught by
  `an_over_large_radius_is_stored_as_asked_and_painted_capped` (`pubapp-doc/src/render.rs`)
  [test + note]. PDF export: a plain shape goes out as SVG with rx and ry (the painted radius,
  three decimals) and the outside library svg2pdf makes the curves [code: `render/shape.rs`,
  `routes/export.rs`]. Only where a gradient wash fills a shape or a picture is clipped to it
  are the corners drawn as Bezier quarters with the circle constant 0.5522848, at export only
  [code: `lay_edge` in `pdf_shading.rs`, `pdf_raster.rs`] (corrected 2026-12-05 by
  cross-check; shape card 4, L118).
- **Outline (path)**: one or more subpaths, each a start point and segments that are only
  **line** or **cubic Bezier**, plus a closed flag; filled even-odd [code: `PathSegment`,
  `Subpath`, `PathOutline`]. "Quadratics, arcs and the shorthand forms all reduce exactly to
  cubics and lines" [note], so **no arc, circle, ellipse or spline type exists** [code].
  Points are stored as fractions 0 to 1 of the shape's own rect, as doubles (`RatioUnit`),
  so a resize needs no point rewritten [note + code]. Up to 4,096 points per outline, else an
  error (`TooManyPoints`); a value outside 0 to 1 or not finite is an error [code]. Vertices
  have no identity; `SetShapePath` replaces the whole outline [note].
- **Ellipse**: the browser's Ellipse button stores four cubic curves with the constant
  0.5522847498, coordinates rounded to six decimals [code: `ellipseOutline` in
  `pubapp-harness/web/shapes.js`]. So an ellipse is stored only as its approximation from the
  start; no first form exists to lose. Polygons store line segments, vertices rounded to six
  decimals [code: `polygonOutline`]. A rounded bevel from the pen tool is a cubic "named as an
  approximation" away from ninety degrees [note: `pen.js`].
- **An edit that replaces a shape by an approximation**: the browser's boolean union,
  subtract, intersect and combine keep curves where one outline contains or misses the
  other, but on a partial overlap "the curves flatten" to 12 samples per curve; the first
  shape takes the result outline and the second shape is deleted, in one transaction [note +
  code: `booleans.js`, `chrome.js`]. The flattened outline is what is stored. Fault P8-589
  (closed): a refused boolean outline still deleted the second shape when sent as two
  requests [note]. Undo is the only way back.
- **IDML import**: `Oval`, `Polygon` and `GraphicLine` become a rectangle over the box of
  their anchor points (control points not read), reported as `ShapeAsRectangle` [code:
  `path_box`, `spread.rs`]; test, in `pubapp-import/src/idml/tests.rs`,
  `what_the_plan_does_not_hold_is_named_where_the_file_declares_it` [test].
- Save, copy: the outline is saved as given [code: `PathWire`]. The browser's duplicate and
  copy furniture send the outline unchanged [code: `duplicateShapeBody`]; see L48 for what
  they leave behind. No save or copy that turns a shape into its approximation was found.

### Newer engine (verity)

- Only rectangles: shapes, frames, pictures and tables are all `Rectangle`s of `Length`
  [code]. "Other shapes, such as a circle ... come later" [note: `chains.rs`]. No curve type
  is stored. A wrap contour is a polygon computed for line placement, not stored [code:
  `WrapContour`].
- **PDF import**: a plain filled, unclipped, unturned rectangle in a known colour becomes a
  shape; a form (which may hold circles or curves) is kept as a **picture made by rendering
  it** (a raster), so its vector form is not in the document [note + code:
  `pdf_import/paint.rs`]. A path painted directly in page content that is not exactly one
  rectangle operator (any move, line or curve) is marked "other" by the reader and becomes no
  graphic at all, neither shape nor picture [code: `pubapp-import/src/pdf/graphics.rs`]; such
  unpaired path paint is reported as "Source decoding omits vector paint" [code:
  `unpaired_paint` in `pdf_import/audit.rs`] (corrected 2026-12-05 by cross-check). Ledger
  P8-775 (open): those pictures are made by an outside program (`pdftocairo`) [note]. Ledger
  P8-774 (open, MUST FIX): text inside a form kept as a picture is lost unnamed when the form
  paints no pixel [note]. The source's own drawing is kept beside the document (L48) and used
  only in a replay export.

## L48. Extra data kept without reading

### Older system (pubapp)

- **Not found on objects.** No field carries importer or add-on data. Every saved struct of the
  document itself (checkpoint, journal and their parts) refuses unknown fields, and since P8-641
  every saved enum arm with a body does too [note + code: `deny_unknown_fields` in each
  `pubapp-doc/src/kinds/*.rs`]. A key stated twice is refused (P8-646, closed) [note].
  - This is not so for files kept apart from the document (corrected 2026-12-10 by cross-check)
    [code]. The library file of styles and colours is read as a general tree. The fonts folder's
    list reads past a field it does not know. A named window arrangement in the settings file is
    kept whole, unread. Approval, review, delivery and merge records are read as general trees
    too. Package card 1, L188, says what becomes of an unknown field in the first three.
- The IDML import keeps nothing it does not model: it counts what it drops by kind (`LossKind`
  in `pubapp-import/src/loss.rs`) and the counts go into the import's reply, not onto
  objects [code]. The IDML round-trip proposal is a draft and does not authorise a writer
  [note: `proposals/import-export/VERITY_IDML_ROUND_TRIP_PROPOSAL.md` at HEAD].
- Add-ons: the only plugin folder (`plugins/family-history`) is a separate browser prototype
  that reads its own snapshot format; nothing in `pubapp-doc` stores plugin data [note:
  its `README.md`; code: no "plugin" match in `pubapp-doc/src`].
- Copy is not a document command; the browser's duplicate and copy furniture rebuild a shape
  from its add-command fields, then apply style and picture in follow-up commands [code:
  `duplicateShapeBody`]. Its own list carries fill, stroke, radius, opacity, turn, blend and
  outline; overprint and text wrap are not in it, so a copy is made without them [code]. No
  ledger row for that was found. Fault P8-596 (open): copying furniture with a group of three
  or more shapes stops at the third member and leaves a partial group [note].

### Newer engine (verity)

- **A PDF import keeps a record of the source beside the document, not on the objects**
  [code: `SourceImport` in `verity-package/src/source_import.rs`]. It holds, among other
  things, a copy of PDF objects as a tree of null, bool, number (double), string bytes,
  name, array, dictionary, reference and stream (`PdfFontObject`), kept by object number
  for fonts and graphics; per page, each graphic's address in the content stream, a
  six-double matrix, rectangle clips, fill and kind (rectangle, image or form); and which
  shape or picture each graphic became, by stored id number (unsigned 64-bit) [code:
  `PdfGraphicPlacement`]. It also holds a seal of that shape's or picture's input as
  imported [code]. Saved as JSON inside the package, at most 64 MiB, under package version
  3, and sealed; a changed payload is refused [code: `verity-package/src/lib.rs`].
  - That check finds a change only if the seals were not made again (corrected 2026-12-10 by
    cross-check) [code]. The payload's seal stands beside it and in the manifest, and the manifest
    has a seal of its own. No secret key is in any of them. With all three made again, a changed
    payload opens if it still parses and passes its own validity check.
  - An unknown field is refused in the outer levels only. In the inner ones it is dropped without
    a word and is gone at the next save (package card 1, L188).
- **Save**: survives save and reopen; test
  `retained_source_import_is_self_contained_and_a_changed_payload_is_refused`
  (`verity-package/src/tests.rs`) [test].
- **Edit**: the record is not changed by an edit, but a shape or picture whose input no
  longer seals to the imported seal stops being drawn from the source graphic [note + code].
  Held by the `shape_seal_tests` and `picture_seal_tests` modules in
  `verity-shell/src/native/source_import.rs`, for example
  `a_shape_moved_one_unit_right_seals_apart` and `an_untouched_shape_seals_as_it_did` [test].
  No code was found that removes a record entry when its shape is edited or deleted
  (searched `verity-shell/src`, `verity-package/src`).
- **Export**: in a replay export the source's PDF operators, fonts and streams are copied
  back out for untouched items; in a normal export everything is written from Verity's own
  data, and the record still decides paint order [note: `pdf_export.rs` `write`].
- **Copy**: no copy action exists in `Action` [code], so not found.
- **Faults that dropped it**: none found in the ledger for the record itself. Faults about
  what the import never kept: P8-774 and P8-775 (L47).
- Add-on (plugin) data on objects: **not found** in `verity-*/src`.
