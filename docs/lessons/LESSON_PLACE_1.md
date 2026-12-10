# NOT FULLY ANSWERED: L154 (three parts), L155 (one). Placement 1: text sent into frames

The parts not found: L154, an older-system test of where a too-wide word ends; a newer test that
sets text through Typst in a frame wholly off its page; a case seen of a whole-page frame left empty
between two with text (the code allows it). L155, what came of an older table row taller than a
page, on whole-page frames. Lines marked "corrected 2026-12-10" were changed by a cross-check.

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed, built or run.

## What I read

- Newer engine, code: `verity-layout/src` (`pour.rs`, `incremental.rs`, `wrapped.rs` whole;
  `lib.rs`, `derive.rs` in part); `verity-engine/src` (`distributor.rs`, `text_wrap.rs`,
  `tables.rs`, `chains.rs`, `length.rs` in part); `verity-placer/src/lib.rs` (in part);
  `verity-shell/src/native` (`poured.rs`, `tables.rs` whole; `new_engine.rs`, `showing.rs`,
  `route.rs`, `inspector.rs`, `caret.rs`, `window.rs`, `panel.rs`, `table_panel.rs`, `words.rs`,
  `pdf_export.rs`, `worker.rs` in part); `verity-shell/src/pdf_import.rs` (in part).
- Newer engine, tests: `verity-engine/tests/distributor.rs`; `verity-layout/tests`
  `checked_pour.rs`, `incremental_pour.rs`, `settled.rs` (in part); the placing tests in
  `new_engine.rs`, `route_census.rs`, `publication_cases.rs`; `verity-view/tests/placed.rs` (part).
- Older system, code: `pubapp-validation/src` (`thread.rs`; `emit.rs`, `typst_adapter.rs` in part);
  `pubapp-vocabulary/src` (`layout.rs`, `frame.rs`, `thread.rs`, `content.rs`, `seam.rs` in part);
  `pubapp-doc/src` (`project.rs`, `preflight.rs`, `apparatus/notes.rs`, `render/figure.rs`,
  `flow_map.rs`, the page, frame and chain commands); `pubapp-harness/src/routes` (`assets.rs`,
  `export.rs`, `compose.rs` in part), `gesture_routes.rs`, `wire.rs`; the browser files
  `preflight.js`, `presets.js`, `paint.js`, `workspaces/write.js`.
- Older system, tests: `thread/tests.rs`, `thread/threaded_table_tests.rs`,
  `repro_thread_passes.rs`, `thread_captures.rs`, `stress_suite.rs`, `figures.rs`,
  `non_uniform_chain.rs` in the composing crate; `link_flow.rs`, `flow_order.rs`, `type_resolver.rs`
  in `pubapp-doc/tests`; the import and export tests of the harness named below.
- Notes: `journal/04-composition-and-threading.md`, `archive/PUBAPP_FRAME_LINKING_SEMANTICS.md`,
  `archive/PUBAPP_APPARATUS_TRIAGE.md` (part), ADR 0002, 0004, the page-units proposal, the ledger
  rows named below and the saved sweep.
- Earlier cards: A, E, G, I, K, shape 1, 3, 5, door 4; text cards 1, 2 and 3.

This card holds no old code.

Sources: [code] read from source; [test] read from a test; [note] read from a comment, document,
ledger row or commit message. A unit is 1/50,800 point (newer engine).

Old words, once each:
- Newer: a "chain" is a list of frames one text runs through. The "pour" is the path that takes
  Typst's lines and lands them in frames. The "distributor" is the newer engine's own line breaker
  and placer in one; it never calls Typst.
- Older: a "story" is a text. A "whole-page frame" has no rectangle and means its page's text area.
  A "bounded frame" has its own rectangle. A "thread" is a story through two or more bounded
  frames; a "pass" is one setting of text for one frame of it. "Overset" is text that did not fit.
  A "slot" is a frame's shape as the line breaker was told it.

## L151. Which piece sent text into frames, and what was left to the line breaker

**Short answer.** In the newer engine its own code chose the frame, the line heights and the stop
at the foot; Typst broke one paragraph at one width and knew nothing of frames. In the older
system Typst did all of it when frames were whole pages. When frames had rectangles, the old code
asked Typst once or more for each frame, let it run past the foot, and cut afterwards.

| Question | Newer: pour | Newer: distributor | Older: whole-page | Older: bounded, linked |
|---|---|---|---|---|
| Frame a line falls in | own code | own code | Typst (frame = page) | own code |
| Height, space of lines | own code | own code | Typst, as told | Typst, as told |
| Stop at the foot | own code | own code | Typst | own code, afterwards |
| Columns in a frame | none exist | none exist | Typst, as told | Typst, as told |
| Keep lines together | none exists | none exists | Typst, as told | not kept at a frame's end |
| Asked of Typst | a paragraph, one width | never | whole text, all frames | per frame |

### Newer engine, the pour (the path of the window, the caret and the PDF writer)

1. The text is cut at each Enter. One paragraph at a time goes to Typst, with the frame's width and
   no limit on height. Typst is told no frame, no height, no count of frames and no place on a
   page [code: `paragraphs`, `typst_paragraph`].
2. The engine's own walk then takes the lines in order. For each it asks: does the line's baseline
   stand at or above the foot of this frame? If not, it tries the next frame from its top, and so on
   to the last [code: `Walk::fill`, `WidthRun::slot_for`].
