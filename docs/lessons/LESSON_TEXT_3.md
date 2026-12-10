Not fully answered: L135 (why unused), L137 (a real case of a wider number), L138 (two cases).

# Lesson card Text 3: what Typst could not express

Each is marked "not found" in place. L135: the repository's own notes give no cause (notes outside
it do). L137: no real document where a wider number moved what it cited. L138: no imported line that
really broke, and nothing on a justified line before a forced break. Corrected 2026-12-10: L137
part 5, where Typst did report a layout that would not settle.

Date: 2026-12-10

Repository read: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. Searches used `git grep` at
HEAD over tracked files; worktrees and branches were not read.

## What I read

- Earlier cards: K (L59, L60), shape 1 (L107), shape 5 (L119 to L121), and the list's own summary.
- Newer engine: `verity-layout/src` lib.rs, pour.rs, derive.rs, recorded.rs, wrapped.rs,
  source_text.rs, part of incremental.rs; `verity-layout/tests` settled.rs, checked_pour.rs,
  incremental_pour.rs; `verity-engine/src` distributor.rs (rules and line laying), spacing.rs,
  text_wrap.rs, chains.rs (frame), and their tests by name; `verity-placer/src/lib.rs` (start);
  `verity-shell/src/native` poured.rs, route.rs, source_import.rs, saved_pour.rs, new_engine.rs
  (placing), table_panel.rs; `verity-shell/src/pdf_import.rs`, `pdf_import/spacing.rs`,
  `pdf_import/dockets.rs`, `idml_recovery.rs`.
- Older system: `pubapp-validation/src` thread.rs, request_pass.rs, emit.rs, typst_adapter.rs,
  fault_log.rs, apparatus_probe.rs, its tests and `examples/apparatus_probes.rs`;
  `pubapp-vocabulary/src` frame.rs, thread.rs, layout.rs (`continuation_of`), seam.rs, request.rs;
  `pubapp-doc/src` project.rs, preflight.rs, `apparatus/`, the frame commands, and
  `tests/apparatus.rs`; `pubapp-harness/src/routes/export.rs` and `tests/scholarly_output.rs`;
  `pubapp-wrap/src`; `pubapp-import/src` pdf, inference, idml/story, docx, jats, loss.
- Notes: `docs/adr/0002`, `0003`, `0007`; `journal/04-composition-and-threading.md`;
  `archive/` PUBAPP_APPARATUS_TRIAGE, SESSION_ARCHITECTURE_TRANSCRIPT, AUTHORITY_MAP_ANNOTATED,
  PUBAPP_LEDGERS_FULL (DC-99, DC-100); `PUBAPP_LEDGERS.md`; commits b11fe7812, e19e4c9ec, 57b934a97,
  45485c3e6, 0edc5c0fa, 6240c924a, ad4ec04ed; ledger rows P8-190, P8-191, P8-310, P8-329, P8-424,
  P8-426, P8-443, P8-444, P8-446, P8-450 to P8-454, P8-457, P8-485, P8-558 to P8-562, P8-567,
  P8-362, P8-575; the saved ledger sweep; the audit of 2026-10-01: `docs/audit/workers/PROBE-12.md`,
  `logs/probe12-p12a1.log`, `probe/src/probe12.rs`, `evidence_ledger.jsonl` (E-0391) and
  `defect_dossier_v2.md` (EX-120).
- Nesting prototype: the four files of `typst-child-r10/src`.
- Outside the repository, in `verity-audit-reports/simplicity-audit`:
  CONCEPT_REVIEW_WITH_VERITY_2026-11-22, HANDOFF_TO_CHATGPT_2026-11-22,
  VERITY_ENGINE_SLICE_33_BRIEF and VERITY_ENGINE_TEXT_COMPOSER_BRIEF_2026-11-23 (the last two are
  plans).

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test; [note] a comment, document,
ledger row or commit message. "Arithmetic" marks a sum done here on numbers that were read. Ledger
status is the row's own words, beside the saved sweep.

Units: newer lengths are whole units of 1/50,800 pt. Older lengths are doubles in points.

Old words: "thread": a story run through linked bounded frames; "pass": one run of Typst for one
frame; "pour": the newer code that lands lines in frames; "overset": text left over past the last
frame; "apparatus": notes, lists and links together; "show": one text command in a PDF.

## L134. Linked frames: how a chain was put to Typst

### Short answer

| System | How the chain was put | Unlike widths in one chain |
|---|---|---|
| Newer, shipped path | One paragraph at a time; own code lands the lines | Yes |
| Newer, whole-chain call | One flow over a list of regions (boxes to fill) | Refused |
| Newer, simple placer | Not put to Typst; own code breaks the lines | Yes |
| Older system, whole-page frames | One document of pages | Yes, switched between blocks |
| Older system, bounded frames | One run for each frame, each frame a placed box on a page | Yes |
| Nesting prototype | One paragraph, one frame; no chain | Does not arise |

No system could put a frame that is not a rectangle, or a turned frame, to Typst.

### Newer engine (verity-*)

