# Lesson card, placement 2: placing again, and kept answers

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed. Nothing was built or run.

This card holds no old code.

## What I read

- Newer engine: `verity-layout/src/incremental.rs`, `pour.rs`, `tests/incremental_pour.rs`,
  `tests/cache_eviction.rs`, `examples/pour_edits.rs`; `verity-view/src/difference.rs`, `view.rs`,
  `tests/view.rs`; `verity-engine/src/chains.rs` (change count); `verity-journal/src/journal.rs`
  (undo); `verity-fonts/src/widths.rs`; in `verity-shell/src/native`: `new_engine.rs`,
  `showing.rs`, `poured.rs`, `tables.rs`, `saved_pour.rs`, `model.rs`, `view.rs`, `words.rs`,
  `pictures.rs`, `page_text.rs`, `source_import.rs`, `route_census.rs`, `worker.rs`,
  `typst_confirmation.rs`.
- Older system, server: `pubapp-doc/src/command/mod.rs`, `command/service.rs`, `cache.rs`,
  `pagination.rs`, `apparatus/numbering.rs`, `model/publication_read.rs`;
  `pubapp-vocabulary/src/request.rs`; `pubapp-validation/src/fragment_cache.rs`,
  `typst_adapter.rs`, `rebreak.rs`, `emit.rs`; `pubapp-harness/src/coordinator.rs`, `state.rs`,
  `derivatives.rs`, `derivative_store.rs`, `core/picture.rs`, `core/edit.rs`, `routes/package.rs`,
  `wire.rs`.
- Older system, browser window (`pubapp-harness/web`): `p6.js`, `projection.js`, `paint.js`,
  `virtual-pages.js`, `workspaces/design.js`, `harness.test.mjs`; and
  `tools/browser_behaviour.mjs`.
- Older tests: `pubapp-doc/tests/cache.rs`, `incremental_layout.rs`, `model.rs`, `layers.rs`,
  `layers_containers.rs`, `styles_family.rs`, `calendar_family.rs`, `multipage_fixture.rs`,
  `pins.rs`; `pubapp-validation/tests/thread_cache_inputs.rs`, `table_cache_currency.rs`,
  `determinism.rs`, `break_before.rs`; tests inside `pubapp-validation/src` and
  `pubapp-harness/src`.
- Notes: `PUBAPP_OPEN_FINDINGS.md`; `archive/PUBAPP_WIRE_LATENCY.md`, `PUBAPP_PHASE7_CACHE.md`,
  `BENCH_PAST_OPTIMISATIONS.md`, `PUBAPP_AUDIT_CORRECTION_RECORD.md`; `tools/BENCH.md`;
  `VERIFY.bat`; `tools/archived_door_tests.txt`; the commit messages named below; the saved ledger
  sweep.
- Outside the repository, folder `verity-audit-reports\simplicity-audit`:
  `VERITY_TYPST_INCREMENTAL_LAYOUT_REVIEW_2026-11-25.md`,
  `VERITY_TYPST_INCREMENTAL_LAYOUT_CLAUDE_RESPONSE_2026-11-25.md`,
  `VERITY_ENGINE_COMPOSER_SLICE3_BUILD_REPORT_2026-11-23.md`,
  `VERITY_FIRST_FIT_BOUNDARY_COMPARISON_2026-11-25.md` (in part), `PAGE_UNITS_DESIGN.md` and
  `OLD_OPTIMISTIC_DRAWING_SURVEY_2026-11-17.md` (by search).
- Earlier cards: Text 6 (L147, L148), door 4 (L97 to L99), E, I, K, Shape 1, Shape 5.

Sources: [code] read from source; [test] read from a test; [note] read from a comment, document,
ledger row or commit message. Ledger status is the saved sweep's. A row the sweep does not list is
given with what its own text says.

**Which tests still run.** The gate stopped running the browser window's tests on 2026-11-15 and
the web door's Rust tests on 2026-11-16 [note: `VERIFY.bat`]. Below, "(archived)" marks a test
that is kept but no longer run by the gate.

Old words, each given once:
- "chain": a text's list of linked frames. "Placing" (newer, `Placing`): the lines of one whole
  chain in its frames. "Showing" (newer, `Showing`): one finished value the window draws from.
- "Checked path" (newer): paragraphs set by Typst, then put into frames by the old engine. "Simple
  placer" (newer): the old engine's own line breaker, without Typst. Text 6 tells when each was
  used.
- "Fragment" (older): one kept finished page of a plain text, or one kept linked frame. "Plain
  flow" (older): a text that fills whole pages. "Envelope" (older browser window): one finished
  layout, held with the name it was asked under. "Furniture": a parent page's shapes.
- "Warm": placed with kept answers in hand. "Cold": placed with none.

## L156. After one typed letter, what was placed again

### Newer engine

**Between texts.** Only the chains named by the comparison of two views were placed again (L159).
One letter in one of two chains placed 1 chain; the other kept the very same placing in memory.
Test: `only_the_touched_chain_is_placed_again_and_the_rest_are_shared` [test].

