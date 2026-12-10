Not fully answered: L97 (no read of outer boxes was found in either system, and no displayed page
number was found among the newer engine's answers; see L97 for where I looked).

# Lesson card, door 4: reading

Date: 2026-12-05

Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. No worktree or other
branch was read; no build, test or script was run.

## What I read

- Older system, server side (`pubapp-harness/src`): `http/routing.rs` (dispatch, the
  merge-run pre-check, `RouteClass`, `route_class`, `currency`, `currency_gate`),
  `state.rs` (`recomputed_state`, `p6_state`, `p6_state_without_held_blocks`, the blocks
  token), `app.rs` (`OriginTrust`), `reply.rs` (header), `routes/compose.rs`
  (`PreparedP6Composition`, `is_current`, the stale-result path), `wire/composed.rs`,
  `wire.rs` (`layout_json_held`), `routes/geometry.rs` (header), `routes/export.rs`
  (`built_export_union`, `UnionRefusal`), `gesture_routes.rs` (`p6_collisions_reply`,
  `settle_typing_burst`), `core/mod.rs` and `core/picture.rs` (`ScreenPages`, `ReadRefusal`).
- Older system, document crate: `pubapp-doc/src/command/service.rs` (`publication`,
  `history`, `selection`, `state_hash`), `persistence/mod.rs` (`service`),
  `model.rs` (`Publication` fields), `model/publication_read.rs` (header),
  `command/errors.rs` (the splice boundary refusal).
- Older system, browser window (`pubapp-harness/web`): `p6.js` (`divergence`,
  `projectP6Document`), `engine.js` (the compose scheduler's gate), `paint.js`
  (`utf16ToByte`, `byteToUtf16`), `find.js` (header); test names in `harness.test.mjs`;
  `tools/browser_behaviour.mjs` (the typing-burst case).
- Native window over the older system: `verity-shell/src/native/worker.rs` (header).
- Newer engine: `verity-journal/src/lib.rs` (header), `journal.rs` (`project`);
  `verity-view/src/lib.rs` (header), `difference.rs` (`ViewDifference`);
  `verity-shell/src/native/new_engine.rs` (header, `apply_typing`, `current`, `draw`),
  `showing.rs` (header, `Showing`, `Next`, `stamp`), `typing.rs` (`TypeRequest`,
  `TypeRefusal`), `model.rs` (`accept_showing`, the panel-action check, named tests);
  `verity-witness/src/lib.rs`, `page_diary.rs` (`PageDiary`, `belongs_to`, `compare`,
  `capture_checked_page`, `CaptureError`); `verity-package/src/diary.rs` (`DiaryStatus`,
  `covers`, `compare_diary_pages`); test names in `verity-package/src/tests.rs`.
- Notes: `PUBAPP_OPEN_FINDINGS.md` rows P8-153, P8-241, P8-244, P8-248, P8-249, P8-279,
  P8-316, P8-318, P8-434, P8-466, P8-468, P8-472, P8-474, P8-476, P8-477, P8-488, P8-596,
  P8-647, P8-665, P8-747, F-04; `journal/07-browser-shell-and-sync.md` (read at an older
  commit, `40d3ebf40`, as that page says of itself); `archive/PUBAPP_AUDIT_CORRECTION_RECORD.md`
  (F-04, F-05); `archive/PUBAPP_PHASE6_TEXT.md`; `archive/PUBAPP_PHASE1_CONTRACTS.md`;
  `archive/LOCAL_GIT_PRESERVATION_INVENTORY_2026-09-12.md`; `docs/audit/workers/SWEEP-BROWSER.md`
  (row C12); `tools/BENCH.md`; commit subjects of `452d46c22`, `e984c9092`, `c8ece28df`.
- The ledger sweep output saved for this work (`ledger_sweep_output.txt`).
- Earlier cards: F (L41, L42), I (L53), M (L68, L70).

This card holds no old code.

Sources legend: [code] read from source at the commit; [test] read from a test's name or body;
[note] read from a comment, document, ledger row or commit message. "Older system" means the
`pubapp-*` crates; "browser window" means `pubapp-harness/web`; "newer engine" means the
`verity-*` crates. Ledger status is given as the sweep reports it.

Old words used below, each given once:
- "publication" (older): the whole document. "mirror" (older browser window): the window's
  own copy of the document, kept beside the screen [note: journal page 07].
- "state reply" (older): the whole account of the document the server sends back; its source
  calls it the projection every reply carries [note: `state.rs` header].
- "compose" (older): the request that lays out pages and answers with the laid-out result.
- "revision" (older): a count of accepted document changes, kept by the publication.
- "state hash" (older): a fingerprint of the whole document's content, said by its comment to
  answer "is this the same document" while the revision orders [note: `state.rs`].
- "typing burst" (older): a run of typed splices held open as one group, ended later.
- "showing" (newer, `Showing`): one value holding what the native window shows of the
  project: the view, the placing of every chain's words, the marks, and what the document
  discloses [code]. "stamp": the showing's own count [code].
- "view" (newer, `verity-view`): plain data copied from a project at one moment [note].
- "page diary" (newer, `verity-witness`): a second, non-authoritative record of what a placed
  page held, naming the journal it observed [note].

## L97. What a caller could read, and how

### Older system: what could be read

- Every document read went through the same HTTP router as every change. A route is given one
  of seven classes; the class "Read" covers every GET and a named list of POST requests that
  "apply nothing" [code: `RouteClass`, `route_class`]. That POST list holds 17 paths: the two
  composition requests (compose and verify), six export requests, collisions, two previews
  (template apply and shape geometry), two scan requests, a chain geometry probe, and three
  font and profile surveys [code]. The dispatch holds 24 GET arms [code: `routing.rs`, counted
  by a text search]. A test holds the class table to the dispatch in both directions:
  `every_dispatched_route_declares_its_currency_class` [note: `RouteClass` doc].
- The stored document: the whole-state request answers the document as the server holds it,
  after first re-reading every picture's origin on disk [code: `recomputed_state` with the
  whole-origin trust; comment in `routing.rs`]. The same state is attached to every change's
  reply; its source counts 19 production call sites [note: `state.rs` header, which says the
  number is measured, not pinned, P8-202].
- Worked-out answers, read as well as the stored document:
  - Laid-out pages: compose answers each page with its placed runs of text, its lines and
    letter clusters by block, its size, its margins, whether its frame overflowed and why
    [code: `layout_json_held`].
  - Page identity, position and displayed page number travel as three separate facts in the
    state reply, worked out from the document by a numbering function [code: `p6_state_build`
    calls `project_pages`].
  - Overlaps: the collisions request answers rectangles and, separately, what could not be
    measured [note: `p6_collisions_reply` doc].
  - Export pages and the native window's page pictures come from one build of all pages (a
    "union") [code: `built_export_union`; `core/picture.rs` header].
  - Outer boxes: **not found** as a read. I searched `pubapp-doc/src`, `pubapp-harness/src` and
    `pubapp-compose/src` for outer box, visual bounds, ink bounds and bounding box; the only hit
    was a frame's own bounds accessor in `pubapp-doc/src/model.rs`.
