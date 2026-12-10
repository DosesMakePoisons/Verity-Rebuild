# Lesson card Text 6: refusals, caches, tests and faults

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed.

## What I read

- Newer engine: `verity-layout` (all of `src`, and its tests `cache_eviction.rs`,
  `incremental_pour.rs`, `checked_pour.rs`, `settled.rs`, `line_agreement.rs`); `verity-placer`
  (source and tests); `verity-engine/src/distributor.rs` and `tests/distributor.rs`;
  `verity-shell/src/native` (`new_engine.rs`, `poured.rs`, `showing.rs`, `route.rs`,
  `route_sentences.rs`, `route_census.rs`, `typst_text.rs`, `typst_confirmation.rs`,
  `saved_pour.rs`, `tables.rs`, `table_panel.rs`, `inspector.rs`, `worker.rs`, `pdf_export.rs`,
  `publication_cases.rs`, `oracle.rs`); `verity-corpus` (names of its tests, its runner).
- Older system: `pubapp-validation/src` (`composer.rs`, `typst_adapter.rs`, `fault_log.rs`,
  `fragment_cache.rs`, `request_pass.rs`, `thread.rs`, `rebreak.rs`) and its tests;
  `pubapp-vocabulary/src` (`seam.rs`, `request.rs`, `layout.rs`, `identity.rs`);
  `pubapp-doc/src/cache.rs`; `pubapp-harness/src` (`coordinator.rs`, `routes/export.rs`,
  `tests/export_goldens.rs`) and `web` (`preflight.js`, `chrome.js`, `engine.js`).
- Notes: `PUBAPP_OPEN_FINDINGS.md` and its saved sweep; `journal/04-composition-and-threading.md`;
  `docs/adr/0002`, `0003`; in `archive/`: `PUBAPP_WIRE_LATENCY.md`,
  `BENCH_PAST_OPTIMISATIONS.md`, `PUBAPP_PARALLEL_COMPOSE_FEASIBILITY.md`,
  `STAGE0_DECISION_RECORD.md`, `SESSION_ARCHITECTURE_TRANSCRIPT.md`,
  `DEFERRED_TYPST_ENGINE_ADAPTATION_PROPOSAL.md`, the full ledgers; commit messages on main.
- Outside the repository, in `simplicity-audit`: the files named beside each fact.
- Nesting prototype: its own four source files, `check_qemu.py`, its results and R10 report.

This card holds no old code.

Sources: [code] read from source; [test] read from a test; [note] read from a comment, document,
ledger row or commit message. A unit is 1/50,800 point, the newer engine's whole-number length.

## Words and paths a reader needs first

The newer engine had four ways to place one chain's text. They are named here once.

- "Checked": the everyday path. Each paragraph goes to Typst alone, at one width and unlimited
  height; the old engine then sets the finished lines into the frames itself [code:
  `verity-layout/src/derive.rs`, `pour.rs`].
- "Simple placer": the old engine's own line breaker, with no Typst in it. It was used in the
  window when the text held a widening, line-start or adjustment mark, when letters of two inks
  would join into one shape, or when imported PDF text that had been edited held a tab [code:
  `place_by_route`, `engine_mark_reason` in `verity-shell/src/native/new_engine.rs`].
- "Settled": a whole chain handed to Typst at once. Its one-cell form still set table cells. Its
  chain form stayed in the code, but the window's path no longer reached it: with Typst on, text
  went by "checked"; with Typst off, Typst was not asked [code: `place_by_route`, `tables.rs`].
- "Replayed": the drawing commands kept from an imported PDF [code]. It is not text setting and
  this card leaves it out.

The older system asked for one story in one frame or one run of equal pages ("single"), or for a
chain of linked frames as one Typst composition per frame ("threaded") [code: `thread.rs`].

## L146. Everything the engine could answer besides lines

### Newer engine

**Text left over past the last frame.** An answer, not a refusal.
- The result carried the place of the first letter that did not land [code: `overflow_from`].
- The author met a red square, inside the bottom right corner of the chain's last frame. The
  words "More text than these frames hold." were printed on the program's text output, once
  however many chains did not fit; the window had no way to show a sentence over a page [code,
  note: `showing.rs`, `window.rs`]. The Inspector said "Overflow starts at character" and the
  place, or "The final empty paragraph did not fit." [code: `inspector.rs`].
- Everything that fitted was still drawn [code].
- The PDF export refused the whole file: the frame's id, then "text overflows its frame chain"
  [code: `pdf_export.rs`].
- Tests: `frames_too_small_mark_the_last_frame_and_not_the_first` (verity-shell
  `new_engine.rs`), `an_unplaced_empty_paragraph_can_land_when_another_frame_is_added`
  (verity-layout `tests/incremental_pour.rs`) [test].

**A word wider than its frame.**
- Checked: not reported at all. Typst returned the line too wide; nothing in this path compares
  a line's right end with the frame, so the line ran past the frame's side with no mark, no
  sentence and no refusal on export [code: search of `horizontal_overflow` in all `verity-*`;
  no use in `pour.rs`, `incremental.rs` or `poured.rs`]. The one test of it,
  `an_overwide_glyph_leaves_the_editor_margin_clear`, sets a W in a frame 4 pt wide and checks
  only that the margin to its left stays white [test: `route_census.rs`].
- Settled: reported as a yes or no for the frame [code]. Test:
  `keeps_typsts_paragraph_boundary_decisions_and_reports_overwide_lines` [test]. In a table cell
  the author read "The cell text is wider than the column.", the cell was tinted, and the PDF
  export refused it [code: `table_panel.rs`, `words.rs`, `pdf_export.rs`].
- Simple placer: never too wide by more than one letter or joined shape. A word too wide for an
  empty line was cut between letters, at least one letter a line, with no word said [note:
  `distributor.rs` header].

**A frame too short for one line.** Not an error. The frame got no line and the text went on to
the next frame; if it was the last, the text was left over as above. No cause was named [code].
A height exactly equal to the last line's standing line counted as fitting; one unit less did
not. Test: `exact_bottom_fits_and_a_short_frame_consumes_no_source` [test].

**A refusal part way through a text** (Checked). The answer carried the place and the cause. All
lines before that place were still drawn; nothing after it was.
- The author met an amber square in the top left corner of the last frame that held a line, and
  the sentence "Text placement stopped at letter N." with the cause after it [code:
  `NativePour::description`, `showing.rs`].
- The causes' words [code: `route.rs` `pour_reason`, held by the tests in `route_sentences.rs`
  where they share a sentence]:
  - "The original shaping context could not be preserved at this change of frame width."
  - "The paragraph uses a spacing mark Typst cannot apply."
  - "letter N is a tab, and tab stops are not designed yet." A tab in ordinary text therefore
    stopped the text at its paragraph. Test:
    `a_refused_tab_and_an_overset_begin_at_distinct_proved_positions` [test].
  - "a glyph could not be traced back to the letters typed."
  - "the glyphs of a line do not follow on from byte N of the text."
  - "The terminal hyphen at byte N could not be proved."
  - "The paragraph's language could not be read."
  - "one run of text on a line is longer than 65,535 bytes, more than its glyph records can
    count."
  - "the table cell has no width." was also the answer when a paragraph's indents left no room
    in a text frame, so the words named a cell where there was none [code: `derive_geometry`
    refuses with the cell's reason].
  - the fonts part's own sentence when a font was missing (text card 4 holds that answer).
- A letter whose caret place could not be proved stopped the text too: lines after it were
  thrown away [code: `PourComposers::place`].
- The PDF export refused the whole file: the frame's id, then "text at scalar N could not be
  placed: " and the cause in the programmer's form, not the sentence above [code:
  `pdf_export.rs`].