3. Line height is the engine's rule, not Typst's: 4/5 of the largest size from the line's top to its
   baseline, 7/5 of it from one line's top to the next (text card 1, L127). So the foot is judged by
   the **baseline**, not by the bottom of the line; the part of a letter below the baseline may
   hang below the frame [code; the last clause is a reading of the rule]. Test:
   `exact_bottom_fits_and_a_short_frame_consumes_no_source`.
4. There is no space before or after a paragraph, and no setting for line distance in the marks the
   text can hold [code: the mark kinds in `docket_text.rs`; searched for leading].
5. Typst is asked again inside one paragraph only when the next frame has another width (L152).

### Newer engine, the distributor

1. It took the whole text and the whole list of frames in one call, with no Typst [code:
   `place_text`]. It used only each frame's width and height; moving a frame on its page changes
   nothing placed [test: `moving_a_frame_on_its_page_changes_nothing_placed`].
2. It laid each line for the width of the current frame. A line goes in when its **whole height**
   (the largest size and a fifth) fits in the room left; otherwise the next frame is tried and the
   line is laid again for that frame [code]. Test:
   `a_line_exactly_as_tall_as_the_room_left_fits`.
3. So the two paths of one engine judged the foot differently: the pour by the baseline, the
   distributor by the line's bottom. Which path set a text hung on its marks (text card 2) [code].
4. Its header states it has no columns and no alignment down the frame [note]. In the window it was
   used only for texts with three rare marks and two special cases (text card 1, L126).

**Columns and keeping in the newer engine: none.** Searched every `verity-*` source and test for
widow, orphan, keep with, keep together and gutter: the only hits are the test magazine's gutter
and the window's gap between pages. The magazine's two columns are two separate linked frames of
243 pt with 18 pt between [code, note: `magazine.rs`].

**Not in use.** `verity-placer` chose no frame; it set the letters of lines already broken, and no
crate used it (text card 2). A third call handed Typst all the frames at once (text card 3, L134);
at this commit only tests give it more than one frame [code].

### Older system, whole-page frames

1. One question held the whole story and the whole list of frames [code: `CompositionRequest`].
2. Typst was told, for each run of pages of one shape: page width and height, four margins, the
   count of columns and the gutter. It chose the page of each line, stopped at the page's foot and
   filled the columns. The old code then read which page each line was on, and called page N the
   N-th frame of the list [code: `push_page_rule`, `slot_for_page`].
3. Line height and space: the old code stated the size, the space between lines, and every gap
   between blocks in whole body lines; Typst did the stacking [code; test:
   `every_emitted_block_gap_is_a_whole_number_of_body_lines`].
4. Keeps were Typst's. Keep with next and keep together were written as settings on the block.
   Widows and orphans were written as costs: "avoid" is 100 times Typst's own cost, "allow" is
   nothing, absent leaves Typst's mild wish [code: `flow_args`, `cost_args`]. They are costs, so
   Typst may still break them [note: `content.rs`].
   - Fault: the costs were first written where Typst does not read them. The setting was saved and
     fingerprinted and moved no line at any of 18 page places tried (P8-617, closed 2026-10-03)
     [note]. Test: `a_widow_or_orphan_rule_on_a_quote_or_a_paragraph_moves_a_line`.
5. A list of frames with more than one page shape was set twice (text card 3, L134).

### Older system, bounded frames

1. **One frame alone:** one question; the rectangle is a box placed on the page. **Two or more:**
   one pass for each frame, in list order. The pass is told one frame only: its rectangle, columns
   and gutter, the size of its page, and the place in the story to start from [code: `thread_with`].
   It knows nothing of the next frame but whether there is one.
2. A pass is not one question for certain. A frame with a frame after it first gets a piece of the
   story about 1.5 times what it is guessed to hold. If that did not reach far enough the guess is
   doubled, at most 6 tries, and no more once the tries hold half of what is left; then all the
   rest is set [code: `compose_pass`]. The last frame always gets all the rest [code].
3. **The stop at the foot is the old code's.** Typst does not stop at the box's foot; it sets on
   below it. The old code reads back which lines lie inside (the bottom of the line, with 0.5 pt
   allowed), finds the furthest place in the story reached without a gap, drops the rest and starts
   the next pass there [code: `continuation_of`, `trim_to_rect`].
4. **Keeps did not hold at a frame's end.** Typst sees one box with no next page after it. The cut
   is found from lines alone; no keep is read there [code: `continuation_of`]. Between two columns
   of one frame Typst still had a next place to break to [note: `thread_captures.rs`]. Three
   saved results show it, the same three as in placement card 4 (L166), and none is ignored:
   - `capture_keep_with_next_across_a_seam`: a heading marked keep with next, first frame 118 pt
     high. The frame ends with the heading; its paragraph begins the next frame [test].
   - `capture_widow_and_orphan_control_across_a_seam`: every paragraph marked to avoid both. At 106
     and 112 pt the first frame holds 9 lines of two paragraphs that take 10, so one line alone
     starts the next frame. At 118 pt all 10 fit [test; the 1 is arithmetic on the saved lines].
   - `capture_a_multi_column_frame_seam`: two columns, frame 120 pt high. The heading marked keep
     with next is the last thing in the frame; its paragraph begins the next frame [test].
   - The third setting, keep the lines of a block together, is in no saved result for linked frames
     (searched the tests of the composing crate) (corrected 2026-12-10 by cross-check) [test].
   - These tests pin what came out; they do not say it is wrong. No ledger row about it was found
     (searched the rows for widow, orphan and keep).
   - The keep-with-next setting was read in one place here: the guessed piece of story never ends
     between a block and the one it keeps with [code: `window_end`].
