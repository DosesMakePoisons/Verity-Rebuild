Not fully answered: L165 page break and threads; L167 why 200, why 4,096, one paragraph count.
# Lesson card Placement 4: a long text in pieces

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed, built or run.

## What I read

- Newer engine: `verity-layout/src` (`incremental.rs`, `pour.rs` and its continuation fixture,
  `preview.rs`, `wrapped.rs`, `derive.rs`, `lib.rs`), `verity-layout/tests` (`incremental_pour.rs`,
  `checked_pour.rs`), `verity-layout/examples/pour_edits.rs`; `verity-engine/src/distributor.rs`
  (the start of a placing), `chains.rs` (split and join), `tests/distributor.rs`;
  `verity-shell/src/native` (`poured.rs`, `new_engine.rs`, `saved_pour.rs`, `inspector.rs`,
  `publication_cases.rs`, `route_census.rs`); `verity-corpus`.
- Older system: `pubapp-validation/src` (`thread.rs` whole, `request_pass.rs`, `rebreak.rs`,
  `typst_adapter.rs` and `emit.rs` where page shape changes, `bin/measure.rs`), its `tests`
  (`repro_thread_passes.rs`, `thread_captures.rs`, `non_uniform_chain.rs`, `determinism.rs`,
  `stress_suite.rs`, `break_before.rs`, `thread_cache_inputs.rs`, `table_cache_currency.rs`,
  `audit_revision_wave.rs`), its `examples` (`absorption.rs`, `split_region.rs`,
  `flow_identity_probe.rs`, `thread_cost.rs`), its `fixture` folder; `pubapp-vocabulary/src`
  (`layout.rs`, `request.rs`, `thread.rs`, `content.rs`, `frame.rs`); `pubapp-harness/src`
  (`wire.rs`, `routes/geometry.rs`, `coordinator.rs`, `gesture_routes.rs`, `tests.rs`);
  `pubapp-import/tests/thread_capture_b1_book.rs`; `pubapp-doc/src/flow_map.rs`.
- Notes: `PUBAPP_OPEN_FINDINGS.md`, the saved ledger sweep, `tools/BENCH.md`, `archive/`
  (`PUBAPP_PARALLEL_COMPOSE_FEASIBILITY.md`, `PUBAPP_WIRE_LATENCY.md`, `PUBAPP_STRESS_SUITE.md`,
  `BENCH_PAST_OPTIMISATIONS.md`), `docs/acceptance`, `spikes/memory-probe-2026-09-19`, the page
  units proposal under `proposals/platform`, commit messages on main.
- Outside the repository, in `verity-audit-reports\simplicity-audit`: `PAGE_UNITS_DESIGN.md`,
  `UNITS_VS_AUDIT.md`, `S8_COUNT.md`, `VERITY_LONG_JUSTIFIED_TYPING_SPEED_BRIEF_2026-11-26.md`,
  the two `VERITY_TYPST_INCREMENTAL_LAYOUT_*` notes, `VERITY_FIRST_FIT_BOUNDARY_*`,
  `VERITY_ENGINE_COMPOSER_SLICE3_BUILD_REPORT_2026-11-23.md`,
  `VERITY_TYPST_ONLY_NATIVE_WINDOW_BRIEF_2026-11-24.md`.

This card holds no old code.

Sources: [code] read from source; [test] read from a test; [note] read from a comment, document,
ledger row or commit message. "Outside" marks a note that is not in the repository. Ledger status
is the row's own words, beside the saved sweep. Cards are cited as "Text 3, L134".

Old words met here:
- "story": one flowing text. "Block": one paragraph, heading, figure or table cell of it.
- "thread": a story run through linked frames, each with its own rectangle. "Pass": the work done
  for one such frame. "Cursor": a place in the text, a block and a byte in it.
- "slot" or "run": neighbouring pages of one shape. "Window": the stretch of text given to one pass.
- "seam": the place where one frame's text ends and the next frame's begins.
- "pour": the newer engine's landing of lines in frames. "Continuation": the rest of a paragraph,
  set again from a letter inside it. "Scalar": one letter as the newer engine counts them.
- "composition unit": a story together with one variant of its design. It is a whole text and
  not a piece of one [code: `UnitKey` in `coordinator.rs`].

## L165. Was one text ever placed in pieces?

**Yes, in both systems, in many ways. No split of one text into chapters or page units was built.**
Every cut below was worked out again at each placing, unless the table says it was stored.

### Newer engine