**Inside one text: yes, much was kept**, on the checked path. The steps were [code:
`IncrementalPour`]:
1. The new text was cut into paragraphs. Equal paragraphs were counted from the front and from the
   back. Equal meant the same words and marks, the same paragraph end and its marks, and the same
   default look.
2. Frames before the edited paragraph kept their lines. So did the lines above that paragraph in
   its own frame. The work began at the first line of the edited paragraph. It began earlier if a
   changed frame had been tried by an earlier paragraph, or if the old placing had stopped before
   that point.
3. The edited paragraph was set again, whole, at each width it met. Paragraphs after it were put
   into frames again line by line, but their set lines came from what was kept.
4. The work ended early at a match. Without a match it ended at the end of the text or of the last
   frame.

**What a match compared.** The walk had to be at the top of a frame, in a paragraph after the edit
that was itself unchanged. That frame and all later ones had to be unchanged in identity and
rectangle. Then the line about to land had to start at the same place as the old first line of
that frame, and be the very same line object in memory. A comment says equal places alone are not
proof. If all held, the later frames were copied, with their letter places and paragraph numbers
moved along. It compared lines, not pages. It did not compare at all when the old placing had
ended in a refusal [code, note].

**When less was kept.**
- A missing font: the whole text was set and placed again (Text 6, L148).
- The simple placer kept no lines. It kept whole frames ahead of the frame that held the last
  forced line end before the edit, then placed to the end of the chain, with no early stop [code:
  `prefix_before_edit`]. In a test of 4 edits to linked frames it kept 1, 1, 0 and 0 frames and
  placed all the others. Test:
  `incremental_typing_matches_whole_placement_after_linked_frame_edits` [test].

**What the page in view had to do with it.** In a paragraph of more than 4,096 letters the edit
could be shown first. "Letters" here are Unicode scalar values, counted in the one paragraph after
the edit. The paragraph also had to be plain: not justified, not hyphenated, with no indent,
centring or right alignment, one look, plain Latin (placement card 4, L165; text card 5, L145). A
justified paragraph over 4,096 was set whole again for each letter (corrected 2026-12-10 by
cross-check: the first version left out these conditions). The early page was worked only to the
last frame of that text on the page being typed in, and it never replaced the kept answer. A helper
thread then settled the whole text [code: `through_frame`, `viewport_lines`, `display_typing`]. If
the new lines joined the old ones inside the lines in view, the rest of that paragraph's old lines
were used. So the page in view ended the early picture, not the placing.

**Counts.**
- 5 paragraphs in 5 frames, one letter typed in the second: 1 paragraph set again, 3 frames
  copied. A size mark on one letter of the third then set 1 paragraph again and copied 2 frames.
  Test: `matching_suffix_rebases_source_and_does_no_more_shaping` [test].
- The width of an unused last frame changed: 0 paragraphs set again. Test:
  `an_unused_or_unusable_different_width_keeps_the_original_paragraph_measure` [test].
- About 4,097 letters in one paragraph: fewer than 1,024 letters sent to Typst. Test:
  `viewport_edits_above_4096_reuse_only_a_matching_suffix` [test].
- One paragraph of 99,997 letters, as built on 2026-11-23: all 2,149 lines were set again for an
  edit at the start, the middle and a frame's edge [note, outside the repository:
  `VERITY_ENGINE_COMPOSER_SLICE3_BUILD_REPORT_2026-11-23.md`].
- The same text after setting in part came in: 25 of 36 hard edits were set in part and 11 whole;
  4 of 24 ordinary keys were whole [note, outside the repository:
  `VERITY_TYPST_INCREMENTAL_LAYOUT_CLAUDE_RESPONSE_2026-11-25.md`].
- The engine counted its own work in six numbers for each update: paragraphs set, letters sent for
  a part, width runs visited, lines placed, frames walked, frames copied [code: `PourWork`]. The
  window threw these away [code: `PourComposers::place`].

**Drawn pages after a letter.** Only pages whose content differed were marked to be drawn again.
The old picture stayed up until the new one came. Test:
`typing_refreshes_only_changed_pages_and_keeps_the_old_picture_until_replaced`, where an edit on
the second page marked that page alone [test].

### Older system

Text 6 (L148) gives this in full. In short:
- **Plain flow:** every page, each time, to the end of the text. Nothing kept could answer part of
  it (P8-311; its row says acceptable debt, 2026-08-22, and the sweep lists it). Typst's own memory
  saved most of the setting [note].
- **The short cut for one letter:** the edited paragraph was set alone. If its shape was the same,
  only its own lines were replaced and nothing after it was touched. "Shape" meant the height,
  place and left edge of each line, and where the paragraph's first line stood [code:
  `ParagraphExtent`, `decide`]. The whole text was then composed behind it and the two were
  compared to a hundredth of a point [code, note].
- **Linked frames:** frames before the edit came from the kept frames. After it, frames were
  composed one by one until a frame began at the same letter with the same words as before. Tests:
  `an_all_prose_late_edit_still_reuses_an_earlier_frame`,
  `an_early_identity_edit_recomposes_until_the_typst_cursor_converges` [test].

**What it compared: not pages, while placing.** Pages were compared only afterwards, to save
sending and drawing: a page's text runs were left out of a reply when the window still held runs
with the same fingerprint [code: `runs_digest`].

