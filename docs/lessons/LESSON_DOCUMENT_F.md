# Lesson card F: identity, names and links

Date: 2026-12-04

Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. No worktree or other
branch was read.

## What I read

- Older system, ids: `pubapp-vocabulary/src/ids.rs`, `identity.rs`, `fonts.rs` (face id),
  `frame.rs` (`FrameSlotId`), `content.rs` (`CellPlace`); `pubapp-doc/src/ids.rs` (the minter).
- Older system, model and commands: `pubapp-doc/src/model/style.rs`, `model/shape.rs`,
  `placement.rs` (figure intent), `mark.rs`, `mark/anchor.rs`, `registry.rs` (assets);
  commands `add_page`, `delete_page`, `insert_block`, `delete_block`, `declare_style`,
  `delete_style`, `mint_container`, `release_child`, `delete_container`, `create_variant`,
  `link_figure_caption` under `pubapp-doc/src/command/commands/`; `command/list_id_tests.rs`;
  `persistence/refusal.rs` (restore refusals).
- Older system, callers that make ids: `pubapp-harness/web/workspaces/write.js`,
  `pubapp-harness/web/shapes.js`, `pubapp-harness/src/gesture_routes.rs`
  (`unnamed_block_id`), `pubapp-harness/src/routes/assets.rs`, `pubapp-harness/src/pdf_text.rs`
  (`table_headers`), `pubapp-import/src/docx.rs`, `idml/apply.rs`.
- Older system, tests: `pubapp-doc/tests/identities.rs`, `tests/links.rs`, `tests/anchors.rs`,
  `tests/apparatus.rs`, `tests/registry.rs`, `tests/p6.rs`; `pubapp-harness/src/tests.rs`,
  `src/tests/shared_block_id.rs`; `pubapp-import/src/idml/tests.rs`;
  `pubapp-validation/tests/font_registry.rs` (names only).
- Newer engine: `verity-engine/src/ids.rs`, `project.rs`, `action.rs`, `chains.rs`,
  `tables.rs`, `shapes.rs`, `pictures.rs`, `colour.rs`, `docket_text.rs`;
  `verity-journal/src/history.rs`, `replay.rs`, `seal_form.rs`; `verity-package/src/lib.rs`,
  `pictures.rs`; `verity-shell/src/lib.rs`, `pdf_import.rs`. Test names in
  `verity-engine/tests/ids.rs`, `tests/project.rs`, `verity-journal/tests/history.rs`,
  `verity-package/src/tests.rs`.
- Ledger `PUBAPP_OPEN_FINDINGS.md`, rows P8-54, P8-195, P8-241, P8-277, P8-280, P8-329,
  P8-341, P8-354, P8-415, P8-432, P8-438, P8-441, P8-456, P8-559, P8-582, P8-583, P8-584,
  P8-595, P8-596, P8-712, P8-721, P8-767, P8-770.

This card holds no old code.

Sources legend: [code] read from code; [test] read from a test or its name; [note] read from
a comment, document, ledger row or commit message. "Older system" means the `pubapp-*`
crates; "newer engine" means the `verity-*` crates.

Old words used below, given once:
- Older system "publication": the whole document. "story": the text that runs through a
  run of frames. "chain": the ordered run of frames a story flows through. "container": a
  group ("Group is not a second kind -- it is a container whose layout is absent") [note].
  "figure": a block of a story that holds a picture. "block": one paragraph-like unit of a
  story. "swatch": a named colour.
- Newer engine "docket": a named group of pages, the guide's docket [code]. "docket text":
  the text that runs through a chain [code]. "text frame": a frame [code].

## L41. How each kind of thing was told from others of its kind

### Older system: the minter

- One minter, `IdMinter`, held by the publication's command service, makes every counted
  id; "nothing else may mint" [note, `pubapp-doc/src/ids.rs`]. Nineteen kinds, each with its
  own counter, each an unsigned 32-bit number: publication, page, frame, chain, command,
  transaction, template, swatch, shape, object style, gradient, constraint, container,
  variant, section, layer, lesson, term, class section [code].
- A counter starts at 0; the first id of a kind is 1; each mint adds one [code]. No clock,
  no randomness and no hash of content are used, so two minters driven alike agree [note,
  test `two_minters_driven_alike_agree`].