- Reads did not pass through the command service's apply path. Every reader takes a shared
  borrow of the whole publication from the command service and walks it through the
  publication's own read methods [code: `CommandService::publication`,
  `DurableDocument::service`]. The publication's fields are private; reading is through
  accessor methods in `model/publication_read.rs` [code]. In `pubapp-harness/src` (tests
  included) that borrow is spelled out at 342 places [code, counted by a text search]. The
  history and the selection are read the same way [code: `history`, `selection`].
- Which callers read inner state directly: every route handler, the composition preparation,
  the export build, the state builder, and the native window's core (`Core`), which reads
  "the state, the page order, and one page" [note: `core/picture.rs` header].
- One lock guards both: all document routes, reads and changes, run under one application
  lock [code: `routing.rs`]. Composition and export take the lock to prepare, wait for the
  composer without it, then take it again [code: `routes/compose.rs`; `built_export_union`].

### Older system: the browser window

- The window never read the document itself; it kept a mirror and replaced it from each
  state reply [note: journal page 07, section 2; code: `projectP6Document`]. Its own reads of
  the server were the whole-state request at start, on recovery, and after a picture capture,
  and the server's comment says it "never polls" [note: `routing.rs`].
- Where the window needed a place in text, it converted its own UTF-16 counts into the
  server's byte counts at the edge (card I, L53) [code: `utf16ToByte` in `paint.js`].

### Newer engine

- The journal owns the project and "lends its project out only to be read"; there is no way
  to borrow it to change it [note: `verity-journal/src/lib.rs`]. A read is a shared borrow
  through `Journal::project` [code]. The project's fields are private and read through its own
  readers [code: `verity-engine/src/project.rs`; note: `verity-view` header].
