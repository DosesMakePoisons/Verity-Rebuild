Not fully answered: L145, "how far" (older window's guess: no distance in units, no count of lines).

# Lesson card Text 5: the caret, the selection and typing

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. No build, test or program
from the old tree was run.

## What I read

- Newer engine, `verity-shell/src/native`: `caret.rs`, `poured.rs`, `typst_text.rs`, `typing.rs`
  and `page_text.rs` (all whole); `model.rs` (clicks, selection, copy, the typing queue and its
  tests); `new_engine.rs` (typing, the early page, the choice of route, the Undo caret and their
  tests); `route.rs` (refusal words); `typst_confirmation.rs`; `route_census.rs` and
  `tide_register.rs` (tests); `source_import.rs` (replayed PDF text); `window.rs` (keys).
- Newer engine, other crates: `verity-layout/src/preview.rs`, `preview/difference.rs`,
  `incremental.rs`, `derive.rs`, `pour.rs` (first half), `tests/settled.rs`;
  `verity-view/src/placed.rs`; `verity-engine/src/distributor.rs` (its rules and joined letters)
  and `tests/ligatures.rs`.
- Older system: `pubapp-validation/src/typst_adapter.rs` (how clusters are made),
  `pubapp-vocabulary/src/layout.rs` (lines and clusters of a page), `pubapp-harness/src/wire.rs`
  (what crosses to the window), `pubapp-harness/src/core/text_geometry.rs` (whole),
  `pubapp-harness/src/pdf_text.rs`, `pubapp-harness/src/routes/export/text_ink.rs`,
  `pubapp-doc/src/selection.rs`, `pubapp-validation/examples/complex_language_probe.rs`;
  `verity-shell/src/native/edit.rs` and `worker.rs` (the native window on the older system).
- Older system's browser window, `pubapp-harness/web`: `paint.js` (clusters, caret, selection,
  patch), `caret-editor.js`, `projection.js` (skipped compositions), `workspaces/design.js` and
  `workspaces/write.js` (the two text editors), `harness.test.mjs` (their tests).
- Notes: `PUBAPP_OPEN_FINDINGS.md`, `tools/BENCH.md`, `journal/07-browser-shell-and-sync.md`, the
  saved ledger sweep. Cards I, door 3, door 4 and shape 6.

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test; [note] a comment, document,
ledger row or commit message. Units: 50,800 to the point.

Tests of the browser window (`harness.test.mjs`, `tools/browser_behaviour.mjs`) are in the tree but
have run only by hand since 2026-11-15; no gate runs them [note: `docs/AGENT_ROLES.md`,
`VERIFY_HARNESS.bat`]. None of the Rust tests named below is ignored, unless the card says so.

Old words met in this card:

- "cluster": the smallest piece of text that a drawn shape, or a group of shapes, stands for.
- "run": a stretch of drawn shapes in one font and size on one line.
- "scalar": one Unicode scalar value, the newer engine's count for a place in text.
- "pour": the newer engine's placing of Typst's lines into the frames.
- "simple placer" or "distributor": the newer engine's own line breaker, without Typst.
- "caret editor" / "caret host": the window's second editor, which leaves the drawn page visible.
- "patch": letters the browser window draws itself before the server has answered.

## L143. From a click to a place, and from a place to a caret

### The short answer

| | Newer engine | Older: browser window | Older: native window |
|---|---|---|---|
| Worked from | kept letter boxes | clusters in the answer | clusters in the answer |
| Engine asked again | no | no | no |
| Letter boxes held as | whole units | doubles, in points | doubles, in points |
| Click compared in | doubles, in points | doubles, in points | doubles, in points |
| Place counted in | scalars | UTF-8 bytes in a block | UTF-8 bytes in a block |
| Click inside a cluster | nearer half decides | nearer half decides | see below |

### Newer engine

**A click to a place** [code: `Caret::at_point`, `place_on_line` in `caret.rs`].

- Every placed letter keeps its left edge and its width in whole units, from the frame's left
  edge. They are made once, when the text is placed, from the advances, not from the ink.