- Unique across: one kind within one publication. Kinds do not share a counter, so page 1
  and frame 1 both exist [test `kinds_do_not_share_a_counter`].
- Written form ("wire name"): the kind's word, a hyphen, the number padded to four digits,
  for example a page shows as the word `page` and four digits [code, test
  `a_wire_name_is_stable_and_padded`].
- At the limit: the add of one on a 32-bit counter. Debug builds (how the tests run):
  **panic**. P8-767 reproduced a panic "attempt to add with overflow" in the transaction
  counter when a journal's transaction id was the 32-bit maximum [note]. At a934f718a the
  command service checks the transaction counter, and refuses at the maximum, only where
  an undo or redo mints a reversal, where a prepared asset edit opens its group, and where a
  rescue restore mints a new group (mint_rescue_transaction, called from
  persistence/rescue_file.rs; corrected 2026-12-05 by cross-check); opening an ordinary
  transaction (begin_transaction) still adds one with no check, and the other kinds stay
  unchecked (corrected 2026-12-05 after door card 3)
  [code: command/service.rs, ids.rs; test
  `p8_767_exhausted_reversals_preserve_the_minter_and_service_state`]. Release builds:
  **wrapped**, inferred and not run [note, P8-54]. No workspace setting for overflow checks
  was found [code: grep of every `Cargo.toml`].
- Each command records the ids it minted; replay reads the recorded id and never mints
  [note, `ids.rs`; code, `add_page` takes a restored id before minting].

### Older system, by kind

- **Page**: `PageId`, counter, 32 bits, minted by `IdMinter`; "independent of its position
  in the page order" [note]. A page's place is a separate list, the page order [code].
  Composed pages also carry a position, `PageIndex`, an unsigned machine word (64 bits here),
  0-based, "page within a composed story" [code, `pubapp-vocabulary/src/ids.rs`].
- **Frame**: `FrameId`, counter, 32 bits, "independent of the chain it belongs to" [note].
  Inside the composition boundary a frame is also `FrameSlotId`, an unsigned 32-bit
  ordinal: "Position of a frame in its chain. Ordinal, and therefore an ordering" [note].
  The chain constructor renumbers it: a slot arriving as a page ordinal leaves as a run
  ordinal [note, `frame.rs`]. It is made by casting a list length to 32 bits [code]; at the
  limit that cast **wraps** (not reachable in practice; not tested) [code].
- **Group**: `ContainerId`, counter, 32 bits [code]. Members are shapes or other containers
  on the same page [code, `errors.rs`; note].
- **Shape**: `ShapeId`, counter, 32 bits; identity "independent of the shape's z-position,
  which the page's shape order carries" [note].
- **Table cell**: no id of its own kind. A cell is a block (a `BlockId`, below) that carries
  a `CellPlace`: row and column, each an unsigned 16-bit number counted from 1, bound 1 to
  1,000, plus an optional scope (row header or column header) [code, `content.rs`]. A
  place outside the bound is an **error** at construction [code]. A table is a run of
  consecutive cell blocks in a story [code, `table_headers` in `pdf_text.rs`].
- **Block**: `BlockId`, a string, ASCII letters, digits and `- _ . :`, 1 to 128 bytes;
  empty, too long or another character is an **error** [code, `MAX_ID_LEN`]. Its doc says it
  is "Derived by the application from (source path, index)" [note]; the code that makes one
  varies by door:
  - the browser's Add block button: a random UUID from the browser (`crypto.randomUUID`),
    128 bits written as 36 characters [code, `write.js`];
  - the DOCX, IDML, PDF and OCR importers: the letter `b`, a hyphen and the block's
    one-based place in its imported story [code];
  - the placing gesture: a stem, then `-r` and the publication revision, stepping past an
    id a generated list names by adding `-1`, `-2` [code, `unnamed_block_id`];
  - the Fountain import: a place number and eight hex characters of a BLAKE3 digest of the
    block's text [code, `routes/assets.rs`].
  Unique across: one story only. A second block with the same id in the same story is an
  **error** (`DuplicateBlock`) [code]; the same id in two stories is accepted [note, P8-438].
- **Story**: `StoryId`, a string under the same alphabet and 128-byte bound [code]. Made by
  the caller of the add-story command; importers take the first free `idml-` or `docx-`
  spelling followed by a number [code, `docx.rs`; note, P8-195]. Unique across: the
  publication (`DuplicateStory`) [code].