| Cut | Where it fell | Chosen by | Stored | Author saw or set it |
|---|---|---|---|---|
| Paragraph | at each Enter | the author's text | as the letter | typed it |
| Change of frame width | a line start | width of the next frame | page record | saw it |
| Same width, next frame | between two lines | the frame's foot | page record | saw it |
| View piece | a line start to a line end | the edit and the view | no | no |
| Early page | a line start to a frame's end | the edited page | no | saw the page early |
| Hyphen repair | last safe line start | own code | no | no |
| Marker piece | after a space, by byte 65,535 | a limit in Typst | no | no |
| Restart of the simple placer | start of an earlier frame | last forced line end | no | no |
| Split chain | before a frame, at a letter | an action | yes | no control found |

1. **Paragraph** [code: `paragraphs` in `pour.rs`]. Each paragraph was set alone and its lines kept
   alone. This was the main piece of the newer engine. See Text 3, L134.
2. **Change of frame width** [code: `WidthRun::slot_for`, `Walk::fill`]. The rest of the paragraph
   was set again at the new width, from the first letter of the line that moved on. Where the cut
   may fall, and the refusal when it may not, are in Text 3, L134.
3. **View piece** [code: `viewport_lines` in `incremental.rs`]. Only for a paragraph of more than
   4,096 scalars that was neither justified nor hyphenated, held no indent or centring, and was
   plain Latin in one look.
   - It began one line before the edited line, and that line had to start after a space (or be
     the first line). The piece also had to hold a space before the edit.
   - It ended at the end of the last line in view. The window sent the stretch in view with each
     key [code: `TypedViewport`].
   - The answer was kept only when a later line in unchanged text matched the old line in letters,
     shapes, places and length. All later lines were then taken from the old answer.
   - The last line of a piece was never trusted, since the true line could hold more words.
   - The 4,096 counts scalars in one paragraph, not bytes. At 4,096 exactly the piece was not used
     [test: `viewport_edits_above_4096_reuse_only_a_matching_suffix`]. It is the paragraph's count
     after the edit. Placement card 2 (L156) and text card 5 (L145) mean the same by "letters" and
     "scalars" (corrected 2026-12-10 by cross-check).
   - The same number had a second use. A **justified** paragraph over 4,096 was broken by filling
     each line in turn, not by Typst's look at the whole paragraph. It was never set by the part in
     view. A ragged one needed no such switch: Typst fills its lines in turn at any length [code,
     note: `typst_paragraph`] (added, corrected 2026-12-10 by cross-check).
4. **Early page** [code: `through_frame`]. The same kind of piece, but reaching to the end of the
   last frame of that text on the edited page. If too few whole lines came back, it was made
   longer and set again. It was only drawn. It never replaced the kept answer.
5. **Hyphen repair** [code: `repair_handoff`]. Before a new width, when the outgoing line ended in
   a hyphen added by Typst, the stretch from the last safe line start was set again. The sample
   began at twice the stretch, or the rest of the paragraph, and doubled until it was enough.
6. **Marker piece** [code: `text_children` in `lib.rs`]. Typst names a letter's source by a 16-bit
   byte count, so a run of text over 65,535 bytes was handed over in parts, cut after a space. All
   parts stayed in one paragraph, so no line changed by it. A single word longer than that was
   refused: "a piece of the text in one look is longer than 65,535 bytes." [test:
   `an_overlong_word` and `an_overlong_piece` in `route_census.rs`, 65,536 letters each].
7. **The simple placer** (`place_text`) took a starting letter and a starting frame, so it could
   place from any frame on [code]. The window used that: it kept the frames before the one that
   held the last forced line end before the edit [code: `prefix_before_edit`].
8. **Split chain.** An action cut a chain before its second or a later frame, and its text at a
   named letter, into two chains with two texts. Joining was the reverse [code: `SplitChain`,
   `ChainStore::split_chain`]. It was a change to the document, made by hand, and no help to
   placing. No part of the native window issued it (searched `verity-shell/src`).
9. **Built but used only in tests:** a strip of one frame set from a named stretch of text
   (`preview.rs`), and lines set slot by slot round a shape, with a new piece at each change of
   width (`wrapped.rs`). The window used the strip call for one whole line of text only [code:
   `single_line_placement`; search of `PreviewSession` and `compose_wrapped` in `verity-*`].

What the author could see: the Inspector gave "Character range" with two numbers for each frame,
"Line ends", and "Handoff at character N" between two frames [code: `inspector.rs`]. The page record
saved beside the document held each frame's lines with their places in the text (Record P, L83).
No row here says a split was shown as a split, and the author could not set any of 2 to 7.

### Older system