- Changing goes in by `Journal::take` or `Journal::move_history` (card M, L68); reading goes
  out by the borrow. So reading is not done through the same way in as changing [code].
- The native window's session reads the project directly in two places of kind: it builds a
  view through `verity-view` (`view_of`), and it hands each chain's text to the engine's
  distributor, which places words; "nothing else is read from the project but through the
  view" [note: `new_engine.rs` header]. `new_engine.rs` spells the borrow 95 times (tests
  included) [code, counted by a text search].
- The window itself never reads the project. It reads only showings sent by its worker:
  page sizes, outlines, marks and the panel's list all come from the one value, and the
  worker draws each page from the same value [note: `showing.rs` header].
- Worked-out answers held in a showing: the placing of every chain (each frame's lines and
  letters, and where the text stopped fitting), the mark on each frame whose chain overflowed
  or could not be placed, the pages holding a frame that reaches past its page, the tables on
  each page, and the lines the document discloses [code: `Showing` fields]. A placing is not
  in the view because it depends on the fonts on the computer [note: `verity-view` header].
- Displayed page numbers: **not found**. I read the fields of `Showing` and the header and
  `ViewDifference` of `verity-view`, and searched `verity-view/src` and
  `verity-engine/src/project.rs` for folio, page number and displayed; pages are held in page
  order and named by id [code].
- Outer boxes: **not found** (searched `verity-engine/src`, `verity-layout/src`,
  `verity-shell/src` for the same words as above; one hit in `pdf_import/paint.rs` is about the
  PDF importer, not a read).
- The page diary reads the project directly too: capturing a page borrows the journal's
  project to find the page, chain and text [code: `capture_checked_page`]. The package's
  diary check reads the project's page list [code: `covers`].

## L98. Was a read bound to one state, and how a caller learned of a change

### Older system: binding

- A read named no state. Only a change named the revision its gesture was made against; a
  Read-class request carries none [code: `currency_gate` passes every class but a change
  through unjudged].
- An answer said which state it showed. The state reply carries the revision and the state
  hash [code: `p6_state_build`]. A compose reply carries the revision its request was built at
  and, unless the caller declines the copy, the state; when declined it carries the revision
  alone "so a caller can tell whether the state it holds is still the one this describes"
  [code, note: `attach_p6_result`]. The SVG, PDF, Fountain and collisions replies carry no
  producer stamp: P8-647, open per the sweep; none caught it.
- A composition finished for an older document is refused, not relabelled. The request keeps
  the identity of its layout inputs; after the lock-free wait it is checked again under the
  reply lock. The words: "the composition completed for an older canonical document state and
  was not published" (the threaded case says "the threaded composition completed ...") [code].
  The identity leaves out the revision and the page selection, "so an unrelated change does
  not discard still-valid work" [note]. Fault P8-434 (closed in its row 2026-09-12): only the
  threaded path re-checked before, so a single-story composition could publish an old layout
  under the current document's identity. Caught by
  `a_composition_that_finished_for_an_older_document_is_refused_not_relabelled`
  (`pubapp-harness/src/tests.rs`) [note].
- Export and the native window's page build retry. The build snapshots, composes without the
  lock and re-checks the revision, at most 3 attempts; then it stops with a 409 and the words
  "the document changed during every export attempt; pause edits and retry" [code:
  `built_export_union`]. The core's typed form of that refusal is `DocumentKeptChanging`
  [code]. A kept set of built pages carries the revision it was built at, and a caller
  compares it with the core's revision before using it again [note: `ScreenPages` doc]; the
  worker checks held pages "against the document before each use" [note: `worker.rs`].
- A merge run owns the document while it walks dataset rows; every request, reads included,
  is refused while it does, and the compose path asks again after its unlocked wait [code;
  note: P8-351 comment in `routes/compose.rs`].

### Older system: reading while a change is half made

- Within one request: no. Reads and changes share one lock [code: `routing.rs`].
- Across requests: yes, for a typing burst. Each typed splice is acknowledged and is in the
  document at once, while the burst's records are journalled as one batch only when the burst
  is settled [code: `settle_typing_burst`]; a commit records that the acknowledged splices of an
  open burst wait in memory [note: `e984c9092`]. A read between splices sees them; the state
  reply's save field says whether the document is on disk [code: `refresh_session_envelope`].
  Fault P8-702 (open per the sweep): those splices are lost if the core is dropped during a
  panic; reproducer `an_acknowledged_splice_of_an_open_burst_survives_a_core_dropped_after_a_panic`,
  marked ignored [note: commit `e984c9092`].