- The click is a double in points. The frame's corner is taken off. The first line whose bottom
  lies below the click is taken. A click above the first line takes the first; a click below the
  last line takes the last.
- On that line the first letter whose middle lies to the right of the click gives the place. Past
  the last letter, the place is the line's end. Before a hard break (Enter or a forced line
  break) the place is the break itself, so a click at a line's end never lands after the break.
- A click on a page whose new text is not yet on screen is refused: "Wait for the updated text
  before placing the caret on this page." If the text moved while the click waited its turn: "The
  text moved before the click could be used. Click again to place the caret." [code: `model.rs`].

**A place to a caret** [code: `Caret::in_frame`, `on_line`]. The line that holds the place gives
the height; the letter at the place gives the left edge. The caret remembers the change count of
the text, and is dropped when the text changed under it [test:
`caret_does_not_carry_an_old_offset_into_changed_text`].

**Keys.** Only Left and Right move the caret, one scalar each. No key for up, down, word, line
start or line end moves it [code: `pressed_key` in `window.rs`, `Direction` in `caret.rs`].

**The cases asked about:**

- *One shape for several letters.* The shape's advance is divided into whole units between its
  letters, so a caret can stand inside it. The parts add up to the advance exactly; a leftover
  unit goes to the earlier letters (5 units over 2 letters gave 3 and 2) [test:
  `ligature_caret_divides_its_advance_without_using_its_ink_origin`, `typst_text.rs`]. On the route
  in use this is done only where every letter of the shape is an ASCII letter [code: `poured.rs`].
  Typing an X after the first f of a joined "ffi" gives "fXfi" [test:
  `native_typst_paints_the_ligature_and_types_through_its_caret_stops`]. The simple placer gives
  each joined letter an equal share too, and never cuts a word inside them [test:
  `joined_letters_share_the_joined_shapes_width_equally`,
  `a_word_is_not_cut_inside_joined_letters`, `verity-engine/tests/ligatures.rs`].
- *A letter and a separate accent mark as one cluster* (two scalars). Refused. The text before
  that line stays placed; from that line on, nothing is placed or drawn. The words: "Text
  placement stopped at letter 3. the glyph cluster at letter 3 has no proved internal caret
  stops." for an e with a separate acute on the second line [test:
  `every_reason_is_in_a_census_case_or_named_as_not_reached`, `route_census.rs`, checks line 1 is
  kept and the reason; the outer words are from code: `description` in `poured.rs`]. An accented
  letter typed as one scalar is placed [test: case `an_accent`].
- *One letter drawn as several shapes.* Neighbouring shapes with the same cluster are treated as
  one group: from the first shape's pen to the last shape's pen end [code: `poured.rs`]. No test
  of it was found (searched the `verity-*` tests for cluster and combining).
- *A soft hyphen or a zero-width space inside a wider cluster* gets no width but keeps its own
  place. So does the hyphen Typst adds at a line end: it owns no letter at all [code; test:
  `a_generated_hyphen_and_a_multibyte_scalar_copy_the_original_spelling`].
- *End of one line and start of the next.* They are one place in the text. A click remembers the
  line it hit, so the caret stays on the clicked side. After a key move or typing that memory is
  gone and the caret is at the start of the lower line [test:
  `caret_click_uses_the_advance_midpoint_and_keeps_the_clicked_side_of_a_wrap`].
- *An empty frame.* The caret stands at the frame's top left corner, as tall as a line in the
  default size [test: `caret_in_an_empty_frame_starts_at_its_corner_and_bare_paper_keeps_it`].
- *An empty line.* An empty paragraph holds only its Enter, at left edge 0, with no width [code].
  After a final Enter the caret stands where the next letter will go, in the next frame with room
  if need be, as tall as the Enter's own size [test:
  `a_terminal_hard_break_seats_the_caret_where_the_next_letter_will_fit`,
  `caret_after_a_final_enter_draws_at_the_start_of_the_next_line`]. In a centred or right-aligned
  empty paragraph the left edge is also 0, since no shape gives a pen [code: `poured.rs`]; no test
  of that was found.
- *Text past the last frame.* The caret moves on through the unseen text, but is shown at the end
  of the last placed line [test:
  `caret_moves_through_overflow_while_the_bar_stays_at_the_last_placed_edge`].