- Tests: `narrow_width_refusal_starts_after_the_already_proved_prefix`,
  `a_width_change_at_a_literal_hyphen_keeps_the_prefix_and_reports_the_cut` [test].

**A refusal of a whole text.** Nothing of that chain was drawn; the amber square stood on its
first frame and the cause was printed. Other chains on the page were drawn [code]. Test:
`a_placed_chains_frame_after_a_refused_chains_frame_is_drawn` [test].

**A fault inside Typst.** Typst's errors came back as text, and the author saw "in Typst's own
words:" with the first message in quotes and a count of the rest [code: `LayoutReason`]. Typst's
warnings were kept for a table cell and shown in its panel. In the Checked path they were
dropped: the paragraph call throws them away [code: `derive_geometry`].

**A panic.** Caught once, round the whole document worker. It printed "native: the page worker
failed and runs no more jobs: " and the panic's words, closed the session, and the program
ended [code: `worker.rs`, `model.rs`]. No page stayed. The cause was not tied to a text. Tests
name a panic while drawing, opening and closing (for example
`a_worker_that_panics_while_drawing_says_so_closes_its_session_and_ends`); none makes Typst
panic [test: names searched]. A panic in the helper thread that measured a typed letter was
passed on to the same place [code: `display_typing`].

### Older system

**Text left over.** An answer, not a refusal, reported three ways.
- A chain of linked frames: the result named the last frame, the block and the byte where the
  text stopped. A chain of plain pages: the count of pages past the chain. One bounded frame: a
  yes or no, and one of three causes [code: `ThreadCompletion`, `layout.rs`, `wire.rs`].
- The author met, in the browser window: the status words "Overset: N pages past the chain",
  "Overset: none" or "Overset: unverified"; an error in the preflight list; a red plus on the
  frame's out-port; and in the writing view "Overset begins here" with a count of lines [code:
  `chrome.js`, `preflight.js`, `paint.js`, `write.js`].
- The three causes and the words shown [code: `preflight.js`]:
  - "A frame took no line of text at all."
  - "Something in this frame is taller than the frame itself."
  - "A frame filled and the story kept going."
- Test of the causes: `a_bounded_frame_names_which_of_the_three_kept_its_text_out` (pubapp-
  vocabulary `layout.rs`) [test].
- The text left over was still drawn, below the frame, on purpose. Test:
  `a_bounded_flow_that_outgrows_its_rect_is_disclosed_not_clipped` (30 paragraphs in a 240 pt
  frame) [test].
- Export was refused with the code `chain-overset`, unless the author allowed blocked issues
  [code: `export.rs`]. For a single frame this was missing until P8-575 (MUST FIX, closed
  2026-11-12): the text was printed under the frame and the report was clean. None caught it;
  an acceptance run found it. Held by
  `a_story_that_overflows_its_single_frame_is_disclosed_as_overset` [note, test].

**A word wider than its frame.** No answer existed. The compositor, the layout facts and the
preflight list hold no check of a line against the frame's side [code: search of
`pubapp-validation/src`, `pubapp-vocabulary/src`, `pubapp-harness/src`, `web`]. A figure too
wide was refused by name, with both widths [code: `CompositionError::FigureTooWide`].

**A frame too short for one line.**
- One frame on its own: left-over text with the first cause above [code].
- In a chain: the whole composition was refused, to stop an endless loop: "frame N of the thread
  placed no text at all; it is too small for one line of this story, and continuing would
  compose the same pass forever" [code]. Test:
  `a_frame_too_small_for_one_line_terminates_rather_than_looping`. The test also accepts an
  ordinary answer, since Typst may put a line past the frame; it proves only that the work ends
  [test].

**A fault inside Typst.** The author met "composition engine failed with N diagnostic(s)". The
cause was withheld on purpose, because Typst's text can name the generated source. Until P8-264
the messages were dropped in the same step that counted them; after it they went to the error
output and to a list of 64 lines in memory [code, note: `fault_log.rs`, `seam.rs`]. A fault of
the old system's own source writer gave only "internal emitter fault" [code]. Tests:
`an_emitter_fault_and_an_engine_refusal_each_leave_a_reason_a_reader_can_find`,
`a_warning_the_engine_raises_reaches_the_log` [test].

**A panic.** Caught round each composition. The answer was "the composer panicked and was reset:"
and the panic's words ("the threaded composer panicked and was reset:" for a chain), and all
kept work was thrown away, since the kept source might be half changed [code:
`coordinator.rs`]. No test makes a composition panic [test: searched for the words]. P8-618 is
the one known way in.

**Was the rest of the page shown?** On any refusal or panic the last good result stayed on the
screen. The status word became "Failed", with the cause as its hover text, and the preflight
list said "The engine refused the current document." [code: `engine.js`, `chrome.js`,
`preflight.js`]. An export carried "story S: compose refused: " and the cause, and was blocked
under the code `chain-not-composed` [code: `export.rs`].

Other answers the older engine could give, each a refusal of the whole composition with its own
sentence: a font family not loaded; drawn letters that could not be traced to a block; a block's
anchor missing, doubled or unknown; a table whose row did not fit, or that broke inside a row; a
table across a change of page shape; a colour or a turn that should not be there [code:
`CompositionError`, `ThreadError`].

**Card E, L40:** that text left over was reported and not refused is confirmed for both systems
at composing. Both refused it at export.

### Nesting prototype

One paragraph, one font, one fixed page. Every trouble stopped the program: "paragraph did not
fit its single slot" (text left over), "Typst warnings:" and the list (a warning was a refusal
here), "Typst refused the paragraph:" and the list, "missing glyph", "paragraph glyph coverage
or multiline control failed" [code: `src/proof.rs`]. It met no author and showed no page after a
refusal. It did not look for a word wider than the page and did not catch a panic [code].

## L147. What was kept between two questions, under which key

### Newer engine

All of it lived in memory for one open document; none was written to disk as a cache. The saved
placing beside a save is card P's (L83) and is not a cache.

**1. Typst's own memory of earlier work** (the note's word: comemo). One store for the whole
process. Its keys are inside Typst; the old tree does not list them.
- Emptied by age: after each batch of work, a result not used since the batch before was dropped.
  The age was 1. A batch was an open, an edit, or a check or save of the page record [code:
  `evict_stale_compositions`, `CompositionBatch`].