**How many pages moved** [note: `PUBAPP_WIRE_LATENCY.md` section 9]. 200 letters were typed at
each of four places in a 93-page book, and all 93 pages were composed each time:
- head of the text: 199 letters stayed on one page; the widest change reached 5 pages;
- top of page 23, no spare room: 199; the widest reached 70 pages, to the last;
- top of page 44, no spare room: 199; the widest reached 1 page;
- top of page 8: 200 of 200 stayed on the page.

When a paragraph did gain a line, a magazine of 23 pages changed on 1 to 3 pages. A book of 107
pages changed on 14, 1, 1, 23, 5 and 31 [note: `tools/BENCH.md`, commit 6648683c4].

**A lesson drawn and then withdrawn.** "1 to 3 pages" was first written as a general bound. It
came from the magazine's own pictures and asides, which soak up a gained line [note:
`BENCH_PAST_OPTIMISATIONS.md`].

**How much was asked for.** The browser window asked for every page, except in its writing view,
which asked for one [code: `pagesForWorkspace`].

## L157. Every kept answer

Door card 4 gave two keys. **Neither was the whole of the key.**
- Newer engine: the fonts, the default look, the language and the settings were also inputs. They
  were held to be fixed and were not in that key.
- Older system: the statement "nothing moved" acted on one part of a name with three parts
  (corrected 2026-12-10 by cross-check; the first version said five, the count of an earlier state).

Text 6 (L147) lists the inputs of the line-setting keys one by one. They are named here only where
this question needs them.

### Newer engine

In memory only, unless said.

1. **A whole text's placing, in a showing.** Key: the text's id, the text's change count, and
   every frame's id and rectangle in order. Not in the key: the fonts, the default look, the
   placer's rules, and which path placed it [code: `PlacedFrom`]. Limit: one for each chain of the
   showing. No limit in bytes; a placing went when no showing held it.
2. **A text's last placing with its set lines** (`IncrementalPour`). Key: font set, font bytes and
   numbers, language, justifying, hyphenation, paragraphs with their marks and default look,
   widths, frames (Text 6, L147, item 3). Limit: 64 chains, then all thrown out at once.
3. **Ready font sets.** Limit 64, then all thrown out at once (Text 6, item 2). Tables had a store
   of their own with the same limit.
4. **Typst's own memory.** Emptied by age after each batch of work (Text 6, item 1).
5. **A table as laid out.** Key: the whole authored table, compared by value, and its page's width
   and height [code: `TableComposers::show`]. Not in the key: the fonts and the default look.
   Limit: the tables of the showing.
6. **A recorded placing that the author chose to keep** (from a saved publication). One decoded
   record was held. Its key was the stored bytes, as one object in memory. Each chain in it had a
   fingerprint over the words with their marks, the text's id, and every frame's id and rectangle.
   If that did not match, the record was passed over and the text was placed afresh [code:
   `SnapshotCache`, `input` in `saved_pour.rs`].
7. **The words at each frame's hand-over,** for the inspector. Key: the two frames' ids. The whole
   store was dropped when the showing's count changed [code: `PageTextRecords`].
8. **A drawn page in the window.** Key: the page's place in the order. Held with it: the scale,
   the pixel size, and whether it was a preview. No stamp and no page id [code: `Held`]. It was
   kept right by being dropped or marked (L159), not by its key. A request for a drawing carried a
   count, so a late answer was not taken. Test: `a_page_drawn_for_an_older_showing_is_not_taken`
   [test]. Limit: 48 times 1,048,576 pixels for all pages and 16 times 1,048,576 for one. Pages
   nearest the view were kept first [code: `view.rs`].
9. **A letter's small picture.** Key: the font file's fingerprint, the font's number in the file,
   the shape's number, the variation settings, the widening, the exact size in pixels, and the
   quarter pixel it starts on, across and down. Limit: 4,096 pictures or 16 times 1,048,576 bytes,
   then all thrown out at once [code: `LetterKey`, `PictureStore`].
10. **A letter's outline.** Key: the font's name as the text gives it, the style, and the
    character (or the letters joined). No fingerprint of the font file. No limit [code:
    `OutlineStore`].
11. **Letter widths, font files, and which font answers a name.** Keys: the file's path with the
    font's number; the path; the lowered name with the style. Refusals were kept too. No limit. A
    file was read once and its bytes were held, "even if the file on the disk changes afterwards"
    [note: `widths.rs`].
12. **A swatch's screen colour.** Key: the colour profile's fingerprint and three channel values.
    "Not found" was kept too. No limit [code: `ScreenColours`].
13. **Opened pictures.** Key: the picture file's fingerprint and how its colours were read. Limit:
    128 times 1,048,576 bytes for pictures and 32 times for masks. The one drawn longest ago went
    first. One larger than the limit was kept alone [code: `Decoded`].
14. **Small previews of pictures, in memory and on disk.** Key: the picture file's fingerprint,
    inside a folder named for the version of the preview recipe. Limit: 24 in each. On disk the
    oldest file went. In memory the one with the lowest fingerprint went, whatever its age. A file
    over 2 times 1,048,576 bytes was not used. Each file carried a fingerprint of its own
    contents, checked on reading [code: `LocalPreviews`].

