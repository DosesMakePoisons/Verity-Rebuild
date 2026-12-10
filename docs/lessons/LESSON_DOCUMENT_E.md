# Lesson card E: the structure, and what counted as broken

Date: 2026-12-04

Seer card for the Verity rebuild, Document part. Facts only; no design advice.

Repository read: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. No worktree, other
branch or the rebuild repository was read.

## What I read

- Newer engine: `verity-engine/src/project.rs` (Project, Docket, Page, ProjectError, Breach,
  Project::check), `chains.rs` (Rectangle, TextFrame, Chain, HeldText, ChainStore, ChainError,
  ChainBreach, FrameDeleted, PageDeleted, TextAfter), `ids.rs` (IdMaker, IdError),
  `shapes.rs`, `pictures.rs` (outline), `tables.rs` (TablePlacement, TableEdit, TableError),
  `action.rs` (the action list and what DeletePage reports).
- `verity-journal/src/replay.rs` (ReplayStop); `verity-package/src/lib.rs` (open, decode,
  the replay on open); `verity-corpus/src/runner.rs` (the one caller of Project::check).
- Tests: `verity-engine/tests/project.rs`, `tests/chains.rs`, `tests/actions.rs`, the unit
  tests inside `project.rs` and `chains.rs`; `verity-journal/tests/forged.rs`;
  `verity-package/src/tests.rs` (names only).
- Older system: `pubapp-doc/src/model.rs` (Publication, Page, Frame, Chain, Story),
  `model/sections.rs` (EditorialSection), `model/shape.rs` (Shape), `model/publication_read.rs`
  (painted_page_order), `model/publication_write.rs` (rect_leaves_page), `ids.rs` (IdMinter,
  IdCounters), `command/commands/` (delete_page, set_page_parent, add_page, delete_frame,
  delete_chain, set_chain_frames, place_story, delete_story, set_frame_bounds,
  set_shape_geometry, add_shape, set_shape_rotation, set_page_geometry), `command/service.rs`
  (slots_for, transaction ceiling), `kinds/pages.rs` (the page reader),
  `persistence/refusal.rs` (RestoreRefusal list).
- `pubapp-vocabulary/src/frame.rs` (FrameSlot, FrameSlotId, FrameRect, FrameChain,
  MAX_PAGE_EDGE_PT, MAX_COLUMNS); `pubapp-harness/src/wire.rs` (MAX_CHAIN_PAGES);
  `pubapp-harness/web/frame-drag.js` and `web/panels/properties.js` (header comments).
- Importer: `pubapp-import/src/idml/spread.rs` (page_for), `idml/apply.rs` (the trim to the
  page), `loss.rs` (MasterSpreads, FacingPages, ItemOnPasteboard, BleedTrimmed).
- Tests: `pubapp-doc/tests/uses.rs`, `history.rs`, `model.rs`, `link_flow.rs`,
  `persistence.rs`, `apparatus.rs`, `template.rs`; `pubapp-import/src/idml/tests.rs`.
- Notes: `docs/SYSTEM_ARCHITECTURE.md` (crate table); `PUBAPP_OPEN_FINDINGS.md` rows P8-15,
  P8-189, P8-274, P8-354, P8-432, P8-438, P8-563 and a grep of every row for orphan,
  dangling, parent, spread, homeless, off the page and duplicate id; workspace `Cargo.toml`
  profiles.

This card holds no old code.

Sources: [code] read from code; [test] read from a test; [note] read from a comment, a doc,
a ledger row or a commit message.

Old words, given once:
- Newer engine: "project" is the whole document. "Docket" is its own word there: a named group
  of pages, with the text and chains that belong to it [code]. "Chain" is the ordered list of
  text frames one text flows through [code]. "Docket text" (held as HeldText) is that text.
  "Text without a home" (in code "homeless") is a docket text with no chain [code].
  "Master docket" is the docket a project starts with; it is NOT a master page [code].
- Older system: "publication" is the whole document [code]. "Story" is the text, "chain" is
  an ordered run of frames with at most one story placed into it [code]. "Section"
  (EditorialSection) is an editorial grouping that names stories and pages [code].
  "Parent page" is the repeated page; a page that uses one "wears" it [code].

## L36. Levels from the document down to one object

### Newer engine (verity-engine)

- Project [code]. Holds, each as a list in the order made: the dockets, every page (the
  list of pages IS the page order), every text frame, chain and docket text (one store),
  pictures, shapes, swatches, tables, print settings, and the id maker. It names its master
  docket by id. List lengths are the platform word (64-bit on this machine) [code].