| Cut | Where it fell | Chosen by | Stored | Author saw or set it |
|---|---|---|---|---|
| Change of page shape | before a block | a first trial placing | no | set the page shapes |
| Linked frame | end of a line, in story order | what fell inside the box | no | saw it |
| Window of a frame | start of a block | an estimate of fit | no | no |
| Author's page break | before a block | the author | yes | set it |
| Table across frames | before a row | own code | no | saw it |
| Uneven columns | earliest column's end | own code | no | saw it |
| Edited paragraph alone | one block | the edit | no | no |
| Drawing a frame again | the seam, inside a block | own code | no | no |

1. **Change of page shape.** The whole story was set once in the first shape, to learn which block
   stood before each change. The second setting wrote the change before that block and padded to
   the page the author had chosen (Text 3, L134). Typst then laid out each run of pages on its own
   thread and gathered them in order [note: feasibility file]. A chain of one shape was one run
   and one thread [note].
   - Two page commands refused to make a chain of unlike pages [code: `ChainsWouldBeNonUniform`].
     A document could still hold one [test: pubapp-doc `tests/model.rs`,
     `a_chain_of_two_different_geometries_is_accepted_and_projects_to_two_slots`].
   - Whether an author's page break also began a run on a thread of its own: **not found** (read
     the feasibility and wire latency files; searched notes and `pubapp-validation/src` for "page
     run" and "rayon"). One note proposes to use it so, and that was not built.
2. **Linked frames.** One pass for each frame, in order, each starting where the last one ended
   [code: `thread_with`]. No frame could be placed before the ones ahead of it, since its start was
   not known. The cut could fall inside a paragraph, at the end of a line.
3. **Window** [code: `window_end`, `compose_pass`]. Built 2026-11-12 for P8-558. Before it, each
   pass was given all the text that was left.
   - Size: 1.5 times what the frame was guessed to hold, corrected by how full the last frame had
     been, then 2 more blocks. The correction had a floor of a quarter and no ceiling.
   - It always ended at the start of a block. It never ended inside a table, nor between a block
     that keeps with the next and that next block.
   - It "held" when the frame's end fell inside it with at least one whole block to spare after
     the block the next frame would start in. If not, the guess was doubled.
   - At most 6 tries. After the first, a try was made only while all the tries together held at
     most half of the text left. Then the pass took all the text left, and that was recorded.
     The record was read only inside the engine crate; no author saw it [code: search for
     `window_fallbacks` in `pubapp-harness/src` and `pubapp-doc/src`: none].
   - The last frame of a chain always got all the text that was left.
4. **Author's page break** ("break before", a setting of a block or a style). Stored with the block.
   In plain pages Typst started a new page, and added no blank page when the block already stood at
   a page's top. In linked frames the old code ended the frame itself [code: `break_within_rect`].
   In the last frame there was nowhere to go: the block stayed, and the export named it [code].
   A comment calls a chapter so begun "a firewall for edit cascades" [note: `content.rs`]. It did
   not cut the work: the whole story was still composed [code: `lay_out`].
5. **Edited paragraph alone** [code: `rebreak.rs`, `try_fast_serve`]. See Text 6, L148.
6. **Drawing again.** A frame that gave text back was drawn from a request that stopped at the
   seam, so its picture did not show the text given away [code: `render_thread`].
7. **Not a split of placing:** a request for a few pages. Typst still set the whole story; only the
   reading back was limited to those pages [note: `composer.rs`].
8. **Kept in the document, and read by no placing:** the section, a named list of stories and
   pages. Its doc says "Nothing in the emitter reads a section yet" [note: `model/sections.rs`].

What the author could see: each reply for linked frames carried a table of which letters each frame
shows; the browser used it to find the frame a caret is in [code: `flow_map.rs`, `engine.js`].
It was built from each placing and never saved [note: `flow_map.rs`]. A test forbids saving any
placing: `derived_layout_cannot_be_persisted` [test].

### Chapters and page units: what the commits hold

**No chapter or page-unit split is in the code at this commit.** Searched all `*.rs`, `*.js` and
`*.mjs` for "page unit", "chapter", "composition unit", "wall map" and "scoped compose".
- The owner's answers of 2026-11-12 took the chapter as the first step and "a chapter break stops
  reflow absolutely" as "Yes at first." On 2026-11-14 he said that chapters are "a part of the
  page ID groupings", so that the work is limited to the pages really touched [note: the page units
  proposal]. Both are rulings on paper. Commits fdf5d58a8 and 85ed40ae5 changed only that note.
- The commits that were undone and put back (504845880 merged, 3b9bd9204 undid it, 84f5ebcb7 put it
  back the next day) are not about page units. Their cause was two refusals that might stop older
  documents opening. The windows of item 3 are in the code at this commit [note, code].