Placing kept nothing on disk as a kept answer. The page record beside a save (cards L and P) was
compared on opening. It was used as an answer in three places (corrected 2026-12-10 by cross-check;
the first version named only the first) [code]:
- through item 6, once the author had chosen to keep it;
- on opening, before any choice. If a place, font or line of text set by the pour (the checked path)
  differed, the saved placing was rebuilt and shown, and the author was then asked
  (`Snapshot::changed`, `package`);
- when the command that writes a PDF from a saved file ran. It made the same comparison, asked
  nothing, and wrote the saved placing. If that could not be rebuilt it stopped, with "The saved
  placement cannot be exported faithfully." and the reason (`export_pdf_as`).

### Older system

1. **Finished pages and linked frames** (`FragmentCache`). One store in memory of 64 entries, the
   least recently used out first; never a byte limit.
   - *A page of plain flow.* Key: engine identity (Typst's version, a fingerprint of the font set,
     the version of the written-out source, the version of the reading-back); the input identity,
     which covers the whole text; the order of all pages in the document; the page's number; the
     page's id [code: `fragment_lookup_key`]. Text 6 lists the parts of the input identity.
   - *A linked frame.* An address without the words, and a guard over the words (Text 6). The page
     order and the page's number were left out on purpose, so a page added elsewhere did not cost
     a frame [code: `thread_fragment_cache_address`].
   - The composer compared the input identity itself on each hit and did not trust the caller's
     key. Test: `the_fragment_cache_serves_identical_bytes_and_never_stale_ones` [test].
   - Tests that each input moves its key: `every_constituent_moves_the_fragment_key`,
     `every_constituent_moves_the_thread_fragment_key`,
     `a_thread_cache_address_excludes_content_and_placement_but_covers_layout_context` [test].
   - A saved what-if layout was never kept, since its pages had no identity. A full check stored
     its pages but was never answered from the store [note: `PUBAPP_PHASE7_CACHE.md`].
2. **The written-out source of the last composition** (one entry) and **Typst's own memory:** Text
   6, L147.
3. **The one-letter short cut's memory.** For each text and what-if layout: the last request, its
   layout, and for each paragraph a fingerprint of its words with its shape. No limit found [code:
   `FastMemory`].
4. **The last outcome of each line of work** (a "lane": text, what-if layout, purpose). It lived
   only while someone waited for it or work ran [code: `Lanes`; note: P8-156].
5. **The whole account of the document for the window** (one entry). Key: the document's
   fingerprint alone. Six parts outside that fingerprint (revision, picture status, save state,
   undo depth, redo depth, selection) were worked afresh over it each time [code:
   `p6_state_impl`].
6. **Layouts held by the browser window:** one quick and one fully checked. Key, three parts: the
   server's fingerprint of the document; the what-if layout; the layout revision (corrected
   2026-12-10 by cross-check) [code: `publicationKeyOf` in `state.js`; test: `B1b: a publication key
   has three parts, and two comments say so` (archived)]. P8-129 describes an earlier form with
   five. The text's id and a hash of the what-if layout's frame and type values were taken out
   later, since the fingerprint covers both [note: that test's comment]. The statement "nothing
   moved" left the layout revision alone and renamed the held layout (L159).
7. **Text runs of each page held by the browser window.** Key: the page's number and the server's
   fingerprint of the runs. The fingerprint left out one field on purpose, the runs' places in the
   written-out source, and the window dropped that field [code, note].
8. **Painted page rows on screen** (browser window). Key: a short hash of a shared part and the
   row's own part. Shared: swatches, gradients, text styles, style colours, selected shapes and
   frames, the overlap report, two view settings, the list of pages, whether a linked text
   overflowed, link lines, colour-plate preview. Own: page number, size, margins, text runs,
   pictures, overflow facts, and the shapes, frames and stacking order whose page number was this
   page's [code: `sharedPaintDigest`, `rowContentDigest`]. Zoom, spread view and mode rebuilt
   everything. Only rows near the view existed.
9. **Pages built for the native window** (`ScreenPages`): every page at once. Key: the document's
   revision. Let go when nothing was wanted [code: `worker.rs`; note]. The drawn pages were keyed
   as in item 8 of the newer engine (P8-747).
10. **Reduced pictures.**
    - Web door, in memory. Key: the picture's fingerprint and the width step. Limit 32 times
      1,048,576 bytes, least recently used out first [code].
    - Web door, on disk, only when a setting named a folder. Key: those two, the format, and a
      name for the recipe that made it. Limit 512 times 1,048,576 bytes. Contents were checked on
      reading. A file of another recipe was never used and was deleted when the store next opened.
      Test: `a_file_from_another_policy_is_never_served_and_is_swept` [code, test].
    - Native window, in memory. Key: the package file's path and the width step. Limit 64 times
      1,048,576 bytes, least recently used out first [code: `ScreenDerivatives`].

Export kept no drawn page: each export built every page [code: `built_export_union`]. A note says
the key made for all linked frames of a page covers text only, and that a complete key for a drawn
page would have to add the shapes and paint [note: `cache.rs`].

## L158. Faults where a kept answer outlived its inputs

Text 6 (L147) already gives these, and they are not told again: a frame's place in its chain (86
of 126 cases); the numbering of colour-marked styles; a table opening just past a frame's end; a
dropped first-line indent in the short cut; P8-124, P8-156, P8-157, P8-493; P8-226 and P8-237.