- Several-request gestures in the window could leave a half-made state that a read then shows
  (P8-244, P8-596; door card 3 owns these).

### Older system: learning of a change

- No notice was pushed. No event stream, socket or polling timer was found in
  `pubapp-harness` (searched for event-stream, EventSource, setInterval, WebSocket and
  long-poll; the one setInterval and WebSocket hits are a test's list of names and a gate
  script's comment) [code].
- A caller learned of a change only from the reply to its own request, or by reading
  everything again. Each change's reply carries the whole state [note: `state.rs` header].
- Two ways a reply avoided resending what the caller held, each judged on the server against
  a fingerprint the caller handed back: the text blocks are left out when the caller's
  fingerprint matches (P8-316 notes) [code: `p6_state_without_held_blocks`], and a page's
  placed runs are left out when the caller names that page's run fingerprint [code:
  `layout_json_held`]. The window never computes either fingerprint; it stores and returns
  the server's [note: `blocks_digest` doc].
- What changed, as a list: each change's reply carries the accepted command's own statement of
  what it invalidated, declared per command in `pubapp-doc`; the window keeps a composed page
  when the command says layout and geometry did not move (P8-153) [note: `projectP6Document`
  comment]. Absence is read as "layout moved" [note]. That statement steers one part only of the
  held page's key, the layout revision. The key at this commit has two more: the server's
  fingerprint of the document, and which what-if layout is active (corrected 2026-12-10 by
  cross-check) [code: `publicationKey` in `state.js`; test: `B1b: a
  publication key has three parts, and two comments say so`, `harness.test.mjs`].

### Newer engine: binding

- A showing is bound to one state of the project. It is built at the open and again after
  each change taken, and every answer is read from it [note: `new_engine.rs` header]. A view
  "goes out of date the moment the project changes" [note: `verity-view` header].
- The stamp counts showings, not changes: one for the first, one more for each later one, and
  an Undo still makes a larger stamp [note: `showing.rs` header]. It is a 64-bit count; the
  session asks for the next stamp before it changes the project, and at the largest value no
  later showing can be made, so the change is not made (stopped at the limit, with an error)
  [code: `Showing::next`; note]. For typing the words are "The document cannot advance to
  another revision." [code: `TypeRefusal`].
- A typing request carries the exact showing it was made against, and the session takes it
  only if it is the same value it shows (the same allocation, not an equal one); otherwise it
  refuses with "The document changed before the typing arrived." [code: `current`,
  `apply_typing`]. Tests: `an_edited_import_rejects_a_typing_request_for_an_old_showing` and
  `typing_refuses_wrong_bases_and_no_ops_keep_the_same_showing` (`new_engine.rs`) [test].
- A panel edit carries the stamp it was made against; on a mismatch the window refuses with
  "The publication changed before the panel edit. Select the item again." [code: `model.rs`].
- A placing is kept with what it was placed from (the chain's text and its change count, and
  the frames with their rectangles), and a showing refuses a placing that does not match its
  own view, "so a placing made for an older text or older frames is never drawn" [note:
  `showing.rs` header]. That is not the whole of what a placing depends on: the fonts, the default
  look, the language and settings, and which placer set it are not compared. They were held to be
  fixed for a session (corrected 2026-12-10 by cross-check) [code: `PlacedFrom`; placement card
  2, L157].
- The page diary names the journal it observed by project id and the journal's last seal;
  two entries are compared only when page and seal agree, else the answer is "different
  journal" [code: `belongs_to`, `compare`]. A diary for an earlier save is reported as "The
  page diary belongs to an earlier save in this journal." [code: `DiaryStatus`]. Tests:
  `missing_stale_and_damaged_diaries_leave_the_saved_journal_readable` and
  `a_diary_from_a_fork_is_unavailable_even_with_the_same_project_and_page`
  (`verity-package/src/tests.rs`) [test].

### Newer engine: reading while a change is half made

- Not possible for the window: one worker thread owns the session, and the window reads only
  finished showings handed to it whole [note: `worker.rs` header; `showing.rs` header].