5. A block's wish to begin a new page ended the pass, so the next frame begins with it (P8-443).
   In the last frame the wish was not kept, and the export named the block [code; test:
   `a_break_in_the_last_frame_is_not_honoured_and_is_named`].
6. Five wishes about flow stored on a section (start at a page, place in a frame, keep together,
   break before, end within the section) were saved, checked and fingerprinted, and read by no
   placing [note: `PUBAPP_FRAME_LINKING_SEMANTICS.md` 1.5].

**Nesting prototype:** one paragraph, one frame, no choice to make (text card 3, L134).

## L152. A change of width, columns, and what was rounded

### Were lines broken again for the second width, and where could the cut fall?

| System | Broken again? | Where the cut could fall |
|---|---|---|
| Newer, pour, same width | No; the lines are kept | after any line |
| Newer, pour, other width | Yes, from the line that moves on | a line's end, only at a safe place |
| Newer, distributor | Yes, for each frame's own width | after any line, also inside a cut word |
| Older, whole-page frames | Same shape: no. Other shape: the block moves whole | between blocks |
| Older, bounded frames | Yes, every time, same width or not | after any line, at a letter |

- **Newer, pour.** The safe places are: after a plain space, after a forced line break, or where
  Typst had begun a new piece of shaping. A cut elsewhere stops the text there, with the words in
  text card 3 (L134). A line that ends with a hyphen Typst added is set again so that the cut falls
  at a space [code: `can_resume`, `repair_handoff`].
  - The rest is broken by "fill each line" and not by Typst's look at the whole paragraph, so a
    paragraph may be broken by two methods. The first-line indent is not repeated [code; test:
    `first_line_offset_applies_once_through_forced_and_unequal_width_breaks`].
  - Before it turns to the new width, the engine sets the rest at that width and checks that its
    first line fits the new frame's height. If not, that frame is passed over and the old breaks
    stay [code: `slot_for`; test:
    `an_unused_or_unusable_different_width_keeps_the_original_paragraph_measure`].
- **Newer, distributor.** The line that moves on is laid afresh in the next frame; the lines before
  it are never looked at again [test: `frames_of_differing_widths_each_lay_their_own_lines`].
- **Older, bounded.** The next pass starts at a byte of the paragraph, and the rest of it is set as
  a paragraph of its own. So even at one width the second part is chosen without the first. Whether
  its first line was indented again: text card 3 (L134) found no code that holds the indent back.
  Trap: the cut may fall inside a word that was hyphenated at the frame's end (P8-696, open)
  [note]. Test that no letter is lost over five unlike frames:
  `one_unicode_paragraph_crosses_five_frames_with_original_provenance`.
- **Older, whole-page.** Typst carries a paragraph over pages and columns of one shape itself.

### Columns

- **Newer: no frame has columns.** A table's columns are the one share-out there. The total width is
  split by whole-number weights: each column's **right edge** is worked from the total and rounded
  to the nearest unit, and a width is the gap between two edges. So the widths add up exactly and
  the units left over fall where the running edge rounds up: 10 units in 3 gives 3, 4, 3. A column
  that would come to nothing is an error [code: `proportional_widths`; test:
  `authored_table_edges_and_cells_replay_through_edits_and_reopen`, verity-package]. It ran
  once, with equal weights, when the author added a table; after that each width is stored and
  changed on its own [code: `table_panel.rs`].
- **Older: Typst worked the columns.** The old code told it the count and the gutter; no column
  width was sent [code: `push_page_rule`, `emit`]. The old code worked the width for itself only to
  judge pictures: text width, less the gutters, divided by the count, in **doubles**. There are no
  whole units, so no column took a remainder [code: `column_width_pt`]. Tests:
  `columns_and_gutters_reassemble_the_text_width` (1 to 6 columns, 12 pt gutter, within
  0.000000001 pt) and `the_chosen_gutter_is_the_gutter_the_page_divides_by` (3 columns, the
  left edges Typst really used).
  - Columns were not balanced: each was filled to the frame's foot before the next [note:
    `frame.rs`].
  - Errors: no columns or more than 6, "{slot} columns must be 1..=6, got {n}"; gutters that eat
    the width, "{slot} {n} columns separated by {g}pt gutters leave no width for a column" [code].
  - Faults at a frame's end with columns: the same text in two frames, since two columns' lines at
    one height were read as one line (P8-451); and text in no frame, since a later column had run on
    past a gap (P8-485, 80 pt frame: bytes 10 to 20 of a block were drawn nowhere). Both closed
    2026-09-18; tests in text card 3 (L134). After the second repair such a frame gives back what
    the later column drew past the gap [code, note].
  - P8-571, open: no way in could change the columns of one existing frame [note].

### Every other rounding made while placing (card A's two: a line's height up, a tab stop down)