1. **The path the window, the caret and the PDF writer used** (`verity-layout/src/pour.rs`,
   called by `PourComposers::place` in the native shell).
   - The text is cut at each Enter. Each paragraph goes to Typst alone, as typed content and not
     as source text, in a region with the frame's width and no height limit [code:
     `derive_geometry`, `paragraphs`].
   - Typst hands back lines. The engine's own walk (`Walk::fill`) then lands each line in the
     frames, by its own line box: 4/5 of the largest size above the baseline, 7/5 of it from one
     line top to the next, each worked exactly and rounded once [code: `line_box`]. A line fits
     when its baseline is at or above the frame's bottom edge; a baseline exactly on the edge
     fits [code; test: `exact_bottom_fits_and_a_short_frame_consumes_no_source`].
   - Next frame of the **same width**: the lines already broken are kept and only landed there.
     Typst is not asked again [test:
     `equal_width_page_turn_retains_breaks_and_changed_width_resumes_at_the_proved_suffix`].
   - Next frame of **another width**: the rest of the paragraph, from the first letter of the line
     that moves on, is put to Typst again at the new width [code: `WidthRun::slot_for`,
     `Paragraph::suffix`]. What is carried is one place in the text, counted in Unicode scalar
     values. The rest is broken by first fit (fill each line, look no further), not by Typst's
     whole-paragraph choice, and does not repeat the first-line indent [code: `MeasureMode`;
     test: `first_line_offset_applies_once_through_forced_and_unequal_width_breaks`].
   - The cut is allowed only where the shaping does not change: after an ordinary space, after a
     forced line break, or where Typst had begun a shaping run anyway [code: `can_resume`].
   - When the outgoing line ends in a hyphen Typst added, the lines of that width are set again
     over a bounded sample, and the break is moved back to a space or a forced break [code:
     `repair_handoff`].
     Test: `justified_paste_keeps_internal_hyphens_and_glyph_positions_across_the_turn`.
   - Anywhere else the pour stops there. The lines already landed stay, and the author reads:
     "Text placement stopped at letter N. The original shaping context could not be preserved at
     this change of frame width." [code: `NativePour::description`, `pour_reason`]. Example: the
     text "red-green" in a 20 pt frame and then an 80 pt frame keeps 4 letters and stops
     [test: `a_width_change_at_a_literal_hyphen_keeps_the_prefix_and_reports_the_cut`].
   - Trap: a later frame of another width that cannot take even one line must not change the
     breaks already made [test:
     `an_unused_or_unusable_different_width_keeps_the_original_paragraph_measure`]. A failure at
     the next width must not throw away the lines before it [test:
     `narrow_width_refusal_starts_after_the_already_proved_prefix`].
   - Text left after the last frame: the first letter not landed is handed back
     (`overflow_from`). It is not an error [code].
2. **The whole-chain call** (`SettledComposer::compose`, `compose_recorded`). All frames go in
   one question: Typst's flow fills a list of regions with one width and a height for each frame,
   plus one last region with no height limit that catches what is left over [code:
   `compose_inner`]. Without that last region Typst puts all the rest in the final frame [note:
   comment there]. Frames of unlike widths are refused, `MixedWidths`: "the frames it was given
   differ in width." [code: route.rs]. A note gives the cause: Typst's regions carry varying
   heights but one shared width, and the pieces come back with no remainder, so a run cannot be
   taken up again in another shape [note: `archive/SESSION_ARCHITECTURE_TRANSCRIPT.md`]. Test of
   the heights: `flows_across_unequal_heights_and_keeps_overset_out_of_the_last_frame` (150 pt
   wide; 14, 27 and 80 pt high). At this commit no shipped caller gives it more than one frame;
   only tests and an example do [code: searched `.compose(` and `compose_recorded(` in `verity-*`].
3. **The simple placer** (`verity-engine/src/distributor.rs`, rules "simple-1", version 8). Own
   code, no Typst. It lays a line for the current frame's width; when the line's height does not
   fit, it moves to the next frame and lays the same line again at that frame's width [code]. It
   is still used for a chain that holds a widening, adjustment or line-start mark, a tab in edited
   PDF text, or a font join across a change of colour [code: `engine_mark_reason`,
   `place_by_route`]. See L138.
4. A frame's outline is a rectangle and nothing else; there is no turn on a text frame [code:
   `TextFrame` in chains.rs]. So neither could be asked for, and no refusal words exist.

### Older system (pubapp-*)

1. **Frames with no rectangle of their own** (each takes its page's text area). The whole story
   is one Typst document, and each frame is a page. Neighbouring pages of one shape are gathered
   into a run. Columns are Typst's own page columns [code: `emit.rs` `push_page_rule`]. Text left
   over runs on by Typst itself.
   - Pages of unlike shape: the document is set **twice**. The first run lays all the text in
     the first shape, to find which block stands before each change. The second writes a change
     of page rule before that block, and pads with page breaks until Typst's own page count
     reaches the page the author chose [code: `lay_out`, `plan_run_starts`, `emit_run_switch`].
   - So the shape changes only **between blocks**. The block that crosses the boundary is moved
     whole to the new page [code].
   - Fault: the change used to be written before the first block at or after the boundary, and the
     new shape came one page late. Fixed by taking the last block before it [test, and its
     comment: `pages_carry_the_geometry_their_slot_authored`, 170 by 240 mm then 140 by 280 mm].
   - Left open: with three or more runs the first pass misjudges where the third starts, since a
     middle run of another shape moves what follows. Such a page is marked `Diverged` from the
     chain, not refused [test: `a_run_the_probe_mis_estimates_diverges_and_says_which`].
   - The padding reads the page count it changes. On a one-line text whose chain had two page
     shapes, Typst did not settle, and an empty second page was added without a word (L137, part 5)
     [note].
   - A table of cells across such a change is refused: "the table beginning at block {block} runs
     across page {page}, where the chain changes page geometry; a table is laid as one engine
     call and cannot change page geometry part way through" (P8-446, closed 2026-11-12) [code;
     test: `a_table_across_a_change_of_page_shape_composes_or_is_refused_by_name`].
   - The page commands refuse to make such a chain at all: "that geometry would leave {chain}
     holding {n} runs, and a slot id in a chain of more than one run resolves to the wrong run's
     measure without error" [code: `ChainsWouldBeNonUniform`].
