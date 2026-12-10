Not fully answered: L169 (which state turned the second test red), L170 (how far rough was off).

# Lesson card Placement 5: background work, and what the window showed

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. No build, test or program
from the old tree was run.

## What I read

- Newer engine, `verity-shell/src/native`: `worker.rs`, `typst_confirmation.rs`, `new_engine.rs`
  (session, typing, placing), `model.rs` (page wants, typing queue, history, replies), `view.rs`
  (the page plan), `window.rs` (effects, the texture thread), `showing.rs`, `route_census.rs`;
  `verity-layout/src/lib.rs`, `incremental.rs`, `tests/settled.rs`, `tests/cache_eviction.rs`.
- Older system, `pubapp-harness/src`: `coordinator.rs`, `lib.rs` (accept loop, watchdog, close),
  `http/routing.rs`, `routes/compose.rs`, `routes/export.rs`, `routes/assets.rs`,
  `routes/scan.rs`, `derivatives.rs`, `gesture_routes.rs`, `core/mod.rs`, `core/picture.rs`;
  `pubapp-worker/src` (`main.rs`, `adapter.rs`, `manifest`); `verity-shell/src/lib.rs`.
- Older browser window, `pubapp-harness/web`: `engine.js`, `lane.js`, `overlay.js`,
  `projection.js`, `paint.js`, `chrome.js`, `virtual-pages.js`, `workspaces/*.js`.
- Tests and settings: `.cargo/config.toml`, `VERIFY.bat`, `pubapp-validation`
  (`typst_adapter.rs`, `tests/determinism.rs`, `rebreak.rs`), `pubapp-doc` (`preflight.rs`,
  `tests/p6.rs`), `pubapp-harness/src/tests.rs`, the two browser test files.
- Notes: `PUBAPP_OPEN_FINDINGS.md`, the saved sweep output, `PUBAPP_AUDIT_CORRECTION_RECORD.md`,
  `PUBAPP_WIRE_LATENCY.md`, `PUBAPP_PARALLEL_COMPOSE_FEASIBILITY.md` (all in archive/ but the
  first), commit messages. Outside the repository, in simplicity-audit:
  `OLD_OPTIMISTIC_DRAWING_SURVEY_2026-11-17.md`, `NATIVE_OPTIMISTIC_UI_PLAN.md`.
- Whole tracked tree searched for every place that starts a thread or names a thread count.
- Earlier cards: door card 4, shape card 1, text cards 5 and 6.

This card holds no old code.

Sources: [code] read from source; [test] read from a test; [note] read from a comment, document,
ledger row or commit message. "Open" or "closed" for a row is the sweep's answer unless said.
"The newer window" is the native window on the newer engine. "The older native window" is the
same window program run over the older system.

## L168. Work off the thread that owned the document

### The short answer

"Document thread" means the one that owned the document.

| | Newer window | Older server | Older native window |
|---|---|---|---|
| Placing | document thread, and one helper | one thread, and one checker | same as the server |
| Drawing pages | document thread | none: the browser drew | document thread |
| Pictures | document thread | a thread for each request | document thread |
| Export | not in the window | placing thread, then request | not in the window |
| Saving | document thread | a thread for each request | document thread |

The newer engine exported a saved file in a run of the program by itself, with no window and no
thread of its own [code: `--export-pdf`]. So no edit could meet an export there.

No count was read from the machine by old code, and none was a setting the author could change.
The one setting was in the separate job program (below).

### Newer window

Four kinds of thread did work, and there was only ever one of each, fixed in the code [code].

1. **The window's own thread.** It drew the frame and took input. It never held the document.
2. **The document thread** ("verity-native-worker"). It owned the document, and did the placing,
   page drawing, picture work, picture import, saving, opening and checking, one thing at a time.
   So here most heavy work was off the window's thread but not off the document's [code].