- No grouped edit exists in the newer engine (card M, L69), so no read between parts of one.

### Newer engine: learning of a change

- The worker sends each new showing to the window as one event [note: `showing.rs` header].
  The window takes a showing only when its stamp is larger than the one it holds; "a late or
  repeated value changes nothing" [code: `accept_showing`].
- A list of what changed: `verity-view`'s `difference` compares two views and names the pages
  added, removed and changed, whether the page order moved, and the chains and texts that
  changed (a text by its change count). The session places again only the chains it names and
  shares every other chain's placing with the showing before [note: `new_engine.rs` header;
  code: `ViewDifference`]. Test:
  `the_value_that_follows_is_stamped_one_more_and_shares_what_it_keeps` (`showing.rs`) [test].

## L99. Faults from a caller's copy falling behind or disagreeing

All rows below are of the older system's browser window unless marked. Status is as the sweep
reports it: a row the sweep does not list is not in the open section, and I give what its own
text says.

### Stale copies in the window

- P8-318, the selection 409 storm (the sweep lists it in the open section with closure signals
  in text and code; its row text says closed 2026-08-23). The ack of a typed splice moved the
  document mirror's revision and left the state mirror's behind, so the next request was built
  one revision behind and the caret's selection command was refused as out of date, then
  "recovered" by reading the whole state and repainting, for every keystroke; a second defect
  (a repaint firing a blur) ended the typing session, and 5 of 48 keystrokes landed [note].
  The trap: two copies of one revision, one moved and one not. Found by an instrument
  (`tools/frame_report.mjs`), not a test [note]. Repair: one function that only lets the
  revision grow, called on the ack [note: row; `tools/BENCH.md`]. Held today by
  `a typing burst settles without a text divergence` (`tools/browser_behaviour.mjs`): with that
  call removed, 5 of 10 characters reached the text box [note: preservation inventory
  2026-09-12]. The in-flight-splice projection proposed beside it did not land on main [note:
  same inventory].
- P8-244 (not listed by the sweep; row says closed 2026-08-15): two window sites posted 3 and 2
  changes in one queued entry with the revision from before the first, so the second was
  refused and the document was left half-applied while the screen showed neither state [note].
  Caught by `a_lane_entry_that_posts_twice_carries_the_revision_between_the_posts` [note].
- P8-596 (open per the sweep): copying a group of 3 or more members adopts them against a
  stale revision and stops at the third (card F, L42) [note]. None caught it.