2. **Bounded frames** (each with its own rectangle). Typst's placed box takes content, not a
   running flow, so "a story does not thread through N bounded frames; it is composed N times,
   once per frame" [note: module doc of `pubapp-validation/src/thread.rs`].
   - Each run is one page the size of the real page, with one box at the frame's corner, of the
     frame's width and height [code: `emit.rs`]. Frames may be of any width, height and page
     [test: `one_unicode_paragraph_crosses_five_frames_with_original_provenance`, widths 150,
     220, 180, 190 and 360 pt, heights 100, 145, 115, 170 and 125 pt].
   - Typst does not cut or stop at the box's foot. It lays on past it. The old code reads which
     lines fell inside (a line's foot may pass the edge by at most 0.5 pt), takes the end of the
     last such line in story order, drops the rest, and starts the next run there [code:
     `continuation_of`, `trim_to_rect`]. The place carried is a block and a UTF-8 byte.
   - The rest of a split paragraph goes to Typst as a paragraph of its own. It is broken afresh
     from that byte. No code was found that holds back the first-line indent for such a rest
     (searched `emit.rs` for indent, first_byte, continu); the story's default indent is 1.2 times
     the size. No ledger row and no test for it were found [code].
   - Each run first laid **all** the story that was left: P8-558 (MUST FIX, open per the sweep). A
     411-page book with 399 linked frames never composed; memory read 5.3 GB, then 11.0 GB [note].
     Since 2026-11-12 a run gets a stretch ending at a block, about 1.5 times what the frame is
     guessed to hold, with at most 6 tries, then all that is left. The last frame still gets all
     that is left [code: `compose_pass`; test:
     `a_threaded_pass_emits_its_own_window_not_the_whole_remaining_story`]. The book itself was
     not run again [note].
   - An author's page break cannot be put inside the box: Typst refuses it there, and a spacer
     tall enough to push the text out is cut to the box's height. One such block made every
     linked story fail (P8-443, closed for good 2026-09-23; closed and reopened 2026-09-16;
     corrected 2026-12-10 by cross-check). Now the old code ends the run at that block
     [note; test: `a_break_before_in_a_threaded_story_composes_and_starts_the_next_frame`].
   - Two columns in one box: text drawn twice (P8-451) and text on no frame (P8-485), both closed
     2026-09-18 [note; tests: `a_columned_frame_shares_no_bytes_with_the_frame_after_it`,
     `a_columned_frame_whose_columns_run_out_unevenly_loses_the_gap`].
   - Refusals: a frame too small for a line, "frame {n} of the thread placed no text at all; it is
     too small for one line of this story, and continuing would compose the same pass forever"
     [code; test: `a_frame_too_small_for_one_line_terminates_rather_than_looping`]. Any figure in
     a linked story, "a figure has no single column measure in a chain of {n} slots" [code:
     `thread_request`]. A chain that mixes both kinds, "{chain} would hold both bounded frames and
     page-area frames, and {frame} is the odd one; a chain is a thread of bounded frames or one
     page-area flow, not both" [code].
   - Still open: a picture that fills a frame can make the next run skip a heading (P8-453), and
     a frame's drawing carries the text that ran past it, not cut off (P8-454) [note].
3. A frame is "rectangular frames only" [note: `pubapp-vocabulary/src/frame.rs`]. It has no turn
   [code]. So neither could be asked for, and no refusal words exist.

### Nesting prototype

One paragraph, in one 112 by 52 pt frame, set once. Its turned child pages were turned after
setting, by the prototype's own code. No chain was put to Typst. Text that did not fit one page was
an error: "paragraph did not fit its single slot" [code: `scene.rs`, `proof.rs`].

## L135. Text round a shape: how the reaches got to the line breaker

### Newer engine

**Short answer.** Typst could not be given a width for each line. The old code asked Typst
again at each change of width, and took only the lines that stood in that width. Typst still broke
every line. No other line breaker was used for this [code: `verity-layout/src/wrapped.rs`].

1. What was handed over. The caller gives the line bands (each with a top, a baseline and a
   bottom, so the caller chooses where every line stands), the shapes to keep clear of, and
   whether to justify [code: `WrapLayout`]. The geometry (shape card 5, L119) turns these into
   slots: for each band, one start and one width. A band with no room gives no slot. It never
   gives two slots in one band: a shape says text stays to its left, to its right, or jumps the
   band. Text on both sides of a shape could not be asked for [code: `line_slots`].
2. How each slot's width reached Typst [code: `compose_wrapped`]:
   - The text left in the paragraph goes to Typst at the width of the next free slot, with no
     height limit.
   - The lines that come back fill slots one by one while the next slot has that same width.
   - At the first slot of another width, the rest of the answer is thrown away. The text from the
     first letter not placed is put to Typst again at the new width.
   - A line with a word wider than the slot is not placed. The slots of that width that follow in a
     row are skipped, since a wider slot further down may take the word. No letter is lost.
   - Each line is then moved to its slot's start and baseline, in whole units.
3. What had to be switched off for this: Typst's whole-paragraph line choice (first fit is used),
   added hyphens, and punctuation hanging past the edge. The note's reason: so that each
   hand-over maps to the author's own text [code; note: doc of `compose_wrapped`]. A tab is
   refused [code: `LayoutError::Tab`]. First fit looks at no later line, so a later change of
   width cannot make an earlier line wrong [note, outside the repository:
   `CONCEPT_REVIEW_WITH_VERITY_2026-11-22.md`].
4. Text left after the last slot: the place of the first letter not placed is handed back, not an
   error [code]. A count of lines that does not match the record of line ends is an error,
   `UnmappedLines` [code].

**What the tests proved** (`verity-layout/tests/settled.rs`, New Computer Modern at 10 pt):

- `wrapped_picture_slots_compose_at_their_widths_and_translate_exactly_once`: a 132 by 110 pt
  frame, 7 bands, a slanted outline at the left and a rectangle at the right. The slots are 98, 90,
  82, 132, 132, 80 and 80 pt wide. Each line starts on its slot's start and no letter passes its
  end. The ranges of text follow on with no gap. The fifth line, before a change of width in mid
  paragraph, still ends exactly on the frame's edge when justified. Moving the rectangle leaves the
  first 5 lines the same and changes line 6. Two runs give equal answers [test].
- `wrapped_composition_skips_a_blocked_band_and_keeps_the_paragraph_boundary`: a shape across the
  whole frame makes the text jump one of 4 bands [test].
- The geometry alone has 3 tests in `verity-engine/tests/text_wrap.rs` [test].
- Not shown by any test: the plan's own target, a real magazine page of 39 lines with the same
  words on each line as the source, the first letter within 0.25 pt and the baseline within
  0.05 pt [note, outside the repository: `VERITY_ENGINE_SLICE_33_BRIEF.md`, a plan; searched
  `verity-*` tests for it]. Nor is text with marks of more than one size round a shape.

**Why no program code used it.** No note in the repository names a cause (searched tracked `.md`
files for compose_wrapped, WrapLayout and irregular wrap). The commit that brought it in,
ad4ec04ed, says it was unfinished work "committed whole at the owner's instruction", with the full
checks red on inventory records and no review run: "Not for merge as it stands" [note]. Notes
outside the repository say the owner then ruled "Keep geometry only" for wrap on 2026-11-22: the
geometry was kept, and filling the bands was to go through the new composer, as a later job
(`HANDOFF_TO_CHATGPT_2026-11-22.md`, `VERITY_ENGINE_TEXT_COMPOSER_BRIEF_2026-11-23.md`, job T11)
[note]. At this commit that job is not built: no text frame, picture or shape stores a wish for
text to keep clear of it [code; card shape 5, L119].

### Older system

**Short answer.** What the notes say stopped it: "Typst composes a paragraph against a single
width, so the obvious route was closed" [note: `docs/adr/0002-composition.md`]. The question sent
to the composer had no place for shapes or free space, so a stored wish was first ignored and
later refused [note: `docs/adr/0007-composition-authority.md`].

- The measured limit in Typst 0.15.1: its regions may differ in height but share one width, and
  its answer gives no remainder to take up again in another width. The note's table says wrap of
  any kind, even round a plain box, was not possible [note:
  `archive/SESSION_ARCHITECTURE_TRANSCRIPT.md`].
- Three routes were weighed [note: ADR 0002]:
  1. Ship without it. This is what stood.
  2. An own line breaker above a shaping library. One was written, `pubapp-galley`, of 1,742 lines
     and 21 tests. It broke text into the free stretches of each band, by first fit or by the best
     whole paragraph. Nothing called it [note: `archive/AUTHORITY_MAP_ANNOTATED.md`]. It is not in
     the tree and not in this branch's history. The best-paragraph search took work that grew with
     the square of the length [note].
  3. Put stiff invisible boxes in the text to force the breaks. A note says four tests proved it on
     Typst: text goes on after the box, and the box keeps its width in a justified line. The loop
     it needs (a box moves the lines, so the boxes move) was never built or shown to settle. The
     four tests are not in the tree (searched `pubapp-validation` for spacer and rigid) [note].
- The geometry crate, `pubapp-wrap`, stayed, with its own tests and no caller [code: no crate
  depends on it; shape card 5, L119]. It could split a line into two stretches. It also held a
  function that turns free space into a chain of plain rectangles where each band has one stretch
  [code: `lowers_to_threaded_frames`]. A count over 72 InDesign templates gave 21 shapes across the
  column, 104 at its edge and 0 in its middle [note: comment there]. Nothing used this either.
- The browser window did do it once, by its own sums: it read the line pitch from the exported
  drawing, worked out bands, and stored them as ordinary frames. That made output an input and gave
  two answers to one question. Removed on 2026-09-11 (P8-426, closed) [note; test:
  `the_browser_has_no_wrap_compositor_or_output_feedback_loop`].
- Fault: the stored wish was part of the document's fingerprint while the page ignored it (P8-424,
  closed 2026-09-11) [note]. Since then every page composition is refused: "shape {shape} has
  authored text wrap, which the active compositor cannot apply" [code; test:
  `authored_shape_wrap_is_refused_until_the_compositor_can_apply_it`]. Setting one is refused:
  "text wrap is not supported by the active page compositor; the setting was not changed" [code;
  test: `durable_wrap_authoring_is_refused_without_moving_document_truth`].