- Until 2026-11-22 (commit 04930e5c1) nothing ever emptied it in the newer engine [note].
- Tests: `fresh_results_survive_for_the_worker`, `unused_results_drop_after_the_next_batch`
  (verity-layout `tests/cache_eviction.rs`); `a_page_edit_sweeps_once_after_composing_its_chains`
  (verity-shell), which starts an ignored helper test in its own process because the store is
  shared by the whole process [test].

**2. Built font sets** (one ready-made engine for one list of fonts). Key, in order, for each
font used: the fingerprint of the file's bytes, the font's number in the file, and the family
name asked for [code: `FaceKey`]. The limit was 64; at a 65th key everything was thrown out at
once, not the oldest. A failed build was not kept here; the older store beside it, with one
font to a key and the same limit, kept failed builds too [code: `PourComposers`, `Composers`;
corrected 2026-12-10 by cross-check]. Table cells had their own store with the
same limit; its key was the first font's family name and each font's fingerprint and number
[code: `tables.rs`]. Tests: `a_novel_font_key_replaces_the_full_cache`,
`a_cached_font_key_remains_a_hit_at_capacity` [test].

**3. One chain's last placing** (`IncrementalPour`). One entry for each chain, holding only the
version just before. At most 64 chains, then all thrown out [code]. What had to match:
- for the whole entry: the same built font set (the same object in memory, not an equal one);
  the same font bytes (again the same object) and numbers, in the same order; the language; the
  default for justifying; the default for hyphenation;
- for each paragraph: its words with every format mark, whether a paragraph end follows it, that
  end's marks, and the default look (font, size, bold, italic);
- for each set of finished lines inside a paragraph: the letter they start from, the frame's
  width in units, and which of the two line breakers was used;
- for each placed frame: the frame's id and its whole rectangle (left, top, width, height).
- What was kept: the shaped lines of each paragraph at each width still in use, and the frames.
  A width no longer used was dropped [note, code].
- Keys in memory, not by value, so a font set built again missed even when equal. Test:
  `frame_order_and_font_identity_participate_in_reuse` [test].

**4. Whole placings carried from one shown state to the next.** A chain was placed again only if
the comparison of the two views named it, its text, or a page holding one of its frames. A kept
placing was refused if its text id, its text's change count, or any frame id or rectangle
differed; the chain was then marked as refused, never shown old [code: `PlacedFrom`,
`Showing::built`]. Test: `a_placing_from_an_older_text_or_older_frames_is_refused` [test].
A table was kept if the table itself and its page's size were equal [code: `tables.rs`]. The
fonts are in neither key: they were read once and held to be fixed for the session [note:
`touched_chains`].

**5. Letter widths and font files**, by file path and number in the file, with no limit found
[code: `verity-fonts/src/widths.rs`].

Faults from a missing ingredient, newer engine: **none found** in the ledger, the commit
messages or the notes read. Placement card 2 (L158) gives three gaps that can be read in the code
and were never recorded as seen (added 2026-12-10 by cross-check). One is a store of letter
outlines keyed by the font's name and not its file. The near misses the notes record were stopped
before they shipped:
- A letter typed in frame 14 changed how letters were grouped in frame 39, because Typst counts
  places in 16 bits and the old engine cuts a paragraph longer than 65,535 bytes at a space; the
  cut moved. Every line in between matched. Held by
  `a_distant_typst_marker_moving_after_an_edit_invalidates_suffix_reuse` [note, outside the
  repository: `VERITY_TYPST_INCREMENTAL_LAYOUT_REVIEW_2026-11-25.md`; test].
- A justified piece of a paragraph had the same line ends as the whole paragraph and different
  letter places. So justified, hyphenated and indented text took no short cut [same note; code
  comment in `incremental.rs`].

Keys so wide that too much was done again, newer engine:
- A frame moved without a change of size does not equal its old self, so its text was placed
  into frames again; the shaped lines were kept, since their key holds only the width [code].
- Any justified paragraph was set again whole for each letter typed (L148).
- A page that did not use an ink was painted again when any ink in the docket changed; no text
  was set again [note, outside the repository:
  `VERITY_TYPST_INCREMENTAL_LAYOUT_CLAUDE_RESPONSE_2026-11-25.md`].

### Older system

**1. Typst's own memory.** The same process-wide store. Emptied by age after every composition,
good or refused. The age was 10, then 5 [code: `COMPOSE_EVICT_AGE` is 5]. A reset emptied it.
Measured before the rule: it grew by 2.89 MB for each edit, 5.78 GB over 2,000 edits [note:
`composer.rs`].

**2. The written-out source and its index** (one entry: the last document composed). Key: the
composition's input identity (listed next), the places where page shape changes, and the body
line height's exact bits [code: `EmitMemo`]. A navigation in a 428-page book wrote 2.14 MB of
source again before this existed [note].

**3. Finished pages and frames** (`FragmentCache`): 64 entries, the least recently used dropped
first; bounded by count, never by bytes. 12 pages measured 1,102,320 bytes [note, P8-160].
- *The input identity* of a composition, every ingredient [code: `canonical_input_bytes`]:
  story id; for every block its id, kind, style, text, picture size, its own format changes and
  its runs' format changes, alignment, flow rules, table place and pinned column width; where the
  piece starts and ends; the page count, and for each run of equal pages its number, page count,
  width, height, four margins, gutter, columns and place; the seven type settings (family, size,
  leading, first-line indent, letter spacing, justify, hyphenate); the canvas size; which styles
  carry a colour mark; the language; every generated number with its place and shown text; the
  column widths a table was measured at; whether tables are to be measured.
- *A page of plain flow*: engine identity (Typst's version, a fingerprint of the font set, the
  version of the written-out source, the version of the reading-back), the input identity, the
  page order, the page's number, the page's id. The composer checked the input identity again
  itself on each hit [code: `fragment_lookup_key`, `compose_reusing`].
- *A linked frame*: an address (engine identity; the list above without the blocks; the numbers
  given to colour-marked styles; the page's id; the frame's id) and a guard over the words: every
  block from where the frame starts to the end of the last paragraph it needed, whether it must
  be the story's end, and every cell of any table it measured [code: `request_pass.rs`,
  `thread_fragment_cache_address`].

**4. The one-letter short cut** (`FastMemory`): for each story and variant, the last request and
its lines, and for each paragraph a fingerprint of its text and the shape it took alone. No
limit on the number of entries was found [code: `coordinator.rs`].

Faults from a missing ingredient, beyond P8-228 and P8-233:
- **P8-487** (MUST FIX, closed 2026-09-18). A frame that measured a table handed its column
  widths to later frames, but its guard covered only its own rows. A later cell was changed; the
  second column was shown at 52.3825 pt where a fresh run gave 157.6175. Found by an audit.
  Test now: `a_late_cell_table_edit_agrees_warm_and_cold`.
- **A frame's place in its chain was not in the address** (no row; commit f0d23102c, review
  R4-1). Linking or unlinking a frame at the end served the old last frame as a middle one: 86
  of 126 cases differed, with lines on two pages. Found by review. Test now:
  `linking_or_unlinking_a_frame_at_a_threads_end_composes_the_same_cold_and_warm` (43 of its 48
  cases failed before).