### Newer engine

**No ledger row and no commit subject records one.** I searched every ledger row and every commit
subject for cache, stale, key, reuse, warm and cold. Three gaps can be read in the code. None is
recorded as seen, and no test was found that covers them.
- **Letter outlines were keyed by the font's name, not its file** (L157, item 10). That store was
  not emptied when another publication was opened in the same window. Fonts carried by an imported
  PDF were named "PDF embedded font" and the font's object number in that PDF [code:
  `pdf_font_alias`]. So two imports whose fonts had the same object number would share outlines.
  It bears only on text placed by the simple placer, the one path that asked for outlines by name
  [code: `words.rs`]. The stores of widths and font files were emptied at that moment [code:
  `set_embedded`].
- **A swatch colour whose profile was not found was remembered as not found** (item 12). That
  store too was not emptied on opening another publication, which might hold the profile [code].
- **The fonts on the machine were listed once,** when the window's session began. A font added or
  removed later was not seen, and opening another publication did not look again [code:
  `NewEngineSession::open`, `package`].

A near miss, stopped while it was being built: a letter typed in frame 14 changed letter groups in
frame 39 (Text 6).

### Older system: a kept layout

- **Alignment, paragraph flow rules and a table's pinned column were missing from the key** (no
  row; commit 2f94303ac, 2026-08-22). All three reached the page and not the input identity, so
  the page from before the change could be served as current. Found by a probe program while the
  page-break rule was being added, not by a test. Test now:
  `identity_covers_what_the_emitter_reads` [note, test].
- **Seven of the nine parts of a type change were missing** (no row; commit 18c39eec9,
  2026-09-05). P8-228 and P8-233 had added the family and the size. Leading, first-line indent,
  letter spacing, justify, hyphenate, weight and slant were still not in the key. The address and
  the guard used the same value, so both failed together. Test now:
  `identity_covers_every_type_override_axis`; a new part stops it compiling until it has a case
  [note, test]. This was the fourth fault of one kind in one function.
- **A layout was published for the wrong what-if layout** (F-02, BLOCKING, closed). The check was
  the revision, and switching layouts moves no revision. The frame and type values joined the key.
  Tests: `F-02: a result composed for another variant is never published` and four more with that
  prefix (archived) [note, test].
- **The short cut lacked the side of the page** (no row; commit 6d4577ce2, 2026-08-22). Inner and
  outer margins swap on odd and even pages. A paragraph that ran over from one page to the next
  had its lines on one page 3 mm out. Caught by the standing comparison of the quick answer with
  the full one. No test named for it was found (searched `rebreak.rs` and `coordinator.rs`).
- **A paragraph set alone cannot see a page's foot** (no row; commit 36b6581d2). When a paragraph
  that crossed two pages was split, the widow and orphan rules were decided again there: 3 wrong
  answers of "nothing moved". A measuring program caught it [note].
- **An old confirmation was accepted under a reused count** (no row; section 15 of
  `PUBAPP_WIRE_LATENCY.md`). A lane that was dropped and made again counted from nought again. So
  the wait for letter 8 was handed the layout of letter 3. A burst test caught it. The repair was
  one count for the whole process. Test:
  `a_confirm_from_a_previous_lane_generation_never_publishes` [note, test].
- **A mismatch of coverage** (no row; section 13). On all six test documents the first one or two
  letters at each new place were served from a kept layout that covered other pages, "50 truth
  lines vs 62 served". The comparison counter caught it. The note only suspects the cause. Later
  sections report none left and name no single repair [note].
- **P8-184** (closed in its text). A picture in a text with linked frames made every composition
  fail. The window went on showing the last good page, rightly marked as old, and never gave the
  server's reason.

### Older system: other kept answers

- **The account of the document lacked which chain was in view** (F3-14 in an audit list, no
  ledger row; repaired 2026-11-12, commit d3a39c665). Opening again the package already open
  changed the chain and not the document's fingerprint, so the old chain's frames were served.
  Test: `the_blockless_state_reply_follows_a_chain_switch_at_an_unchanged_hash` (archived). Moving
  the selection to another chain now empties it too [code: `core/edit.rs`].
- **Three keys written down too narrow** (section 20, with a dated correction beside it). The
  account above was said to depend on the document's fingerprint alone; a check of pictures on the
  figures alone; page identity on the page order alone. A review listed what each lacked [note].
- **P8-242** (MUST FIX, closed in its text). Opening another package changed the document and drew
  nothing again. Every surface showed the old publication and the status read Current. Nobody
  asked the kept page's key. Test: `a_package_swap_repaints_and_recomposes`, which only reads the
  source text; the row says a test in a real browser was written, broke the cases after it and is
  still owed.