3. **The measuring helper** ("verity-typed-story"). Started for one typing batch and ended with
   it. Only when an early page could be shown (a long plain paragraph, text card 5, L145) or the
   type was too small on screen to read. One at a time [code: `display_typing`].
   - It held a copy of the text and a copy of the kept line measures. No lock and no document.
   - Meanwhile the document thread took the next keys into the document.
4. **The smaller-picture helper** ("verity-texture-levels"). It made the half-size copies of one
   page picture at a time. It held a share of that finished picture, nothing else [code].

A fifth, the typing checker ("verity-typst-confirm"), was started with every session but got no
work at this commit, since the route that fed it is not reached (text card 5, L145) [code]. It
was given a fixed copy of the text, the frame and the fonts, kept only the newest waiting check,
and dropped an answer for an older showing, counting it [code]. No test covers that count
[searched: `verity-shell/src`].

No `verity-*` crate other than the window's starts a thread outside its tests [code: tree search].

**Overtaken work in the newer window.**
- Typing measured by the helper: finished and thrown away, then begun again on the newer text,
  until no new key had come. It was never stopped part-way [code]. Test:
  `following_keys_reach_the_journal_and_page_before_the_batch_settles`, where two later keys
  arrive during the first and the end equals a fresh placing [test].
- A page being drawn: finished. The next page came from the newest list, so the old list's other
  pages were never begun. Test: `a_newer_list_takes_over_after_the_page_in_flight` [test].
- The finished picture of an older showing: thrown away by the window. Test:
  `a_page_drawn_for_an_older_showing_is_not_taken` [test].
- Half-size copies: finished, and dropped unless that very picture was still the one shown. Test:
  `late_smaller_textures_cannot_replace_a_new_edit_or_an_evicted_page` [test].

### Older system: the server

- **One thread for each connection**, 64 at most; the next was refused with "too many concurrent
  connections" and the count. The limit was a fixed number, raised from 32 because the window
  opened about 13 files at once [code; note: `app.rs`]. Reads, changes, saving, picture scaling,
  import reading and the building of an export file ran on these.
- **One composing thread** ("composition-coordinator") for all placing: typing, full check and
  export. Fixed at one [code]. It held a copy of everything the placing needed (the request), its
  own Typst and fonts, and no lock while it worked.
- **One checking thread** ("composition-confirmer"), from 2026-08-23. It ran the full placing
  behind each quick answer (text card 6). It held a copy of the request and of the quick answer.
- **One timer thread** ("burst-settle-watchdog"). It took the document lock briefly, over and
  over, to save a typing run that had gone quiet (record card N) [code].
- **Typst's own threads.** Runs of pages of different size were set side by side (shape card 1,
  L106). No code of the old system set how many: the only mention of the count is a test that
  sets it to 1 [code: tree search]. An even book used about one core, 0.92 of 32 [note:
  feasibility paper]. A trial ran 1, 2 and 4 composers in a measuring program; the paper says no
  parallel coordinator was built, and none was found [note; code].
- **The job program** (`pubapp-worker`, a separate program) had 1 to 64 slots, from its settings
  file; outside that range the file was refused: "max_concurrency must be between 1 and 64". Each
  slot was a thread, with two more to read the output of the program it ran. It reached the
  document only by asking the server [code].

**What was held.** One lock covered the whole document. Composing and export took it to copy the
request, let go to wait, and took it again to check (door card 4, L98). Export placed one chain
of frames after another, not side by side, and put the pages together with the lock held [code:
`built_export_union`]. Two things did slow work with the lock held:
- Reading linked pictures and scaling them, until P8-202 (its row says closed). The row counted 18
  places that did so, then corrected that to 23 [note]. After it, scaling ran unlocked. Two
  requests for one picture could then both scale it, the later answer replacing the first [code:
  `cached_derivative`; no test of it found].
- Reading text out of a scanned page. The outside program was waited for with the lock held and
  with no limit on the wait, still so at this commit [code: `recognize` in `scan.rs`, called from
  the locked router]. No ledger row on this was found (searched for recognizer and scan).