| System | What | Direction | Loss handed back? |
|---|---|---|---|
| Newer, pour | A frame's width and indents, units to points | nearest double | no |
| Newer, pour | Line top to baseline (4/5), line top to next top (7/5) | nearest unit | no |
| Newer, pour | Each drawn shape's place and the pen before and after it | nearest unit | no |
| Newer, pour | A joined shape's width shared by its letters | first letters get more | none lost |
| Newer, distributor | Each letter's left edge, from exact sums | nearest unit | kept in the sum |
| Newer, distributor | A line start that falls between units | nearest unit | stays in the sum |
| Newer, distributor | The running sum at a tab | nearest unit | no; the part is dropped |
| Newer, table cell | Cell text height and places, from Typst's doubles | nearest unit | no |
| Newer, PDF import | A source baseline, when the frame is moved onto it | nearest unit | no |
| Newer, text round a shape (tests only) | Left reach down, right reach up | outward | no |
| Older | Page size, margins and gutter, to 1/65,536 pt | nearest | no |
| Older | A bounded frame: left and top up, right and bottom down | inward | no |
| Older | Sizes, line space and gaps, written to six decimals | nearest | no |
| Older | A line's foot judged against the frame | 0.5 pt allowed | not a rounding |

- All [code]: `to_abs`, `line_box`, `to_length`, `divide_evenly`, `lay_line`, `settle_region`,
  `calibrate_pdf_text`, `projection` in `text_wrap.rs`; `exact_page_pt`, `from_pt_inward`.
- **Did a loss add up down a frame?** Yes in both newer paths, by the code. The pour adds the
  rounded step line after line, so up to half a unit a line. The distributor adds the rounded-up
  height, up to 4/5 of a unit a line; it keeps the fifths with the line but never gives them back
  to the next one [code; the bounds are arithmetic]. A size that divides by 5 in units loses
  nothing: 12 pt gives a step of exactly 853,440 units [arithmetic].
- **Two answers to one frame, older.** The box sent to Typst was rounded inward; the foot was judged
  against the rectangle before that rounding [code]. The gap is under one unit of 1/65,536 pt on a
  side and the 0.5 pt allowance covers it [arithmetic]. No fault from it was found.
- A bounded frame narrower than one unit was kept at one unit, not refused [code].

## L153. Text that did not fit its last frame

### What was kept, and what was shown

**Newer engine.** One number was kept: the place of the first letter not landed, counted from
nothing in Unicode scalar values (`overflow_from`). No count of lines or letters over [code:
`PouredChain`, `Placement`]. Trap: an empty last paragraph that does not fit has no letter, so the
place is then the length of the text. Tests:
`publication_remembers_the_blank_paragraph_overset_at_end_of_source`,
`an_unplaced_empty_paragraph_can_land_when_another_frame_is_added`.

What the author saw [code]:
- A solid red square, 8 device pixels a side at every zoom, inside the bottom right corner of the
  **last** frame. No words on the page.
- The line "More text than these frames hold.", once for the whole document however many texts did
  not fit. It went to the program's printed output, not into the window [code: `OVERFLOW_WORDS`;
  `Effect::Say` in `window.rs`].
- In the Inspector: "Overflow mark", "Overflow starts at character N" (counted from nothing), or
  "The final empty paragraph did not fit."
- The letters over were not drawn anywhere. The caret, when its place was among them, stood at the
  end of the last placed line [test:
  `caret_moves_through_overflow_while_the_bar_stays_at_the_last_placed_edge`].
- The PDF export stopped for the whole document: "text frame N: text overflows its frame chain".
- Text that could not be set is not overset: amber square, its own sentence (text card 3, L134).

Tests: `words_added_past_the_frames_bring_the_overflow_mark_and_its_line`,
`words_taken_away_take_the_mark_away`, `a_chain_overflows_where_its_frames_run_out`.

**Older system, bounded frames.** Kept: the last frame's id and the place reached, as a block and a
UTF-8 byte (`ThreadCompletion::Overset`). No count of lines; the count of pages over was written as
1, whatever was left [code: `wire.rs`]. The lines over were laid below the last frame and stayed in
the drawing (P8-454, open) [code, note].

**Older system, whole-page frames.** All the text was set on extra pages that had no frame. Kept:
the count of pages past the end of the list, and for each block the page it begins on [code:
`overset_pages`, `slot_for_page`].

What the author saw [code: `preflight.js`, `chrome.js`, `write.js`, `paint.js`]:
- For each page with no frame: "Page N has no frame slot to live in."
- Status line: "Overset: N pages past the chain", "Overset: none" or "Overset: unverified".
- In the list of problems, as an error, whole pages: "The story composes to N pages but the frame
  chain has M pages. That is K past the chain."; linked frames: "The story reaches all N linked
  frames and still has overset text after frame F."
- A single frame, by cause: "A frame took no line of text at all.", "Something in this frame is
  taller than the frame itself.", "A frame filled and the story kept going." Each has its own
  advice; for the first two it says that cutting text will not help [test: `preflight: each overset
  cause names a different repair, and two of them rule out the obvious one`].
- A red plus on the last frame's edge, with "Overset: the story reaches the end of its thread with
  text left over".
- In the writing view, a dashed line before the first block past the end: "Overset begins here -
  about N lines past the M-page chain." (the old text has a long dash). N is an estimate: pages over
  times whole lines on a page.
- Too few words was told as well: "The story ends before its thread does: N linked frames stay
  empty." (P8-185, closed).
- Export was refused with code `chain-overset` unless the person chose to go on. Words: "story S:
  text remains after linked frame F at block B byte N", "story S: text remains past frame F
  (more-text-than-fits)", "story S: page N overflows the chain and is not placed" [code].