- Open per the sweep: P8-567 (no way in applies a wrap) and P8-191 (the InDesign importer only
  counts them) [note].

### Nesting prototype

It had no text round a shape [code: the four files of its `src`].

## L136. Footnotes in the older system

**Short answer.** The old system set a footnote's text, not Typst's own footnotes. It was an
ordinary separate text, set in its own bounded frame by a run of its own. No room was taken from
the frame above, and nothing moved the note when its mark moved. A mismatch was only found and
refused when a page file was exported.

1. **Which code set it.** A note is made by one function, `add_note`, in 8 ordinary commands that
   undo as one: a new text, an empty paragraph in it, a chain, a frame, the frame's rectangle, the
   frame put in the chain, the text placed in the chain, and the mark [code:
   `apparatus/notes.rs`; test: `the_whole_note_gesture_is_one_undo`]. The caller states the page
   and the rectangle. The test's rectangle is 360 by 60 pt at 72, 590 [test: `note_bounds`].
   - The note's own text then reaches Typst as any bounded story does: one run, one placed box
     (L134) [code].
   - The raised number in the main text is written by the old system into the main run, at 0.62 of
     the size and raised 0.32 of it, as finished digits [code: `emit.rs`; test:
     `a_note_added_by_the_gesture_composes_its_marker`]. Card K gives how it is numbered.
   - The short line above the notes was to be a drawn shape of the document, since Typst's own
     line would carry paint, which the old system refused from Typst. A function works out its
     rectangle. No program code calls it, only tests [code: `separator_rect`].