- P8-468 (not listed; row says closed 2026-09-17): two causes. The divergence check compared
  object fields by identity, so a block wearing a run disagreed with itself; and a state reply
  built before a splice took the typed letter back out of the mirror ("61 characters before,
  70 after" under the gate) [note]. Caught by `a run the server re-serialises is not a
  divergence (P8-468)` (`harness.test.mjs`) and `a full send between keystrokes keeps every
  character typed` (`tools/browser_behaviour.mjs`) [note].
- P8-472 (not listed; row says closed 2026-09-17): a reply built before a splice but delivered
  after its ack un-typed the letter [note]. Caught by `a reply older than the ack does not
  un-type the mirror (P8-472)` and `a reply composed before a splice cannot un-type it after
  the ack` [note].
- P8-474 (not listed; row says closed 2026-09-17): a reply older than the mirror walked the
  revision back, so the next command was refused with "the request expected revision r439 and
  the publication is at r440" [note]. Caught by `a reply older than the mirror does not move
  the revision (P8-474)` and `a reply older than the mirror cannot make the next command
  stale` [note]. The refusal's words come from one function, `currency` [code].
- P8-476 (not listed; row says closed 2026-09-17): the same older reply still overwrote every
  other field, moving the compose key and the selection [note]. Caught by `a reply older than
  the mirror still overwrites every other field (P8-476)`; the case `an older reply still
  carries news the mirror has no other way to get (P8-476)` holds why such a reply is not
  dropped whole [note].
- P8-477 (not listed; row says closed 2026-09-17): after an older reply reverted a block
  another writer moved, the next ack stamped the server's fingerprint onto the reverted text
  [note]. Caught by `a chained claim cannot outlive the manuscript it was chained to` [note].
- P8-488 (open per the sweep): a stale reply's repaint left the caret in no block once in ten
  runs of its case; mechanism not established [note]. The failing case is `a reply older than
  the mirror cannot retire the page or move the caret`; it has not failed again [note].
- P8-249 (not listed; row says closed 2026-08-15): a durable-write path projected a whole
  reply without the staleness check every other path made, so the document key could regress
  [note]. Caught by `a durable template reply does not move the document identity while a
  newer local change is staged` (`harness.test.mjs`) [note].
- P8-248 (not listed; row text closes it): a compose was sent before the write it depended
  on and judged against the revision the window predicted, so the currency gate compared the
  window's guess with itself [note]. The gate now judges by the state hash the reply carries
  [code: compose scheduler in `engine.js`]. Test found by searching for the ruling it cites:
  `DC-75: a composition is judged on the identity it composed against, not on the prediction`
  (`harness.test.mjs`) [test].
- P8-279 (not listed; row says closed 2026-08-16): opening another package was reported as a
  disagreement, because the window compared two different documents [note]. Repaired by the
  caller saying it is a replacement [note].
- P8-316 (open per the sweep): during typing, the compose request carried a blocks fingerprint
  already overtaken, so in a burst of 15 keystrokes all 4 composes came back with every block,
  2,229 kB where 17 would do [note]. None caught it.
- P8-466 (not listed; row says closed) and P8-665 (open per the sweep): a rail rebuilt from the
  mirror threw away text typed into a field. P8-466 is held by `a lesson title typed before a
  forced repaint is still there at the click` [note]; P8-665's case `a library name typed
  before a forced repaint is still there at the click` failed under the gate, and the row is
  open [note].
- F-05 (audit finding; the correction record says closed): a page could mix old geometry with
  new text; results now carry the key and the text they were composed from [note]. No test
  name is given in the record.
- Native window over the older system, P8-747 (open per the sweep, SCOPING), item 3: a held
  page texture is keyed by its page's place alone and carries no revision, so the first edit
  path "will keep showing the old texture while the worker rebuilds" [note]. The row was written
  before this window could edit. At this commit the key is the same, but an accepted edit drops
  every held picture, so an empty page is shown and not the old one (corrected 2026-12-10 by
  cross-check) [code: the `Editing` step in `model.rs`]. The row was not closed. Held by
  `native_worker_selection_type_backspace_history_and_save_share_the_authored_owner` [test].

### Things found by their place in a list

- P8-241 (open per the sweep): the window joined document state by a composed page's index at
  16 sites in 6 files (card F, L42). P8-596 above adopts group members by position (card F).

### Counts made in different measures on each side

- The window counts UTF-16 units; the server counts UTF-8 bytes (card I, L53). The window
  converts at the text box's edge [code: `paint.js`]; a later rule limits that conversion to
  the text box, its own string, and removed every use against laid-out text [note:
  `archive/PUBAPP_PHASE6_TEXT.md`].
- F-04 (audit finding, recorded in the ledger's closed section under another title; the
  correction record holds the offset part): a caret inside an emoji (4 bytes, 2 UTF-16 units)
  gave byte 3, which is no character boundary; and a byte inside a character decoded to a
  replacement character and inflated the count by one character that does not exist [note].
  Caught by `F-04: a caret inside a surrogate pair snaps to a real character boundary`,
  `F-04: a caret inside a combining sequence snaps back to its base` and `byte and UTF-16
  offset conversions round-trip across multi-byte text` (`harness.test.mjs`) [test]; the
  record counts nine such tests [note].
- The server refuses a splice whose end falls inside a character, in these words: "splice
  offset N splits a UTF-8 scalar; offsets index whole characters" (N is the offset) [code:
  `pubapp-doc/src/command/errors.rs`]. An audit sweep sent such a splice and saw it refused
  with 409 [note: `SWEEP-BROWSER.md`, row C12].

### Newer engine

- No ledger row was found for a stale copy, a place in a list, or a count in different
  measures in the newer engine (searched `PUBAPP_OPEN_FINDINGS.md` rows naming verity-,
  native or new engine for scalar, char, byte, UTF, offset, stale and older).
- Guards held by tests: `a_page_drawn_for_an_older_showing_is_not_taken` (a picture of an
  older showing would otherwise be shown under the newer one's outlines) and
  `a_stale_click_keeps_later_typing_for_an_unchanged_frame_on_the_same_page` (`model.rs`)
  [test]; the typing tests named under L98 [test].
- The engine counts places in text in Unicode scalar values (card I, L53); I did not trace
  what measure the native window's caret code uses before it hands a place to the engine.