- Docket [code]. Holds only its id and its name. It lists no pages: each page names its
  docket, and the pages of a docket are found by reading the page order; they need not stand
  together in it [code, note]. Chains, docket texts, swatches, tables, pictures and shapes
  each name their docket; the docket does not list them [code].
  - Name: at most 200 characters after trimming (NAME_LIMIT); a longer name is an error
    (NameTooLong) [code]. Test: `a_docket_name_over_the_limit_is_caught` and
    `a_docket_name_at_the_limit_is_sound` (unit tests in project.rs) [test].
  - Default numbers ("Docket N") are an unsigned 64-bit count that is only raised; when it
    can rise no further the add is an error (DefaultNumbersUsedUp) [code]. Test:
    `an_unnamed_docket_past_the_last_default_number_is_refused` [test].
  - The master docket is never deleted (MasterDocket error) [code].
- Page [code]. Holds its id, its docket, a width and a height (exact lengths, see card A).
  Each must be more than nothing (SizeNotPositive error). A page lists none of its objects;
  every object names its page [code]. "A page belongs to exactly one docket" is marked as
  tech debt to revisit [note]. No action moves a page to another docket [code: action list].
  - Place in the page order is a platform-word index; a place past the end is an error
    (PlaceOutOfRange) [code]. Tests: `a_page_is_not_moved_past_the_last_place`,
    `the_only_page_is_not_moved_past_its_place` (tests/project.rs) [test].
- Objects on a page [code]: a text frame (page, rectangle, chain), a picture (page, docket),
  a shape (page, docket), a table (docket, and an optional placement of page, x, y). A frame
  is always in exactly one chain; a lone frame is a chain of one [code].
- Ids: each kind has its own unsigned 64-bit counter in the IdMaker, starting at 1; the
  largest id is 9,007,199,254,740,992 (2^53, LARGEST_STORED). At the limit: error
  (IdError::Exhausted); never wrapped, never a panic [code, note]. Card F owns ids.
- Tables: at most 65,536 cells (MAX_CELLS), error InvalidGrid; a new table's row count is an
  unsigned 16-bit number [code].

Did a docket stand between document and page? Yes, in the newer engine: the docket, which
owned the text and chains of its pages; but it was a label each page pointed to, not a
container holding pages [code].

### Older system (pubapp-doc)