**Overtaken work in the server.**
- Waiting: never begun. Each text had room for one running job and one waiting; a newer request
  took the waiting one's place. In the test 5 arrive while one runs, and 4 are never begun:
  `a_burst_coalesces_to_the_newest_and_the_queue_never_exceeds_one` [test].
- Running: finished and thrown away. "Cancellation is abandonment", because stopping Typst
  part-way was "untested" [note: `coordinator.rs`]. Tests:
  `a_result_that_was_superseded_mid_flight_never_publishes`,
  `a_stale_failure_is_discarded_like_a_stale_success` [test].
- The request that had been overtaken was given the newer answer, not an error [code].
- A saved what-if layout and the live one did not overtake each other. Test:
  `a_live_edit_never_supersedes_a_variant_preview` [test].
- Export: on a changed document it began again, 3 times at most (door card 4, L98).
- A full check behind a quick answer: a newer one took its place while it waited. If it ran late,
  its answer was still compared, but not shown [code]. One measured run of 199 quick answers had
  90 checks run and 109 replaced [note: wire paper, section 15].

### Older system: browser window and native window

- **Browser window.** No background worker of its own: all its script ran on the page's one
  thread [code: search of `web/` for workers, idle callbacks and off-screen canvases]. It asked
  for one placing at a time and kept one wish waiting, the newest [code: `ComposeScheduler`].
- **Native window.** One worker thread held the document, and edited, built pages, drew and
  saved, with the server's composing and checking threads behind it. It kept a finished set of all
  pages, marked with the document's change count, and looked at that count before each use. Test:
  `built_pages_that_are_no_longer_the_documents_are_built_again` [code, test].

## L169. The order of waiting work, and faults where two pieces met

### The order

**Newer window, and the older native window (the same code)** [code: `view.rs`, `worker.rs`].
1. First every job already sent: edits, undo, saving, in the order sent. Then one page is drawn,
   and the jobs are looked at again. So an edit waited for at most the one page being drawn.
2. Then the pages on screen, the one nearest the middle of the window first.
3. Then pages within one window height above or below, nearest first, while the picture limit
   lasted. Pages further off were not drawn at all.
4. The newer window alone put the page with the caret before the others on screen after typing.

The placing itself was not split into pages and had no such order (text card 6): the newer window
placed the changed chains in the order the view listed them. For typing in a long plain paragraph
the page on screen was set early (text card 5, L145) [code].

Held by tests [test]:
- `the_window_opens_on_the_fitted_start_page_and_asks_for_view_then_ring` (pages 2, 1, 3 of 9,
  counted from 0);
- `the_plan_wants_the_viewport_then_the_ring_and_keeps_through_the_band`;
- `one_build_serves_every_wanted_page_and_is_let_go_when_nothing_is_wanted` (asked 1, 0, 2 and
  answered in that order);