Faults: the count and the fact came from two different answers, so the line could say "0 pages past
the chain" in red (P8-90, repaired; not in the sweep's list); a reply for one page said nothing was
over for a story 3 pages
over (P8-491, closed 2026-09-19); a single frame's overset was exported with no word (P8-575,
closed 2026-11-12). Tests: `P8-90: the overset fact and its count come from one envelope`,
`a_scoped_reply_reports_the_storys_overflow_and_not_the_extractions`,
`a_story_that_overflows_its_single_frame_is_disclosed_as_overset` [note, test].

### The limit of 0.0001 point

It judged only the **cause** named for a single bounded frame already known to be overset. Twice: is
any line's baseline at or above the frame's bottom plus 0.0001 pt (if none, "took nothing"); and is
any picture taller than the frame by more than 0.0001 pt (if so, "item taller") [code:
`overset_cause`]. A second constant of the same size, in the Typst adapter, decided **whether** the
frame was overset: is any baseline, or any picture's bottom edge, more than 0.0001 pt below the
frame's bottom [code: `typst_adapter.rs`]. The comment says the two must be equal, or a frame could
be overset with no cause [note]. Neither chose where the next frame starts; that is the 0.5 pt rule,
which reads the bottom of the line and not its baseline [code]. Test:
`a_bounded_frame_names_which_of_the_three_kept_its_text_out`.

### Did a system make a page or a frame by itself for the rest?

**Newer engine: no.** No code makes a page or a frame because text did not fit. In product code
frames are made in two places: the author's drag, and the PDF import, one for each piece of source
text. Pages are made by the import alone [code: searched `AddTextFrame`, `AddPage` in `verity-*`].
The built-in sample magazine is made from a fixed script of such actions.

**Older system: only once, as the last act of two imports (Word and PDF).** Never while editing.
1. The import made one page, one whole-page frame and the story, as one undo step.
2. The story was set, and the pages past the end were counted.
3. A second group of ordinary commands added that many pages after the first, each with the first
   page's size and margins, one whole-page frame on each, and gave the story the longer list of
   frames [code: `append_import_flow`]. The comment calls the count exact, as the extra pages
   already had the same shape [note].

- **Maker:** not recorded. They are ordinary commands in an undo step of their own; no record names
  a maker (record card L, L64) [code].
- **Name:** none of its own. Each page and frame took the next ordinary id; nothing marks it as made
  for the overflow [code: `Command::AddPage`]. The report gave a count, shown as "N continuation
  pages" [code].
- **Survived the next placing:** yes; they were stored pages like any other [code].
- **Taken away when the text grew shorter:** no. No code removes a page by itself: a page is deleted
  by the person's command or by undo [code: searched `DeletePage` in all `pubapp-*/src`]. They
  would stay empty.
- **When it was not done:** the words stayed on one page and the report held "not flowed across
  pages: " and the reason: "a merge run owns the document", "the document changed while the
  imported story was measured", or an error. The import then counts as not complete [code].
- Tests: `a_long_docx_flows_across_pages_in_two_gestures` (120 paragraphs, two undo steps),
  `the_pdf_door_lands_proposals_flagged_and_flows` (110 lines),
  `an_imports_flow_gesture_is_refused_when_a_run_takes_the_document_mid_import`.
- The scan and InDesign imports did not do this [code: `ocr.rs`, `idml/apply.rs`].
- **Adding pages during editing was talked of, not built.** A note says it "needs a ruling", since
  setting text cannot make ids [note: triage]. A proposal of 2026-11-12 sets out two outcomes: grow
  (a page is added, and removed when no longer needed unless the person put something on it) and
  hold. A later line in it records the owner's answer that there is a third, a deliberate spill past
  the box, and that it is a setting [note]. None is in the code. P8-189 first said the person could
  not even add a page by hand; closed, with a page that copies its neighbour's size [note].

**Nesting prototype:** text that did not fit its one page was an error (text card 3, L134).

## L154. The awkward cases

### What placing did with each

| Case | Newer, pour | Newer, distributor | Older, whole-page | Older, bounded |
|---|---|---|---|---|
| Frame too short for a line | skipped | skipped | took text | linked: refused; alone: overset |
| Word wider than the frame | past the edge | cut between letters | Typst's answer | the same |
| Object in text, too wide | no such object | no such object | refused | refused |
| Frame wholly off its page | filled as usual | filled as usual | cannot exist | cannot exist |
| No-line frame between two | skipped | skipped | can stay empty | linked: refused |
| Text with no frame | never placed | refused | refused, or never asked | same |

None of them ran without end.

**1. A frame too short for one line.**
- Newer: the frame stays empty, the line goes to the next frame, and nothing is shown or said on the
  skipped frame [code]. Tests: `a_frame_too_short_for_a_line_gets_none` (11 pt frame, 12 pt line);
  `exact_bottom_fits_and_a_short_frame_consumes_no_source` (7 pt frame, baseline at 8 pt).
  - A line too tall for **every** frame stops the text there: that line and all after it are
    overset, even smaller lines that would fit [code; test:
    `a_line_too_tall_for_any_frame_overflows`].
- Older, linked: the whole story is refused, and no frame of it is set, not even those before:
  "frame {n} of the thread placed no text at all; it is too small for one line of this story, and
  continuing would compose the same pass forever". N counts from nothing [code: `NoProgress`].
