# Lesson card Placement 7: tests and faults

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed, built or run.

What I read:
- the tests of placing in `verity-engine/tests`, `verity-layout/tests` and its example
  `pour_edits.rs`, `verity-view/tests`, `verity-corpus/tests`, `verity-shell/tests` and the tests in
  `verity-shell/src/native`; and in `pubapp-validation/tests` and `src/thread/`, `pubapp-doc/tests`,
  `pubapp-harness/src/tests*` and `pubapp-vocabulary/src`;
- `PUBAPP_OPEN_FINDINGS.md`, the saved sweep, `archive/PUBAPP_STRESS_SUITE.md`,
  `archive/PUBAPP_WIRE_LATENCY.md`, and commit messages on main;
- the prototype's source and its report; the notes in `simplicity-audit` named below.

This card holds no old code.

Sources: [code] read from source; [test] read from a test; [note] read from a comment, document,
ledger row or commit message. "Outside" means a note outside the repository. A unit is 1/50,800
point.

Old words, once each: "warm" is a placing made with kept answers at hand, "cold" one made with
none. A "thread" is the older system's chain of linked frames. A "pass" is the work for one frame
of it. The "anchor" of a paragraph is the mark that shows where it landed.

## L174. Tests that held placing as a whole

The short answer.
- Placed twice in one run: both systems. After reopening, in a fresh process: both. On a second
  machine: never (shape card 1, L107).
- Many edits taken back, ending on the first **placing**: no test in either system. The long
  do-and-undo runs compared the document, not the lines.
- Every kind of edit against a fresh placing: in neither system. The newer engine drew 11 of its
  27 kinds of action, on its simple placer only. With Typst on, four kinds were drawn.

### Newer engine: one document placed twice

| Test | Count | What "same" meant |
|---|---|---|
| three `a_long_run_from_the_..._seed_stays_true` in `distributor.rs` | 400 each | below |
| four `..._runs_the_same_twice` in `tests/corpus.rs` | 4 scripts, twice | project view, no lines |
| `building_twice_gives_equal_views_and_no_difference` | 1 | project view, no lines |
| `the_selected_geometry_matches_its_frame_record` | 62 cases | a pinned SHA-256 (L149) |

- The first row is the strongest. For each of 400 made-up texts and frame lists it required: no
  letter lost, doubled or moved; a second placing equal to the first, whole value; every line,
  place and left-over letter equal to a second placer written in the test; and placing begun at
  each later frame equal to the tail of the whole. Seeds, in base 16: 9E3779B97F4A7C15,
  D1B54A32D192ED03 and 8CB92BA72F3D8DD7. A seed that never reached a short frame, a broken word, a
  tab, mixed sizes or an overflow failed the test. [test] It covers the simple placer only.
- The corpus scripts compare the view of the project, its labels and its records. That view holds
  no placed line. [code]

### Newer engine: after reopening

- `publication_preserves_magazine_and_long_paragraph_positions`: the magazine and one paragraph of
  4,800 letters. Each is saved, opened in a fresh process, and exported. Every drawn shape's
  place, in units, must equal the window's, and so must the places read back out of the PDF.
  [test; the count is arithmetic, 120 times 40]
- `publication_round_trip_keeps_three_sources_and_the_selected_unit`: one shape at 6,117,502 units
  in the window, the diary, a reopened window, a fresh process and the PDF. [test]
- `native_save_labels_linked_frames_and_reopen_matches_after_incremental_typing`: three linked
  frames on three pages, one letter typed, saved, opened. Saved and fresh page records equal,
  whole value. Simple placer only. [test]
- `native_table_edits_reflow_one_grid_and_reopen_at_the_same_pixels`: a table's rows and the
  page's pixels equal. [test]
- `justified_spread_edit_and_publication` (4,097 letters, three frames of unlike widths) and
  `typing_across_the_cutoff_matches_a_fresh_window_and_publication` use the same save, fresh
  process and PDF comparison. [test]
- Two machines: **not found**. Searched as shape card 1 did; nothing newer was found.

### Newer engine: an edit made and taken back

| Test | Steps | Compared after undo |
|---|---|---|
| two `a_long_run_..._undoes` in `tests/chains.rs` | 500 each | frames, chains, words |
| two `a_long_run_..._undoes` in `tests/docket_text.rs` | 3,000 each | letters and marks |
| `tide_register_hanging_indent_survives_undo_redo_and_publication` | 1 | every shape's place |
| `native_swatch_paint_survives_reopen_and_undo_...` | 1, two documents | letters; pixels |
| `publication_reopen_ruling_survives_save_history_and_reexport` | 3 moves | one shape's place |
| `a_typed_missing_glyph_is_marked_without_hiding_the_story` | 1, by deleting | the page's pixels |

- Seeds of the first two rows: 2545F4914F6CDD1D and 5851F42D4C957F2D. They work on the engine's
  data alone, with no font and no placing. [test]
- The last row types a letter the font lacks and deletes it again; it uses no undo, and the simple
  placer (added, corrected 2026-12-10 by cross-check). [test]
- In the other rows the undo is one step deep. The full name of the fourth is
  `native_swatch_paint_survives_reopen_and_undo_without_changing_text_positions`. [test]
- `check_following_keys` (two tests) compares placing before its undo, and after it only the count
  of letters. [test]