- `typing_refreshes_only_changed_pages_and_keeps_the_old_picture_until_replaced` ("the page that
  received the key draws first");
- `changes_are_kept_in_order_before_a_close_and_those_after_it_are_dropped`.

**Older server.** Not by page at all: a request was placed as a whole [code].
1. Any waiting interactive request first, the oldest text first. Then full checks and exports, in
   the order they came. A check or export already running was not stopped.
2. A request to empty the kept answers went before all of these.

Held by `interactive_work_outranks_queued_proof_work` and
`interactive_work_outranks_queued_export_work` [test]. Nothing stopped steady typing from keeping
an export waiting; its wait then ended in an error at the fixed limit. No test of that was found
(searched the coordinator's tests) [code].

**Older browser window.** Write asked for the one page of the selection, Design for all pages.
Design then built on screen only the rows within one window height either way. A full check was
asked for when the document had been still [code: `pagesForWorkspace`, `designVirtualWindow`,
`scheduleP6Verification`]. Changes went out one at a time, in the order made; a newer change to the
same setting took the place of one still waiting. Tests: `lane: entries run strictly in gesture
order, whatever their own pace` and `lane: a keyed gesture replaces the QUEUED intent, and both
callers share the newest result`.

All tests of the browser window named in this card are in `harness.test.mjs` or
`browser_behaviour.mjs`. They exist but left the gate on 2026-11-15 [note: `VERIFY.bat`].

### Faults: an answer for one state met another

Known already and not repeated: F-05, P8-434, P8-316 and the late replies (door card 4).

1. **An old check shown over a newer answer** (older server, found while it was being built, no
   row). The checking thread compared a per-text counter. That counter began again at 0 when its
   record was thrown away, so an old check matched by chance: "gesture 8's waiter holding gesture
   3's geometry". Mended with one counter that never begins again. Caught by a typing-burst test
   [note: wire paper, section 15; its name is not given]. Held by
   `a_confirm_from_a_previous_lane_generation_never_publishes` [test].
2. **P8-422** (its row says closed 2026-09-11). Reading a DOCX, PDF or IDML held the document
   lock, and then changed whatever document was current by the end. Mended: read unlocked, then
   commit only if the document is the same. Held by
   `an_import_read_holds_no_app_lock_and_refuses_a_changed_target` [note, test].
3. **P8-351** (the sweep lists it; its text says closed). A merge run set one row of data at a
   time and took it back by a count of undo steps. Typing that arrived while it was placing
   unlocked would have been taken back instead. Found by reading. Mended: the run owns the
   document and everything else is refused. Held by
   `nothing_may_read_or_change_the_document_while_a_merge_run_owns_it`. The name the row gives is
   no longer in the tree [note, test].
4. **P8-352** (same status). The same run joined an open typing group, so it took back nothing and
   later files held the first row's data. Found by reading. Held by
   `a_merge_settles_the_typing_burst_it_finds_open_and_leaves_the_typing_alone` and
   `every_merged_row_composes_its_own_row_and_not_the_row_before_it` [note, test].
5. **P8-642** (its row says closed 2026-10-04). An edit that landed during a delivery was reported
   as a broken promise of same input, same page: "page 0 composed differently than approved under
   the same state hash, engine and posture; the determinism claim failed and nothing was delivered".
   Held by
   `an_edit_landing_mid_delivery_is_refused_as_the_document_moving_and_not_as_determinism`
   [note, test].
6. **P8-610** (its row says closed 2026-10-04). Two requests with one key each wrote job record 1
   and the last replaced the other: 3 of 20 rounds. Held by
   `concurrent_submits_of_one_key_write_one_first_generation` (8 threads, 12 rounds). Still open on
   a disk that cannot link files [note, test].
7. **P8-246** (its row says closed). In the browser a waiting change to the live layout replaced a
   waiting change to a what-if layout. The second was never sent, and its shown value stayed. Found
   by reading. Held by `lane: a key is one OVERLAY` and what follows in its name [note].
8. **A one-page answer replaced the whole book** for the same document, when the author changed
   view while it was on its way. The book fell to one page and the place was lost. Found when the
   gate was under load. Held by `a narrower composition never replaces a full envelope of the same
   key`. No row is named [note: `engine.js`; test].
9. **P8-321** (the sweep lists it; its text says closed 2026-08-31). A check's redraw that landed
   during a scroll made a test blame the scroll. The fault was in the test [note].

### Faults: a wait that did not end

1. **P8-325 and P8-657** (both listed by the sweep). The test binary stopped twice with every
   thread waiting, once with 35 threads; the first row calls it a deadlock. It passed 10 times
   alone [note].
   - Found by reading: a stop was stored and signalled without the lock, so a thread between its
     look and its sleep missed it and slept for ever. Then the close waited for that thread with
     no limit.
   - Mended by storing the stop under each thread's lock, and by a limit on the close, after which
     the thread is left and named. The commit says it is "not established" that this was what
     stopped those two runs [note: commit 091f695eb].
   - Held by `a_stop_that_lands_between_the_check_and_the_wait_is_not_lost`,
     `a_worker_that_will_not_stop_is_reported_wedged_and_the_shutdown_returns` and
     `a_panic_beside_a_stuck_worker_is_still_reported` [test].
2. **P8-558** (open). The waiter gave up at its limit while the placing of a 411-page book ran on
   and grew (text card 6). The answer was "the composition coordinator did not answer: TimedOut".
3. **P8-181** (open). The browser's status read "Composing" for ever while everything worked. The
   trigger was never named: it needs a long run of gestures. A check that corrects and counts it
   was added, and for a time was called from nowhere. Held by `P8-181's watchdog is reached from
   shipped code, not only from this suite` [note].
4. **F-06** (the record says closed). A failed request left the newest waiting one unsent. Held by
   `F-06: a transport failure does not strand the newest queued request` [note].
5. **P8-495** (its row says closed 2026-09-20). Opening the plan view while fonts were loading froze
   the page. The cause of the freeze was not found; measuring before a font is ready was stopped
   [note].
6. **P8-266** (its row says closed). A request that panicked kept its place among the 64; after 64
   the server refused everyone. Read, never seen. Held by
   `a_panicking_connection_worker_returns_its_permit`. A panic with the lock held still makes every
   later request fail [note, test].

### Faults: an edit or a page held up by a placing

- **Every edit behind one slow caller** (older server, no row). One thread once read every request,
  so one half-sent request stopped all others. Mended with a thread for each [note: `app.rs`].
- **A key's answer behind the last key's check** (older server). The check ran on the placing
  thread until 2026-08-23, so a key that came during it waited for a whole placing. Mended with the
  second thread [note: wire paper, section 15].
- **P8-744** (open; older native window). Built pages were let go when nothing was wanted, so each
  later page cost a build of the whole document: 6 builds for 6 pages wanted one after another.
  None caught it; a review found it [note].
- **P8-740** (open; same window). A page refused because the document was busy for a moment was not
  asked for again until the zoom changed or it left the screen and came back [note].
- **Older native window, an edit behind a build.** Edits, building and drawing shared one thread,
  so an edit waited for the whole build in hand [code; note, outside the repository:
  `NATIVE_OPTIMISTIC_UI_PLAN.md`]. No row was found for this.
- Newer engine: no ledger row was found about two pieces of work meeting (ledger searched for
  thread, race, lock, deadlock, concurrent, stale, queue, order and worker).

### The two tests that 16 threads turned red (P8-489, open)

- `a_publication_with_no_figure_is_preflighted_without_a_walk` (pubapp-doc `tests/p6.rs`). The state
  is known: one count, shared by the whole process, of how often the figure check walked a
  document. It read 1 where it expected 0, because another test had added to it. The count is
  still there at this commit [code, note].
- `a_finished_run_clears_its_marker_and_a_standing_one_is_reported` (pubapp-harness
  `src/tests.rs`). Its connection was cut (error 10054). Which state was shared is **not found**.
  The row offers "a server or port shared with a concurrent case". The code does not bear that out:
  the test asks the machine for a free port, makes its own server and package, and holds a lock
  that keeps such tests apart; it did so when the note was written too. A comment by that lock
  names load as a cause: a connection that waits too long is closed by the server [code, note]. I
  looked in the test, its helpers, the row, the settings file and commits 4c772f71b and b5ca1614d.
- Another test failed in the same way in one gate run, and passed twice on the same tree:
  `a_media_neutral_delivery_is_the_interactive_media_neutral_file` [note, outside the repository:
  `DRAFT_FINDING_intermittent_delivery_test_2026-11-16.md`].
- The limit stays at 8. One later run at 16 was green, and was not taken as proof [note].

### One document on one thread and on several

Older system, yes. "Same" meant one fingerprint of the whole layout: every drawn run's place, every
letter shape and its width, at full precision [code: `LayoutResult::digest`].
- `two_composers_on_two_threads_agree_with_a_serial_baseline`: a one-sentence document, on one
  thread and then on two at once. The exported pages were compared byte for byte too. A changed
  sentence had to differ [test].
- `a_two_run_chain_composes_identically_warm_cold_and_concurrent`: 240 paragraphs, more than 9
  pages, page width changing from 170 to 140 mm, on two threads at once. The baseline here already
  used Typst's own threads [test].
- `the_digest_is_the_same_under_a_perturbed_environment`: the sample story in a new process with
  Typst's thread count set to 1, against the machine's own count; also with two page widths [test].
- `a_typing_burst_is_served_by_the_fast_path_and_ends_on_composed_truth`: 8 letters and one
  sentence through the two server threads, then every line against a fresh composer: paragraph,
  baseline, left edge and width, to a thousandth of a point [test].

Newer engine: no test places one document on several threads at once (names and thread starts
searched in all `verity-*` crates). Two tests compare a placing measured on the helper with a fresh
one made without it, and need them equal in every line:
`following_keys_reach_the_journal_and_page_before_the_batch_settles` (4,800 letters) and
`typing_across_the_cutoff_matches_a_fresh_window_and_publication` (4,097) [test].

No difference caused by a count of threads is recorded in either system (ledger searched).

## L170. What was shown while an exact placing was not ready

One typed letter is answered in text card 5, L145. This adds the other cases.

### Newer window

| Case | Shown until the new page came |
|---|---|
| Typing; undo; panel, picture and table edits | the old page |
| Undo that changed the count or size of pages; a page deleted | an empty grey page |
| A file opened; a page scrolled to for the first time | an empty grey page |
| Zoom | the old picture, stretched |
| A page that could not be drawn | a page of another, darker look, and its reason in words |

[code: `publish_changed_pages`, `accept_showing`, `scene`, `look` in `model.rs`]
- **The mark.** A small amber bar at the top left of each frame whose text was waiting. It came
  if the new page was not there after a short fixed wait, and only after typing. After an undo
  or a panel edit there was no mark on the page [code: `pending_text_rects`].
- **Outlines ran ahead.** With the old page kept, the frame outlines and marks came from the new
  value at once. So a frame just drawn, or moved or taken away by an undo, had its new outline over
  the old picture until the page came [code: `frame_rects`; no test or note of it found].
- A click in a frame on such a page was refused: "Wait for the updated text before placing the
  caret on this page." A click already waiting when the text changed gave: "The text moved before
  the click could be used. Click again to place the caret." [code]. Test:
  `typing_refreshes_only_changed_pages_and_keeps_the_old_picture_until_replaced` [test].
- Pages beyond the screen could be drawn first from their small preview pictures, and again with
  the full pictures when they came on screen [code].
- Saving and checks used the settled placing only (text card 5, L145).

**A rough answer of its own: none now.** The early page is a real placing of part of the text, and
tests hold it equal to the settled page. The one rough answer built, the provisional layout, is not
reached (text card 5, L145).

### Older browser window

| Case | Shown until the answer |
|---|---|
| Any change | the old page, with words saying it is old |
| Start, before any answer | no page: "No composition yet." |
| The plan view, no full check yet | "Running full verification for the flatplan..." |
| The plan view, check out of date | the old plan, a warning and a "Re-verify" button |
| Write, page not in the answer | another page, with words naming both |
| A refusal | the old page; the status word "Failed" |
| No server | the old page; "Server unreachable", after 3 failures in a row |

- The note on an old page ended "NOT the current document state". The status word was "Composing",
  or "Behind (composed for rN, now rM)" [code: `envelopeNote`, `updateStatus`].
- A page was drawn with the words it was placed from, never the live words; that was the mend of
  F-05 (door card 4).
- If the server said a page had not changed and the window no longer held it, the page was left
  blank on purpose rather than shown old [code: `restoreHeldRuns`].
- **P8-478** (its row says closed 2026-09-17): the note itself went stale, saying nothing was old
  after a key. Held by `the write preview answers for the keystroke that dated its sentence`
  [note].
- **P8-184** (its row says closed): when the server refused, the window said only that the page was
  old, for ever, and never why [note].
- A new setting for columns, type, colours or a template showed in the panels at once, before the
  server had it. The page did not change until the answer. If it was refused the panel went back.
  Faults of that: P8-201 (a refused one stayed shown) and P8-247 (no reason was given), both closed
  by their rows [note].

**What it worked by itself, as text:**
1. The width of the typed letters in the drawn line, and the slide of what followed on that line.
2. The caret's place: where the browser itself had stopped drawing the letters.
3. How many more letters the paragraph's last line could take, to put off asking.
4. In the first editor, whole lines, broken by the browser in a typing box.

It never worked which lines a frame holds, where a frame ends, or a page [code: `paint.js`,
`projection.js`, `design.js`]. Text card 5, L145 gives 1, 3 and 4, with their limits and faults.

**Faults where rough and exact differed on screen**, beyond the five in L145:
- The caret was moved on by each letter's measured width and the errors added up: it stood a whole
  letter too far right, then jumped back. Mended by asking the browser where it had drawn [note:
  `paint.js`; text card 5, L143].
- An older layout could take the caret away or move it while the guess stood. Mended by holding
  the guessed caret [note, outside the repository: `OLD_OPTIMISTIC_DRAWING_SURVEY_2026-11-17.md`].
- Each new page counted the guesses as confirmed, patched or taken back [code: `design.js`]. No
  note gives a count of those taken back.
- By how many units or lines rough and exact differed: **not found**, as in L145 (same places).

**A rough answer sent back into the document:**
- Text: none found. The message for a typed letter holds the place, the letters and an order
  number, and the one asking for a page holds page numbers and fingerprints. Neither holds a width,
  a line or a caret in points [code: `queueP6Text`, `P6_COMPOSE_FIELDS`].
- A caret's place, yes. A click while the full check was out of date gave the start of the drawn
  run, marked as approximate, and that place became the selection [code: the click handler in
  `design.js`; text card 5, L143].
- Shapes: the pen and the joining tools worked points in the browser and those were stored. That
  was chosen (DEBT-8, open), and was not a stand-in for a placing (shape card 4).

### The older server's own rough answer

The quick answer (text card 6) was shown first and the full one after, on the next thread. The
server compared the two each time, line by line, to a hundredth of a point, and counted a
difference. Found by that count, all in August 2026 [note: commits 6d4577ce2, de5fdc9a6; wire
paper, sections 11 to 15]:
1. **A paragraph across a left and a right page.** Margins swap, so its lines on one page were 3 mm
   out. Mended by keeping each line's own left edge.
2. **A shift of 5.890 points** in the edited paragraph and all below it. A word wider than the line
   made Typst drop the indent, and the quick test compared only heights. First blamed on the quote
   that followed. Mended by comparing the left edges and the first line's place. Held by
   `a_monster_word_dropping_its_indent_is_a_shape_change` (pubapp-validation `rebreak.rs`) [test].
3. The comparison was first too fine: 97.802 against 97.803 points counted as a difference.
4. 50 lines against 62: the two answers covered different pages.

After the mends the count was 0 on six test books [note]. What the author saw: the full answer took
the place of the quick one in the server for the next request; nothing was said on screen. The
difference went to the error output [code: `report_disagreement`]. The window itself was not told:
the request had already been answered, and nothing was pushed (door card 4, L98) [code].

### Older native window

- After any accepted edit every page was an empty grey page until drawn (text card 5, L145). So too
  at the start and after a scroll to a new page. A zoom stretched the old picture [code].
- It worked no rough answer [code]. A key pressed meanwhile waited in order. A click on an empty
  page did nothing [code: `model.rs`].
- P8-747, item 3 (open) feared an old picture under a new document. At this commit an accepted edit
  drops every held picture, so that path shows the empty page instead. Held by
  `native_worker_selection_type_backspace_history_and_save_share_the_authored_owner` [code, test].