- Publication [code]. Holds keyed maps of pages, frames, chains, stories (keyed by the
  story's text id), shapes, containers, layers, sections, styles, swatches, templates and
  more; a separate page order (a list of page ids); and, per page, a list of the page's items
  in stacking order (shape_orders). Only the command service changes it [code, note].
  - Revision count: at its limit, error (RevisionExhausted) [code].
- Section (EditorialSection) [code]: optional, between document and page. It holds a list of
  story ids and a list of allocated page ids (pointers only), a page budget (optional
  unsigned 32-bit target, minimum, maximum) and a starting side. A page may be allocated to
  more than one section ("section allocation is not exclusive", DC-124) [note: model.rs].
  It is not a container of pages and pages do not name it [code].
- Page [code]. Holds its id, width and height in points (snapped to the layout grid), four
  margins, an optional parent page, and an optional numbering restart. A page lists no
  frames; frames and shapes name their page, and the page's stacking list is held by the
  publication keyed by page [code].
  - Page edge limit: 10,000 points (MAX_PAGE_EDGE_PT); above it, error [code].
  - Page order: a list; an insert place past the end is an error (PositionOutOfRange) [code].
- Frame [code]: page, column count (unsigned 32-bit; 1 to 6, MAX_COLUMNS, else error),
  gutter, and optional bounds (absent means the page's text area).
- Chain [code]: a list of frame ids and an optional placed story. Story [code]: name, a list
  of blocks, typography.
- Shape [code]: page and rectangle (plus paint). Containers (groups) and layers are covered by
  card G.
- Ids [code]: unsigned 32-bit counters per kind in IdMinter. Pages, frames, chains, shapes and
  most kinds are raised by plain addition with no check. The workspace release profile does
  not turn overflow checks on, so in a release build the count wraps; in a debug build it
  panics [code: ids.rs, Cargo.toml]. Only the transaction counter is ever checked, and only
  where undo or redo mints a reversal, a prepared asset edit opens its group, or a rescue
  restore mints a group; opening an ordinary transaction (begin_transaction) still adds one
  with no check (door card 3; corrected 2026-12-05 by cross-check) (error; P8-767; test
  `p8_767_exhausted_reversals_preserve_the_minter_and_service_state` in command/service.rs)
  [code, test]. No test reaches the page or frame limit
  [not found in pubapp-doc/tests or src].
- Chain length: the harness geometry route refuses more than 200 pages (MAX_CHAIN_PAGES),
  error; FrameChain itself has no length limit [code, note]. A frame's slot ordinal is its
  place in the chain turned into an unsigned 32-bit number by plain conversion (it would
  wrap); no test reaches it [code: service.rs slots_for].

## L37. Where text that runs over several pages was kept, and frame order

### Newer engine

- Above the pages: the docket owns the text. Each chain names one docket text and the text
  names its chain back [code, note: chains.rs header].
- Frame order is the chain's own list of frame ids, first to last, "in the order a person
  gave it; it need not follow the page order" [code, note]. Moving a page in the page order
  changes nothing in any chain [code].
- Every frame of a chain sits on a page of the chain's docket; a join across dockets is
  refused (DocketsDiffer), and so is giving a homeless text a frame on another docket's page
  (PageInOtherDocket) [code].
- Deleting a frame: the chain closes up round the gap and keeps its other frames in order.
  If it was the chain's last frame the chain goes; its text becomes text without a home if it
  holds a letter, or is removed if empty (TextAfter: InChain, Homeless, RemovedEmpty) [code].
  Test cases: `frame_report` in tests/chains.rs [test].
- Deleting a page: every frame on it is deleted as above; the owner's ruling is "the frames
  go with the page and the text stays" [note]. The report (PageDeleted) lists the frames and,
  per chain touched, its text and what became of it [code]. Tests: `page_report` cases and
  `a_chain_reaching_past_a_deleted_page_keeps_its_other_frames_in_order` (tests/chains.rs)
  [test].
- Reordering: MoveFrameInChain moves one frame within its own chain; a place past the last
  is an error (FramePlaceOutOfRange) [code]. Join and split exist; join is marked a
  prototype [note].
- A frame never moves to another page: PlaceTextFrame changes only its rectangle [code].
- The engine never throws words away on its own; only DiscardHomelessText does, and a docket
  holding homeless text cannot be deleted (DocketHoldsHomelessText) [code, note].

### Older system

- Above the pages: the story is held by the publication; a chain points to it (placed story)
  [code].
- Frame order is the chain's list of frame ids; "Slot ordinal is this order. There is no
  second representation of it" [note]. It is kept apart from the page order, so moving a page
  (SetPageOrder) leaves chains as they were [code].
- A frame may be in at most one chain, once (refused: FrameHeldByAnotherChain,
  ChainRepeatsAFrame). Before Phase 16 slice 4 both were accepted [note]. Tests:
  `a_frame_two_chains_both_want_is_refused_by_name`,
  `a_chain_that_names_one_frame_twice_is_refused_by_name` (tests/model.rs) [test].
- A chain may not mix bounded frames and page-area frames (refused) [code].
- No cascades. Deleting a frame that is in a chain is refused (FrameIsChained); deleting a
  page that hosts any frame is refused (PageHostsFrame); a person first takes the frame out
  of the chain by SetChainFrames, then deletes it [code]. Test:
  `removing_a_page_that_hosts_a_chained_frame_is_refused_until_the_chain_lets_go_of_it`
  (tests/link_flow.rs) [test]. The story is untouched by all of this [code].
- Deleting a chain is refused while it holds frames or a story; deleting a story is refused
  while it is placed, holds blocks, is in a section, is a note body (P8-432) or is named by a
  generated list (P8-354) [code].
- No refusal was found for placing one story into two chains: PlaceStory checks only that
  the chain and story exist, and readers take the first chain found holding the story
  [code: place_story.rs, delete_story.rs, service.rs]. Not found as a ledger row.

## L38. A page whose contents repeat on other pages

### Newer engine

- **not found.** Searched verity-engine, verity-journal, verity-package, verity-layout and
  verity-placer for master, parent page, spread and facing; nothing. Its "master docket" is
  the first docket, not a repeated page [code].

### Older system

- Yes: the parent page. Any ordinary page can be a parent; a page points to it by holding its
  page id in its parent field (absent means standing alone) [code].
- One level only. SetPageParent refuses: a missing page, a page as its own parent
  (PageIsItsOwnParent), a parent that itself wears one (ParentWearsAParent), and dressing a
  page that is already worn by another (PageIsWornAsAParent). So a parent cannot point to
  another parent [code]. Test:
  `a_page_wearing_a_parent_holds_the_parent_until_it_is_taken_off` (tests/uses.rs) [test].
- What repeats: only the parent's shapes, painted beneath the wearer's own, and hidden-layer
  items are skipped; text frames are never lent [code: painted_page_order, note]. Test:
  `the_frozen_parent_lends_furniture_only_to_its_wearers` (tests/multipage_fixture.rs) [test].
- Changing or hiding one repeated thing on one wearing page: **not found.** No command does
  it (the Command list has no such variant); hiding a layer hides it on every page [code].
- Deleting a parent: refused while any page wears it (PageIsWornAsAParent), so no page is
  left pointing at nothing; it can be deleted once every wearer is taken off [code, test as
  above]. On opening, a page wearing a missing parent, or a parent that wears one, is
  refused (PageParentMissing, PageParentWearsAParent, PageWornAsParentAndWearsOne) [code].
  Test (tests/uses.rs):
  `a_checkpoint_whose_page_wears_a_missing_or_a_wearing_parent_is_refused_by_the_reader`
  [test].
- Parents have no side: no verso or recto master. Ledger P8-563 (SHOULD FIX, open): "A
  document has no facing pages: no master for a verso and a recto" [note].
- Import: IDML master spreads are not read, reported as a loss (MasterSpreads) [code].

## L39. Objects larger than the page, off it, or across the fold

### Newer engine

- Kept. A text frame's corner may be below nothing or past the page edge, partly or wholly
  off its page; this is marked as tech debt to revisit [code, note]. The only rule is width
  and height more than nothing. Test: `a_frame_off_its_page_is_sound` (unit test in
  chains.rs) [test].
- A shape is checked only for size and for far edges a length can hold; nothing ties it to
  the page edge [code]. A rotated picture is refused only past the length range
  (InvalidPictureRotation) [code].
- No spread or fold exists; pages stand in one order and nothing pairs them [code, as L38].
- Moving to the next page: frames, pictures and shapes keep their page for life (their edits
  change only place, size or fill) [code]. A table is the one object that can change page:
  TableEdit::Place stores a new page, x and y, refused if the page is in another docket
  (WrongDocket) [code].
- When a page is deleted, its pictures and shapes are removed with it and its tables lose
  their placement [code]. The DeletePage report lists pictures, their assets and tables but
  not shapes [code: action.rs].

### Older system

- Refused. A frame's bounds or a shape's rectangle must start at zero or more and end inside
  its page: BoundsOutsidePage, ShapeOutsidePage at the command; FrameBoundsLeavePage,
  ShapeBoundsLeavePage on opening [code]. Shrinking a page so a frame or shape would leave it
  is refused too [code: set_page_geometry]. Test:
  `a_page_cannot_shrink_out_from_under_a_bounded_frames_rect` (tests/model.rs) [test].
- SetShapeRotation's checks hold no page-edge test, so a turned shape's corners are not
  judged against the page [code].
- A canvas drag: the browser stops the origin at the page's left and top edge; past the right
  or bottom it posts and the document refuses. A drag never changes the page [note:
  frame-drag.js]. No command changes a frame's or shape's page [code: Command list].
- No spread and no fold: the model has no spread type; facing pages are not carried [code,
  note P8-563]. Each object names exactly one page.
- Import (IDML): an item is given to the page holding its centre, else the page it overlaps
  most; an item on no page is dropped as a loss (ItemOnPasteboard); the rest is cut to the
  page and the cut named (BleedTrimmed); if under 4 pt is left it is refused
  (NothingLeftAfterTrim). Facing pages are carried single-sided, as a loss [code]. Tests:
  `an_item_off_every_page_is_dropped_as_pasteboard`,
  `a_zero_area_rule_lands_on_the_page_it_is_drawn_across` (idml/tests.rs) [test].

## L40. Which stored states counted as broken

### Newer engine

When: every public change checks every rule first, so a refused change leaves the project as
it was [note: project.rs header]. Project::check exists "for a project whose state came from
somewhere else" [note]. Opening a package replays the sealed records through the same checked
functions; a refused record stops the open (ReplayStop::RefusedOnReplay, PackageError::Replay)
[code]. Project::check is not called on open; its one non-test caller is the corpus runner,
whose comment says no test can show the check is made [code, note]. Tests:
`replay_stops_at_an_action_refused_now` (verity-journal/tests/forged.rs),
`broken_records_and_missing_parts_are_refused` (verity-package/src/tests.rs) [test].

- Object on no page: a frame on a missing page is a breach (FrameOnMissingPage); stopped at
  the change because deleting a page deletes its frames [code]. Test:
  `a_text_frame_on_a_page_gone_from_the_order_is_caught` [test]. A picture or table on a page
  of another docket or a missing page is a breach (InvalidPicture, InvalidTable) [code].
  Shapes: Breach::InvalidShape is declared but Project::check never examines shapes, so a
  shape on a missing page would pass the check [code]. No ledger row found.
- Pointer to a gone thing: a page naming a missing docket (MissingDocket); chain, frame and
  text pointing at each other wrongly or at missing ones (FrameInMissingChain,
  ListsMissingFrame, ChainTextMissing, TextInMissingChain, TextNotNamedBack and others)
  [code]. Stopped at the change: a docket holding pages, homeless text or tables cannot be
  deleted [code]. Tests: unit tests in chains.rs such as
  `a_chain_listing_a_missing_frame_is_caught`, `a_text_naming_a_missing_chain_is_caught`;
  `a_docket_holding_a_page_is_not_deleted` (tests/project.rs) [test].
- Two things with one name: repeated docket, page, frame, chain, text ids are breaches;
  two dockets showing one name (SharedName) or a typed name equal to a kept default
  (ReservedName) [code]. Stopped at the change by NameTaken; swatch names unique within a
  docket (SwatchNameInUse) [code]. Tests: `a_repeated_page_is_caught`,
  `a_pair_of_dockets_typed_alike_is_caught` (unit tests in project.rs) [test].
- Text with no frame: allowed, listed as text without a home; it cannot be edited until it
  has a frame (Homeless error). An EMPTY homeless text is a breach (EmptyHomelessText) [code].
  Test: `an_empty_text_without_a_home_is_caught` [test].
- Ledger: no row found for the newer engine's structure (grep of rows P8-700 to P8-782 for
  docket, page, frame, chain, shape, table, picture).

### Older system

When: commands refuse ("no cascades": a referenced thing is not deleted) [code, note]; the
checkpoint reader refuses a bad file by name on opening (RestoreRefusal) [code].

- Object on no page: refused at the change (PageHostsFrame, PageHostsShape,
  PageAllocatedToSection on DeletePage) and on opening (FramePageMissing, ShapePageMissing,
  ChainFramePageMissing) [code]. Test: `each_cascade_refusal_names_its_own_reason`
  (tests/history.rs) [test].
- Pointer to a gone thing:
  - P8-274 (MUST FIX, closed `da7c93d`): deleting a shape or frame left it a member of its
    layer; found later as a fault, at the save door; fixed at the removers. Test:
    `a_deleted_layer_member_leaves_no_membership_for_the_reader_to_refuse`
    (tests/persistence.rs) [note, test].
  - P8-432 (open in the sweep [note: ledger_sweep.py]): a note-body story could be deleted
    under a surviving marker; found later; now refused at the change (StoryIsNoteBody). Test:
    `a_note_body_story_cannot_be_deleted_beneath_its_marker` (tests/apparatus.rs) [note].
  - P8-354 (closed 2026-11-13): a generated list naming missing stories or blocks; the
    reader admits it on purpose and readers treat the missing part as cleared, while
    commands refuse to make it. Test:
    `a_package_whose_list_names_a_deleted_block_opens_and_every_reader_treats_it_as_cleared`
    [note].
  - P8-15 (closed): a story keeps the id of a deleted template on purpose, since it holds a
    copy; ids are never reused. Test:
    `deleting_a_template_does_not_disturb_a_story_already_designed_by_it`
    (tests/template.rs) [note, test].
  - On opening: ChainFrameMissing, ChainStoryMissing, PageParentMissing, SectionPageMissing,
    ShapeOrderFrameMissing and others [code].
- Two things with one name: duplicate or zero ids refused on opening (PageIdDuplicateOrZero,
  FrameIdDuplicateOrZero, ChainIdDuplicateOrZero, StoryIdDuplicate, ShapeIdDuplicateOrZero)
  [code]; a frame in two chains refused at the change (see L37). Block ids are unique only
  within a story; P8-438 (MUST FIX, closed 2026-09-18) was two stories sharing a block id
  merging into one element at the PDF export, found later as a fault. Tests:
  `two_stories_sharing_a_block_id_keep_their_own_text_role_and_element` [note]. Swatches,
  templates and styles may share a label by design, being keyed by id [note: model.rs].
- Text with no frame: allowed. A story need not be placed; a chain may hold a story and no
  frames; neither is refused [code]. Words past the chain's end are reported as overset, not
  refused [note: P8-189].