- **Style**: `StyleId`, a string under the same rules, which is also the style's key, for
  example `body` [code]. It is a name chosen by whoever declares the style; the shown name
  is a separate `label` [code, `model/style.rs`]. Unique across: the publication's style map
  [code]. Object styles are different: `ObjectStyleId`, counter, 32 bits, "independent of
  the name" [note].
- **Swatch, layer, section, gradient, class section, lesson, term**: counters, 32 bits, each
  doc saying identity is independent of the name [note].
- **Asset**: `AssetId`, a string `asset-` plus a four-digit-padded ordinal, minted by the
  asset registry's own counter (`next_ordinal`, unsigned 32 bits, starting at 1), not by
  `IdMinter` [code, `registry.rs`]. Unique across: one registry, that is one publication's
  package [note]. Beside it, `AssetDigest`: the text `blake3-` and the first 32 hex
  characters of a BLAKE3 hash of the bytes, so 128 bits of fingerprint [code]. A second
  import of the same bytes returns the existing id and mints none [code, `import_bytes`]. A
  placeholder's digest is taken over a declaration that includes its id, so two placeholders
  of one size are two assets [code]. Mint at the limit: **panic** in debug at the add [note,
  P8-54 residue]; a restored manifest naming the ceiling ordinal is an **error** [test
  `a_manifest_id_at_the_counters_ceiling_is_refused_not_overflowed`].
- **Font face**: `FontFaceId`, 64 bits: the first 8 bytes of a BLAKE3 hash over a fixed
  tag, the face's index in its file, the file length and the file bytes; the family name is
  deliberately not an input [code, `fonts.rs`]. Unique across: all bytes everywhere, so the
  same file under two family folders is one face [note, P8-280].
- **Content hashes**: `Hash`, 256 bits, "One type for every hash the boundary reports" [code].
- **Revision**: unsigned 64 bits, at the limit **stopped at the limit** (saturates) [code,
  test `revision_saturates_rather_than_wrapping`].
- **Command and transaction**: counters, 32 bits; the command id is the journal's
  deduplication key [note].
- **Apparatus mark** (note anchor, index term, link): no id; keyed by story, block and a byte
  offset (unsigned machine word) into the block's text [note, `mark.rs`].

### Newer engine

- One maker, `IdMaker`, makes every counted id [note, `verity-engine/src/ids.rs`]. Kinds:
  docket, page, chain, docket text, asset, swatch, table, table row, table column, text
  frame, picture, shape [code]. Each id is its own type holding an unsigned 64-bit number;
  outside code cannot build one from a bare number [code; compile-fail doc tests]. The three
  on-page kinds (text frame, picture, shape) also wrap into one `ObjectId`, where equal
  numbers of different kinds are different objects [code].
- Each kind has its own counter, starting at 0, first id 1; nought is never handed out; no
  clock and no chance [note]. Unique across: one kind within one project [code].
- Limit: `LARGEST_STORED`, 2 to the 53rd (the largest whole number a double keeps exact)
  [code]. At the limit: **error** (`Exhausted`), never wrapped and never a panic [code, tests
  such as `the_asset_count_refuses_at_its_limit`, `the_last_page_id_below_the_limit_is_handed_out`].
  A refused action moves no counter [note; test
  `a_refused_shape_changes_nothing_and_uses_up_no_id`].
- Reading back: nought or a number above the limit is an **error** (`Zero`, `OutOfRange`)
  [code].
- **Project**: `ProjectId`, 128 bits, not counted: bytes handed in when a project is made;
  all-zero bytes are an **error** [code]. The PDF import door makes them from the shell's
  session-token function, which hashes the clock and process id under the standard
  library's random hasher state [code, `pdf_import.rs`, `lib.rs`]. No other non-test
  creation site was found in `verity-shell/src` [code: grep].
- **Page**: `PageId`, counter. Its place is its index in the project's single page order;
  the page records its docket, and a docket's pages are found by reading the order [note,
  `project.rs`].
- **Frame**: `TextFrameId`, counter. Its place in a chain is its index in the chain's frame
  list [code, `chains.rs`].