- **The numbering of colour-marked styles** (no row; commit bc4b69301). Styles were numbered
  over the whole story, so one added far away changed a frame's source; ranges came back one
  byte short. Test now: `every_input_a_pass_reads_is_in_its_address_or_its_digest`.
- **A table opening just past a frame's end** (no row; commit 314299861). Any later row could
  change the first row's height; 8 of 38 cases differed. Test now:
  `a_table_opening_at_a_seam_depends_on_every_row_of_it`.
- **The short cut's shape held heights and not left edges** (no row; note in `rebreak.rs` and
  `coordinator.rs`). Typst dropped a first-line indent when the first word grew wider than the
  line; every height matched, and the text stood 5.890 pt off. Caught by a running comparison
  of the quick answer with the full one. Test now:
  `a_monster_word_dropping_its_indent_is_a_shape_change`.
- Two older ones, added 2026-12-10 by cross-check (placement card 2, L158, tells them in full):
  - **Alignment, flow rules and a table's pinned column were set and not in the identity** (no
    row; commit 2f94303ac, 2026-08-22). Found by a probe program. Test now:
    `identity_covers_what_the_emitter_reads` [note, test].
  - **Seven of the nine parts of a type change were not in it** (no row; commit 18c39eec9,
    2026-09-05): leading, first-line indent, letter spacing, justify, hyphenate, weight and slant.
    P8-228 and P8-233 had added family and size only. Test now:
    `identity_covers_every_type_override_axis` [code before the commit; note, test].
- **P8-434** (MUST FIX, closed): not a missing ingredient but a missing check. A finished
  composition of an older state was labelled as the current one. Test now:
  `a_composition_that_finished_for_an_older_document_is_refused_not_relabelled`.

The trap under four of these: the commit notes say each review round found one more input that
neither the address nor the guard covered [note: `thread_cache_inputs.rs`]. The first form of the
test that walks every input could not fail for four of them: the language, the column count, the
carried widths and a table's later rows (review R5-3, commit 592ff4d49) [note].

Keys so wide that everything was set again:
- **P8-311** (open per the sweep). A page's key held the identity of the whole request, so any
  edit anywhere missed every page: editing the last of 150 blocks missed page 0. Left as it is:
  the note says Typst's own memory held the costly work, and a fix gained nothing that could be
  measured [note].
- **P8-226** and **P8-237** (closed). Minus zero and zero gave two keys for one document. Card
  Shape 1 (L107) holds them.

Faults of bounding and emptying:
- **P8-124** (closed). Three places ran a composition and one emptied Typst's memory after it.
  The test that guarded it claimed all and checked one.
- **P8-157** (closed). The reset button emptied an engine that composed nothing; the 64 kept
  pages could not be emptied at all. Test now:
  `resetting_the_caches_reaches_the_cache_the_worker_is_serving_from`.
- **P8-156** (closed). The list of last results grew for the life of the process: each variant
  looked at stayed.
- **P8-493** (open per the sweep). The age rule was measured on 12 pages. On a 500-page story
  five ages held about 430 MiB.

### Nesting prototype

It kept nothing between questions: it composed once and ended. It wrote a companion file with the
letters' numbers, their leftover parts of a step, and fingerprints of the package, the font, the
drawing and the pixels; on reopening it composed again and refused on any difference, saying
"saved glyphs, residuals or proof outlines differ from fresh Typst" [code: `main.rs`].

## L148. After one typed letter, how much was put to Typst again

### Newer engine

**The paragraph, and no more, when the text is ordinary.** In a story of 5 paragraphs in 5 frames,
one typed letter set 1 paragraph again and carried 3 frames over unchanged; a size mark on one
letter then set 1 paragraph again and carried 2 frames. Test:
`matching_suffix_rebases_source_and_does_no_more_shaping` (verity-layout
`tests/incremental_pour.rs`) [test].
- The edited paragraph was put to Typst whole when it held 4,096 letters or fewer [code].
- It was put again for each further width it met: at a frame of another width the rest of the
  paragraph was set at the new width, and a later frame of another width was tried to see
  whether a line would fit [code: `WidthRun`].
- A paragraph of more than 4,096 letters could be set in part: from the line before the edited
  line to the last line in view. The test asserts fewer than 1,024 letters sent, of about 4,097
  [test: `viewport_edits_above_4096_reuse_only_a_matching_suffix`]. A worker then joined the new
  lines to the old ones at the first line that matched in text, shapes, places and line length.

**Where the whole paragraph was set again although it was long.** The causes are in the code:
the paragraph was justified or hyphenated; it had an indent or was centred or right-aligned; it
held marks that were not one same run; it held a letter outside plain Latin and a few marks; the
edit was outside the lines in view; the line before the edit was not a proved start; a 65,535
byte cut had moved; or no later line in view matched the old ones [code: `viewport_lines`]. On
one paragraph of 99,997 letters, 11 of 36 hard edits and 4 of 24 ordinary keys set the whole
paragraph; the note says no cause was recorded for each [note, outside the repository:
`VERITY_TYPST_INCREMENTAL_LAYOUT_CLAUDE_RESPONSE_2026-11-25.md`]. An undo never used the short
cut [same note].

**The whole chain was set again** when a font of the text was missing, since that path kept
nothing [code: `PourComposers::place`], and by the simple placer from the start of an earlier
frame: it restarted in the frame holding the last forced line end before the edit, and placed to
the end of the chain. Test: `incremental_typing_matches_whole_placement_after_linked_frame_edits`
(4 edits; 0 or 1 frames kept) [test].

**Other work for one letter.** The view of the whole project was built again once [code:
`show_after`; test `a_change_builds_the_whole_view_once`]. Only the chains named by the
comparison were placed: `only_the_touched_chain_is_placed_again_and_the_rest_are_shared` [test].
A typed letter in a table set every cell of that table again, and no other table [code:
`TableComposers::show`].

**Did it stop early? Yes.** After the edited paragraph, when a frame was about to begin with the
same line object, at the same place in an unchanged paragraph, as before the edit, and every
later frame was unchanged, the walk stopped. The later frames were copied with their letter
positions moved along [code: the last part of `IncrementalPour`]. It compared the line itself,
not its text: a comment says equal positions alone are not enough. It did not stop if the old
answer had been a refusal [code].

### Older system

**One story in plain pages: every page, each time.** There was no call for less. A note says why:
Typst's entry "is still 'compile the document'", with no way to ask for one paragraph or to stop
after a page [note: `archive/PUBAPP_WIRE_LATENCY.md`, section 9].
- For one letter in a 93-page book the old system wrote out all 459,755 bytes of source again;
  Typst re-read 113 of them, and its own memory saved most of the setting [note, section 10].
- A chain with more than one page shape was composed twice each time: once to find where the
  pages fell, once with the changes placed [code: `lay_out`].
- The quick answer read back only the pages asked for; a full check read
  back all pages [note: `composer.rs`].
  (corrected 2026-12-10 by cross-check: the first version called them "the visible spread". The
  browser window asked for every page, and for one page in its writing view [code:
  `pagesForWorkspace` in `projection.js`]. Only the measuring program asked for two facing pages
  [code: `measure.rs`].)