2. **Why not Typst's own footnotes.** The notes give four reasons: Typst's counter would start at
   1 again in each frame's run; its line paints; its letters could not be copied out; and where a
   note sits was ruled a matter of frames, not of the engine [note:
   `archive/PUBAPP_APPARATUS_TRIAGE.md` section 6; DC-100]. A test on hand-written Typst text
   shows that Typst's own footnote does work in 5 arrangements, inside a block and inside columns
   among them: the note's line stands at 360.0 pt on a 400 pt page with a 40 pt margin in each
   [test: `a_container_does_not_disable_footnotes`]. No product code used it.
3. **Room taken from the frame above.** None. The frame with the mark keeps its size; the note's
   frame is laid where the caller said. The frames may overlap: "Overlap is not refused" [code,
   note: `set_frame_bounds.rs`]. No code moves or shrinks either (searched `pubapp-doc/src` for
   note, NotePlacement and add_note) [code].
4. **A note too long for its frame.** It does not go on to the next page: "Note continuation across
   pages" was ruled out for the first version [note: DC-100]. It runs past its frame and is drawn
   below it. The export said nothing of this for any one-frame story until P8-575 was closed on
   2026-11-12. Now the export is refused, with "story {id}: text remains past frame {frame}
   ({cause})" [code; note: row P8-575; test:
   `a_story_that_overflows_its_single_frame_is_disclosed_as_overset`, on a plain story]. No
   test does this with a note (searched the apparatus, scholarly output and export tests) [test].
5. **A note whose mark stands on another page, or moves to one.** The note stays on the page it was
   given.
   - P8-559 (SHOULD FIX, open per the sweep): nothing moves the note's frame when an edit moves the
     mark, so the note stays where it was. What the export then did was not seen, since no way in
     for a person could make a note: `add_note` is called by tests only [note; code: searched
     `add_note(` in all `pubapp-*`].
   - P8-329: the rule "a note appears on its marker's page" was stated and not enforced. Its row
     says CLOSED 2026-09-11; the saved sweep still lists the row, with closing signals. The export
     now reads each mark's page from the set pages and compares it with the pages of the note's
     frames. A difference refuses the file with the code `note-page-mismatch`: "The note marker
     appears on {pages}, but its body story {id} appears on {pages}. Move the note frame onto every
     page where the marker appears." A caller may override it [code: `apparatus_page_preflight`].
     Tests: `a_note_body_on_a_different_page_from_its_composed_marker_is_blocking` and
     `paginated_export_blocks_a_note_body_on_the_wrong_composed_page` (mark on page 1, note on
     page 2, refused with 409) [test].
   - Nothing is shown before the export; the person must move the frame by hand [code].
6. **Other refusals.** A mark whose note is in no frame: `note-unreadable`, "The note's body story
   {id} reaches no frame, so the marker cites a note that appears on no page." An empty note is a
   warning, `note-empty` [code; tests: `a_note_reaching_no_frame_is_blocking`,
   `a_note_with_no_prose_is_a_warning`].
7. **Imported notes.** The InDesign importer cuts a note's text out of the paragraph, places it
   nowhere and counts it. The one book in the tests has 60 [code, note: `idml/story.rs`]. Before
   that repair, 57 of the book's 132 paragraph ranges (43 percent) had note text spliced into the
   sentence [note: triage, probe X-12; test:
   `the_text_inside_a_footnote_or_a_table_cell_does_not_enter_the_paragraph`]. The Word importer
   reports a note as a loss (card K).

**Newer engine:** no footnote. Searched all `verity-*` files for footnote, in any case: no hit.
**Nesting prototype:** none [code].

## L137. Contents lists, and Typst's own counting

**Short answer.** The old systems handed Typst only finished words. Typst's own contents list,
references and footnotes were never used in a shipped path. One Typst counter was read: the page
count, to pad pages where a chain changes page shape. That padding once kept Typst from settling,
and the author would have been told nothing (part 5).

1. **What Typst was given (older system).** A contents list is stored text: rows of a title, a tab
   and a page number, sent as a plain two-column table [code: `apparatus/generated_list.rs`]. A note
   number is sent as digits [code]. Page numbering is switched off in every page rule, and no page
   number is drawn [code: `push_page_rule`; card K, P8-562]. A link to a heading shows no page
   (P8-560, card K). A note forbids adding Typst's footnote, outline, bibliography, numbering or
   counter to the calls the body may hold [note: `archive/PUBAPP_APPARATUS_TRIAGE.md` section 6].
   - The one exception: at each change of page shape the old code writes a small piece that reads
     Typst's page counter and adds page breaks until the wished page is reached (L134) [code:
     `emit_run_switch`]. It is the only thing in the emitted source that depends on Typst's own
     page count [code: searched `pubapp-*` for counter, context and outline in emitted text].
   - The old code's own hidden labels are read back after setting, to learn which page each block
     fell on [code: `collect_anchors`].
2. **What Typst was given (newer engine).** It was called with an empty place-finder
   (`EmptyIntrospector`), so nothing in the text could ask for a page or a count [code:
   `layout_regions`]. Typst's line numbering is switched on, but only for the hidden mark it puts
   at each line's start; no number is painted [code, note: `recorded.rs`]. No contents list
   (card K).