- `PAGE_UNITS_DESIGN.md` (outside) plans a chapter that owns its text and a command to cut a
  story at its breaks. It says itself that nothing was built. It also records that its first rule,
  to merge pages that share a text, was withdrawn: a shared page then merged without limit.
- The three examples named in the brief split nothing. `absorption.rs` and `split_region.rs` count
  how far an edit moves; `flow_identity_probe.rs` asks whether a block setting changes a key.

### Nesting prototype

No: one fixed paragraph in one frame, set once (Text 3, L134).

## L166. What was carried across a cut, and did pieces equal the whole?

### Carried, newer engine

- **The place:** one number, the count of letters from the start of the text [code: `Walk`].
- **The frame and the height already used in it.** A paragraph could begin half way down a frame;
  both were handed on from one paragraph to the next [code: `Walk`].
- **Whether the paragraph had begun in an earlier piece.** If so the first-line offset was set to
  nothing, and lines were broken by first fit [code: `MeasureMode`]. The paragraph's own settings
  were always read at its first letter, not at the cut [code: `ParagraphFormat`].
- **The last safe line start**, so that a hyphen at the cut could be taken back [code].
- **Notes, list numbers, page numbers:** nothing to carry. The text held no such thing [code: the
  kinds of mark in `docket_text.rs`].
- **Lines kept together:** nothing to carry. There was no keep with next, widow or orphan setting
  (searched `verity-engine`, `verity-layout` and `verity-shell` sources).

### Carried, older system

- **The place:** a block and a byte in it. A place never rested in a block with no text; it moved on
  to the next block that had some [code: `normalize_cursor`].
- **Table column widths.** Measured once, by the pass that kept the table's first row, and stated to
  every later pass [code: `measure_table_columns`; note: DC-173].
- **Numbers shown in the text** (note marks). Worked out for the whole story before any pass, and
  handed whole to each pass, which wrote only those that stood in its stretch [code: `emit.rs`].
  So no count began again at a cut. Test: `capture_note_markers_crossing_a_seam`.
- **List numbers:** none were drawn on a page, so there was no count [note: `emit.rs`].
- **Page numbers:** each pass called its own page nought, and the thread gave it the true place
  after [code: `rebase_page`]. At a change of page shape, Typst's own page count was read to pad to
  the right page [code: `emit_run_switch`].
- **Colour marks of styles.** Numbered over the whole story, never over the piece [code].
- **How full the last frame was**, only to guess the next window [code].
- **A paragraph begun in one frame and ended in the next.** The rest went to Typst as a paragraph of
  its own (Text 3, L134, with the open point on its first-line indent). Nothing said that lines had
  gone before.
- **Lines kept together: not carried.** No pass was told of a keep that the cut had broken, and the
  code that chose the cut read no such setting [code: search of `thread.rs` and
  `continuation_of` for keep, widow, orphan: only the end of a window reads "keep with next"].
  A comment gives the cause: each pass is one box in which the text runs over, so Typst never
  reaches a break where it would apply a keep [note, at the test
  `a_kept_block_at_a_seam_depends_on_nothing_past_it`]. Between two columns of one frame Typst still
  had a next place to break to [note: `thread_captures.rs`]. Three saved results, none ignored, hold
  what followed, the same three as in placement card 1 (L151) (corrected 2026-12-10 by cross-check;
  the first version named two) [test]:
  - `capture_keep_with_next_across_a_seam`: in a frame 118 pt tall, a heading set to keep with the
    next paragraph stood last in the frame, and that paragraph began in the next frame.
  - `capture_widow_and_orphan_control_across_a_seam`: at 106 and 112 pt, 9 lines of two
    paragraphs stayed and 1 line went on alone, though both were set to avoid that. At 118 pt all
    10 fitted [the 1 is arithmetic].
  - `capture_a_multi_column_frame_seam`: in a frame 120 pt tall with two columns, a heading set to
    keep with the next paragraph stood last in the frame, and that paragraph began in the next.
  - The setting that keeps the lines of one block together is in no saved result for linked frames.
  - No ledger row says so (searched the rows for widow, orphan and keep with next).

### Did a test prove that pieces equal the whole?