**The short cut above Typst** (from 2026-08-22). The edited paragraph was set alone. If its shape
was unchanged, the old page was shown with that paragraph's lines replaced, and the full
composition ran behind it on a second thread [code: `try_fast_serve`, `rebreak.rs`].
- Measured on 800 typed letters at 4 places in a 93-page book: 797 answered by the short cut, 0
  wrong, 3 declined, and all 3 had moved something [note, section 10].
- It declined for a chain of more than one page shape, for any generated number in the story,
  for figures and tables, and for any change besides the text of one block. It was never used
  for linked frames [code: `guard`, `single_text_edit`].

**Linked frames: one composition per frame, and at first the whole rest of the story in each.**
- P8-558 (MUST FIX, open per the sweep). A 411-page book with 399 linked frames never finished;
  the process held 11.0 GB when it was stopped. Cut to 200 blocks, the frames together handed
  Typst 2,056,056 bytes of source; after each frame was given only a window of the story it was
  272,387 [note: the row; commit 20c7a998e]. The full book was not measured again.
- Each frame could take up to 6 tries to find a large enough window, then took the whole rest of
  the story and said so [code: `WINDOW_COMPOSITIONS`]. Tests:
  `a_threaded_pass_emits_its_own_window_not_the_whole_remaining_story` (at most 3 times the
  story's own source), `a_thread_reports_every_byte_its_engine_was_handed` [test].
- Frames before the edit came from the kept frames, and so did a frame after it if it still
  began at the same letter with the same words. Test:
  `an_all_prose_late_edit_still_reuses_an_earlier_frame` [test].

**What the notes name as the cause.**
- "It is the price of a book we did not need to recompose": 199 or 200 of every 200 letters
  moved nothing past their page, at four places; one moved 70 pages. The cause was not spare
  room on the page (the middle page had 0.62 of a line), but that one letter seldom changes a
  paragraph's line count [note, section 9].
- The repeated work was the old system's own: writing the source and indexing it [note,
  section 10].
- An earlier note blamed Typst; it was withdrawn the same day, since the figure it used was the
  whole request and not Typst's part [note: `archive/BENCH_PAST_OPTIMISATIONS.md`].

**Did it stop early? Not in plain pages. In linked frames, in effect.** There the frames after an
edit were asked for one by one, and once a frame began at the same letter as before, it and those
after it came from the kept frames and no composition ran. Test:
`an_early_identity_edit_recomposes_until_the_typst_cursor_converges` [test].
- How far a change reached when a paragraph did grow a line: 1 to 3 of 23 pages in a magazine
  with figures; in a book of 420 unbroken paragraphs, six such changes reached 14, 1, 1, 23, 5
  and 31 pages [note: `BENCH_PAST_OPTIMISATIONS.md`, `tools/BENCH.md`].