3. **Where the page for each entry came from.** From the caller, not from Typst by way of the list.
   The settle asks the caller for a table of block to page text, writes the rows, and asks again
   [code: `settle_list`]. The caller is meant to set the document as it stands at each ask [note].
   In the tree every such caller is a test with made-up page numbers; no test settled a list on
   pages Typst had really set [test: `fixed_folios`, `index_folios`; searched `settle_contents`,
   `settle_section`, `trial_settle`].
   - **One composition behind?** When it settles, no: the last ask changed nothing, so the numbers
     are those of the text as it stands. When the limit of 5 is reached, yes: the rows last written
     came from pages set before that write [code]. And between settles the stored list is as old as
     the last settle (P8-561, card K).
   - The limit's stored outcome is tested with one entry switching between 4 and 5:
     `a_list_that_will_not_settle_keeps_its_last_generation` [test].
4. **What the author would see.** "The generated list was still changing after {n} passes, so the
   numbers on the page are the last iteration rather than a settled answer. Block {id} is where it
   was still moving." It would block the export. It never could: the export passes an empty list of
   outcomes (P8-310, open per the sweep) [code; note].
5. **Did Typst itself ever report a layout that would not settle?** Yes, once in the tree. An
   audit's test program met it on 2026-10-01, on commit 0cf7ca6 [note:
   `docs/audit/logs/probe12-p12a1.log`, line 47; `docs/audit/workers/PROBE-12.md`; E-0391].
   - **The words:** "document did not converge within five attempts | value of the page counter did
     not converge". They are two Typst warnings, joined by the old code with a bar [code:
     `engine_warnings`].
   - **The document:** a text of one line, in a chain of two whole-page frames. The first page was
     400 by 500 pt, the second 481.89 by 680.31 pt. Before, both were 481.89 by 680.31 pt and
     nothing was reported. Making a trial design live for another text had resized the shared first
     page. The direct page command refuses that change. The test program called the
     inner commands [note]. A web request for the same trial-design command exists [code:
     `gesture_routes.rs`]; no one has shown the whole case through it.
   - **The cause.** Typst names its page counter. The one thing in the emitted source that reads
     that counter is the old code's own page padding at a change of page shape (part 1), and at that
     commit it was the same [code]. The text filled one page only, so the change of shape was
     written after the last block, and the padding added the page breaks it was counting [code:
     `plan_run_starts`, `emit_run_switch`]. No shown number was in it. Why five tries did not end it
     needs Typst's own source, so this card stops there.
   - **What was done with it:** kept in a log, not shown, not refused. The layout was taken. The
     text then had two pages where it had one, the second empty, and both were marked as matching
     the chain. The document was saved and opened again with nothing refused [note].
   - **What the author would have seen:** an extra empty page and no message. The warning goes to
     the program's error output and to a list of 64 lines in memory that no page, reply or window
     reads [code, note: `fault_log.rs`; test: `a_warning_the_engine_raises_reaches_the_log`, on
     invented warnings]. Before 2026-09-16 every Typst warning was thrown away (P8-450, closed).
   - **Now.** The padding and the trial-design command are unchanged in this at HEAD; the command
     still asks nothing about other texts on the page [code: `promote_variant.rs`]. No ledger row
     names the warning. The audit ties the command's fault to P8-362, closed 2026-09-18, and asks to
     reopen it [note: `defect_dossier_v2.md`, EX-120]. No test in the tree makes Typst's tries run
     out (searched for converge and five attempts) [test].
   - A note on reading Typst agrees: at 5 tries "the compiler emits warnings and returns attempt
     five rather than erroring" [note: `archive/SESSION_ARCHITECTURE_TRANSCRIPT.md`].
   - Newer engine: it could not arise, since nothing in the text could ask for a page (part 2). Its
     path for authored text throws all Typst's warnings away [code: `derive_geometry`]. Only the
     table panel shows them, for a cell [code: `table_panel.rs`].
6. **Did a wider number move the thing it cited?** In a measurement, yes; in a real document, not
   found.
   - A contents row with a long title was set twice, with one-digit and then three-digit numbers.
     With columns sized by Typst, the number column's left edge moved by 8.835 pt. Padding the
     numbers with figure spaces left 0.513 pt, since that space is not exactly a digit wide in the
     face. A number column of a fixed width gave 0.000 pt [note: probe X-6 in
     `pubapp-validation/examples/apparatus_probes.rs`; triage]. The whole list stayed on
     one page, and the probe did not show a cited heading changing page.
   - So a fixed width was added to the block (card K). Leaving it out was allowed [note: doc of
     `locator_column`]. Test that the column does not grow with its digits:
     `a_pinned_column_does_not_widen_with_its_own_digits` [test].
   - A note sets out the case in words only: a number going from 9 to 10 sets its page again, and a
     note one line longer pushes a mark off its page [note: triage section 3].

**Nesting prototype:** no counting, reference or list. Any Typst warning at all made it stop, with
"Typst warnings:" and the list [code: `proof.rs`].

## L138. Line breaks fixed in advance

**Short answer.** No importer forced a list of line ends on an engine. The newer PDF importer made
each piece of a source line a text and a frame of its own, so there was no break left to choose, and
carried the source's spacing as marks. The older importers joined the lines into paragraphs and let
Typst break them afresh. The only forced break was the character U+2028 in the text.

### What each importer carried

| Importer | Line ends | Line start | Line width |
|---|---|---|---|
| Newer, PDF | As separate frames | Yes: frame edge and a mark | No limit; marks add up to it |
| Older, PDF and scans | No: joined by a space | No | No |
| Older, InDesign (IDML) | Forced breaks only | No | No |
| Older, Word | No: a forced break became a space | No | No |