| Test | Pieces against whole | Document (bare numbers are letters) |
|---|---|---|
| Newer: `equal_width_page_turn_retains_breaks_...` | 2 frames against 1 | one sentence |
| Newer: `viewport_edits_above_4096_...` | a piece joined on, against afresh | 4,095 to 4,098 |
| Newer: `a_distant_typst_marker_moving_...` | 13 of 16 frames, early, against full | 65,553 |
| Newer: `the_kerned_space_before_we_...` | rest at a new width, against one line | 203 |
| Newer: 3 tests `a_long_run_from_the_..._seed_...` | from each frame, against whole | 1,200 texts |
| Newer: example `pour_edits` (no gate) | kept answer against afresh | 4,852 and 99,997 |
| Older: the window check (below) | each window against all text left | every linked test |
| Older: `a_threaded_table_lays_its_cells_...` | up to 20 frames against 1 | 7 tables, 7 heights |
| Older: `a_table_whose_first_cells_are_...` (4) | frames against 1 | 4 tables, 31 heights each |
| Older: `an_unchanged_extent_means_...` | a paragraph alone, against whole | 13 paragraphs |
| Older: `a_typing_burst_is_served_by_...` | 8 letters patched in, against afresh | 150 blocks |

Full names, in the same order:
`equal_width_page_turn_retains_breaks_and_changed_width_resumes_at_the_proved_suffix`,
`viewport_edits_above_4096_reuse_only_a_matching_suffix`,
`a_distant_typst_marker_moving_after_an_edit_invalidates_suffix_reuse`,
`the_kerned_space_before_we_continues_at_the_new_width`,
`a_long_run_from_the_first_seed_stays_true` (and second, third),
`a_threaded_table_lays_its_cells_as_the_table_laid_whole`,
`a_table_whose_first_cells_are_empty_lays_as_the_table_laid_whole_empty_corner` (and
`_empty_first_row`, `_empty_first_column`, `_only_empty_cells`),
`an_unchanged_extent_means_the_rest_of_the_document_did_not_move`,
`a_typing_burst_is_served_by_the_fast_path_and_ends_on_composed_truth`. None is ignored.

- **Newer, the simple placer.** The three seeded tests run 400 texts each, up to 40 letters and 4
  frames. For every frame they placed again from that frame's first letter. Frames, lines and
  overflow had to be equal. Only the list of fonts used might be shorter [test].
- **Newer, `pour_edits`.** A program run by hand. 96,000 edits on the magazine story (8 frames) and
  4,000 on long prose (120 frames), from ten seeds, each compared with a fresh pour: no difference
  [note, outside: slice 3 build report].
- **Newer, against Typst's own whole-chain setting.** The line ends were the same, but 4 of 8
  magazine frames and 60 of 120 long-prose frames held other lines, since Typst chose frames by
  other rules [same note]. So the two ways were not equal, and the old engine kept its own.
- **Older, the window check** ("window oracle") [code: `with_window_oracle`]. In every test build
  of the engine and document crates, each windowed pass was set a second time from all the text
  left. Page, next place, anchors, fonts, widths and the cut had to be identical, or the test
  stopped and named the frame. The largest document it covered is `b1-book-smoke`: 89 blocks, 23
  frames, 14 of them used [test: `capture_the_smoke_book_as_it_threads_today`]. The product
  never ran it.
- **Older, prose over several linked frames against one tall frame: no test found** (searched the
  test names and every use of "laid whole" and "tall" in `pubapp-validation`). Other tests checked
  only that no byte was lost or doubled: `a_threaded_story_shows_every_paragraph_once_and_in_order`
  (12 paragraphs, 2 frames), `one_unicode_paragraph_crosses_five_frames_with_original_provenance`.
- **Older, runs of pages on several threads against one:** the same 24-page chain, changing at its
  ninth page, with 240 paragraphs, set warm, set cold, and set twice at once: one fingerprint
  [test: `a_two_run_chain_composes_identically_warm_cold_and_concurrent`]. The two pieces were
  never compared with a placing that was not split, because the shapes differ.

### Faults that showed at a cut, older system

Open or closed is the row's own word; "open" is also in the sweep.

| Row | Lost, doubled or wrong | State | Catching test now |
|---|---|---|---|
| P8-451 | text on two frames, 8 heights | closed | T1 |
| P8-485 | bytes 10 to 20 on no frame | closed | T2 |
| P8-445 | a cell on two pages; bytes on none | closed | T3 |
| P8-486 | column 2 at 95.9685, then 52.3825 pt | closed | T4 |
| P8-487 | column 2 at 52.3825 for 157.6175 pt | closed | T5 |
| P8-443 | a page break refused the whole story | closed | T6 |
| P8-452 | a picture that fitted moved on a frame | closed | T7 |
| P8-666 | 120 pt picture refused by a 70 pt frame | closed | T8 |
| P8-446 | table across two page shapes, no name given | closed | T9 |
| P8-448 | "71 anchorable block(s) in, 21 anchor(s) out" | open | T10 |
| P8-453 | a heading skipped after a full-frame picture | open | T11 |
| P8-454 | a frame's picture shows text past its foot | open | T12, ignored |
| P8-695 | a run that draws nothing kept 5.9 pt past | open | none |
| P8-696 | 31 lines in 8 of 534 frames drawn wrong | open | none |