- So "made and taken back many times over and ending on the first placing": **not found**.
  Searched: every function in the `verity-*` and `pubapp-*` crates that both undoes and places or
  draws, by a script over the whole tree.

### Newer engine: every edit against a fresh placing

1. `a_run_of_changes_shows_what_a_whole_build_shows`: 200 changes, seed 5EA40001, on a project of
   two chains. After each, the window's whole value (view and every placing) must equal one built
   from nothing. It must take more than 100 and refuse at least 1. [test]
   - The draw has 14 arms: insert (3 of the 14), delete a span, insert past the end (always
     refused), resize or move a frame (2), add a page, move a page, add a frame, join two chains,
     set a font, delete a frame, resize a page. What an arm cannot do becomes a rename. [test]
   - So 11 of the engine's 27 kinds of action are drawn. [arithmetic; test: the list in
     `actions.rs`] Never drawn, among others: splitting a chain, moving a frame within its chain,
     deleting a page, giving text without a home a frame, pictures, tables; nor size, bold, colour
     or undo. [test]
   - Typst was off in it, so only the simple placer was proved (text card 6, L149). [code]
2. `a_long_run_of_changes_shows_what_a_whole_build_shows`: the same, 10 seeds (5EA41001 to
   5EA4100A) of 1,000 changes. **Ignored**: "a soak, run by hand". No result of a run was found in
   the commit messages or notes. [test; note]
3. `a_route_kept_through_edits_is_the_route_placed_afresh`: 62 cases, 12 edits each, so 744
   comparisons. Four kinds in turn: insert one character, delete one, colour one letter, set a
   frame's width. After each, the journal is replayed into a fresh window and a fingerprint of the
   placing of every chain must be equal. The seed is the first eight digits of the case's pinned
   fingerprint. Typst on. The edited text has one or two linked frames. [test; note, outside:
   `VERITY_ENGINE_COMPOSER_SLICE1_REPORT_2026-11-22.md` counts the 744]
4. `incremental_typing_matches_whole_placement_after_linked_frame_edits`: 4 edits, 3 linked
   frames, simple placer. [test]
5. Ten tests in `verity-layout/tests/incremental_pour.rs` compare the kept pour with a fresh one,
   whole value: widths, heights, order and number of frames, fonts, marks, the 4,096-letter cut
   from both sides. Each edit is written by hand. [test]
6. `pour_edits`, an example program and not a test: steps of 10 kinds, in a round of 12, with the
   document put back to its start every 128 steps. It is compiled by the gate and never run by it.
   [code]
   - Run by hand on 2026-11-23: ten seeds, 96,000 edits to the magazine and 4,000 to 99,997
     letters of prose, 0 differences; 3,618 and 260 of the states ended in an equal refusal.
     [note, outside: `VERITY_ENGINE_COMPOSER_SLICE3_BUILD_REPORT_2026-11-23.md`]
   - That run was before the line source changed on 2026-11-24. A later run: **not found** in the
     notes or commit messages.
- What a run of drawn edits had caught before: a spike that placed again from the edited frame
  kept a stale line in the frame before it, in 8 of 8 edits at a frame's first word, 8 of 240 at a
  line's start and 1 of 1,500 drawn at random. Its own 1,000 checks had passed, because the words
  it typed never split a word at a frame's start. [note, outside:
  `PROTOTYPE_WHOLE_UNIT_COMPOSER_BLINDED_REVIEW_2026-11-22.md`] The edit that splits a frame's
  first word is a kind of its own in item 6. [code]

### Older system: one document placed twice

- `warm_cold_and_edit_away_and_back_agree`: one story warm, cold, then changed and changed back.
  Four placings, one trip away and back. "Same" is the layout fingerprint. A twin,
  `..._on_the_two_pass_chain`, does it for a chain whose pages change size. [test]
- `three_separate_processes_agree` and its two-pass twin: 3 fresh processes and this one. [test]
- `the_digest_is_the_same_under_a_perturbed_environment`: 6 settings (two time zones, two
  languages, one thread, another folder), both paths, each in a fresh process. [test]
- `every_shape_is_stable_across_recomposition`: 6 made-up documents, 3 placings each; long ones
  cut to 150 paragraphs from each end. [test]
- `a_two_run_chain_composes_identically_warm_cold_and_concurrent`: 240 paragraphs, over 9 pages,
  two engines on two threads at once. [test]
- `threaded_identity_and_completion_ignore_cache_warmth`: 10 paragraphs in 3 linked frames. [test]
- By hand: `measure soak`, 3,000 placings of changed copies and then the first one again; the
  fingerprint had not moved. 600 on a second document, the same. [note:
  `archive/PUBAPP_STRESS_SUITE.md` section 7]
- Second machine: never (shape card 1, L107; P8-292).

### Older system: after reopening

- `the_stage_zero_fixture_projection_and_digest_survive_save_and_reopen`
  (`pubapp-doc/tests/persistence.rs`): the standard text saved, opened and placed again; layout
  fingerprints equal, and equal again in a child process. It is the only one found. [test]
- Every other reopening test compares the document's fingerprint, which holds no placed line.
  [test; card P, L83]

### Older system: an edit made and taken back