1. **Newer PDF importer** [code: `pdf_import.rs` `add_page`, `frame_place`;
   `pdf_import/spacing.rs`].
   - A "span" is a run of the source's text on one baseline. Each becomes one text in one frame.
     Lines of one paragraph are not linked and not one text.
   - The frame's width is the largest of 1.5 times the span's width, 6 times the size, and 1 pt. Its
     height is the larger of 3 times the size and 2 pt. So the source's line end is not a limit; the
     frame is loose, so that the line does not break.
   - The start: the frame's left edge goes on the whole unit at or before the source's start, and a
     line-start mark holds the part of a unit left over [test:
     `a_line_between_units_gets_a_frame_on_the_unit_before_and_a_line_start`: 72.00001 pt is
     3,657,600.508 units, so the edge is 3,657,600 and the mark is 1/900,000 of a 9 pt size].
   - The package also keeps the PDF's own text commands for each frame. While the text, marks,
     frame and fonts are unchanged, those are drawn as they were and no engine is asked [code:
     `place_pdf_source`]. After any change the window says: "Not replayed: the text, its marks,
     its frame or its fonts changed after the import." Then the marks below apply.
   - A text that runs through several linked frames is never drawn that way: "only a single frame
     is replayed" [code].
2. **Older PDF and scan importers.** Lines are grouped into a paragraph while the gap stays within
   1.6 times the usual line gap and the size stays within 1 pt. They are joined with a space [code:
   `inference.rs`]. Each line's place and width is then dropped.
3. **Older InDesign importer.** A forced line break (U+2028) is kept as a newline inside the
   paragraph [code: `idml/story.rs`]. But the newline was then handed to Typst as a plain newline,
   and a comment in the code says a newline "is a space in markup" [note: `typst_adapter.rs`]. No
   code was found that writes a Typst line break (searched `emit.rs`), no test that such a break
   starts a new line, and no ledger row (searched for U+2028 and forced break). In a heading or a
   cell the newline is turned into a space on purpose [code: `Body::literal`; test:
   `a_line_separator_inside_a_title_does_not_split_it`].
4. **Older Word importer.** A line break becomes a space, with the loss "a forced line break,
   flattened to a space" [code].
5. **Newer InDesign reader.** It only checks positions and reads no text [code: `idml_recovery.rs`].
6. **Forced break in the newer engine.** U+2028 went to Typst as a real line break, in both calls
   [code: `paragraph_content`]. Text after it still breaks again when too wide. A justified line
   before it: not found stated or tested. Tests:
   `recorded_forced_break_keeps_scalar_offsets_across_marks`,
   `first_line_offset_applies_once_through_forced_and_unequal_width_breaks` [test].
7. **Records of line ends.** The newer engine wrote down where each line ended, "compared against
   but never obeyed" [note: `distributor.rs`; test: `placing_takes_no_line_break_record`]. The one
   place where old lines were obeyed was the author's choice to keep a saved placing (card P).

### The three marks

All are ratios of whole numbers, held exactly, and are applied by the simple placer, not Typst.
Order along a line: the letter's width, plus letter spacing, plus adjustment, plus word spacing at
a space; the sum times the widening [code: `Spacing::advance_exact`, verity-engine `spacing.rs`].

- **Adjustment**: a distance added after each marked letter, as a share of the size, at most 10
  sizes either way. It is for one pair's gap. The importer makes it from the numbers a PDF writes
  between letters, and from a gap between two commands of one line [code; tests:
  `a_number_between_two_letters_becomes_an_adjustment_after_the_first`,
  `an_adjustment_on_one_letter_changes_the_gap_after_that_letter_only`].
- **Widening**: how much wider or narrower letters are set, from 1/100 to 100 times. It stretches
  the spacing too. The importer also uses it when the source's size falls between units: the size is
  put on a unit, and the widening makes up the rest [code; test:
  `a_size_between_units_is_made_up_for_by_the_widening`].
- **Line start**: how far in from the frame's edge a line begins when the marked letter is first on
  it, as a share of the size. On any other letter it does nothing [test:
  `a_line_start_on_a_letter_that_is_not_first_on_its_line_moves_nothing`]. Below nothing it is
  refused: "the line that letter {n} begins would start to the left of its frame" [code].

Any one of the three took the whole chain away from Typst, since Typst has no setting for an
adjustment or a widening: "Typst was not asked: the text holds a {kind} mark from letter {n}, and
Typst is given no such mark." [code: `engine_mark_reason`; note: `lib.rs`]. If such text reached the
Typst path anyway, it was refused: "The paragraph uses a spacing mark Typst cannot apply." [code].
A letter or word spacing mark alone did not [code: `supported_spacing`]. So an imported line that
held only those, once changed, was set by Typst in the same loose frame [code].

### A forced line too wide or too narrow

- **Too wide** in the engine's own measure. It was neither squeezed nor refused. The simple placer
  broke it like any text: at the last space, or between letters when one word alone was too wide, at
  least one letter to a line [code: rules in `distributor.rs`; tests:
  `a_word_a_unit_too_wide_is_broken`, `a_word_too_long_for_a_line_is_broken_between_letters`]. For
  an imported line that takes more than 1.5 times the source's width (and 6 sizes). The rest then
  goes to a second line in the same frame [arithmetic: 3 sizes of height hold two lines of 1.2
  sizes]. A case where this happened to an imported line: **not found** (searched the import tests
  and the commit messages of 2026-11-21).
- **Too narrow.** Nothing was stretched to fill. The line ended short in its loose frame [code].
- **Spacing that could not be held as marks**: the line is imported without them, with the reason
  in the report, such as "its text is turned or sheared", "its shows are of different sizes", "its
  shows stand on different baselines", "its spacing is beyond what a mark holds" or "its numbers are
  too long to work exactly" [code; test:
  `a_line_whose_spacing_cannot_be_held_still_says_which_letters_are_joined`].

### What held the 89 of 98 lines apart