- *Right to left.* Not supported. The clusters must come in reading order from left to right. A
  run whose first cluster is not its first letter is refused: "the glyphs at letter N are not in
  reading order." [code: `poured.rs`, `route.rs`]. The simple placer also lays letters only left
  to right [code]. The one test named `right_to_left` does not reach this: its font has no Hebrew
  letters, so it stops with "the font has no shape for letter 1." [test: `route_census.rs`]. The
  list of reasons no test reaches names the reading-order one. No other right-to-left text case
  was found in the `verity-*` crates.
- *An emoji or a letter the font lacks.* The route in use stops at that line: "the font has no
  shape for letter N." A test that keeps the story and marks the missing letter,
  `a_typed_missing_glyph_is_marked_without_hiding_the_story`, runs only the simple placer, which
  the window uses only for text with certain marks and for edited PDF text with a tab [code:
  `place_by_route`; test].

**Text replayed from an imported PDF** has its own map: widths run from one shape's origin to the
next, a joined shape is cut into equal parts, each edge is rounded once, and a space the importer
guessed has a place but no width [code: `source_import.rs`].

### Older system: what the server made

- A cluster was made from neighbouring shapes that stood for the same bytes: a joined shape is one
  cluster over several letters, and several shapes of one letter are one cluster with their
  advances added [code: `typst_adapter.rs`]. Each has a left edge and width, doubles in points,
  and a byte range in its block's own text [test:
  `the_page_text_geometry_is_attributed_and_ordered`: every range is nonempty and on character
  boundaries, every cluster is inside its line].
- A shape nobody typed (an added hyphen, a footnote number) had no cluster, so a click could not
  turn it into a wrong place [test: `the_text_geometry_holds_no_generated_run`,
  `pubapp-validation/tests/generated_attribution.rs`].
- Numbers crossed to the browser rounded to three decimals of a point, so each edge is within
  half a thousandth of a point (25.4 units, arithmetic) [code: `pt3` in `wire.rs`].

### Older system: the browser window