- **P8-315** (SHOULD FIX, open per the sweep). The window did not ask for a layout while a count
  of letters that "certainly" fit still held. Each letter was priced at 1.2 times the type size;
  the widest shape in the body font is 6.272 times. So a page could stay as it was after a line
  had broken in a new place. The test program typed only the letter x, so it could not see this.
  None caught it.
- **P8-9** (closed in its text). A line-grid readout divided the live text area by the line height
  of the last layout, so after a type change it mixed two states. Four tests now (archived with
  the rest of their file).
- **P8-648** (closed in its text). A picture fitted to the line height stayed on the old height
  (12.141 points where 24.282 was now right) after the type size was doubled, with no warning.
  **P8-643** (closed in its text) was the reverse: the warning fired after any edit at all.
  **P8-649** (open per the sweep): two pieces judge the same basis by different tests.
- **Reduced pictures** (P8-168, P8-169). Two repairs, to turning and to the colour profile, each
  changed the result for the same key. Only the store's short life hid it. That is why the disk
  key names the recipe [note: `derivative_store.rs`].
- **Painted rows and the parent page:** see L160. Read in the code; no row.

**Exported from a kept answer after an input changed:** none found beyond the rows the question
names. **Compared:** P8-550 (closed in its text) compared a press page with an approval made for
the screen, because the approval did not record which kind it was. Test:
`a_delivery_of_another_posture_than_approved_refuses_by_name_and_not_as_determinism`.

### Which tests compared warm with cold

**Newer engine.**
- `viewport_edits_above_4096_reuse_only_a_matching_suffix`: 7 cases, 2 kinds of edit (a letter put
  in, a letter taken out). Equal as whole values [test].
- The other tests in `incremental_pour.rs`: letters, size marks, widths, heights, frames swapped,
  taken out, put back and added, another font set. After each step, equal as whole values [test].
- `a_route_kept_through_edits_is_the_route_placed_afresh`: 62 small documents with 12 edits each,
  4 kinds (put letters in, take a letter out, colour a letter, change a frame's width). After each
  edit the journal was replayed into a new window and the two were compared by a fingerprint of
  every letter's place. That is 744 edits [arithmetic] [test].
- `a_run_of_changes_shows_what_a_whole_build_shows`: 200 changes from one seed. Letters put in and
  taken out; a font mark; a frame moved, added or deleted; a page added, moved or resized; two
  chains joined; a docket renamed. After each, the whole showing had to equal one built from
  nothing. **It ran without Typst, so it held only the simple placer** [code: `with_fonts`]. It
  had no undo, table, picture or shape. Its longer form, 10 seeds of 1,000, is ignored and run by
  hand [test].
- `pour_edits`: a program, not a test. 10 kinds of edit, each compared with a fresh placing as a
  whole value; it stops at the first difference. A report gives 96,000 edits on a magazine text
  and 4,000 on a long one, over 10 seeds, all completed. 3,618 and 260 of those states ended in
  the same refusal both ways [note, outside the repository:
  `VERITY_ENGINE_COMPOSER_SLICE3_BUILD_REPORT_2026-11-23.md`]. The engine has changed since that
  run.

**Older system.**
- `warm_cold_and_edit_away_and_back_agree`, and its twin for two page shapes,
  `warm_cold_and_edit_away_and_back_agree_on_the_two_pass_chain`: 1 edit, made and taken back.
  Measure: the layout fingerprint. Until the twin, no test reached the path that composes twice
  (P8-236, closed in its text).
- `every_input_a_pass_reads_is_in_its_address_or_its_digest`: 34 changes and 2 checks of what the
  export door stores [counted from the test]. Measure: every line, run, picture and place to a
  thousandth of a point, and the layout fingerprint. It also asks that a cold layout really moves,
  after a review found cases that could not fail [test].
- `linking_or_unlinking_a_frame_at_a_threads_end_composes_the_same_cold_and_warm`: 48 cases, the
  same measure.
- `table_cache_currency.rs`: `a_late_cell_table_edit_agrees_warm_and_cold` and two more on tables.
- `incremental_layout.rs`: a blank page added; chapters put in another order; a frame's corner
  moved; a section split; a frame linked; a paragraph added. Each equal to a fresh layout. The
  first two needed 0 calls to the compiler.
- `threaded_identity_and_completion_ignore_cache_warmth`,
  `a_two_run_chain_composes_identically_warm_cold_and_concurrent`: no edit.
- The browser window's two checks are in L160.

## L159. The statement of what a change made out of date

### Older system

**Three facts, used in three sets** [code: `Invalidation`]:
- "layout": a composed layout of the text is no longer good;
- "geometry": the shape of frames or pages changed; it always came with "layout";
- "presentation": only looks or a name changed; nothing is composed again.

**How many kinds of command stated each.** 125 kinds in all [code, counted from the list]:
- geometry with layout: 14 (pages, frames, chains, placing a text, taking up a what-if layout);
- presentation only: 54 (swatches, shapes, groups, object styles, gradients, sections, saved
  designs, what-if layouts, a page's parent, a page's numbering, the theme, and others);
- layout only: 57 (text, type, figures, notes, language; also layers, lessons and school terms).

Undo had 6 kinds of its own: 3 layout, 1 geometry with layout, 2 presentation. An undo of a group
stated everything that any part of it stated. A change that did nothing stated nothing.

**A second, finer list** named which texts each command changed. The two did not always agree: the
layer, lesson and term commands said "layout" and named no text. Tests hold that as it is, for
example `the_layer_and_container_family_applies_journals_replays_and_undoes`; a comment calls it a
tension "Reported, not resolved here" [test, note].

**How the window used it.** With neither "layout" nor "geometry" set, the held layout was given
the new document's name and kept. A missing statement counted as "layout" [code:
`projectP6Document`]. Tests (archived): `P8-153: a presentation-only accept carries the
composition forward`, `P8-153: a layout-affecting accept retires, and so does an absent one`.