- **Group**: **not found**. No group kind is in the list of kinds [code, `ids.rs`]; no
  group type in `verity-engine/src` [code: grep for "group"].
- **Table cell**: no id of its own. A cell is named by its row id and column id
  (`TableRowId`, `TableColumnId`, counters) and stored at the column's index inside the
  row's list of cells [code, `tables.rs`]. At most 65,536 cells [code, `MAX_CELLS`].
- **Asset**: `AssetId`, counter; every added picture mints a new picture id and a new
  asset id, even for bytes already held [code, `edit_picture`]. The bytes are stored once
  per fingerprint: a 256-bit BLAKE3 hash (`ImageDigest`) [code, `verity-package/src/pictures.rs`,
  `seal_bytes`].
- **Style**: no named style kind. Text carries marks: the font by its name, colour by a
  `SwatchId` or a legacy colour name [code, `docket_text.rs`]. A swatch's name is unique
  within its docket; a second use is an **error** (`SwatchNameInUse`) [code].
- **Docket name**: a typed name, or a default carrying a number given "at most once in its
  life" [note, `project.rs`].

## L42. What kept its identity, what a copy got, and faults from places in lists

### Move to another page

- Older system: moving a page in the order changes the order, not the page; `PageId` is
  kept [note]. No command that changes the page of a shape, frame or container was found;
  the shape model has a page field and no setter [code: grep of `pubapp-doc/src`]. The
  browser's "copy furniture" rebuilds a page's shapes and groups on another page as new
  adds, so the copies get new ids [note, `shapes.js`].
- Newer engine: `move_page` keeps the page's id, docket and size [code]. A text frame
  "keeps its page and its place in its chain" when moved or resized [note, `place_frame`].
  Shapes and pictures take their page only when added [code]. A table can be placed on
  another page of the same docket and keeps its `TableId`; another docket is an **error**
  (`WrongDocket`) [code].

### Cut and paste

- Older system: **not found** for objects. No cut or paste command for shapes, frames or
  blocks was found [code: grep for paste and clipboard in `pubapp-doc/src`,
  `pubapp-harness/src`, `pubapp-harness/web`]. Pasted text arrives as an ordinary text
  splice carrying no ids [note, `history.rs`]. A picture pasted twice is one asset, by the
  digest [note, `routes/assets.rs`].
- Newer engine: "Cut, copy and paste have no action, since the clipboard is put off" [note,
  `action.rs`]. Marked text inserted as a paste carries marks and no ids [code].

### Rename

- Older system: swatch, layer, section, object style, class section, lesson and term keep
  their counted id through a rename [note]. A style's shown label is changed by declaring
  the same `StyleId` again; the id stays [code, `declare_style`]. No command changes a
  `StyleId`, `BlockId` or `StoryId` [code: command list].
- Newer engine: renaming a docket keeps its `DocketId` [code]. Setting a swatch keeps its
  `SwatchId` [code; test
  `authored_swatches_keep_their_ids_and_channels_through_save_reopen_and_undo`].

### Grouping and ungrouping

- Older system: making a group mints a `ContainerId` and puts it in its first member's slot
  in the page's item list; members keep their `ShapeId` [code, `mint_container`]. Releasing
  a member puts it back into the page's list at a given position, same id [code,
  `release_child`]. Deleting a group is refused while it holds more than one member [code].
- Newer engine: **not found** (no groups).

### Undone delete

- Older system: undo of a page delete re-adds the page under the same `PageId`, through the
  restore list the reversal carries [code, `delete_page` reversal]. Undo of a block delete
  re-inserts the same `BlockId`: "The exact id comes back, not a fresh one" [note,
  `delete_block`]. The minter is never rewound: an undone mint's id stays spent, so a fresh
  publication and one that edited and undid can share a content hash and mint different
  next ids; ruled a property, not a defect [note, P8-584, CLOSED; test
  `undo_restores_content_identity_and_never_rewinds_allocation_identity`]. A deleted frame
  came back on top of its page's stack, not in its old place [note, P8-277, SHOULD FIX].
- Newer engine: undo rebuilds the project from the start, applying the active edits; ids
  made by edits left off are reserved so later edits get their original ids [code,
  `verity-journal/src/history.rs`]. Tests:
  `undo_a_page_deletion_restores_linked_frames_and_marked_text_under_the_same_ids`,
  `new_edits_invalidate_redo_but_keep_ids_allocated_on_the_abandoned_branch` [test].