- **Click to place** [code: `caretFromClick`, `clusterHit`]. The click was scaled into the
  server's own width for the drawn run, so the browser's own letter widths dropped out. The line
  was the one whose baseline was nearest, within half a point. The cluster under the click gave
  its start or its end by its middle; past the last cluster, the line's end [test: `clusterHit:
  the midpoint rule adopts a cluster edge, and past the end is the end`].
- The clusters came only with the full check that ran when typing paused. With no current check,
  a click gave the start of the clicked run, labelled "extent only" [code: `design.js`]. A click on
  an added hyphen moved no caret and said so.
- **Place to caret** [code: `clusterForAuthorByte`]. The left edge of the cluster that holds the
  byte, or its right edge at its end. A byte inside a joined shape stood at the shape's start:
  the browser window never placed a caret inside a joined shape [test: `clusterForAuthorByte: the
  caret x is a cluster edge, never an interpolation`].
- **Line end and line start.** Three pieces of code chose differently. The cluster lookup took the
  first cluster that touched the byte, the end of the upper line, though its comment says a
  boundary belongs to the cluster it starts. The caret editor's lookup in the drawn page took the
  last run, the start of the lower line. The server's own code for the native window took the
  lower line [code: `clusterAt`, `paintCaretFromDom`, `TextGeometry::rects`]. No test has two
  lines that share a byte.
- **Emoji and accents.** A place from the typing box was moved back off the middle of an emoji, and
  back from between a letter and its accent mark (F-04, card I). It handled pairs of UTF-16 units
  and combining marks only; nothing handles an emoji joined from several [code: `clampToScalar`].
- **Empty block or frame.** No cluster, so no caret on the page: the bar was left out rather than
  guessed [code; test: `caret editor: the verified envelope answers first, and only while
  current`]. The typing box itself kept a caret.
- **Right to left.** No code in the window reads a direction. The left half of a cluster always
  gives its start, and a start always stands at the left edge [code]. Typst did lay Arabic and
  Hebrew right to left, also inside an English line [note: P8-313, from
  `complex_language_probe.rs`]. No test of a right-to-left caret exists (P8-303, open per the
  sweep, asks for one).
- A page whose clusters were dropped to save memory refused the question with an error instead of
  answering "no caret here" [test: `a page whose geometry the tier dropped refuses a caret
  question rather than answering none`].

### Older system: the native window [code and tests: `text_geometry.rs`]

- A caret between letters was offered only in a block of ASCII text in a left-to-right language.
  In any other block a click selected the whole cluster and no caret was shown. The document's
  own title held a long dash and so had no caret [test:
  `the_default_screen_projection_keeps_the_opening_cluster_without_caret_affinity`].
- Backspace removed the whole cluster before the caret, so a joined "fi" went in one press [test:
  `the_projection_uses_held_line_and_cluster_boxes_and_refuses_bad_source_ranges`,
  `an_ambiguous_cluster_is_selected_whole_and_backspace_never_splits_it`].
- Refusals: "there is no authored text at this point", "there is no earlier authored cluster to
  delete", "the displayed text changed; select it again" [code: `worker.rs`]. An empty block has no
  cluster, so it could not be clicked.

### Faults beyond F-04

1. **The caret was missing while typing in every document with a picture** (browser, caret
   editor). 33 of 48 keystrokes had no caret in one document. Two paths asked for a page; only one
   asked for the clusters. Found by counters in a measuring run, then 0 of 48 [note: `BENCH.md`,
   commit 259c18ed7]. No ledger row and no test naming it was found.
2. **The caret jumped one letter to the right and back** (browser, caret editor). A layout made
   before the last key was asked for a place after it; measured as 8 pixels, one whole letter. It
   was then read from the letters as drawn [note: `design.js`, `paint.js`]. The notes still counted
   40 backward moves after that and left them undiagnosed [note: `BENCH.md`]. No row, no test.
3. **P8-451: two columns became one line** (older system). Lines were grouped by baseline alone, so
   a row of one column and a row of the next were one line across the gutter. Closed 2026-09-18
   per its row; a gap of more than one em now parts them [note; code].
4. **P8-488: a late answer left the caret in no block**, once in ten runs. Open per the sweep;
   cause unknown. Caught by `a reply older than the mirror cannot retire the page or move the
   caret` (`tools/browser_behaviour.mjs`) [note].
5. **P8-313: Hindi is silently wrong** (older system). Six letters gave three clusters and six
   shapes, with no joined form where Hindi wants one, and no report. Whether a vowel sign was
   moved inside its cluster cannot be seen from the clusters. Open per the sweep; none caught it
   but the probe, which is a program and not a test [note].
6. **The typing box moved the first line** (browser, first editor). Clicking into an indented
   paragraph took its indent away (commit 10a917a88). Its box was also laid over two frames when a
   block crossed from one to the other on one page [note: `design.js`, DC-64].
- Newer engine: no ledger row names its caret code (searched the ledger for `caret.rs`,
  `poured.rs` and `typst_text.rs`). Card I has its one-scalar step as debt.

## L144. Selection boxes, copied text, and letters put back in the PDF

### Boxes of a selection

- **Newer engine** [code: `checked_selection_rects` in `model.rs`]. A selection is two carets in one
  text. One box for each line it touches, on every frame and page the text runs through: from the
  left edge of the first chosen letter to the left edge of the letter after the last, or to the
  line's end; as tall as the line. Part of a joined shape gives part of its width. An Enter has no
  width, so a chosen empty line gives a box of no width. Chosen text past the last frame gives no
  box. A page still waiting for its new picture shows none. Test that a selection across a page
  turn has boxes: `the_native_magazine_copies_the_source_across_a_checked_page_turn`. No test
  checks a box's numbers (searched the uses of `selection_rects`).
- **Older system, browser window**. In the first editor, the one used unless the operator turned
  the caret editor on at start, the typing box showed its own selection. In the caret editor the
  boxes came from the clusters: one a line, from the leftmost to the rightmost touched cluster,
  and a partly chosen cluster was covered whole [code: `selectionRects`; test: `caret editor:
  selection rects are cluster-snapped, per line, honest when absent`]. Leftmost to rightmost is
  one unbroken box, so a chosen part of a line that mixes directions would also cover letters not
  chosen [code; no test]. A selection stayed inside one block.
- **Older system, native window**. One box for each touched cluster, cut to the frame, not joined
  into lines [code: `TextGeometry::rects`; test:
  `overlays_keep_the_selected_placement_and_clip_to_its_viewport`]. "a text range stays within one
  paragraph" was the refusal past a block [code: `worker.rs`].

### Copied text

- **Newer engine** [code: the copy step in `model.rs`]. On the route in use, the copied text is the
  stored text, cut by its range. A joined letter gives its own letters. A hyphen Typst added gives
  nothing. A stored soft hyphen and an Enter are copied. Chosen text past the last frame is copied
  although it has no box.
  - On the simple placer and for replayed PDF text it is gathered from the placed letters, which
    are copies of the stored letters. If their number is not the range's length, nothing is copied
    and nothing is said.
  - Tests: `the_native_magazine_copies_the_source_across_a_checked_page_turn`,
    `tide_register_selection_across_the_turn_reports_and_copies_the_touched_range`. For the hyphen,
    `a_generated_hyphen_and_a_multibyte_scalar_copy_the_original_spelling` checks the letter map
    that stands behind a copy, not the copy key itself.
  - Only plain text was copied: the marks did not go with it [code: the clipboard effect holds a
    string].
- **Older system, browser window**. No copy code of its own exists (searched `pubapp-harness/web`
  for clipboard, copy, cut, paste and getSelection). The platform copied from the typing box, whose
  words are the stored words, so no joined shape or added hyphen could enter. The drawn letters in
  the Design view could not be chosen by dragging [code and note: `app.css`].
- **Older system, native window**: no copy command [code: `Input` in `edit.rs`].

### Letters put back in the older system's PDF

**No letter was matched to its outline.** The answer to "how was a letter matched" is that the
match was avoided [code and note: `text_ink.rs`, `pdf_text.rs`]:

1. For each page, every letter outline was removed from the drawing by its name: the drawing named
   each letter shape with an id that begins with g. No outline was looked at.
2. The shapes Typst had placed were then drawn again as real letters, from the list that came with
   the layout: shape number, advance and offset, in the embedded font.
3. Where a shape's advance differed from the font's own, by more than half a thousandth of the
   letter size, the difference was written beside it.

The notes say why counting did not work: page 1 of the test document had 2,951 placed shapes and
2,450 drawn outlines, because spaces have no outline.

**Matching a letter's words to its shape**, so that text could be copied out of the PDF:

- A cluster was paired with a shape by their places along the run, both doubles in points, when
  they agreed within 0.05 points (2,540 units, arithmetic). Exactly one shape had to start where
  the cluster starts, and the next had to start where it ends. Otherwise no pair was made: "nothing
  is established, so nothing is written" [code: `glyph_text_of`].
- For the whole file, each shape of a font kept the first words found for it [code: `demand`]. A
  shape that has a letter of its own in the font used that letter. A shape with neither used the
  font's own name for it (such as f_i), and otherwise had no words.
- Each run also carried the author's words as a whole. One reader (Poppler) ignored those, so the
  pairs had to be right: without them "The first shot" came out as "The rst shot" [note].

**Which pages failed** [code: `page_text_inks`]. Decided page by page. A failing page kept its
outlines, with the author's words laid over them unseen:

| Name in the export's report | Why |
|---|---|
| `multi_ink` | two or more letter colours on the page |
| `off_pen_glyphs` | a shape is set off its pen, sideways only (accent marks, Hebrew points) |
| `inherited_fill` | an outline states no colour of its own |
| `unparseable_fill` | a colour the scan cannot read |
| `unnamed_ink` | in a press export, a colour the export has no ink for |
| `no_glyphs` | no letters on the page: nothing to do |

- The test document gave 12 pages drawn as letters, 2 kept for off-pen shapes and 10 with no
  letters, out of 24 [test:
  `the_fixture_export_draws_text_on_every_page_and_stays_under_the_glyph_budget`]. A page in two
  colours does not spoil the page beside it [test:
  `a_coloured_page_keeps_its_outlines_and_costs_no_other_page_the_text_path`].
- The off-pen rule came from a measurement: Latin text read back byte for byte, and 14 characters
  of pointed Hebrew came back in another order [note].
- The check reads the sideways offset only. A shape moved up or down alone passes it, and the
  layout's list holds no upward offset [code: `GlyphPlacement`, `glyphs_ride_the_pen`].
- Words read back by an outside tool, in order and the same number of times as in the text [test:
  `the_exported_pdf_reads_back_as_the_authors_words`; it stops early if that tool is absent and an
  environment setting says so].
- The same two pages drawn both ways, as letters and as Typst's outlines, differed in 3 and 2
  parts per thousand of their blurred pixels; the limit is 8 [test and note:
  `the_fixtures_words_render_through_their_font_as_their_own_outlines_and_poppler_is_silent`,
  `pubapp-harness/src/tests/acceptance_stage6iib.rs`; it needs Poppler, as the test above does].

**An added hyphen is lost from such a page, as the code reads.** The hyphen is a run of its own
with no cluster. A run with no words is left out of the list that is drawn again, and all outlines
of the page have been removed, so nothing draws it [code: `layer_spans` in `assembly.rs`,
`attribute` in `typst_adapter.rs`]. The comments and the commit that built it (41ca59c22) say such
hyphens do come through. No test and no ledger row about this was found (searched the ledger and
`pubapp-harness/src` for hyphen); it was not run.

**Faults:** P8-309, no text in the PDF at all (its row says closed 2026-11-12). P8-548, the fonts
were embedded as the wrong kind; found by Poppler's warning, now held by the two-way drawing test
above. P8-696, open per the sweep: where a column is cut inside a word the picture can miss the
hyphen, and words stood about 10 points from their unseen text (31 lines in 8 of 534 frames).

### The newer engine's PDF

It never had outlines to replace: it writes letters from the same placed shapes the window draws.
Each shape carries its cluster's letters. An added hyphen is drawn and marked as standing for no
text, so a copy from the PDF has no hyphen [test:
`publication_maps_a_generated_hyphen_to_no_additional_source`]. If the shapes do not cover the
text in order the export is refused, with "the glyphs do not map in order to the text" or "glyphs
do not cover the settled text" as its reason [code: `pdf_export.rs`].

## L145. What the author saw after one typed letter, before the answer

### The short answer

| | What was shown before the answer |
|---|---|
| Newer engine, paragraph of 4,096 scalars or fewer | the old page, unchanged |
| Newer engine, longer plain paragraph | the new page, set early by Typst itself |
| Newer engine, the provisional layout of `preview.rs` | nothing: no longer reached |
| Older, browser, Write view | a plain typing box; the old page beside it |
| Older, browser, Design view, first editor | a typing box laid over the page |
| Older, browser, Design view, caret editor | a guess drawn into the old line, or nothing new |
| Older, native window | no page picture until the new one came |

### Newer engine: the usual case

- The old page picture stays until the new page is drawn [test:
  `typing_refreshes_only_changed_pages_and_keeps_the_old_picture_until_replaced`]. If nothing new
  comes within a short fixed wait, a small mark shows that the frame is behind.
- While the reply is awaited the caret stays at its old place. From the reply until the new picture
  is up, that page shows no caret and takes no click.
- Further keys wait in order. A click, an arrow or Undo between them keeps its turn [test:
  `following_keys_stay_queued_until_taken_and_never_cross_undo`].

### Newer engine: the early page for a long paragraph

Built 2026-11-25 (commit fe0d2d229). It is not a guess of widths. Typst sets the edited part, with
the same fonts and the same rounding to whole units as the settled answer [code: `viewport_lines`
and `through_frame` in `incremental.rs`, `pixels_before_settlement` in `new_engine.rs`].

- **What was worked out.** Typst was given the paragraph from one line above the edited line down
  to past the end of that page. Lines above came from the kept measure, and so did every other
  paragraph. The frames of the text up to the last one on that page were filled, and the whole page
  was drawn. The last line of the piece was never used, since its break could change.
- **When.** Only if all of these held; otherwise the old page stayed:
  - the edited paragraph is longer than 4,096 scalars after the edit, and only it changed;
  - the edit lies in the lines on screen;
  - the letters are plain: ASCII, Latin letters with accents, curly quotes and the two dashes;
  - the paragraph has one set of marks, is not justified or hyphenated, and has no indent or
    alignment;
  - the line above starts after a space, and the paragraph was measured at one frame width;
  - the earlier placing had no refusal and was not a kept one from a save.
- The limit is exact: one letter typed into 4,096 gives an early page, and the delete back to 4,096
  does not [test: `typing_across_the_cutoff_matches_a_fresh_window_and_publication`].
- **How far from the settled answer.** None was allowed. Tests hold the early page equal to the
  settled page in every pixel, and the early lines equal to a fresh placing [tests:
  `a_visible_edit_reuses_a_later_native_frame_with_the_same_caret_and_diary`,
  `following_keys_reach_the_journal_and_page_before_the_batch_settles` in `route_census.rs`;
  `a_distant_typst_marker_moving_after_an_edit_invalidates_suffix_reuse` in
  `verity-layout/tests/incremental_pour.rs`].
- **If they differed.** The two page pictures are compared. If not equal, the settled one takes the
  place of the early one, and nothing is said [code: `apply_typing`]. No test makes them differ,
  and no note of a difference was found.
- The caret is not shown on an early page: its place waits for the settled answer [test:
  `a_typed_page_can_present_while_the_settled_geometry_is_withheld`].
- Type smaller than 6 screen pixels to the em at the zoom in use gets no early page; the finished
  old page stays [test: `tiny_type_keeps_the_finished_page_until_the_batch_settles`].

### Newer engine: the provisional layout of one region (`preview.rs`)

Door card 3 names this. At this commit the program never reaches it. The one route that asks for
it is taken only when the session has no Typst composer, and then it stops before asking. This was
so from commits e8cfec3b6 and 28c231951 (2026-11-23 and 24); it was built 2026-11-19 (270eac306)
[code: `place_by_route`, `place_uncalibrated_or_legacy`, `shape_text_frame`; notes: the log]. Its
own tests still run.

- **From what it was worked out.** A region is a frame, a range of text and a strip of the frame's
  height. Typst set only that range, with its marks, in a box as wide as the frame and as high as
  the strip. Same composer, same fonts, same widths as the settled answer; what it lacked was the
  text around it. Shapes outside the strip were left out and counted [test:
  `preview_composes_only_the_marked_stretch_at_its_frames_strip`].
- **How the window used it.** Only for a text of at most 128 scalars, in one frame, in one look,
  on one line. The region was the whole text and the whole frame, so both runs got the same
  question. The window's own comment says so.
- **How far it could stand from the settled answer.** It was measured as counts of shapes kept,
  removed and added at exactly the same place, font and size, never as a distance. The one
  recorded difference is a whole line: the range "First" alone was set in a low frame, while in the
  full text Typst moved the paragraph to the next frame, so every one of its shapes was removed
  and none kept [test: `confirmation_counts_glyphs_removed_by_typsts_paragraph_rules`].
- **What the author saw if they differed.** The page was not redrawn for it. The check ran behind,
  and only its result was told, in the inspector: "Typing check of showing N: differed from the
  preview, N glyph places removed and N added. Previews while typing are off for the rest of this
  session." [code: `typst_confirmation.rs`]. A save set such a text again and kept the settled
  form [code: `page_diaries`].

### Older system: browser window

**Two editors in the Design view.** The caret editor was off unless the operator set
PUBAPP_CARET_EDITOR at start, and setting it to nothing also turned it on [code: `lib.rs`; note:
`BENCH.md`].

- **First editor (the usual one).** The block's drawn letters were hidden and a typing box was laid
  over them, in the drawn font, size and colour. The browser broke its lines with its own widths.
  So the author saw the new letter at once, in lines the engine had not made: without its
  justifying, letter spacing or hyphens. The rest of the page stayed old until the answer. Closing
  the box brought the engine's lines back [code: `seatCanvasEditor`, `closeCanvasEditor`].
- **Write view.** The same kind of box for each block, with the old page beside it and a line of
  words saying which state that page was made for [code: `write.js`; note: P8-478].
- **Caret editor.** The drawn page stayed visible and the window drew the letter itself [code:
  `patchRunOptimistically`, `applyOptimisticKeystroke`].
  - *From what.* The letter was put into the drawn run that held the place. Runs of the same block
    touching it on the right slid along. Nothing else moved, and no line was broken again.
  - *With which width.* The browser's own measure of the typed letters in that font, a double in
    pixels, times the stretch the window already used to fit that run to the engine's width.
  - *When.* Only for letters added, never for a delete or a replacement. Only if the growth plus
    15 per cent fitted before the next thing on the line and before the page's furthest line end.
    Only while the letters typed, each measured plus 15 per cent, still fitted the room left on
    the paragraph's last line. The server also sent a count, that room divided by 1.2 em a letter;
    past it the window went on by its own measure and counted those guesses apart. Otherwise
    nothing new was shown until the answer, which was then asked for at once. On a full justified
    line it refused every time, 43 of 43 [note].
  - The server's count was not safe by itself: the widest letter of the body font was 6.272 em. The
    window therefore also spent the real width of each letter [note: `projection.js`].

**How far the guess could stand from the answer.**

- The browser's widths against the engine's, run by run on one live page: 0.45 per cent off in the
  middle case, 4.6 per cent at the 95th in 100, 6.2 per cent at worst, because the engine's runs
  hold letter spacing and justifying [note: `advancePt` in `paint.js`].
- In units: **not found**. No test or note gives a distance on a page. Searched `paint.js`,
  `projection.js`, `BENCH.md`, the ledger, and `OLD_OPTIMISTIC_DRAWING_SURVEY_2026-11-17.md`
  (outside the repository), which repeats the same percentages.
- In lines: the caret editor never changed a line break, so any line the answer broke otherwise
  was wrong until then. How many lines the first editor's box could differ by was **not found**
  (same places).

**What the author saw when they differed.** The rows of the page that had changed were drawn again
from the answer, letters and caret together. Nothing was said. Until then the status read as
behind, not as current. Counters noted each guess as confirmed, patched or reverted [code:
`design.js`]. In the first editor the difference showed only on closing the box.

**Faults of the guess:**

1. **A line ran off the page.** With nothing to its right, a line had no bound, so the guess never
   refused, no new page was asked for, and the line never broke: "the lines were pushed way off the
   format". Mended 2026-08-25 (commit 1239ec085) with the page's furthest line end as the bound.
   Found by a person; now held by `caret editor: the optimistic patch plans a target, a sliding
   chain, and a growth budget` [note; test]. No ledger row was found.
2. **The guess stopped itself.** Asking early for the next page happened once in a session and
   never again, because a flag was not cleared [note: `BENCH.md`]. No test was found.
3. **P8-318** (its row says closed 2026-08-23; the sweep still lists it, with closure signals;
   corrected 2026-12-10 by cross-check). After each key the window sent its
   caret with an old revision, was refused, and drew everything again (door card 4).
4. **P8-382**: a comment said one place skipped the wait; three did. Not in the open section per
   the sweep. Held by `projection: skipAbsorption reaches composeAfterKeystroke from exactly its
   known call sites` [test].
5. The comparison of widths, the server's count and the spending of it have no test of their own
   (searched `harness.test.mjs`, `browser_behaviour.mjs` and the Rust tests); the server's count is
   only checked to be present, in `the_one_door_keystroke_embeds_the_compose_in_the_ack`, which is
   archived and ignored.

### Older system: native window

After an accepted key all held page pictures and all letter places were dropped, so each page was
an empty pending page with no caret until its new picture came. No guess was drawn [code: the
`Editing` step in `model.rs`, `answer` in `edit.rs`; test:
`native_worker_selection_type_backspace_history_and_save_share_the_authored_owner`]. A refused key
also dropped the keys typed after it, and said how many [code: `edit.rs`; test:
`refused_input_discloses_cancelled_later_input_and_refuses_the_first_close`].