- A plan to compose only between forced page breaks is written in section 21. No code for it was
  found (searched `pubapp-validation/src` and `pubapp-harness/src` for "wall map" and "scoped
  compose").

### Nesting prototype

Not asked: its text was never edited. It composed one fixed paragraph, whole, once per run
[code: `proof.rs`].

## L149. How the tests held the engine's answer

Shape card 1 (L106, L107) names the tests that ran one question twice. These are the others.

### Newer engine

**Bit for bit, by a pinned fingerprint: 62 cases.** `route_census.rs` (verity-shell) holds 62
small texts. Each has a pinned SHA-256 of every letter's place, every drawn shape, the place of
any left-over text and any refusal. Each gives three tests: the path taken and its sentence, the
fingerprint (`the_selected_geometry_matches_its_frame_record`), and a run of random edits
compared with a fresh placing (`a_route_kept_through_edits_is_the_route_placed_afresh`) [test].
- One more fingerprint is pinned for an imported page:
  `opening_a_saved_pdf_frame_replays_its_original_placing` [test].
- 21 are single cases, 6 mix fonts, 27 are 9 hard texts at 3 widths, 1 has a width that is not a
  whole point, and 7 come from an imported page [test; arithmetic on the list].

**Bit for bit, against a fresh run.** Many tests keep no saved answer: they compare the kept
placing with one made from nothing, whole value against whole value. Examples:
`viewport_edits_above_4096_reuse_only_a_matching_suffix`,
`typing_across_the_cutoff_matches_a_fresh_window_and_publication`,
`incremental_typing_matches_whole_placement_after_linked_frame_edits` [test].

**Bit for bit, across a save and a fresh process.** Every drawn shape's place in units, in the
window, after reopening and as read back from the PDF, must be equal:
`publication_preserves_magazine_and_long_paragraph_positions`. It starts an ignored helper,
`publication_compare_in_fresh_process` [test].

**Saved pages on disk: one.** The folder `verity-shell/tests/fixtures/diary-v2` holds one old
package of 3 files. Its test, `publication_reads_the_real_v2_package_and_preserves_its_source`,
checks that the words survive and that the missing placing is reported; it pins no place [test].

**Nearly:**
- A right-aligned line's end: within 1 unit of the frame's edge. A centred line: the two gaps
  within 2 units of each other (`check_aligned_offset` in `tests/checked_pour.rs`) [test].
- Pixels from the graphics card against a plain drawing: each colour channel within 1 of 255 at
  rest; in motion, a mean difference of at most 8 of 255 [code: `oracle.rs`].
- Two graphics tests: within 2 of 255 [code: `gpu.rs`].

**A test that stopped being independent.** From 2026-11-23 the old engine shaped every Typst line
again with its own placer, and the test held the two within 1 unit: 582 of 587 justified lines
exact and 5 within 1 [note, outside the repository:
`VERITY_ENGINE_COMPOSER_SLICE2_REPORT_2026-11-23.md`]. On 2026-11-24 (commit 28c231951) the
comparison was taken out, with 3 whole files. The file `tests/line_agreement.rs` stayed,
with its 87 pairs of text and width [arithmetic: lines in its list]. Both sides of it now come
from one Typst result, so it checks the copying and not the places [code: `check_geometry`]. Its
first line still says "independent agreement" [code]. The placer crate remains, with 6 tests of
its own and no user in the product [code: search of every manifest].

**How the saved results were renewed.**
- By hand: a failing test prints the new fingerprint, and a person or agent writes it into the
  file. No command or setting rewrites them [code: search for such a switch in all `verity-*`].
- When the line source changed on 2026-11-24, 61 of the 62 rows were edited in one commit. Its
  message is one line and names no look at a page [note: 28c231951].
- When the placer's rules number changed, one line in `tests/distributor.rs` that spells the
  number was changed with it; the expected places in that file are written out by hand, not
  saved from a run [test; note: b11fe7812].
- Typst's version never changed on this line of history, so no result was ever renewed for that
  [note: git history of the manifest; 0.15.1 since the first commit].

**A simpler breaker or a fake.**
- The "simple placer" is a real second line breaker without Typst. Its tests (verity-engine,
  verity-view, verity-witness) use made-up letter widths: ten stand-ins for a font were counted,
  for example one giving every letter 400 units [test: the types `Giver`, `FourHundred`, `Six`
  and others].
- The tests with the fake widths missed, by their own header's words, kerning and shaping: "a
  letter's width is asked one letter at a time, with no neighbours" [note: `distributor.rs`].
- Window tests built with the helper `with_fonts` ran with Typst switched off, so they prove the
  simple placer and not the path the author used [code: `with_fonts` passes no Typst].
- Several tests hand the frame walk a false refusal or mark a line as unsafe, to reach a state
  the real engine would not give on demand (for example
  `a_width_transition_consults_the_original_line_start_proof`) [test].

### Older system

**Bit for bit, by a pinned fingerprint** [test]:
- 33 threaded compositions in 18 tests (`tests/thread_captures.rs`), each a readable list beside
  a layout fingerprint and a fingerprint of each drawing;
- 2 whole tables (`a_table_composed_whole_in_one_frame_keeps_the_digest_it_had`);
- 2 of the written-out Typst source (`the_emitted_source_hash_is_pinned`);
- 1 of one exported page, made by a fresh engine
  (`the_export_is_byte_reproducible_across_processes_not_only_within_one`);
- 5 whole replies or files and 24 page drawings, in 5 tests of pubapp-harness
  `export_goldens.rs`; one of the 5 is a refusal;
- the body line height's exact bits
  (`the_composer_identity_and_the_body_line_are_pinned_across_the_seam_crossing`).
- Also pinned, but of made-up inputs and not of an answer from Typst (added 2026-12-10 by
  cross-check): 4 made-up layouts (`the_layout_digest_is_pinned_across_the_vocabulary_crossing`);
  one made-up page, in pubapp-doc `cache.rs`; and the question's own identities
  (`the_three_digests_are_the_bytes_this_tree_produced_before_the_split`,
  `the_order_of_the_canonical_fields_is_pinned_where_their_values_differ`).
- The layout fingerprint of the standard text was not a test. It was a number in a note, measured
  by hand at each change [note: `archive/STAGE0_DECISION_RECORD.md`, `PUBAPP_LEDGERS.md`].

**Nearly, with the tolerance:**
- The body line height worked out against the one measured: 0.001 pt
  (`the_emitters_body_line_is_the_engines_body_line`).
- A figure's rectangle: 0.000000001 pt in one test, 0.0001 pt in two.
- A table's cells in linked frames against the table set whole: 0.000001 pt
  (`a_threaded_table_lays_its_cells_as_the_table_laid_whole`).
- Something drawn where each run of text should start: 0.01 pt
  (`every_frame_is_drawn_where_its_text_layer_stands`).
- A page's size: 0.01 pt. Two placed frames: 2 pt.
- The short cut's quick answer against the full one: 0.01 pt, after 0.001 pt reported noise
  (97.802 against 97.803) [note: `coordinator.rs`].

**How they were renewed.**
- By hand, as above. The rule in the files: a tidy-up must move none; a wanted change measures
  again "in its own commit and says which lines moved and why" [note: `thread_captures.rs`].
- For the standard text the notes give a method: three fresh processes, then the old and new
  code on one tree. At version 9 of the written source, 486 baselines were compared and were the
  same, though the fingerprint moved [note: STAGE0 section 3.12]. That is a comparison by
  program; the note names no person looking at a page.
- Twice, changes went by with no new measurement, so one number covered three changes and none
  could be told apart (ST-33, P8-147) [note].

**Did a person look at each? Not found** for either system. Looked in the commit messages of the
pinned files, their headers, the STAGE0 record and the ledger rows. A pin could hold a fault: the
headers say a capture "freezes today's behaviour, open defects included" [note].

**A fake engine: none.** The only other engine in the tests is `Counting`, which passes each call
to Typst and counts bytes [test: search for every type that implements the composer]. What the
tests missed all the same:
- P8-236 (closed): every repeat-run test used a chain with one page shape, so the path that
  composes twice was never covered.
- P8-772 (open per the sweep): the drawing test checks where runs start, not each letter, so a
  line drawn with natural spaces passed.
- P8-141 (closed): a count that was to fail on a new unordered collection could not fail.
- ST-30 (closed): five refusals of stray colour could be switched off with 0 of 193 tests
  failing.

### Nesting prototype

- Exact: 13,000 of 13,000 final places agreed with a second program in another language, working
  from Typst's own bits (`check_qemu.py`). After reopening, letters, leftovers, drawing and
  pixels had to be equal.
- Nearly: places after pan and zoom within 0.00000001 pixel; a round trip exact.
- One saved result, made by its own run. No fake engine. No test runner: the checks are in the
  program itself [code: `main.rs`, `scene.rs`].

## L150. Every fault traced to setting text, to Typst or to the placer

**How many rows the ledger holds** (corrected 2026-12-10 by cross-check): 818 different ids, on 821
table lines, since P4-7, P4-17 and P4-18 each have two. The 767 below is the count of four families
only: 716 P8, 34 ST, 9 F and 8 DEBT. It left out 51: 23 P6, 22 P4, 4 SYS and 2 MEM. The titles of
those 51, and of the rows below that held no search word, were read in the cross-check. One is
about this subject:
- **MEM-1** (closed 2026-08-05). Typst's memory of earlier work grew without bound in the older
  system: about 2.89 MB for each edit, 3.4 MB to 5.78 GB over 2,000 edits. Emptying by age, then at
  10, held it at 82.8 MB (L147) [note: the row].

**How the ledger was searched.** It holds 767 rows of those four families. 564 contain a search
word (typst, compos, line, break, hyphen, justif, glyph, shape, overset, overflow, cache, key,
stale, placer). The titles of all 564 were read, and 120 rows were opened and read in their text.
- 446 of the 564 were set aside on their title: the word meant something else. They are about
  saving and the journal, the browser window, colour and PDF writing, import, undo, licences,
  and the notes and checking tools themselves. 31 of them name a file of the text crates; those
  titles were read a second time and none is a fault of setting text.
- The 203 rows with no search word were set aside unread. (A plain search for the same words
  anywhere in a row finds 592 rows and leaves 175, so the 564 rests on a narrower match; the titles
  of the 175 were read in the cross-check of 2026-12-10, and none adds a fault of setting text.)
- Of the 120 opened, those not listed here or under L146 to L149 were set aside: type settings
  in templates (P8-12, P8-9, P8-47, P8-649, P8-643), the browser's own state (P8-107, P8-109,
  P8-181, P8-248, P8-278, P8-318, F-02, F-05, F-06), PDF fonts (P8-548, P8-438), import of lists
  (P8-192, P8-193, P8-282), notes (P8-330, P8-559), measuring (P8-166, P8-172, P8-196, P8-298),
  and a few that name text but fault something else.
- Rows P8-773 to P8-782, on PDF import, hold none about the newer engine's text. The newer
  engine's faults are in commit messages and notes, not in the ledger.

"Audit" below means a person or agent read or probed the code; no standing test caught the fault.
Every fault listed was found that way unless a line says otherwise. "Now" names the test that
holds the repair.