T1 `a_columned_frame_shares_no_bytes_with_the_frame_after_it`. T2
`a_columned_frame_whose_columns_run_out_unevenly_loses_the_gap`. T3
`a_cell_table_threaded_across_a_boundary_lays_each_cell_on_one_page_only`. T4
`a_threaded_cell_table_states_one_column_geometry_in_every_fragment`. T5
`a_late_cell_table_edit_agrees_warm_and_cold`. T6
`a_break_before_in_a_threaded_story_composes_and_starts_the_next_frame`. T7
`a_figure_that_fitted_its_frame_stays_in_it`. T8
`a_figure_taller_than_an_earlier_frame_lands_in_the_frame_it_fits`. T9
`a_table_across_a_change_of_page_shape_composes_or_is_refused_by_name`. T10
`a_run_of_paragraphs_that_draw_nothing_threads_past_a_frame` (the half that was mended). T11
`a_plate_filling_a_frame_never_skips_the_heading_after_it` (its comment calls it a passing check;
the row stayed open). T12
`a_continued_frame_draws_no_more_than_it_retains`.

Each was found by an audit, a review or while mending another, not by a standing test. The traps:
- P8-451, P8-445: lines were grouped by the height they stood at. Two columns, or the cells of one
  table row, stand at one height, so the cut was named after the wrong text.
- P8-485: the next frame began after the furthest text drawn, not at the first gap.
- P8-486, P8-487: a piece of a table measured the table. Then the measurement was kept, and a change
  past the end of the piece did not reach it.

Faults with no row, from commits on main of 2026-11-12 and 13 [note]:
- A last frame served as a middle one after a frame was linked or unlinked: 86 of 126 cases, lines
  on two pages. A style far away renumbered a frame: places one byte short. A later table row
  moved a cut: 8 of 38 cases. (Text 6, L147, gives these and their tests.)
- A frame that pushed a table row on was kept after another cell of that row changed: 17 cases
  differed with the mend taken out. Test:
  `cold_and_warm_compositions_agree_after_edits_on_either_side_of_a_seam_every_seam_rows_cells`.
- A table whose first cells are empty, met at a cut: 8 of 31 heights had other columns. Test: the
  four `a_table_whose_first_cells_are_empty_...` tests.
- The last column read from where its text ended: about 1.7 pt too narrow, so a later row moved to
  the next frame. Test: `a_threaded_table_lays_its_cells_as_the_table_laid_whole`.
- A window was first allowed to refuse. A 40 pt story with its blocks set at 4 pt, which one frame
  took, was refused once a second frame was added. Test:
  `a_story_the_whole_story_pass_composes_is_never_refused_by_the_window_search`.
- A search for a window that kept failing handed Typst 1,714,619 bytes where the plain way took
  1,235,868. Now 648,208. Test:
  `a_window_search_that_gives_up_costs_no_more_than_the_whole_story_pass`.
- A change of page shape came one page late (Text 3, L134).

**A count that began again at a cut: none found** in either system (searched the
ledger rows that name a frame, seam, thread or pass for numbering, restart and marker, and the
commit titles since 2026-11-12 for the same).

### Faults that showed at a cut, newer engine (no ledger rows)

- **Line before the cut left stale.** A prototype that began at the edited frame kept a stale line
  in the frame before, in 8 of 8 tries. Test now:
  `splitting_the_first_word_of_a_frame_can_pull_letters_into_the_previous_frame` (Text 6, L150).
- **The rest of the text unplaced at a change of width:** 3,618 of 96,000 and 260 of 4,000 edits. A
  space set apart from the capital T or W after it was 512 font units wide, and 475 beside it
  [note, outside: slice 3 report]. Mended for spaces on 2026-11-24. Inside a word it is still
  refused: `a_width_change_at_a_literal_hyphen_keeps_the_prefix_and_reports_the_cut`.
- **A cut far away moved.** An edit in frame 14 changed how letters were grouped in frame 39, by
  moving the 65,535-byte cut [note, outside: incremental layout review]. Equal lines in view did not
  show it. Test: `a_distant_typst_marker_moving_after_an_edit_invalidates_suffix_reuse`.
- **Justified text.** A piece could have the same line ends and other letter positions [same note].
  So a justified paragraph was never set as a view piece.