### Save and reopen

- Older system: a checkpoint carries the counters; the reader refuses a counter below the
  highest id the content holds [note, `ids.rs`; test
  `a_counter_behind_its_entities_is_refused_for_gradients_and_swatches`]. The restore door
  refuses a duplicate or zero page, frame, chain, shape, container, swatch, layer, section
  or gradient id, a duplicate story, a duplicate block within a story, and two marks at one
  byte [code, `persistence/refusal.rs`]. Journal records carry minted ids and replay uses
  them [note]. Test: `a_reopened_package_keeps_the_allocation_identity_its_undone_edits_spent`.
- Newer engine: the package holds the sealed journal; opening replays it [note,
  `verity-package/src/lib.rs`]. Replay stops (`DifferentIds`) if an action makes other ids
  than its record says [code, `replay.rs`]. Tests:
  `a_shape_keeps_its_id_and_rectangle_through_save_reopen_and_undo` [test].

### What a copy got

- Older system: a template minted from a page "copies the design and takes a new identity"
  [note]. A new variant mints a new `VariantId` [code]. Copied furniture gets new ids
  [note]. Importing bytes already held returns the existing `AssetId` [code].
- Newer engine: adding a picture always gets a new picture id and asset id [code]. Splitting
  a chain gives the new part a new chain id and a new text id; joining removes the second
  chain's and text's ids, and split after join is "the exact reverse, though with new ids"
  [note, `chains.rs`].

### Was one identity handed out twice