The page is NASA Spinoff 2023, page 6, 98 lines with spacing marks. "Matching" means every letter's
left edge and width agree with the source's, each rounded once to a unit [note: commit b11fe7812].
At 9 of 98, 66 of the other 89 were within 1 unit, and the furthest edge was 8 units out. The two
causes named there:

1. A frame's corner is a whole unit, while the source starts a line between units. That part of a
   unit was inside the source's rounding and outside Verity's, so letters fell 1 unit apart.
2. A mark then held whole parts in a million. Some source numbers need more, such as a widening of
   9.039 to 9, and the gap between two commands of one line. This left up to 8 units.

**It did not stay at 9.** The next change the same day, e19e4c9ec, held marks as exact ratios and
added the line start: all 98 of 98 matched [note]. 13 lines with joined letters had no marks and
still differed. Once a mark for joined letters was added (57b934a97), 111 of 111 matched; with the
page's footer read as text (45485c3e6), 113 of 113 [note]. Each commit says no full check and no
review had been run. What was left was in the drawing: the PDF writer put each letter on its rounded
unit, so four letters were drawn a quarter of a pixel off (424 differing pixels at 300 dots an inch)
[note]. No test in the tree repeats the page; the source file is not in the tree [test].

**Nesting prototype:** no forced break. It took Typst's lines as they came [code].

## L139. Equations, and Typst source written by the author

**Short answer.** Neither system set an equation, in a line or on its own. No author could type
Typst source into a document; whatever was typed came out as plain letters. So there was no mistake
in it to handle, and no stored source for a new Typst version to break.

### Equations

- **Newer engine: none.** No equation, formula or math in any `verity-*` file [code: searched for
  equation, formula, math, MathML, LaTeX, KaTeX and oMath, in any case]. Its answer may hold only
  letters: anything else Typst returns is refused, "its answer held something that is not text."
  [code: `UnexpectedLayoutItem`].
- **Older system: none.** There is no block kind, command or stored field for one [code: same
  search over `pubapp-*`; the hits are the importers below and a lesson title in a test].
  - The calls the old code could write into Typst text were a closed list without math [code:
    `BODY_ALLOWLIST`]. The dollar sign, which opens math in Typst, was always escaped, so a
    formula typed between dollar signs came out as letters [code: `ESCAPE_ANYWHERE`; test:
    `brackets_backslashes_and_comment_markers_become_type`].
  - A font named New Computer Modern Math was among the built-in fonts, with 3 faces [note:
    `archive/PUBAPP_FONT_DECISION_BRIEF.md`]. No code set an equation with it.
- **Importers.**
  - Word: an equation is counted and left out: "an equation (m:oMath): its content is not read"
    [code]. A paragraph that holds only an equation is not called empty [test:
    `the_unexecuted_silent_rows_are_named_where_the_file_uses_them`].
  - JATS (a format for journal articles): no rule for an equation. A block outside the known set is
    reported as unsupported and left out [code: `jats.rs` `process_container`]. No test uses an
    equation (searched for formula, tex-math and mml) [test].
  - InDesign and PDF: no mention of one [code: same search].
- A contract lists math as still owed in the EPUB output [note:
  `docs/PUBAPP_REFLOW_EPUB_CONTRACT.md`]. A proposal says "Verity composes through Typst, which sets
  mathematics well", and others plan LaTeX formulas in plugins [note: `proposals/`]. None of it was
  built. The one plugin in the tree is for family history [code: `plugins/`].

### Typst source written by the author

- **Newer engine: none.** Text was handed over as typed values. The place where Typst asks for a
  source file or any other file always answers "access denied" [code: `FontWorld`].
- **Older system: none.** One private module writes all the Typst source: "No raw Typst source
  appears in the public API, in either direction" [note: `pubapp-validation/src/lib.rs`]. Tests:
  `no_public_request_type_carries_source` and the emitter-stays-private check in
  `pubapp-validation/tests/boundary.rs` [test]. No `.typ` file is in the tree [code: file list].
  - What was typed was escaped, so a typed set rule, import or file read was drawn as letters.
    Tests: `a_set_rule_becomes_type`, `an_import_becomes_type`, `a_file_read_becomes_type`,
    `a_show_rule_becomes_type`, `a_let_binding_becomes_type` in
    `pubapp-validation/tests/source_safety.rs` [test].
  - A second check reads the finished source and stops it if it holds a call that is not on the
    list. The caller is told only "internal emitter fault"; the detail goes to the log [code:
    `audit`, `emitter_fault`; note: P8-264].
  - The nearest thing to author markup was three signs of the old system's own: a pair of stars for
    bold, one star for italic, and back-ticks for a fixed-width font. The old code turned them into
    Typst calls. A sign with no partner stayed as the letter typed [code: `Body::convert`,
    `find_close`; test: `malformed_emphasis_becomes_type`].
  - Where the escape failed (P8-444): Typst treats the place just after an opening bracket as the
    start of a line; the old code did not. Bold text that began with an equals sign was dropped, or
    became a heading, and a plus or a number with a full stop made the whole document refused. A
    first repair missed headings and table cells (90 of 106 measured cases still refused). Closed on
    the second try, 2026-09-16 [note; tests:
    `a_marker_just_inside_a_wrapper_does_not_cost_the_author_the_words`,
    `a_folded_newline_does_not_start_the_line_for_the_marker_after_it`].
- **A change of Typst's version.** With no author source stored, none could break. What a change did
  to saved results is L141's question.
- **The plan.** A record of 2026 says Typst should own "Typst-backed computational assets" placed on
  a page like pictures [note: `docs/adr/0003-session-decisions-and-typst-containment.md`]. No such
  asset is in the code (searched the model and block kinds) [code].
- **Nesting prototype:** its Typst source was built in by its maker around one fixed sentence; any
  other sentence is an error, "unexpected test paragraph". No equation [code: `proof.rs`].