- Older, one frame alone: not refused. All the text lies below the frame and the cause is "A frame
  took no line of text at all." (L153) [code].
- Older, whole pages: there is no least page size. A 5 by 5 pt page took the test story over 8,640
  pages [note: `frame.rs`]. Margins that leave nothing are refused: "{slot} margins leave no text
  area" [code].

**2. A word wider than its frame.**
- Newer, pour: Typst puts it on a line and it runs past the edge. The pour does not flag it and the
  PDF export lets it through (text card 2, L131) [code]. Test of one such letter, in a 4 pt frame:
  `an_overwide_glyph_leaves_the_editor_margin_clear`.
- Newer, distributor: cut between letters, at least one letter to a line; one letter wider than the
  frame stands alone, past the edge [test: `a_word_too_long_for_a_line_is_broken_between_letters`,
  `a_letter_wider_than_the_frame_is_placed_alone`].
- Newer, table cell: kept, cut off at the cell in the drawing, flagged "The cell text is wider than
  the column.", and the PDF export refused (text card 2) [code].
- Older: Typst's own answer. The old code compares no line's width with the frame and says nothing
  [code: searched `typst_adapter.rs`, `thread.rs`, `layout.rs` for a width check on runs; only
  pictures have one]. A test of where such a word ends: **not found** (same files and
  `pubapp-validation/tests`, searched for too wide, wider than, unbreakable).
  - Fault near it: a paragraph that begins with a very long word loses its first-line indent when
    the word grows past the line. No height changes, so the quick path for typing served the old
    places, 5.890 pt off [note]. Test: `a_monster_word_dropping_its_indent_is_a_shape_change`.

**3. An object wider than its frame.** Only the older system had one in a text: the figure (L155).
"figure "X" is {n}pt wide and one column is {m}pt" [code].

**4. A frame wholly off its page.**
- Newer: allowed (card E, L39). Placing never reads the page, so the frame takes its share of the
  text. Those letters are not seen, and they are not counted as overset [code]. The one sign is in
  the Inspector: "Frame extends outside the page." The PDF writer reads the page's size only for
  the page itself, not to leave out text [code: `pdf_export.rs`].
  - Tests (corrected 2026-12-10 by cross-check). The simple placer has one:
    `moving_a_frame_on_its_page_changes_nothing_placed` moves a frame 24 pt wide to 300 pt left of
    the page's edge, and nothing placed changes. It holds frames only, with no page. A test that
    sets text through Typst in such a frame: **not found** (searched `verity-*` tests for off,
    outside and past a page; the others put a frame partly off, or only check that it may be
    stored).
- Older: refused when asked for: "the bounds for {frame} leave its page's trim; a frame sits on its
  page" [code].

**5. A frame that takes no line between two that do.**
- Newer: the text goes past it and on [test:
  `an_unused_or_unusable_different_width_keeps_the_original_paragraph_measure`: the second of 16
  frames made 1 pt high stays empty].
- Older, linked: as case 1, the whole story refused. An empty frame was allowed only after the end
  of the story [test: `a_story_that_fits_leaves_the_later_frames_unused`].
- Older, whole pages (corrected 2026-12-10 by cross-check): the code allows it. Before a change of
  page shape it adds page breaks until the planned page is reached. Where the text stands two or
  more pages short of that page, the pages between stay empty [code: `emit_run_switch`; the last
  clause is a reading of it]. Its comment says why: without them the new shape would take the pages
  that are left [note]. A case seen, or a test of one: **not found** (searched the composing and
  document crates for empty and blank page). The one empty page a note records stood after the end
  of the text (placement card 3, L163).

**6. A text with no frame.**
- Newer: kept and never placed; its names stand in the Inspector under "Texts without frames". To
  change it was refused: "{text} is text without a home: give it a text frame before changing it".
  The distributor, if asked with no frames: "there is no text frame to place the text in" [code;
  test: `no_frames_are_refused`].
- Older, story in no list of frames: it was never placed, since both the screen and the page export
  start from lists of frames [code]. Four things did name it (corrected 2026-12-10 by cross-check;
  the first version said no message was found):
  - If the story is in a section: "{section}: story {id} is not placed on any chain, so its flow
    composes nowhere". It stands as a warning in the list of problems and beside the section in the
    plan view [code: `section_violations`, `projection.js`, `plan.js`]. A test makes that finding
    and does not read the words (pubapp-doc `tests/sections.rs`) [test].
  - If the story holds a figure: "Story {id} is not placed in a frame chain.", an error on the
    figure, `figure-boundary-refusal` [code: `geometry_for_story`, `placement`].
  - The e-book output has no frames. It takes the story in, after the others, with the warning "the
    story is in no editorial section or placed frame; canonical story-id order appends it" [code:
    `reflow/project.rs`].
  - A note's text has a message of its own (L155).
  - A plain story in no section gets no message in the window.
- Older, story in a list that holds no frames: allowed, and refused at setting: "a frame chain needs
  at least one frame". The export reports "story S: projection refused: " and those words [code;
  test: `today_a_chain_may_be_emptied_of_frames_and_keeps_its_placed_story`].

### What stopped a placing that would not end