### Older system: words lost, doubled or changed

- **P8-444** (MUST FIX, closed on the second try). A mark such as an equals sign just inside an
  opening bracket was code to Typst and plain text to the old source writer. Three outcomes: the
  words vanished, a heading appeared inside a block, or the document was refused. Trap: the
  first repair forgot that a space does not end the start of a line; 90 of 106 cases were still
  refused. Now:
  `a_marker_just_inside_a_wrapper_does_not_cost_the_author_the_words`,
  `a_folded_newline_does_not_start_the_line_for_the_marker_after_it`.
- **P8-450** (closed). Typst warned that it had ignored a block; the warning was thrown away and
  the composition was called good. Now: `a_warning_the_engine_raises_reaches_the_log`.
- **P8-457** (closed). Warnings then filled the 64-line record and pushed the faults out. Beside
  it: a run in a font that was not loaded was set in another font without a word. Now:
  `a_recurring_warning_does_not_evict_the_faults_the_reader_came_for`.
- **P8-445** (MUST FIX, closed). A table across two frames: a cell on both pages, columns
  collapsed, and bytes on no page, all reported as fully placed. Trap: lines were grouped by the
  height they stand at, and a table row is several blocks at one height. Now:
  `a_typed_grid_that_outgrows_its_frame_is_refused_rather_than_silently_cut` and 8 others.
- **P8-486** (closed). Each frame sized a table's columns afresh: 43.6045 pt in one frame and
  165.8125 pt in the one before. Widths are now measured once and carried. Now:
  `a_threaded_typed_grid_states_one_column_geometry_in_every_fragment`.
- **P8-451** (MUST FIX, closed). In a frame of two columns the same text was drawn on that frame
  and the next, at 8 of the heights tried. Trap: two columns' lines at one height were taken as
  one line. Now: `a_columned_frame_shares_no_bytes_with_the_frame_after_it`.
- **P8-485** (MUST FIX, closed). Columns that ran out at different places lost the text between:
  bytes 10 to 20 on no frame. Now:
  `a_columned_frame_hands_on_exactly_the_bytes_it_gave_back`.
- **P8-696** (open per the sweep). After that repair the picture and the text layer differ: a
  hyphen missing, and 31 lines in 8 of 534 frames drawn with natural spaces, about 10 pt to the
  left. None catches it (P8-772).
- **P8-490** (MUST FIX, closed). 17,292 letters added to a 500-frame book gave 503 pages; the
  PDF had 500 and the answer was success. Found by an outside audit. Now:
  `an_export_that_cannot_place_the_whole_story_is_refused_and_names_the_loss`.
- **P8-491** (closed). A reply for one page said 0 pages past the chain when there were 3. Now:
  `a_scoped_reply_reports_the_storys_overflow_and_not_the_extractions`.
- **P8-448** (open per the sweep). A paragraph of only zero-width characters composed on a page
  and was refused in linked frames: "71 anchorable block(s) in, 21 anchor(s) out". Mended. A text
  ending in a soft hyphen is still refused in both. Its test,
  `a_trailing_soft_hyphen_does_not_refuse_a_thread`, is ignored.
- **P8-695** (open per the sweep). A run of such paragraphs is kept whole by one frame though it
  runs 5.9 pt past it. None holds it.

### Older system: breaks, frames and pictures

- **P8-443** (MUST FIX, closed after two reopenings). A forced page break in any linked story
  made the export fail, since Typst refuses a page break inside a box. Trap: a tall filler to
  push the text on was clamped by Typst to the box. The old system now ends the frame itself.
  Now: `a_break_before_in_a_threaded_story_composes_and_starts_the_next_frame`.
- **P8-452**, **P8-666** (closed). A picture that fitted was moved to the next frame; a picture
  of 120 pt was refused because an earlier frame was 70 pt, though a later one was 600. Now:
  `a_figure_that_fitted_its_frame_stays_in_it`,
  `a_figure_taller_than_an_earlier_frame_lands_in_the_frame_it_fits`.
- **P8-453** (open per the sweep). Beside a picture that fills a frame, Typst laid a paragraph
  above the heading before it; the heading was never set and the story was refused. Trap: height
  on the page was taken for reading order. A later test,
  `a_plate_filling_a_frame_never_skips_the_heading_after_it`, runs; the row was not closed.
- **P8-446** (closed). A table in frames of unlike shape was refused as "internal emitter
  fault". It is still refused, now by name. Now:
  `a_table_across_a_change_of_page_shape_composes_or_is_refused_by_name`.
- **P8-454** (open per the sweep). A frame's picture holds the letters that did not fit, drawn
  below it. Its test, `a_continued_frame_draws_no_more_than_it_retains`, is ignored.
- **P8-184** (closed). A story with a figure, put in linked frames, stopped composing, and the
  window said only that the page was old. Found while building a browser test.
- **P8-185** (closed). A chain longer than its story left blank frames and nobody was told.
- **Headings printed over the text below** (no row; commit 9015ca15b). Every section heading
  stood 6.251 pt above the next line where lines stand 12.141 pt apart. The pinned number had
  held the fault. Found by looking at a drawn page. Now:
  `no_two_lines_on_a_page_overlap_vertically`. The standard text grew from 12 to 14 pages.
- **ST-31** (closed). Typst gives no first-line indent after a block, so the paragraph after
  every heading had no mark at all. Now:
  `a_paragraph_after_a_heading_carries_the_first_line_indent`.
- **Four pending faults with no row.** Four tests in `tests/audit_revision_wave.rs` are ignored
  with the words "pending finding": a right-aligned last column has different right edges in
  different frames; a forced break splits a table row; an empty last column narrows the grid;
  and a story that gains a table composes differently from kept frames and afresh.

### Older system: settings hashed and not set

- **P8-447** (MUST FIX, closed). A table cell's size, alignment, flow and colour mark were
  stored and never set: 24 pt asked, 9.5 pt set. Now:
  `a_cell_composes_at_the_size_its_override_asks_for`.
- **P8-615** (closed). Leading, indent and justify on titles and runs were accepted and did
  nothing: 33 cases.

### Older system: places, scripts, fonts and numbers

- **P8-171** (closed). Typst's own code-text element gave no place in the author's words: 1,302
  runs in one manual. Now 0; held by
  `an_inline_code_span_is_the_one_conversion_that_loses_its_author_text`.
- **P8-313** (open per the sweep). Hindi letters that should join did not: 6 shapes, no missing
  shape, so nothing warned. Chinese and Japanese letters were boxes. Upright text cannot be
  asked for. Right-to-left text was set right. Found by a probe; none catches it.
- **P8-174** (closed). No plain sans font was shipped, and Typst put a serif in its
  place with no error; 53 of 80 templates asked for one.
- **P8-494** (closed). Two of Typst's bundled fonts had one damaged letter that browsers refuse,
  so the screen used another font than the page. Now:
  `no_embedded_face_applies_a_hint_mask_before_a_stem_hint`.