- Older system:
  - P8-54, CLOSED 2026-08-04: the asset manifest reader let two lines share one id or one
    digest, and a ceiling ordinal would have let the next import mint the same id again.
    Now refused [note]. Test `a_manifest_id_at_the_counters_ceiling_is_refused_not_overflowed`.
  - P8-438, closed 2026-09-18 per its row: two stories each holding block id `b-1` (the
    importers' habit) became one element at the PDF door, with the wrong text, role and
    outline. Repaired by keying on story and block together [note]. Tests
    `two_stories_sharing_a_block_id_keep_their_own_text_role_and_element` and
    `two_stories_figures_sharing_a_block_id_keep_their_own_alt_and_box` in
    `pubapp-harness/src/tests/shared_block_id.rs`.
  - P8-341, open [note: ledger_sweep.py]: figure preflight matched figures by block id alone
    across stories [note].
    Test `a_figure_in_another_story_takes_nothing_from_the_accepted_layout`.
  - P8-195, closed 2026-08-16: imported story ids were minted from the frame's place in its
    own import, so a second import collided and was refused [note]. Test
    `a_second_import_mints_story_ids_the_document_does_not_already_hold`.
  - P8-280, closed 2026-08-16: the same font file in two folders is one face id, so the
    first folder read decided both licences. Now refused [note]. Test
    `one_face_admitted_under_two_disagreeing_declarations_is_refused`.
  - P8-583, CLOSED 2026-10-03: the audit tool re-applied records through the public door,
    which minted ids afresh and disagreed with the open [note].
  - P8-770, SHOULD FIX (repaired, open pending closure evidence): a shape-image rescue took
    different bytes under the same asset id, because the fill and the state hash name the
    asset id without its digest [note].
- Newer engine: none found in the ledger [note: grep of row titles]. Tests pin it:
  `a_deleted_page_id_is_not_handed_out_again`, `a_deleted_docket_id_is_not_handed_out_again`,
  `asset_ids_never_repeat` and the other generated cases [test].

### Things found by their place in a list, and the faults

- P8-241, SHOULD FIX: the browser joined document state by a composed page's index at 16
  sites in six files; one was a write, so on a reordered document a pen stroke made a shape
  on a different page [note]. Tests
  `no_browser_surface_indexes_document_state_by_a_composition_index` and
  `the_two_page_spaces_are_reachably_different` in `pubapp-harness/src/tests.rs`.
- P8-277, SHOULD FIX: a frame's place in its page's stack is not stored by its add, so undo
  of a delete puts it on top [note]. None caught it as its own test; found by a P8-274
  census row [note].
- P8-596, SHOULD FIX: copying a group of three or more adopts members by position
  (`child_at`) against a stale revision and stops at the third [note]. None caught it.
- P8-595, SHOULD FIX: Ungroup worked out a slot from the unflattened item list and sent
  position -1 [note]. The node case passed over it [note].
- P8-195 above: a story id made from a place in the import plan.

## L43. Links: stored, or worked out

### Older system

- **Caption and figure: stored.** The figure's record (keyed by story and block) holds an
  optional caption block id in the same story, set by `LinkFigureCaption` [code,
  `placement.rs`]. A figure cannot be a caption [code]. Deleting the caption block is an
  **error** (`BlockIsCaption`) while the link stands [code, test
  `a_figure_naming_a_caption_block_holds_it_until_the_caption_is_taken_off`]. Deleting the
  figure block removes its record and so the link [code]. P8-456: a generated list could be
  made its own caption [note]. No importer sets a caption link [code: grep of
  `pubapp-import/src`].
- **Reference and what it cites: stored.** A link is a mark at (story, block, byte) with a
  byte extent and a target: an external URI, or an internal story and block [code,
  `mark.rs`]. Deleting a cited block is an **error** (`BlockIsLinkTarget`) naming the citing
  block and byte [code, test `a_block_a_link_points_at_cannot_be_deleted_under_it`]; so is
  deleting a story holding one [test `a_story_holding_a_linked_block_cannot_be_deleted_either`].
  An external URI can dangle and nothing tells [note].
- **Footnote and its place: stored at the anchor, worked out for number and page.** A note
  mark at (story, block, byte) names its body story [code]. The marker's number is
  "derived from document order ... never stored"; no page is stored [note, `mark.rs`].
  Deleting a body story a marker cites is an **error** (`StoryIsNoteBody`) [note, P8-432,
  open [note: ledger_sweep.py]; test
  `a_note_body_story_cannot_be_deleted_beneath_its_marker`]. A note on its marker's page is
  checked from the composed layout [note, P8-329, open: ledger_sweep.py]. P8-559, SHOULD
  FIX: the body frame stays on the page first given when the marker moves [note].
- **Mark ends under edits.** A text splice moves each anchor exactly or destroys it, never
  clamps [code, `mark/anchor.rs`]. Deleting a block takes its marks; undo puts them back
  [note]. A mark naming a missing block makes the checkpoint reader refuse, "so the document
  would go on working while every checkpoint it wrote was discarded" [note, `delete_block`].
  P8-415, closed: formatting a range rebuilt the block with no marks [note; test
  `a_range_can_be_given_a_face_and_carved_back`]. P8-712, SHOULD FIX: a mark in a generated
  list's destination stops the list regenerating [note].
- **Header cell and its rows: worked out.** A header cell stores only its scope; which
  cells it heads is computed from row and column numbers among consecutive cell blocks
  [code, `table_headers`]. P8-441 (no IDTree for those headers) is closed per its row [note].
- **Style links: stored.** A block stores its `StyleId`; a style may store a basis
  `StyleId` and a `SwatchId` colour [code]. Deleting a worn style or a basis is an **error**
  (`StyleIsReferenced`, `StyleIsABasis`) [code].
- **Generated list: stored.** It names source stories and a destination block [note,
  P8-354]. Deleting a destination is an **error**; a restored file naming missing ids was
  admitted, P8-354 SHOULD FIX [note].
- **Page deletion:** an **error** while a frame, shape, section or wearer page refers to it
  [code, `delete_page`].

### Newer engine

- **Caption and figure, reference and citation, footnote:** **not found**. Searched
  `verity-engine/src`, `verity-journal/src`, `verity-package/src` for caption, footnote,
  hyperlink, citation [code: grep]; only test text in `verity-shell/src/pdf_import.rs`.
- **Header cell:** a cell stores a role (data, row header, column header) [code]. No code
  that works out which cells a header heads was found [code: grep for the role names].
- **Stored links that are:** a picture, shape or frame stores its page; a swatch mark
  stores its `SwatchId`; a chain stores its frame list [code]. No swatch delete exists
  [code, `SwatchEdit`]. Deleting a page removes its pictures and shapes, unplaces its
  tables, and deletes its frames; a chain left with no frame goes and its text becomes
  homeless, or is removed if empty [code, `delete_page`, `delete_frame`].