- **Older, linked frames: the only guard by name.** If a pass would hand on the same place it began
  at, the story is refused at once, so at the **first** repeat [code: `thread_with`].
  - Tests: `a_frame_too_small_for_one_line_terminates_rather_than_looping` (frames 60, 3 and 3 pt
    high) and `a_frame_too_small_for_one_line_reports_no_progress_rather_than_an_ending`.
  - Trap: the first test also passes if the story is set, so it proves an end and not the refusal
    [test].
  - A table row that cannot move on has its own refusal (L155).
- Older, the size of the guess: at most 6 tries, or half of the story left, then all the rest at
  once. The frame is recorded as having fallen back [code]. Tests:
  `a_window_search_that_spends_its_compositions_falls_back_and_says_so`,
  `a_window_search_that_gives_up_is_recorded_naming_the_frame`.
- **Newer: no count.** It ends because each line takes at least one letter and frames are only
  walked forwards [code]. Where a line was set again to mend a hyphen, the sample at least doubles
  until it holds the whole paragraph, then the text stops there with a reason [code:
  `repair_handoff`]. An answer with no lines is an error, not a repeat [code].
  - Work, held by counting widths asked: 20,000 letters with no space after 1,000 frames too short
    ask 20,000 widths, 20,002 or 22,000, by case [test:
    `short_frames_of_one_width_ask_no_width_again` and three beside it]. The fault behind it: each
    short frame laid the whole line again [note].
- Typst's own rounds and the 5 passes of a contents list: text card 3 (L137).

### After a frame in the middle was deleted, resized or moved in the order

**Newer engine.** The text runs on through the frames that are left, in their new order. Every later
frame shows what now falls to it, and the red mark comes or goes.
- The edited text is worked through again from the first paragraph that a changed frame could have
  touched; a later part is kept only when it is shown to begin the same [code: `incremental.rs`;
  placement card 2 has the keys].
- Deleted: the list closes up (card E, L37). After a page delete the window says "Page deleted."
  and, as needed, "Text without a frame was kept in the docket.", "Some text no longer fits in its
  frames.", "Some text could not be placed." Before it: "Text is kept. It may overflow or be left
  without a frame." [code]. Test:
  `deleting_a_page_delivers_its_retained_text_and_reflow_to_the_model`.
- Made another width: the text may now stop at the turn, with the sentence of text card 3 (L134),
  and nothing shows in the frames after it [code].
- Trap: an edit at the start of a frame can pull letters back into the frame **before** it, so the
  work may not start at the edited frame. Test:
  `splitting_the_first_word_of_a_frame_can_pull_letters_into_the_previous_frame`.
- Tests: `a_moved_frame_moves_its_outline_and_its_words`,
  `a_chain_that_gains_or_loses_a_frame_is_placed_again_whole`,
  `frame_order_and_font_identity_participate_in_reuse`, and
  `a_run_of_changes_shows_what_a_whole_build_shows` (200 drawn changes, each compared with a
  fresh placing). Its long form, 10 runs of 1,000, is ignored by default.
- **In the window itself** the author could draw a frame and delete a page. No control resized,
  deleted, linked or reordered a frame [code: searched `PlaceTextFrame`, `DeleteTextFrame`,
  `JoinChains`, `MoveFrameInChain` in `verity-shell/src`]. Apart from tests and scripts, one piece
  of code moved frames: the PDF import, up or down, to bring the line onto the source's baseline
  (corrected 2026-12-10 by cross-check) [code: `calibrate_pdf_text`].

**Older system.**
- Delete: refused while the frame is linked: "{frame} is a member of {chain}; unlink it first rather
  than cascading". Its rectangle must be cleared too [code]. Once unlinked, the story runs on from
  the frame before to the frame after. The freed frame stays on its page with no text. Nothing of
  the story is lost [test:
  `unlinking_a_middle_frame_loses_no_block_mark_or_figure_intent_of_the_story`].
- Order: the new list is followed, whatever the page order. Tests:
  `a_thread_visits_its_frames_in_chain_order_even_when_the_pages_run_backwards`,
  `a_reversed_chain_sends_the_story_backwards_through_the_document`.
- Resize or reorder: passes from the changed frame on are asked again. The author saw the old page,
  marked as old, until the new one came [note: P8-184].
- If the new setting was refused, no frame of the story got a new picture: the old page stayed, and
  the reason was at first not shown (P8-184, L155) [note]. One frame too short is enough to cause
  such a refusal [code].

## L155. Things in a text that are not lines

| Thing | Who chose frame and page | Cut across two frames? | When it fitted nowhere |
|---|---|---|---|
| Older figure | Typst on whole pages; no linked frames | no, moves whole | story refused |
| Older table | Typst, or own code by rows | between rows only | story refused |
| Newer table | the author; not in a text | no | the rest of the rows not shown |
| Older note body | the author, by page and rectangle | no | runs below its frame; export refused |
| Text round a thing | nobody; not in use | - | - |

**The older figure.** It was a block of its own with a fixed width and height, marked as not to be
cut [code; test: `a_figure_box_is_unbreakable_and_spaced_in_whole_lines`].
- Whole pages: if it does not fit in what is left of the page it moves whole to the next one [note:
  `figures.rs`]. Wider than one column or taller than the text area by more than 0.0001 pt, it is
  never shrunk; the whole story is refused: "figure "X" is {n}pt tall and the text height is {m}pt",
  or the wide form in L154 [code]. Tests: `a_figure_taller_than_the_text_height_is_refused_by_name`,
  `a_figure_wider_than_the_column_is_refused_by_name`.