- **Paste at a frame turn lost the paragraph's settings** (Text 6, L150).

### Nesting prototype

Nothing was carried: its text was never cut.

## L167. The longest text

### Newer engine

| Where | Letters | Paragraphs | Frames or pages | Kind |
|---|---|---|---|---|
| Example `pour_edits`, "long" | 99,997 | not found | 120 frames | run by hand |
| Example `pour_edits`, "stress" | 99,997 | 1, of 2,149 lines | 120 frames | run by hand |
| Simple placer, one unbroken word | 200,000 | 1, of 20,000 lines | 1 frame | test |
| Pour, a text past the byte limit | 65,553 | 1 | 16 frames | test |
| Native window, long word or piece | 65,536 | 1 | 1 frame | test |
| The magazine story | 4,852 | 18 | 8 frames | test and note |
| Native window, one paragraph | 4,800 | 1 | 2 frames | test |
| Save, reopen and PDF, justified | 4,097 | 1 | 3 pages | test |

- The number of paragraphs in "long" was printed by the program. The notes read do not give it, and
  its text file is not in the repository.
- The simple placer test is `a_long_run_with_no_space_is_placed_in_time_linear_in_its_length`. The
  most frames in one call was 100,000, with an empty text:
  `many_frames_are_checked_for_repeats_in_time_linear_in_their_count`.
- A text of 2,000,000 letters was built and walked, but not placed [test:
  `a_long_text_is_built_from_runs_quickly`].
- Saving did set two limits (added, corrected 2026-12-10 by cross-check) [code]. One change may take
  at most 67,108,864 bytes in the file; above that the save is an error, "The package record exceeds
  the supported size." The page record beside the save may take at most 268,435,456 bytes; above
  that none is written, with "The page diary exceeds the supported size."
- No limit on the letters of a text or the frames of a chain was found (searched `docket_text.rs`,
  `chains.rs` and `distributor.rs`). What would happen at a very long text is not held by a test.

### Older system

| Where | Pages | Blocks | Size | Kind |
|---|---|---|---|---|
| Fixture story on 5 by 5 pt pages | 8,640 | 150 | 39,053 letters | note |
| Ladder, R2 repeated 16 times | 1,424 | 11,136 | 1,077,152 words | note |
| Ladder, R1 repeated 64 times | 1,153 | 14,784 | 771,840 words | note |
| Audit story, one chain of 500 frames | 500 | 500 | about 2.25 to 2.5 million letters | note |
| The same, after a paste of 17,292 letters | 503 | 500 | as above | note |
| `book_monster_600` | 428 | 3,493 | 1,720,446 letters | note |
| `b1-book`, 399 linked frames | 411 | 1,653 paragraphs | 129,057 words | never finished |
| R2 report, whole | 89 | 696 | 371,699 letters | test |
| Catalogue, whole | 70 | 3,001 | 130,868 letters | test |
| One paragraph, "pathological" | more than 1 | 1 | 60,725 letters | test |

- Ladder blocks and words are arithmetic: the fixture's count times the rung. Letters are counted
  from the fixture files. The ladder is `measure stress`, run by hand; it repeated the same text
  with fresh names. Its 128th rung, 29,312 blocks and 1.46 million words, was killed before it
  ended [note: `measure.rs`].
- The tests are `every_committed_shape_composes_and_fits` and
  `a_block_taller_than_the_chain_oversets_rather_than_vanishing` (`stress_suite.rs`). All the
  fixtures above but `b1-book` were plain pages, one run, with no linked frames.
- **Linked frames were only ever proved short.** The longest in
  `pubapp-validation` hold 48 paragraphs in 48 frames
  (`a_threaded_pass_emits_its_own_window_not_the_whole_remaining_story`) and 104 paragraphs over 40
  frames, 96 of them one letter padded with invisible characters. One more has 1,230 paragraphs
  over 28 frames, but 1,200 of them are empty:
  `a_run_of_empty_paragraphs_is_absorbed_without_a_search`. The real book ran only cut to its
  first 200 blocks [test, ignored: `measure_the_book_thread_at_several_story_lengths`].
- A fault at length: 503 pages exported as 500 with success (P8-490, closed; Text 6, L150).

### The limit of 200 pages

**It was not a limit on a document's chain.** It stood in one place: the request that asked what a
page layout would measure, before applying it (`POST /api/geometry`) [code: `chain_from`, its only
caller]. A document of 500 frames in one chain was made through the public routes [note: memory
probe], and the ladder went to 1,424 pages.
- **Why 200:** "200 is what the browser's own control already offered, so this changes nothing a
  user could reach" [note: `wire.rs`]. Why the browser's control had stopped at 200: **not found**
  (history on main begins with one squashed commit, 2026-08-08; the ledger row P8-51 quotes the
  control and gives no reason).