- **P8-315** (open per the sweep). A count of letters "certainly" safe to type took 1.2 em as
  the widest letter; one font's widest is 6.272 em. The test typed only the letter x.
- **P8-142** (closed). A margin worked out to make whole lines was sent rounded to 0.01 mm;
  0.0045 mm too much lost a line, 46 in place of 47.
- **P8-648** (closed). After the type size changed, figures kept heights worked out from the old
  line: 12.141 pt where the new line was 24.282.
- **P8-138**, **P8-150** (closed). The Typst version in a fingerprint was read from a file that
  might not be the one used to build. It never went wrong. Now:
  `the_repository_resolves_through_exactly_one_lockfile`.
- **P8-424**, **P8-426** (MUST FIX, closed), **P8-567** (open per the sweep). Text round a shape
  was stored, hashed and not set; the browser had worked out its own. Shape card 5 holds this.

### Older system: the work around the engine, with no row

`journal/04-composition-and-threading.md` lists three it calls inferred and not run: a panic in
the short cut is outside the catch, so the thread would end and every later composition would
wait its full limit; a failure could be shown where nothing failed; and an asker of one page
could be given another's answer. No test was found for them [note].

### Newer engine (no ledger rows; commits and notes)

- **Two parts setting the same line.** Typst and the simple placer ended 6 of 369 lines at
  different words, because kerning makes Typst's lines narrower. Typst's first line stood 2.55
  to 8.11 pt higher, and its lines 1.01 to 3.99 pt further apart. Typst's line distance moved by
  1 unit within a paragraph. Found by a measurement [note, outside the repository:
  `VERITY_ENGINE_TYPST_T1_MEASUREMENTS.md`].
- **Which line goes in which frame.** Typst, given a whole chain, moved a two-line paragraph on
  although its first line fitted, leaving the first frame empty. The old engine took frames back
  into its own hands; 4 of 8 magazine frames then held other lines. Tests:
  `keeps_typsts_paragraph_boundary_decisions_and_reports_overwide_lines`,
  `confirmation_counts_glyphs_removed_by_typsts_paragraph_rules` [test; note:
  `VERITY_ENGINE_COMPOSER_SLICE3_BUILD_REPORT_2026-11-23.md`].
- **Text stopped at a change of width.** 3,618 of 96,000 random edits to the magazine, and 260
  of 4,000 to long prose, ended in a refusal with the rest of the text unplaced. Trap: a space
  set apart from a following T or W was 512 font units wide, and 475 beside it. Found by random
  edits against a fresh run [same note]. Since 2026-11-24 Typst's own line starts after a space
  are used; a cut inside a word is still refused.
- **The line before.** A space typed into the first word of a frame can pull letters back into
  the frame before. A prototype that began at the edited frame kept a stale line in 8 of 8 tries
  [note, outside the repository: `CONCEPT_REVIEW_WITH_VERITY_2026-11-22.md`]. Test now:
  `splitting_the_first_word_of_a_frame_can_pull_letters_into_the_previous_frame`.
- **Typst's memory never emptied.** 0.48 MiB more for each letter typed; 2,000 letters would
  pass the limit of 1 GB [note: the T1 file]. Mended by commit 04930e5c1; see L147.
- **Pasted text at a frame turn.** Paragraph settings were read at the place of the cut, and a
  paste leaves a gap in the marks there. Commit 0386045f5 fixed the settings to the paragraph's
  first letter. Tests: `a_pasted_continuation_uses_its_paragraph_indent_and_its_own_character_size`,
  `justified_paste_keeps_internal_hyphens_and_glyph_positions_across_the_turn` [test, note].
- **Letters in another letter's colour.** A shape's place in bytes was used in a list counted in
  letters; after an accented letter the colours slid and the last letter had none. Found by a
  blinded review (217da93bf). Test now:
  `a_letter_after_a_letter_of_several_bytes_takes_its_own_swatch`.
- **The simple placer, version 1.** A line could begin with a space after a letter too wide for
  its frame; an accent could leave its letter; a font that decided a break was not named; a long
  run cost the square of its length. Found by review (dd5b5f02c). Tests now:
  `a_font_measured_only_to_decide_a_break_is_in_the_label`,
  `a_long_run_with_no_space_is_placed_in_time_linear_in_its_length`.
- **Sums along a line.** 5,321 of 6,196 letters stood 1 unit or more from their source [note:
  8ca89cd54]. Shape card 1 holds the repair.
- **Rounding an exact ratio** ran out of range once its lower number passed 2 to the power 126
  (217da93bf). Found by review.

### Nesting prototype

Rounding too early moved 3,586 of 13,000 places (card B2). No other fault is recorded [note: the
R10 report].

### Where the notes say the old system worked against Typst

The word "fought" was found nowhere: `archive/`, `journal/`, `docs/`, `proposals/`, the top-level
notes and the notes folder were searched for fought, fights, against and workaround. Found:
- "It fights Typst directly." (`archive/SESSION_ARCHITECTURE_TRANSCRIPT.md`). It was said before
  building, of a free-form page. It blames leaving Typst's flow to put things at chosen places:
  "You'd be using a typesetting engine as a coordinate renderer".
- "The page is a Typst document here." (`docs/adr/0003-session-decisions-and-typst-
  containment.md`). It blames letting Typst own the page: every drag of a frame had to become
  Typst source. The same record says there is "no seam inside Typst's inline layer" to give each
  line its own width. Its decision, that Typst should set parts and not pages, was not built in
  the older system [code: its source writer still sets the page].
- "Typst composes a paragraph against a single width, so the obvious route was closed"
  (`docs/adr/0002-composition.md`), on text round shapes.
- Typst's placing box takes "content, not a flow tap" (`thread.rs`). So a story in N linked
  frames was composed N times, each time past the frame's end, and cut. P8-443, P8-445, P8-451,
  P8-452, P8-453, P8-454, P8-485, P8-558 and P8-666 all sit on that seam [arithmetic: 9 rows].
- Settings that failed without a word, pinned by tests of Typst itself in `typst_adapter.rs`:
  - a columns box lost half the line numbers, 4 of 8
    (`a_columns_wrapper_silently_renders_half_its_line_numbers`);
  - a box round a paragraph took away its indents
    (`a_block_wrapper_zeroes_both_indents_unless_its_body_is_an_explicit_par`);
  - between two paragraphs Typst took the larger line gap, not the second one's
    (`a_second_leading_moves_the_paragraph_boundary_off_the_line_grid`).
- ST-36 (closed): three of four written beliefs about that columns box were wrong, one of them
  marked as observed. The trap was belief, not Typst.
- Of the newer engine: "Two width models. Typst judges the fit; the placer sets the widths."
  (`CONCEPT_BLIND_REVIEW_2026-11-22.md`, outside the repository). It blames marks Typst has no
  setting for: widening, a gap between one pair, a line start between units. Since 2026-11-24
  Typst does both for ordinary text, and those marks go to the simple placer [code].
- Against this, `archive/DEFERRED_TYPST_ENGINE_ADAPTATION_PROPOSAL.md` says most gaps were
  "primarily product and model gaps", and refuses a changed copy of Typst.
