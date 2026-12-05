# Lesson card I: text, styles and roles as stored

Date: 2026-12-04

Seer card for the Verity rebuild, Document part. Facts only; no design advice.

- Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
  `a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there.

This card holds no old code.

## What I read

- Older system (`pubapp-*`):
  - `pubapp-doc/src/model.rs` (`Story`, `Publication`), `pubapp-doc/src/model/style.rs`
    (`Style`), `pubapp-doc/src/model/publication_read.rs` (`resolved`, `chain_type`,
    `chain_flow`, `resolved_run_type`).
  - `pubapp-vocabulary/src/content.rs` (`ContentBlock`, `BlockKind`, `InlineKind`),
    `pubapp-vocabulary/src/typography.rs` (`TypeOverride`), `pubapp-vocabulary/src/spans.rs`
    (`TextSpan`, `check`, `with_run`, `with_layered_run`, `spliced`, `split`).
  - `pubapp-doc/src/mark.rs`, `pubapp-doc/src/mark/anchor.rs` (apparatus marks).
  - Commands: `set_block_text.rs`, `edit_block_text.rs`, `delete_block.rs`,
    `declare_style.rs`, `delete_style.rs`, `link_figure_caption.rs` under
    `pubapp-doc/src/command/commands/`; `command/mod.rs`, `command/errors.rs`,
    `command/service.rs`, `command/validate.rs`.
  - Restore: `pubapp-doc/src/kinds/stories.rs`, `pubapp-doc/src/kinds/styles.rs`.
  - `pubapp-doc/src/project.rs` (run style resolution), `pubapp-harness/src/routes/edit.rs`
    (the `format` edit), `pubapp-import/src/idml/apply.rs` (block creation on import),
    `pubapp-harness/web/find.js` (offset conversion comment).
  - Tests: `pubapp-doc/tests/uses.rs`, `styles_family.rs`, `history.rs`, `persistence.rs`,
    `model.rs`, `type_resolver.rs`; the unit tests inside `spans.rs` and `anchor.rs`.
- Newer engine (`verity-*`):
  - `verity-engine/src/docket_text.rs` (`DocketText`, `TextMarks`, `MarkedText`, `MarkKind`,
    `MarkValue`, `Paragraph`), `verity-engine/src/chains.rs` (`HeldText`),
    `verity-engine/src/action.rs` (text actions), `verity-layout/src/recorded.rs` (header).
  - Tests: `verity-engine/tests/docket_text.rs`.
- Notes: `PUBAPP_OPEN_FINDINGS.md` (rows P8-190, P8-228, P8-233, P8-269, P8-272, P8-415,
  P8-449, P8-462, P8-464, P8-468, P8-614), `PUBAPP_LEDGERS.md` (DC-120, DC-163, DC-164, the
  v58 schema row), commit subjects of `a934f718a` and `0386045f5`.
- Searches: `git grep` at HEAD over `verity-engine/src`, `verity-journal/src`,
  `verity-package/src`, `verity-layout/src`, `verity-shell/src` for style types and
  `based_on`; over `pubapp-doc/tests` and `pubapp-harness` for style loop tests; over the
  ledger for span, override, style, cycle, mark and offset rows.
- Not read: worktrees, other branches, `verity-rebuild`.

Sources: [code] read from source; [test] read from a test; [note] a comment, document, ledger
row or commit message. "Older" means the `pubapp-*` system; "newer" means the `verity-*`
engine.

## L53. How the flowing text was held, and how a place in it was named

### Older system

- Old words: a "story" is the text that flows through a "chain" of frames; a "block" is one
  paragraph (or heading, list item, table cell, figure) of it. [code]
- Held as one string per block: a story holds an ordered list of `ContentBlock`, and each
  block holds its own text as one string, plus its own run list (`spans`). [code]
- A place is a count of UTF-8 bytes from the start of the block's text. Span ends, mark
  anchors and splice ranges are all byte counts, and every edge must fall on a character
  boundary or it is refused (`SpanError::NotOnCharBoundary`, `SpliceNotOnCharBoundary`,
  `MarkNotOnABoundary`). [code]
- The browser counts in UTF-16 units and converts to bytes when it posts, through a helper
  named `utf16ToByte` in the caret machinery. [note: comment in `pubapp-harness/web/find.js`]
- Three kinds of named place, each moved by its own rule across a splice, deliberately not
  one function [note: `mark/anchor.rs` header]:
  - A run (span): a byte range; see L54 for the five cases. [code]
  - The selection cursor: ephemeral, moved by `remap_splice`, and allowed to clamp. [note]
  - An apparatus mark (note anchor, index term, link; old word "mark", meaning a named
    point or passage in text, not a format): kept in one document-wide collection keyed by
    story, block and byte. [code]
- What a splice does to a mark anchor (`mark::spliced`) [code, test in `anchor.rs`]:
  - Before the splice: stays. After it: moves by the size difference.
  - Strictly inside the deleted text: destroyed, never clamped
    (`a_mark_inside_a_splice_is_destroyed_rather_than_clamped`).
  - Text typed exactly at the anchor: the mark moves past the typed text
    (`an_insertion_at_the_anchor_moves_the_mark_past_it`).
  - A deletion starting exactly at the anchor: the mark stays alive at that byte
    (`a_deletion_beginning_at_the_anchor_leaves_the_mark_alive`).
  - Near the largest offset the shift stopped at the limit
    (`an_anchor_shifted_past_the_largest_offset_stops_there`). [test]
  - A mark with an extent (index passage, link): both ends follow; if either dies the whole
    mark dies. [note: `PUBAPP_LEDGERS.md` v58 schema row]
- A destroyed mark comes back only through undo: the inverse of a text edit is a
  whole-text `SetBlockText` carrying the prior text, prior runs and prior mark list
  ("A destroyed mark rides home on the command that destroyed it", DC-120). [code, note]
- Deleting a whole block clears that block's marks; undo returns them with the block.
  [code: `delete_block.rs`; test `a_mark_on_a_deleted_block_comes_back_with_the_block` in
  `pubapp-doc/tests/history.rs`]
- Paste: no paste door that carries runs or marks was found in the older system. Searched
  `pubapp-harness/src/routes`, `pubapp-doc/src/command`, `pubapp-harness/web/engine.js` and
  `p6.js` for "paste". Text arrives through a splice (`EditBlockText`) as a plain string, and
  replacement text takes no formatting. [code]
- Faults:
  - A mark left pointing past the end of its block after a splice did not crash: the
    checkpoint reader refused it, so every later checkpoint was silently discarded and the
    document lived on journal replay. No ledger row found (searched the ledger for the test
    name, `splice_marks` and DC-120). Caught by
    `a_splice_leaves_no_mark_pointing_past_the_end_of_its_block`
    (`pubapp-doc/tests/persistence.rs`), which asserts the recovery report. [test, note]
  - P8-415 (closed 2026-09-11): formatting a range rebuilt the block with an empty mark list
    and discarded its marks. Caught by `a_range_can_be_given_a_face_and_carved_back`
    (`pubapp-harness/src/tests.rs`). [note]
  - P8-190 (closed 2026-08-16): the IDML import split paragraphs on U+2029, but InDesign
    writes `Br` elements, so 1,653 authored paragraphs arrived as 125 blocks with their text
    run together. Caught by
    `the_break_split_moves_the_book_and_leaves_the_catalogue_exactly_where_it_was`
    (`pubapp-import/src/idml/tests.rs`). [note]

### Newer engine

- Held as one string per chain: each chain's text is a `DocketText` (the words only) with a
  `TextMarks` beside it, kept together as a `MarkedText`; `HeldText` adds the id, docket,
  chain and a change count. Paragraphs are separated inside the one string by the line
  feed; U+2029 and the carriage return are refused, U+2028 and tab are taken. [code]
- A place is a count of Unicode scalar values (Rust chars) from nought; the end is a place.
  It may fall inside a letter a person sees (an accent after its letter, a joined emoji);
  stopping the caret there is marked as tech debt. [code, note]
- `DocketText` keeps its char count beside the string; finding the byte for a place walks
  the text from its start (marked as tech debt). [code, note]
- Actions name places the same way: `InsertText`, `InsertMarkedText`, `DeleteText`,
  `SetTextMark`, `ClearTextMark` carry a text id and char places or spans. [code]
- No named place that outlives edits (anchor, bookmark, note mark) was found in the newer
  engine. Searched `verity-engine/src` for anchor, bookmark, caret and cursor; only a caret
  comment in `distributor.rs` and the tech-debt note above. The only stored places are the
  spans of format marks (L54). [code]
- Delete hands back what it took as a `MarkedText` with its marks; a paste
  (`insert_marked`) puts letters in with their own marks only. [code; tests
  `pasted_letters_keep_their_own_marks_at_the_end`, `pasted_plain_letters_inside_bold_stay_plain`
  in `verity-engine/tests/docket_text.rs`]
- Faults: no ledger row on newer-engine text storage found (searched `PUBAPP_OPEN_FINDINGS.md`
  for MarkedText, docket text, TextMarks, insert_marked).

## L54. How a direct format was stored, and what edits did to it

### Older system

- Old words: "type override" (`TypeOverride`) is a direct format; a "span" or "run"
  (`TextSpan`) is a byte range of one block carrying an optional character style and an
  optional type override. [code]
- Two levels:
  - Whole paragraph: one optional `TypeOverride` on the block. [code]
  - Inside a paragraph: a list of ranges over the block's text, each carrying its formats;
    the list is sorted and non-overlapping, no nesting (bold inside italic is three flat
    runs), checked against the text by `spans::check`. An empty range is refused. [code]
  - An override that sets nothing is refused (`EmptyOverride`); a span carrying nothing is
    not refused by the type, only at the command door. [code, note]
- Axes a `TypeOverride` can hold: family, size, leading, first-line indent, tracking,
  justify, hyphenate, weight, slant, language. Each absent means "keep the resolved value".
  [code]
- Formatting gestures: `with_run` replaces the runs under the range (a character style
  names a whole posture); `with_layered_run` layers only the stated axes over each run it
  crosses, cutting at every existing edge. Stating neither clears the range. [code; tests
  `layering_a_weight_over_an_italic_run_leaves_it_italic`,
  `a_range_across_several_runs_layers_over_each_of_them`,
  `layering_nothing_clears_rather_than_doing_nothing` in `spans.rs`]
- A splice of bytes `from..to` replaced by new text (`spliced`) [code, test]:
  - Run before: untouched. Run after: shifted by the size difference.
  - Run wholly inside the deleted text: dropped, never kept as an empty run
    (`a_run_whose_text_is_gone_is_gone`).
  - Run reaching over one edge: clipped at that edge.
  - Run reaching over both edges: kept as one run (head plus tail).
  - Text typed exactly at a run's edge takes no formatting; text typed strictly inside a run
    keeps it (`text_added_at_an_edge_takes_no_formatting_and_text_added_inside_keeps_it`).
- A cut of one block into two (a figure put at the cursor, `split`): a run across the cut
  becomes two runs, one in each half; undo restores the prior list whole rather than
  rejoining, because two touching runs and one run hash differently. [code, note]
- Undo of any text edit restores the prior run list whole (`SetBlockText` carries text,
  runs and marks). [code]
- Paste: no door carrying runs found (see L53); pasted text is a splice and takes none.
- Faults that lost a format:
  - P8-269 (closed 2026-08-15): undoing `DeleteBlock` dropped the block's runs and its type
    override, because the inverse named six fields. Caught by the census row
    "DeleteBlock (carrying runs and an override)" driven by
    `undo_restores_the_state_hash_for_every_command` (`pubapp-doc/tests/history.rs`). [note]
  - P8-272 (closed 2026-08-15): putting a figure at a cursor split the block and dropped
    both halves' runs and override on the forward gesture. Caught by
    `a_cursor_split_gives_each_half_its_type_and_divides_the_run_it_lands_in`
    (`pubapp-doc/tests/model.rs`). [note]
  - No row id given: editing a block's text rebuilt the block and dropped its override, so
    "a block set at 14pt returned to its story's size". Fixed by carrying it across the
    rebuild. [note: comments in `set_block_text.rs` and `edit_block_text.rs`]
  - P8-228 and P8-233 (closed 2026-08-15): a block's override, then its runs, reached the
    page source but not the composition identity, so the cache served the page from before
    the format. P8-233 caught by
    `styling_a_run_moves_the_composition_and_the_identity_it_is_cached_under`
    (`pubapp-validation/tests/determinism.rs`). [note]
- Doubled a format: not found in the ledger (searched rows for span, override, run).
  P8-468 (closed 2026-09-17) looked like it but found "No run is dropped": a divergence
  report compared run lists by object identity in `pubapp-harness/web/p6.js`. [note]
- Left a format on no text: the arithmetic forbids it (runs inside a deletion are dropped,
  empty runs refused at construction and restore). No fault found. [code]

### Newer engine

- Old words: a "mark" (`MarkValue` of a `MarkKind`) is a direct format; "span" is a char
  range. [code]
- Stored as ranges over the text, one list per kind, in one normal form: no empty range,
  ranges of one kind never overlap, touching equal ranges are joined, stored in kind order
  then start order. Runs (`Run`) are worked out from the ranges on demand, not stored. [code]
- Kinds: font, size, bold, italic, colour (a name or a swatch id), paragraph (header or
  body), letter spacing, word spacing, widening, adjustment, line start, ligatures,
  justified, start indent, end indent, first-line offset. A mark set off differs from no
  mark. [code]
- Typing (`MarkedText::insert`): new letters take the marks of the letter just before; at
  place nought, of the letter after; in empty text, none. The comment says this rule "has
  not yet been ruled on by the owner". [code, note; tests
  `typing_at_the_end_of_bold_goes_on_in_bold`, `typing_after_plain_before_bold_is_plain`,
  `typing_at_nought_takes_the_marks_of_the_letter_after`]
- Deleting: marks inside go with the deleted letters (handed back), marks reaching in
  shrink, marks after move back; equal marks either side of the gap join into one. [code;
  tests `a_mark_inside_a_deletion_goes_with_it`, `marks_alike_either_side_of_a_deletion_join`]
- Paste: the pasted letters keep only their own marks; a mark reaching over the place is cut
  round them unless they hold the same value. [code; test
  `pasted_bold_letters_inside_bold_join_it`]
- Paragraph settings (justified, indents) are re-aimed when a line feed is typed or
  deleted so they follow the paragraph. [code; test
  `paragraph_settings_follow_typed_splits_and_joins`; note: commit `0386045f5`]
- Faults that lost, doubled or stranded a format: no ledger row found (searched as in L53).

## L55. Styles

### Older system

- A `Style` holds: a label; an optional `TypeOverride` (the ten axes in L54); an optional
  fill colour as a swatch id; an optional paragraph flow (space before and after, keep with
  next, keep together, widows, orphans, break before); an optional basis (`based_on`); an
  optional inline kind. [code]
- Styles are kept by id in the publication; the label is separate. Blocks and runs name a
  style by id. [code]
- One style type serves both paragraph and character use: a block wears one through its
  `style_id`; a run wears one through its optional style. [code]
- Based on: one basis per style, a reference read at resolution. Depth: no limit found; the
  walk ends at a style with no basis, a missing style, or a repeat. [code]
- Loops refused at declaration: `StyleBasedOnItself` (tested in
  `every_style_refusal_leaves_the_document_exactly_as_it_was`,
  `pubapp-doc/tests/styles_family.rs`), `StyleBasisMissing`, `StyleBasisCycle`. No test
  that drives `StyleBasisCycle` through a longer loop was found (grep of `pubapp-doc/tests`
  and `pubapp-harness`). [code, test]
- Loops refused at restore (`StyleBasisLoops`, `StyleBasisMissing` in `kinds/styles.rs`);
  the missing-basis case is tested by
  `a_checkpoint_whose_style_names_a_missing_basis_is_refused_by_the_reader`
  (`pubapp-doc/tests/uses.rs`); the loop case appears only in refusal rosters. [code, test]
- The resolvers still carry a visited set, "because a hang is a worse failure". [note]
- Which wins:
  - A block's own override is the whole answer over its style chain, not a blend. [code;
    test `a_block_takes_its_styles_type_and_its_own_override_still_wins` in
    `pubapp-doc/tests/model.rs`]
  - Inside the style chain each axis takes the nearest stated value. [code]
  - A run's own override is the whole answer over its character style; a run's character
    style speaks with no block or story fallthrough. [code: `project.rs`,
    `resolved_run_type`]
  - The answer is then cut to the axes the block kind or a run can carry. [code]
- Faults on precedence and style contents:
  - P8-614 (closed 2026-10-03): the cascade dropped a style's weight, slant and language for
    every kind and run. Caught by `a_styles_weight_and_slant_reach_the_page` and
    `a_styles_language_reaches_the_page` (`pubapp-doc/tests/type_resolver.rs`). [note]
  - P8-449 (closed 2026-10-03): a size override on a heading lost to the heading's show
    rule. Held by `a_headings_authored_size_and_weight_win_over_its_rank`
    (`pubapp-doc/tests/type_resolver.rs`). [note, test]
  - P8-464: a style published to a library lost its weight, slant, language and inline
    kind. [note; row is in the ledger's section 5]
- Rename: no command changes a style's id; changing a label is a whole re-declaration
  (`DeclareStyle`) under the same id, so text naming the id is untouched. [code]
- Delete (`DeleteStyle`):
  - Refused while any block wears the style (`StyleIsReferenced`) or any style is based on
    it (`StyleIsABasis`). [code; tests
    `a_block_wearing_a_paragraph_style_holds_the_style_until_the_block_is_gone`,
    `a_style_based_on_another_holds_its_basis_until_the_basis_is_cleared`, `uses.rs`]
  - Its check walks block styles and bases only, not runs. `SetBlockText` checks a run's
    range and not that its style is declared; the `format` edit route does check it. The
    resolver stops quietly at a missing style id. Read from code only; no test or ledger row
    found on a run left naming a deleted style. [code]
  - Undo returns the style whole through `DeclareStyle`. [code]
  - A checkpoint whose block names an undeclared style is refused
    (`a_checkpoint_whose_block_wears_an_undeclared_style_is_refused_by_the_reader`). [test]
- What text is, apart from its style:
  - A block carries its role as `BlockKind` beside its style id: title, section,
    subsection, paragraph, pull quote, aside, figure, table (a typed grid), list item, table
    cell. Retyping and re-styling are separate commands. [code]
  - There is no caption kind: a caption is a separate block linked to its figure by
    `LinkFigureCaption`. [code, note]
  - A run's role (emphasis, strong, citation, code) is the `inline_kind` field of the style
    it wears, never read from a name; it never implies typography (DC-163). A link is an
    apparatus mark, not a style field (DC-164). [code, note]
  - P8-462 (closed 2026-09-16): blocks whose runs all stated a kind were still reported as
    having no inline semantics. Held by
    `a_block_whose_every_run_states_a_kind_is_not_warned_as_unavailable`. [note]
  - The IDML import makes every paragraph a `Paragraph` block wearing style "body" with no
    runs; it does not read a role from the source style's name. [code]

### Newer engine

- Styles: not found. Searched `verity-engine/src`, `verity-journal/src`,
  `verity-package/src`, `verity-layout/src` and `verity-shell/src` for style types,
  paragraph or character style and `based_on`. So based-on, loops, precedence, rename and
  delete: not found.
- Role: a format mark of kind `Paragraph` says header or body for a span of letters, apart
  from any style; the comment marks as tech debt that it may sit on any span rather than
  whole paragraphs. [code, note]