**Did a test walk every kind and compare the kept page with a fresh one? No.** I searched the
older tests for every use of the statement and of the input identity.
- `command_invalidation_is_exhaustive_and_carries_no_wildcard` checks that all kinds are named one
  by one.
- `every_operation_answers_its_classifiers_as_captured` pins the answers in a file. It holds that
  they do not change, not that they are true.
- `a_dry_run_answers_exactly_what_the_apply_then_does` compares the statement of a trial run with
  that of the real one.
- One command was held against the composer's input: hiding a layer moves no input identity
  (`layers.rs`). It said "layout", so it erred on the safe side.

**Faults from a statement that said too little.**
- **P8-73** (closed 2026-08-05). Changing a frame's columns said "layout" and not "geometry", and
  named no text. A reader that followed the rule would have kept a one-column page after a change
  to two. It did no harm then, because the only users composed again anyway. Found by audit. The
  pin is in `pubapp-doc/tests/model.rs`.
- **A style** said "presentation" while a style was only a name. It moved to "layout" in the same
  commit that let a style hold type (9640e848a). No fault is recorded. Test:
  `re_declaring_a_style_retires_the_layout_even_for_a_rename`.
- **Sections and note numbers** (read in the code; no row found, none caught it). When notes count
  on through a section, a note's digits depend on which texts the section holds and in what order.
  Those digits were an input to composing. Yet the commands that make, refill or delete a section
  said "presentation" and named no text, on the ground that nothing composed reads a section. No
  web door sent the numbering setting or the refilling command, so a person at the window could
  not reach it [code: `note_markers`, `composition_units_changed_by`; searched
  `pubapp-harness/src`].

**Faults of the statement's path, not its content.**
- **P8-153** (closed 2026-08-08). The statement existed and was never sent, so every change threw
  the page away.
- **The renaming then failed on every real layout,** because a held layout could not be altered in
  place. It shipped, since the tests covered the naming and not the loop that applied it [note:
  `projection.js`].
- **Until 2026-08-23 the window composed again anyway** after a "nothing moved" answer (commit
  2a019bc7a) [note].

**Faults of saying too much.** P8-343 (closed): 58 of the then 127 kinds fell to "layout" through
a catch-all that nobody had decided. All were then named one by one with the same answer. Its text
says several are "very likely PRESENTATION" and leaves them.

### Newer engine

**What the comparison looked at** [code: `difference`]: the project; the list of dockets as a
whole (names, order, pages, texts without a frame, swatches); the page order; for each page its
docket, width, height, frames, pictures and shapes; for each chain its docket, text and frames;
for each text its docket, chain, count of letters and change count. A page's place in the order
was left out of its contents on purpose. Every field of a page is named, so a new field must be
weighed or the code does not compile. The change count went up by one for each change that altered
words or marks.

**Which texts were then placed again:** each chain named, each chain whose text was named, and
each chain with any frame on a page that was new or changed. For an imported PDF, also chains
whose ink had changed [code: `touched_chains`, `show_after`].

**What could pass unseen.**
- *A font on the machine:* yes. The comparison holds no font. Fonts were held to be fixed for the
  session [note: `touched_chains`].
- *A frame moved on another page:* no. That page is named, and every chain with a frame on it is
  placed again as a whole. Had the caller missed it, the kept placing's own key (all frames and
  rectangles) would have refused it, and the frame would have been marked, not drawn old. Tests:
  `a_frame_moved_changes_its_page_alone`, `a_moved_frame_moves_its_outline_and_its_words`,
  `a_placing_from_an_older_text_or_older_frames_is_refused`.
- *A thing that text flows round:* a shape or picture on the same page would be seen, since both
  are in the page's contents. No text depended on one: only tests ever made text flow round
  anything (Shape card 5, L119).
- *Tables:* not in the comparison. A piece of their own compared them each time (L157, item 5).
- *The author's choice to keep a recorded placing:* not in the comparison. That choice, and
  undoing it, placed every chain again [code: `publish_layout_choice`].
- *The default look and the program's own rules:* not in it. They did not change while the window
  was open [note].

**Undo.** The journal built the project afresh from its records, so the change count of a text
went back down for an undone edit [code: `rebuild_history`]. The comparison asks only whether two
counts differ. The count's own comment says a count kept from before a project is built again
"must not be compared with one read after" [note: `change_count`]. No seeded run named in L158
holds an undo.