- A list of unlike pages, or linked bounded frames: a story with **any** figure is refused before
  setting, fit or not: "a figure has no single column measure in a chain of {n} slots" [code:
  `NonUniformFigureMeasure`].
- **P8-184** (closed) is about that refusal, not about a figure that fitted nowhere. The person saw
  only that the page was old and "Composing"; the sentence the server sent was shown nowhere. Since
  then it stands as an error in the list of problems. Test: `preflight: a refused projection is
  disclosed in the engine's own sentence` (in the test file with a curly mark) [note, test].
- Under that refusal the composing code could place figures in linked frames, and its tests do: own
  code chose the frame, by the rule for lines. Found there: a fitted picture was moved to the next
  frame (P8-452, closed 2026-11-12); a picture too tall for an early frame refused a story that a
  later frame could hold (P8-666, closed 2026-11-12); a picture that fills a frame can put the next
  paragraph above its heading (P8-453, open per the sweep) [note]. Tests:
  `a_figure_that_fitted_its_frame_stays_in_it`,
  `a_figure_taller_than_an_earlier_frame_lands_in_the_frame_it_fits`,
  `a_figure_taller_than_every_frame_is_refused_by_name`,
  `a_picture_only_in_the_last_frames_overset_is_an_overset_not_a_refusal`.

**Tables, older.** The cells were blocks of the story, and one table went to Typst as one call.
- Linked bounded frames: own code chose. A table goes on only at the first cell of a row, so a row
  moves whole [code: `table_row_split`]. Before this, a cell was drawn on two pages and columns were
  lost while all was reported placed (P8-445, closed 2026-09-18) [note].
  - A row that does not fit the frame its pass begins at, even if a later frame is taller, refuses
    the story. Words: text card 1 (L129). Test:
    `a_table_row_too_tall_for_the_frame_it_begins_at_is_refused_by_name` (3 pt frame, then 600).
  - The other kind of table, one block with all rows in its text, may also go on between rows. If
    the foot falls inside a row it is refused: "the table in block {b} does not fit the frame it
    begins in, and the rect ends inside the row starting at byte {n} rather than between rows; this
    table model lays the whole grid from one block, so the lines that row wrapped onto above the cut
    were drawn inside the rect and cannot be given back to the next frame" [code]. Tests:
    `a_typed_grid_threads_at_a_row_boundary_with_every_row_intact`,
    `a_typed_grid_that_outgrows_its_frame_is_refused_rather_than_silently_cut`.
  - Column widths are measured once, in the frame that holds the table's first row, and sent to
    every later frame. Before, one column stood at 95.9685 pt in one frame and 52.3825 pt in the
    next (P8-486, closed) [note]. Test:
    `one_logical_table_lays_one_column_geometry_in_every_frame_opening_included`.
- Whole pages: Typst chose the page and the cut. Across a change of page shape it is refused (text
  card 3, L134). What came of a row taller than a page: **not found** (searched
  `pubapp-validation` and `pubapp-doc` sources and tests, and the ledger, for row with taller, split
  and break beside page).

**Tables, newer.** A table is an object on a page, with a page, x and y the author gives; it is in
no text and no frame [code: `tables.rs`].
- Rows are set from the top down, each as tall as its tallest cell and 3 pt above and below, at
  least 18 pt. The first row whose bottom passes the **page's** foot ends the table there. That row
  and all after it are not drawn and go to no other page [code: `TableComposers::compose`].
- Words: "Rows from table row N do not fit on this page." and "The table extends outside the page."
  PDF export refuses: "table N: table row M does not fit on its page" [code]. Test:
  `native_table_edits_reflow_one_grid_and_reopen_at_the_same_pixels`, whose last step moves the
  table down until no row fits.
- Text frames under a table are not moved or shortened by it [code: placing a text reads no table].

**A note's body, older.** Text card 3 (L136) answers this in full. In short:
- It took **no room** from the frame that held its mark. It was a story of its own in one bounded
  frame, on the page and rectangle the caller named [code: `add_note`].
- Mark and body on different pages: nothing moved either. Only the export saw it and refused the
  file; the words are in text card 3 [code]. The rule asks that **every** page that shows the mark
  holds a frame of the body [code: `apparatus_page_preflight`].
- P8-329: its own text says closed 2026-09-11; the saved sweep still lists it. P8-559: open in both.
- A body with no frame: the export is refused, "The note's body story {id} reaches no frame, so the
  marker cites a note that appears on no page." [code].
- A body too long for its frame could not go on to another page; it ran below (L153).
- **Newer engine:** no notes (text card 3). **Nesting prototype:** none of the things in this
  question.

**A thing text flows round: no other path was found.**
- Newer: the one function that fills lines round a shape is called by two tests and no program code
  [code: searched `compose_wrapped`, `WrapLayout`, `line_slots` in every tracked Rust file]. A
  picture, shape or table laid over a text frame changes nothing in its lines; the list of what
  placing reads holds none of them [note: doc of `touched_chains`].
- Older, at this commit: a stored wish refuses every setting of every story in the document (shape
  card 5, L119), and the geometry crate has no caller [code: no manifest depends on it].
- Older, until 2026-09-11: the **browser** did it. It worked out bands beside the shape and stored
  them as ordinary linked frames (P8-426, closed; text card 3, L135) [note]. So the text went round
  through frames, and the line breaker never knew of a shape.