- **Why a limit at all:** P8-51, closed 2026-08-04. A list of one entry a page was built before any
  check. A pasted 300,000,000 would have asked for about 19 GB and ended the program, and the open
  document with it. Found by reading, never run.
- **At 201: an error.** The words: "pages of 201 is out of range; the maximum is 200". The request
  was still answered as a success that says it is not ok [code: `geometry_value`].
- The test is `the_published_chain_length_range_is_the_one_the_wire_enforces`. It is ignored since
  2026-11-16, when the web program was stopped.
- **A second door had no limit.** A variant of a design also stored a count of pages. A count at the
  top of 32 bits asked for 378 GB and ended the program (P8-579, MUST FIX, closed 2026-10-03). Its
  limit is now 1,000,000, and the words are "a variant geometry of N pages exceeds the 1000000 pages
  a publication may hold". Test:
  `a_huge_variant_slot_count_is_refused_before_anything_is_allocated`.
- The newer engine has no such limit [code].

### At what length did one edit become too much work?

**Older, plain pages.** No note gives a count of pages or lines placed again as the point of too
much. Before the short cut every edit composed every page, so the notes name document sizes:
- The standard for typing was first missed, as R1 was repeated, at 73 pages and 924 blocks; for the
  menu at 57 pages and 2,400 blocks. Four shapes missed it at their own size: 65 to 89 pages [note:
  stress suite, section 6].
- The work needed was far less than the work done. Of 800 letters at four places in a 93-page book,
  797 moved nothing past the page they were typed on; one moved 70 pages. Only 39 of the 93 pages
  had room for one more line [note: wire latency, section 9; the 797 is arithmetic].
- When a paragraph did grow, it grew by one line each time, and up to 31 of 107 pages moved [note:
  `tools/BENCH.md`].

**Older, linked frames.** Too much at 399 frames: the book never finished (P8-558, MUST FIX, open
per the row and the sweep). At 200 blocks all frames together handed Typst 2,056,056 bytes,
and 272,387 after windows came. The whole book was not tried again [note].

**Newer.** One paragraph of 99,997 letters: all 2,149 lines were set again for each letter typed.
That was named too much [note, outside: slice 3 report and the native window brief, ruling 5]. In
prose of many paragraphs only the edited one was set again, and no length was named too much.
- The 4,096-letter point was confirmed by the owner on 2026-11-25. The reason for that number:
  **not found** in the files this card may read; they point to a trial report kept elsewhere.
- Still too much after that: a justified paragraph over 4,096 letters was set whole for each letter
  [code; note, outside: long justified typing brief].

### What was proposed

| Proposal | Built at this commit |
|---|---|
| Set the edited paragraph alone; skip the rest if its shape is the same | yes, plain pages only |
| Give each linked frame a window of the text | yes |
| Keep frames until the text's place matches again | yes, both systems |
| Newer: over 4,096 letters, first fit; if not justified, set only the part in view | yes |
| Compose only from one author's page break to the next | no |
| When a paragraph grows a line, move lines between pages without setting them | no |
| Keep the proved first part of a long justified paragraph | no |
| Chapters as groups of pages that stop reflow | no |
| Each chapter a file of its own, gathered into a book | no |
| Pages hot, warm or cold, with far pages shown as pictures | no |
| Several composers on several threads | one more, only to confirm |

- Sources, in order: wire latency sections 10 and 11; P8-558; L148 of Text 6; native window brief;
  wire latency section 21; `tools/BENCH.md` 2026-08-25; long justified typing brief (outside); the
  page units proposal (three rows); the feasibility file [note]. "No" rests on the searches under
  L165, on `pubapp-validation/src/rebreak.rs`, which has no answer for a changed line count, and
  on `viewport_lines`, which still turns justified text away [code].
- The feasibility file says plainly that a long book of one page shape cannot be shared among
  threads: a cut needs a known page end, and a page end is known only after placing. More workers
  would change nothing for it [note].
- The outside design note adds a limit of its own plan: both large test books are one story in one
  chain, so a stop at chapters helps them only where a page break already stands [note, outside].

### Nesting prototype

One paragraph in one frame (Text 3, L134). It had no long text.

## Where this card and earlier notes differ

- The question list says the older system limited "one list of frames" to 200 pages. Card E (L36)
  says it rightly: one geometry route refused more, and the chain itself had no limit.