**Tests of the comparison itself:** three runs of 300 steps from fixed seeds hold it to a second
working of the same answer, for example `a_long_run_from_the_first_seed_stays_true` [test].

**Too wide, not stale.** A changed swatch marked every page of the docket to be drawn again, also
pages that did not use it; no authored text was placed again [code: `text_page_changed`]. A frame
moved without a new size had its text put into frames again, with its set lines kept (Text 6).

**How drawn pages were kept in step.** After typing, undo, a panel edit, a picture edit or a drawn
frame, with the pages and sizes unchanged, each page was compared and only changed ones were drawn
again. After other changes, and whenever a page came, went or changed size, every drawn page was
dropped. Test: `a_later_showing_drops_held_pictures_and_asks_again` [code, test].

## L160. A parent page's shapes, and a page's number

### Older system

**When a parent's shape changed, no text was placed again.** The shape commands, and giving a page
a parent, said "presentation" and named no text. The comment gives the ground: the parent lends
shapes only, "so no story's flow can depend on who wears whom" [code, note]. The parent's shapes
were put at the front of each wearing page's painting order whenever that order was read. Nothing
was copied or kept for a wearer [code: `painted_page_order`]. Test of the order:
`the_frozen_parent_lends_furniture_only_to_its_wearers` [test].

**What was drawn again.**
- *Native window:* every page. One set of pages was built for one revision, so any change built
  the whole set again, and every held drawing was dropped [code].
- *Export:* every page, built each time [code].
- *Browser window:* only rows whose hash had moved. Here the code has a gap. A row's own part took
  only shapes whose page number was that page, and a borrowed shape carries its parent's page
  number. So:
  - a shape added to, deleted from or restacked on the parent changed the wearer's stacking list,
    and the wearer was drawn again;
  - a changed swatch drew all rows again;
  - a parent's shape that was moved, resized or given another colour changed nothing in the
    wearer's hash. A wearer already on screen kept the old furniture, unless something in the
    shared part, such as the overlap report, happened to change too [code: `rowContentDigest`,
    `shapesInZ`].

  This is read from the code; nobody is recorded as having seen it. No ledger row names it
  (searched for parent, furniture, wearer and repaint).

**Why no test caught it** [code, test].
- The window's one test of borrowed shapes checks that they cannot be clicked: `parent pages:
  borrowed furniture paints in the order but takes no hits` (archived).
- `a publish keeps the pages an edit could not reach, and repaints like a rebuild` (archived)
  makes one edit, an alignment. Its "forced rebuild" calls the ordinary drawing function. At an
  unchanged zoom and view that takes the same keep-or-redraw path, so the check compares the path
  with itself.
- A check at rest drew one row again, the first on screen, and compared the two letter for letter.
  On a difference it said "A painted page diverged from the document and was repainted." It would
  see the gap only if a wearer were that row. Test: `a wrong painted page is caught, announced,
  and reverted to truth` (archived).

**Was a page's text kept apart from what the page wore? Yes.** Kept pages and frames held text,
pictures in the text and their places, under the keys of L157. No shape was in any of those keys
or was sent to Typst [code, note]. Shapes lived in the account of the document and were laid under
or over the text at drawing.

**When a page's number changed.**
- *The displayed number* (restarts, roman numerals, prefixes) was worked only for the account sent
  to the window [code: the one caller of `project_pages` outside tests]. Nothing read it while
  placing. Changing it said "presentation". A contents list took its page numbers as text from
  whoever asked (card K), so it did not follow.
- *A page added before, plain flow:* the kept pages' key held the order of all pages and the
  page's number. All were missed and the text was composed again, though no letter moved. The
  reason given: a page reused across a new order "would carry the right bytes under the wrong page
  identity" [note: `cache.rs`]. Typst's own memory still held the costly part [note: P8-311].
- *A page added before, linked frames:* nothing was composed. Three chapters of 3 pages each, with
  a blank page put before the second: 0 compositions and 0 calls to the compiler for all three.
  Each page got its new number and equalled a fresh layout. Tests:
  `inserting_a_blank_page_reuses_independent_chapters_with_current_placement`,
  `reordering_independent_chapters_reuses_layout_with_current_placement` [test].
- *What did read a page number while placing:* Typst's own count of the pages of that one
  composition. Where the page shape changed inside a text, the written source read that count to
  add blank pages up to the planned page [code: `emit_run_switch`]. Inner and outer margins also
  swapped between odd and even pages [note: commit 6d4577ce2]. Neither was the number shown to a
  reader.
- P8-562 (open per the sweep): the number reached no output, and no web door set a restart.

### Newer engine

**It had no parent page and no displayed page number** (cards E and K), so the question cannot be
asked of it. The nearest facts:
- A page moved in the order placed no text again, because a page's place is left out of its
  contents. Test: `a_page_moved_changes_the_order_and_no_page` [code, test].
- A page added placed only the chains with a frame on it [code].
- A picture or shape changed on a page did send every chain on that page to be placed again, since
  both are part of the page's contents [code: `same_contents`, `touched_chains`]. With its words
  and frames equal, the checked path then gave back the same lines at once and set nothing [code:
  `update_for_view`].