- By the document's fingerprint only. `undo_reopen_and_crash.rs` does it for 5 changes (a frame
  added to a chain, a text placed in one, a parent page worn, a note's mark, a caption), one step
  each, then once more after reopening. [test]
- By hand: `soak_write_lane`, 4,000 edits; 39 walks of 8 steps back and 8 forward, and 17 closings
  and openings, each returning to the same fingerprint. Text edits only; nothing was placed.
  [note: the same archive file, section 7.5; code]
- Ending on the first placing: **not found** (the same search; the undo cases in
  `browser_behaviour.mjs` compare the document's fingerprint).

### Older system: edits against a fresh placing

All compare linked frames placed with kept answers against placed from nothing, after one change.
"Same" is every line, word run and place as text, unless said.

| Test (file) | Comparisons |
|---|---:|
| `every_input_a_pass_reads_is_in_its_address_or_its_digest` (`thread_cache_inputs.rs`) | 36 |
| `linking_or_unlinking_a_frame_at_a_threads_end_composes_the_same_cold_and_warm` (same) | 48 |
| `a_kept_block_at_a_seam_depends_on_nothing_past_it` (same) | 64 |
| `a_table_opening_at_a_seam_depends_on_every_row_of_it` (same) | 38 |
| eight `cold_and_warm_compositions_agree_...` (`repro_thread_passes.rs`) | 218 |
| `a_longer_cell_in_a_tables_last_row_composes_the_same_cold_and_warm` (same) | 10 |
| `a_document_composes_the_same_cold_and_warm_after_an_edit_past_the_seam` (same) | 6 |
| four in `table_cache_currency.rs` | 1 each |
| six in `pubapp-doc/tests/incremental_layout.rs` | 1 to 3 chapters |

- [test; counts by arithmetic on the loops; 218 is also in commit 2bbf1277e]
- No seeds: every change is written by hand. Drawn changes entered the older system once, for
  opening a damaged file, not for placing (P8-299, closed). [note]
- The first row is the nearest to "every kind". It changes one input at a time, 34 changes and 2
  placings stored by an export. 29 of the 34 must also move a cold placing, or the test fails: a
  review had found 4 changes that moved nothing, so their cases could not fail. [test; note:
  592ff4d49]
- It walks the inputs of placing, not the kinds of request the document takes.
- The six in `incremental_layout.rs` go through the document: a blank page put in, chapters put in
  another order, a frame's corner moved, a chain across two sections, a frame linked at the end, a
  paragraph added. They compare the whole layout, the cut points, what was left over and the map
  from text to frames. [test]
- **A second placing inside every test.** From 2026-11-12 each pass was placed over a part of the
  story only. In test builds the same pass was then placed over the whole rest of the story, and
  the test stopped if the two kept anything different. It is off in the product. Held by
  `the_window_oracle_runs_in_this_binary_without_being_asked`. [code; test; note: 20c7a998e,
  e4098a2e1]
- It could not see a stale kept answer, because it compared two fresh placings. The 218
  comparisons were added for that. [note: `repro_thread_passes.rs`]
- Still ignored: `audit_table_free_suffix_acquiring_a_table_diverges_warm_and_cold`. A story with
  no table gained one at its end and the two fingerprints differed. Its comment says it awaits a
  row; none was found. Whether it would fail today was not run. [test]

**A check in the running product.** After a letter was set by the quick path, a second thread
placed the text in full and compared. Each line of the two was compared, rounded to 0.01 point; a
difference was counted and printed. [code: `report_disagreement`] 299 of 300 letters on a 93-page
book took the quick path, with 0 differences. [note: `archive/PUBAPP_WIRE_LATENCY.md` section 12]
On six made-up templates it then did differ, on the first one or two letters at each new place: 50
lines against 62, which was a difference in how many pages each held, not in where lines stood.
Later that count was 0 on all six. [note: sections 13 and 15] Which change ended it: **not found**
there or in the commit messages that name the check.

### Nesting prototype

- One document, one save, one reopening in a fresh process. It set the paragraph again, and asked
  for equal letters, leftovers, outlines, 13,000 final places and page pixels, all exact. [code:
  `main.rs`; note: the R10 report]
- The view was panned and zoomed and brought back, and the places had to be the same (text card 6,
  L149). No edit, no undo, no seed, no second machine. [code; note]

### The saved placing compared on opening: did it ever find a difference in real use?

**No case was found, and no real use was found for it to happen in.**
- The save kept a placing from 2026-11-20 (93a33c261) and the last commit on main is of
  2026-11-27. [note: git history]
- A note of 2026-11-15 records as settled that no document made with the program existed outside
  its tests. [note, outside: `DECISIONS.md`] No later note says otherwise.
- Looked for a report of one: the messages of every commit on main that touches a `verity-*` crate
  since 2026-11-15, the ledger, `docs/`, `archive/`, `journal/`, and every `.md` of the audit
  folder that may be read, for the words of the notice, "diary" and "reopen".
- Looked for a saved file that shows one: the only saved newer project the repository tracks is
  `verity-shell/tests/fixtures/diary-v2`. Its placing lacks the drawn shapes, so it is reported as
  missing evidence and not as moved (text card 2, L132).

The differences its tests made by hand:

| What was changed in the saved file | What opening said |
|---|---|
| a frame's left edge by 1 unit | "Page 1, frame 1 x moved by -1 Length ticks." |
| the tab stop's recorded distance | "... the tab stop distance changed from "48 pt" to "36 pt"." |
| one shape, 6,117,502 to 6,117,504, and the rules' name | the choice of two (L132) |
| the rules' name only | named, nothing asked |
| the font file's fingerprint | named; keeping was not offered |

- Tests: `inspection_reports_a_reopened_layout_change_and_preserves_both_saves` (rows 1 and 2) and
  three `publication_...` tests named in text card 2. [test]

**The same comparison in the PDF export** (added, corrected 2026-12-10 by cross-check). The command
that writes a PDF from a saved file, with no window, also placed the text afresh and compared it
with the saved placing. It asked nothing. Where a place, font or line of text set by the pour
differed, it wrote the PDF from the **saved** placing. If that could not be rebuilt, for example
because a font had changed, it stopped with "The saved placement cannot be exported faithfully." and
the reason. Text set by the simple placer was exported as placed afresh. [code: `export_pdf_as` in
`new_engine.rs`, `Snapshot::changed`] No report of a difference met there was found either.

A change that would have shown itself, had a file been kept. From 2026-11-23 the old placer put
one shape at 6,117,503 where Typst put it at 6,117,502, and the next day the window took Typst's
place. [note, outside: the slice 3 report; note: 28c231951] No saved file of those two days was
found among the tracked files.

**The check at saving.** Before the simple placer's text was recorded, the whole chain was placed
again if its last placing had only begun part-way. A difference stopped the record of the pages
with "The full placement of C differs from the editor.", where C is the chain. Text placed by
Typst was recorded as shown, with no second placing. No report of this sentence being met was
found, and no test makes it appear. [code: `page_diaries` in `new_engine.rs`; search of the tree
and the notes]

**The older system's nearest thing.** It saved no lines (card P, L83). But an approval kept a
fingerprint of each page's drawing, and a delivery drew the pages again and compared.
- The words: "page N composed differently than approved under the same state hash, engine and
  posture; the determinism claim failed and nothing was delivered". [code: `pages_match_approval`]
- Both times it fired, the placing was not at fault. P8-550 (closed): the approval was drawn for
  the screen and the delivery for a press. P8-642 (closed): an edit arrived while the delivery was
  at work. Neither was found by a test; an acceptance run and an audit found them. [note]
- Both are now refused first, by name: `approval-posture-differs` and `approval-document-moved`.
  Tests: `a_delivery_of_another_posture_than_approved_refuses_by_name_and_not_as_determinism`,
  `an_edit_landing_mid_delivery_is_refused_as_the_document_moving_and_not_as_determinism`. [test]

## L175. Faults of frames, placing again, kept answers, pages and nesting

How it was searched. `PUBAPP_OPEN_FINDINGS.md` holds 818 rows. 459 hold a word of the subject
(frame, chain, thread, overset, overflow, page, nest, compose, fragment, reflow, layout). The
titles of all 459 were read and 127 rows were opened in their text. 97 rows are listed below. The
other 367 were set aside on the title or the text: in them the word meant the browser window's own
panels, "page" as web page, saving, the PDF's inner structure, colour, fonts, import of other
things, templates, or the notes and tools themselves. The titles of the 359 rows with no such word
were read too; 5 of them are listed. Rows that the question list gives to other cards (P8-153,
184, 189, 228, 233, 310, 316, 329, 434, 487, 559 to 562, F-05, ST-32) are
left to them. No
row is about a page inside a page. Also searched: `docs/audit/exception_register.csv` (158
entries; 28 of them, with three or more such words, read), `journal/`, `docs/`, `archive/` (its
notes on linked frames), commit messages, and the follow-up and debt lists of the audit folder.

"Open" means listed by the sweep. "T6" means text card 6, L150, tells the fault in full; only what
it leaves out is added. "Found by reading" covers reviews and audits. **By what the rows say, no
fault below was first caught by a standing test, unless the line says so.** The test named is the
one that holds the repair; each was found in the tree, and runs unless the line says it is
ignored. Where a line has no mark, the fact is [note: the row or commit it names] and the test is
[test]. "None catches it" rests on a search of the crates and tools for the row's name and its
subject.

### The named rows that concern the subject: 12 of 14

All are of the older system.

- **P8-185** (closed). A chain longer than its text left frames blank, and nobody was told. The
  server sent the count of empty frames; a search of the window's code for it found nothing. Trap:
  the notice had been made for text that does not fit, when that was the only way a chain could
  fail. Found while listing what a wrong chain looks like. Now: "The story ends before its thread
  does: N linked frames stay empty.", at the lowest level. Test: `preflight: a thread the story
  does not fill is reported, quietly` (`harness.test.mjs`).
- **P8-446** (closed; T6). A table in a list of unlike pages was refused as "internal emitter
  fault". Trap: the cut for a new page shape is planned at the last paragraph before it, and every
  cell is a paragraph, so the cut fell inside the table. It is still refused, in these words: "the
  table beginning at block B runs across page N, where the chain changes page geometry; a table is
  laid as one engine call and cannot change page geometry part way through".
- **P8-448** (open; T6). Trap: one path asked "is this paragraph blank?" of its letters, the other
  of what was drawn. A paragraph of only a no-break space failed the other way round: 6 paragraphs
  in, 7 marks out. Tests: `a_paragraph_that_draws_nothing_threads_as_the_page_lane_composes_it`,
  `a_run_of_paragraphs_that_draw_nothing_threads_past_a_frame`.
- **P8-453** (open in the ledger and the sweep; T6). The row was run again on 2026-11-12 over 36
  heights of the first frame, 90 to 160 points, and the fault did not come back. The place to go
  on from is now chosen by order in the text.
  `a_plate_filling_a_frame_never_skips_the_heading_after_it` is a passing check; the row was left
  open. [test; the count is arithmetic]
- **P8-485** (closed; T6). At a frame height of 80 points, bytes 10 to 20 of one paragraph were on
  no frame. Ruling: give back. The frame stops at the first place where any column was cut, and is
  drawn again without what it gave back. Trap: "the furthest text drawn" was taken for "all text
  up to there". First test: `a_columned_frame_whose_columns_run_out_unevenly_loses_the_gap`; its
  name still tells the fault; it is no longer ignored.
- **P8-486** (closed; T6). One column of a table stood at 95.9685 points in one frame and 52.3825
  in the next. A row taller than its frame is still refused, by name.
- **P8-666** (closed; T6). Trap: to find where a frame runs out, the old system laid on past its
  foot; every picture met on the way was then judged against that frame. The document refused any
  picture in linked frames before this point, so only a direct call met it.
- **P8-696** (open; T6). One missing hyphen stood at 171.961, 127.853. A first line 142.006 points
  wide had its second word at 43.61 in the text layer and 42.40 in the picture. Why the line lost
  its spacing was not found. `every_frame_is_drawn_where_its_text_layer_stands` runs and does not
  look at either.
- **P8-617** (closed). A rule against a lone line at a frame's head or foot moved nothing. For a
  paragraph and a list item it was written inside the paragraph, where Typst does not read it. For
  a pull quote, an aside and a grid it was stored and never written. A page break asked of a table
  cell was stored and never done. Trap: the fingerprint moved, so the change looked real. Found by
  an audit's sweep of every setting. Tests:
  `a_widow_or_orphan_rule_on_a_quote_or_a_paragraph_moves_a_line`,
  `a_page_break_on_a_table_cell_is_refused_at_the_door`.
- **P8-643** (closed). Heights of pictures were worked out from a measured line and kept with the
  revision they were measured at. One edit anywhere made every one read as out of date: measured
  at revision 9, judged stale at 12, the same engine both times. Trap: "older" was taken for
  "wrong". Test: `a_refit_basis_stays_current_through_later_edits_by_the_same_engine`.
- **P8-649** (open). The same kept measure was judged twice by two rules, one by the engine and
  one by the numbers within a tolerance, so the two could disagree. A template made at one size
  and used at another pinned 12.141 points where the engine measured 15.336. None catches it.
- **P8-740** (open). In the native window a page refused because the whole document could not be
  built just then was not asked for again until the zoom changed. The page stayed striped. Trap: a
  refusal that passes and one that does not were answered alike. Two tests hold it **as it is**:
  `a_refused_build_refuses_every_wanted_page_with_its_reason` and
  `a_refused_page_is_shown_refused_said_once_and_asked_again_at_a_new_scale`.

### The other two, one line each

- **P8-192** (closed): the count of list paragraphs in an imported file missed bullets set by a
  style.
- **P8-444** (closed): a sign at the start of a bracket was code to Typst and plain text to the
  author.

### Not named by the list: text sent into frames (older system)

Told in full by T6: **P8-443**, **P8-445**, **P8-451**, **P8-452**, **P8-454** (open), **P8-490**,
**P8-491**, **P8-695** (open). Added here:
- P8-451: at a frame height of 300 points one frame drew bytes 20 to 32 and the next 20 to 28.
- P8-454: the first of three frames drew 1,728 shapes where the text it kept draws 288. [note:
  785b551d9]
- P8-695 also takes the empty first rows of a table: each adds 10 points inside a frame and
  nothing at a frame's head.

Others:
- **P8-575** (MUST FIX, closed). Text too long for its one frame was drawn below the frame and
  exported as clean. The same loss in linked frames was reported. Trap: two paths, and only one
  read the fact. Found by working through a catalogue. Test:
  `a_story_that_overflows_its_single_frame_is_disclosed_as_overset`.
- **P8-558** (MUST FIX, open). Each frame's pass laid the whole rest of the text. The text handed
  to Typst was 4.08, 6.81 and 12.29 times the story at 12, 24 and 48 paragraphs. A book of 411
  pages and 399 linked frames never finished; memory stood at 11.0 GB when the run was stopped.
  Each pass now takes a part of the text. The row asks for the whole book through the product, and
  no test does that. Test of the part:
  `a_threaded_pass_emits_its_own_window_not_the_whole_remaining_story`.
- **P8-183** (closed). A frame could be in two chains, or in one chain twice; both were answered
  as success. A repeated frame was counted twice in the number that the overflow warning used.
  Trap: a comment in the window said the document refused it. Tests:
  `a_chain_refuses_to_name_one_frame_twice`, `a_frame_two_chains_both_want_is_refused_by_name`.
- **P8-319** (closed). Clearing the box of one frame in a chain of boxed frames was accepted. The
  document could then neither be placed nor, after its next full save, opened. Trap: the rule was
  asked when a box was set and not when it was cleared. An audit found 17 commands of that shape.
  Test: `every_closure_hole_is_refused_at_the_command_door`.
- **P8-225** (closed). "Link" clicked twice: both were answered as applied, and the chain held one
  frame. Trap: each click sent the whole list as last drawn. Found by a browser case that failed.
  Test: `appending_a_frame_twice_is_answered_as_a_no_op_rather_than_applied`.
- **P8-182** (closed). Two commands promised to shorten a chain and could not; the window said
  "Applied." Test: `the shell offers no control that changes the live chain's length`
  (`browser_behaviour.mjs`; the tree's name has a curly mark).
- **P8-564** (open). No control put a text into a chain, or moved or deleted a paragraph.
- **P8-571** (open). The control for columns rewrote every page with the chain's frames, so a
  document whose pages differ was refused, and one frame's columns could not be changed.
- **P8-591** (closed). Binding a chain to the page's text area used a margin of 36 points for
  every page, because the window read a name the server did not send. Boxes stood 15.02 points
  into the margin and were 21.54 by 35.72 too large. Trap: its own tests built the page in another
  shape. Test: `the_bind_thread_rect_reads_only_keys_the_state_wire_publishes_on_a_page`.
- **P8-389** (open). A comment says linked frames are the only path an export takes; it takes the
  one-frame path too.
- **P8-618** (open). A debug build stopped with a panic on a German table, 20 words before it; a
  release build goes on. None catches it (shape card 1, L107).
- **ST-31**, **ST-36** (closed; T6). What Typst does after a block, and what a columns box does.
- **P8-450**, **P8-457** (closed; T6). Typst's warnings thrown away, then filling the record.
- **P4-14** (closed). No test had ever placed two pictures in one text. **P4-19** (closed). A
  picture too wide, on a page not asked for, passed on one path and was refused on the other.

### Not named: pages, page shapes and page numbers (older system)

- **DEBT-1** (closed as accepted). Where the page shape changes, a paragraph that spans three
  pages leaves no place to put the change, so the wrong page shape is used and reported. Shapes
  three and later are placed by an estimate. Tests:
  `pages_carry_the_geometry_their_slot_authored`,
  `a_page_under_the_wrong_margins_says_so_even_at_the_same_trim`. **DEBT-3** (closed): that report
  did not reach the window. Test: `the_layout_wire_publishes_each_pages_real_slot_fit`.
- **P8-178** and **P8-241** (closed). A page as placed and a page of the document were both called
  by a number, and the two lists differ: 19 placed pages against 24. 7 places in the window, then
  16 more, used one for the other. One of them wrote: a drawn shape went to another page. First
  found by the first test in a real browser. Test:
  `a_composed_page_carries_the_document_page_it_is`.
- **P8-71** (closed), **P8-350** (open). A page's inside margin was taken as its left on every
  page. On a left-hand page the box moves by the difference, 51 against 42 points. None catches
  P8-350.
- **P8-563** (open). No facing pages: a parent page has no left or right side.
- **P8-566** (open). A reopened book showed the program's own sample text, because the window took
  the first chain that held a text.
- **P8-113** (closed). The program's sample document was built with 1 page in place of 24, as a
  trial, and all 79 tests of the window's server passed. Trap: 24 like pages are kept as one
  entry, and the entries were counted. Test:
  `the_session_document_has_one_page_per_page_of_its_chain`. **DEBT-2** (closed): the same word
  had been used for pages and for entries.
- **P8-51**, **P8-579** (closed). A count of pages with no limit. The second, at 4,294,967,295,
  asked for 377,957,121,960 bytes and ended the process, even for a trial. Limits now: 200, and
  the most pages a saved document may hold. Tests:
  `the_published_chain_length_range_is_the_one_the_wire_enforces`,
  `a_huge_variant_slot_count_is_refused_before_anything_is_allocated`.
- **P8-625** (open). Making a trial design live on a chain of unlike pages, then undoing it, gave
  every page the first page's size: 481.89 by 680.31 where one had been 400 by 600. Trap: the undo
  kept one page's values and wrote them to all. None catches it.
- **P8-277** (closed). A deleted frame came back on top of its page's order, not in its place.
  Held by a row of `undo_restores_the_state_hash_for_every_command`. **P8-227** (closed):
  overlapping frames could be made and saved, and then not opened. Test:
  `overlapping_bounded_frames_read_back_from_a_checkpoint`.
- **P8-90** (closed). The window said "Overset: 0 pages past the chain": the fact came from one
  placing and the count from another. Test: `P8-90: the overset fact and its count come from one
  envelope`.
- **P8-297** (closed by a ruling). Asking for page 9,999 gives no page and no refusal. Test:
  `an_out_of_range_page_is_answered_by_absence_rather_than_clamped`.
- **P8-438**, **P8-439**, **P8-690** (closed). Two texts on one page in the PDF: paragraphs of the
  same name became one; a list going on to the next page became two because another text stood
  between; and the repair of that joined one text's list to the next text's. Tests:
  `two_stories_sharing_a_block_id_keep_their_own_text_role_and_element`,
  `a_list_continuing_past_another_chains_block_on_its_page_stays_one_list`,
  `a_list_ending_one_story_and_a_list_opening_the_next_stay_two_lists`.
- **P8-442** (closed): a page with no text broke a table in the PDF. **P8-175** (closed): the
  window drew pictures over text whatever the page's order said. **P8-250** (closed): page sizes
  drifted through millimetres (shape card 1 has the arithmetic).
- **ST-2**, **ST-3**, **ST-27** (closed): a frame's text width was worked out in 5 places and its
  height in 3. **P8-283** (closed): "inside its page" was written out 6 times. **SYS-1**,
  **SYS-3** (closed): page size had no limit, and the limit on columns was written twice.

### Not named: kept answers and placing again (older system)

Placement card 2 has this subject. These are the rows met here.
- **P8-236** (closed). Every test of repeat runs used pages of one shape, so the path that places
  twice, where the second source is made from the first placing, had none. No difference was found
  when it was covered (shape card 1, L107). Tests: the two-pass twins under L174.
- **P8-226**, **P8-237** (closed): minus zero and zero in a page's numbers made two keys for one
  document (shape card 1, L107).
- **P8-23** (closed). Of the 29 numbers in the key of a placing, the test could reach few: not the
  page's height, a margin, the gutter, or 6 of the 7 type settings. Test:
  `every_input_identity_leaf_moves_the_identity`. **P8-49**, **P8-50** (closed): the check for a
  stale placing compared a request with itself; a placing made to verify carried no key.
- **P8-73**, **P8-343** (closed). A change of a frame's columns was not declared as a change of
  shape; a command that forgot to declare anything was taken as "the layout moved".
- **F-02** (closed): a placing of one trial design could be shown for another. **P8-248**,
  **P8-278** (closed by a ruling): the window compared its own guess of the revision with itself.
  **F-06** (closed): a failed request left the newest one waiting.
- **P8-311** (open, accepted). Any edit changes the key of every page of a plain chain. An edit to
  the last of 150 paragraphs lost page 1. It was measured and left.
- **MEM-1**, **P8-124**, **P8-156**, **P8-157** (closed), **P8-160** (accepted), **P8-493**
  (open). Kept answers with no limit: Typst's memory grew from 3.4 MB to 5.78 GB over 2,000 edits;
  two of three ways in never emptied it; every trial design kept its last placing; the "empty the
  caches" door emptied one that held nothing; 64 pages was the limit and nobody had read its size
  (about 5.6 MB). A 500-page text still settles at about 1.0 GB. Tests:
  `composition_enters_only_through_the_coordinator_worker_which_evicts`,
  `resetting_the_caches_reaches_the_cache_the_worker_is_serving_from`.
- **P8-9** (closed): after a change of type, the line grid was worked from the new page and a line
  height one placing old. **P8-648** (closed; T6): the other half of P8-643.
- **P8-550**, **P8-642** (closed): told under L174.

**Faults of linked frames with no row.** Five rounds of review, 2026-11-12 and 13, each looked for
a difference between kept and fresh. All are mended. [note: the commits named; test]

| What was wrong | How often | Commit |
|---|---|---|
| a table measured in the wrong frame | 1 of 6 edits | 5812189d1 |
| the last column sized from later rows: 53.314 kept, 56.667 fresh | not given | bd82eca3c |
| a row moved on, but only its first cell was in the key | 21 of 144 | 2bbf1277e |
| a frame linked or unlinked at the end: last and middle frames mixed up | 86 of 126 | f0d23102c |
| a style's number depends on the whole text, and was not in the key | not given | bc4b69301 |
| a table opening at a frame's foot depends on every row | 8 of 38 | 314299861 |
| an empty first cell: no frame measured the table | 8 of 31 heights | 6d4584bde |
| a frame drawn again took another style's colour | not given | f48bd7aff |
| a frame drawn again sized its table's columns afresh | 5 of 594 | f48bd7aff |
| an empty last column was not measured | not given | 0cfb7646f |

- Tests: those of the table under L174, with
  `a_table_whose_first_cells_are_empty_lays_as_the_table_laid_whole` (four tests share that
  start), `a_cut_frame_is_drawn_in_the_numbering_export_resolves_it_with` and
  `a_column_with_no_text_in_it_is_measured_with_the_rest`.
- The trap in all: a frame's answer was kept under the text it showed, and it depended on text it
  did not show.
- Faults the same reviews found in the shorter passes: a text that one frame could hold was
  refused once a second frame was linked (40-point type set at 4); on one text the search for a
  part failed at all 8 frames and cost 56 placings, with more text handed over than laying the
  whole each time; a picture too tall for the last frame was called "overset", and then a picture
  far past the last frame was refused by name. Tests:
  `a_story_the_whole_story_pass_composes_is_never_refused_by_the_window_search`,
  `a_window_search_that_gives_up_costs_no_more_than_the_whole_story_pass`,
  `a_figure_too_tall_for_the_last_frame_is_refused_by_name`,
  `a_picture_only_in_the_last_frames_overset_is_an_overset_not_a_refusal`.
- **P8-772** (open). The test of where a frame is drawn asks only that something stands at each
  run's start. A deliberate fault in the columns passed it, and drew text elsewhere in 15 frames.

### Not named: faults an audit recorded and no ledger row tells (older system)

From `docs/audit/exception_register.csv`. Each was read again in this commit's code and still
stands there. [note; code] No test was found that catches any of them. The audit ties two of them to
closed rows, EX-120 to P8-362 and EX-21 to P8-49, and says each closing is contradicted [note:
`defect_dossier_v2.md`] (corrected 2026-12-10 by cross-check).
- **EX-26.** Two rules for "fits". A frame is called full by the line's baseline, within 0.0001
  point. A line is cut by its lowest point, within 0.5. So a line whose tails hang out by more
  than 0.5 stays in its frame when it is the last of the text, and moves on when any line follows.
- **EX-134.** One text could be placed in two chains. By the audit's reading, the export drew it
  twice and other readers took the first chain. A test holds the double placing **as it is**, until
  the owner rules on it: `today_one_story_may_be_placed_in_two_flows` (pubapp-doc
  `tests/link_flow.rs`) (corrected 2026-12-10 by cross-check) [test].
- **EX-120.** Making one text's trial design live resized a page that another text also used
  (placement card 3, L163).
- **EX-91.** The rule "stay inside the text area" took the inside margin as the left one on every
  page.
- **EX-21.** A request to verify could be answered with the placing of a newer document, after an
  edit and an undo. The everyday path asks one question more and refuses.
- **EX-52.** An import moved the window to a new chain; undoing the import did not move it back.
- **F5-20**, named in a test file only: an import put its pages before those already there. Two
  tests, both ignored: `a_word_import_leaves_the_existing_page_first`,
  `an_idml_import_leaves_the_existing_page_first_and_keeps_its_own_order`.

### Notes on linked frames, with no row (older system)

From `archive/PUBAPP_PHASE16_THREADS.md` section 9 and `PUBAPP_FRAME_LINKING_SEMANTICS.md`
sections 7 and 9. [note]
- A refusal told a person the wrong thing. It still said a boxed frame could be a chain's only
  member, after linked boxes had been allowed.
- Almost every test of linked frames gave each frame a page of its own. Two linked frames on one
  page were first composed from a real document on 2026-08-26; it worked.
- On such a page the typing box was laid over both frames and the gap between, because a paragraph
  was looked for on the page and not in the frame. Test: `two frames linked on one page compose as
  one page, and the shell paints both` (`browser_behaviour.mjs`).
- The fingerprint sent for a shared page covered only its first frame's words. Nothing read it
  yet.
- A checker of frames gave 22 false findings on a real document: like frames are kept as one
  entry, and its own test used three unlike frames.
- Taking a frame out of the middle left it blank on its page, and nothing said so. It was judged
  right.

### The native window over the older system

- **P8-742** (open): 1.43 GB at the first page of the largest test book, spent before any page was
  shown. **P8-744** (open): 6 pages asked for one by one built the whole document 6 times.
- **P8-747** (open): a drawn page was kept under its place in the order and not its revision.
  Nothing in that window could edit then.

### Newer engine

The ledger holds no row on its frames, chains or kept placings. Its rows that name `verity-shell`
are about the older document's window or PDF import. Told in full by T6: Typst choosing which
frame a line goes in; text stopped at a change of width; the line before; paste at a frame's turn;
Typst's memory. Others, from commits and notes:
- **P8-776** (open): one page with a size too large stops the import of every page asked for.
  **P8-778** (open): a check of one later page compared it with page 1 of the export.
- A change far off. An edit in frame 14 moved how letters were grouped in frame 39. Lines that had
  come back into step were not proof. The test's case: one piece of text ends at 65,535 bytes, and
  an added accent moves that end. Test:
  `a_distant_typst_marker_moving_after_an_edit_invalidates_suffix_reuse`. [note, outside:
  `VERITY_TYPST_INCREMENTAL_LAYOUT_REVIEW_2026-11-25.md`; test]
- At first the words were placed once, at opening, and "is this page current" asked only the
  project's view. Found by review before any edit could be made. Now only touched chains are
  placed again. Test: `only_the_touched_chain_is_placed_again_and_the_rest_are_shared`. [note,
  outside: `VERITY_ENGINE_FOLLOW_UPS.md`, TD-68; test]
- The saved page record named Typst as the placer of text whose places came from a PDF. Now it
  says "by recorded PDF"; held by
  `publication_round_trip_keeps_three_sources_and_the_selected_unit`. [note, outside:
  `VERITY_ENGINE_TECH_DEBT.md`, TD-75; test]
- Deleting a page reported the chains it touched in lists that had to be paired by position. It
  now gives one entry for each chain. [note: bdccc3590] A refused change used up ids, and a join
  did not say which frames had changed chain: door card 6.
- A second "keep" of a saved placing could drop the first: text card 2, L132.
- A frame wholly off its page was allowed and no rule said what it meant. [note, outside: TD-31]

### Nesting prototype

- No ledger row and no archive note. The one fault recorded is rounding too soon: 3,586 of 13,000
  places (card B2). [note]
- What its report says was never tried is in cards B and B2: more than one level, more than one
  paragraph, a second machine. [note: the R10 report]

## Not found, in one place

- L174: a second machine for any placing; many edits taken back and ending on the first placing;
  every kind of edit against a fresh placing with Typst on; a result of the long soak; a run of
  `pour_edits` after 2026-11-24; the cause of the quick path's 50 lines against 62; any difference
  found on opening in real use. Where each was looked for is said beside it.
- L175: nothing is left out. How often four faults of linked frames showed is "not given": their
  commits do not say.
