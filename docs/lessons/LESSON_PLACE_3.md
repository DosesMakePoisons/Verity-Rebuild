# Lesson card Placement 3: shown numbers, and the round that must end

Date: 2026-12-10

Repository read: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there.

This card holds no old code.

## What I read

- `pubapp-doc/src/apparatus.rs` and, in `apparatus/`: `generated_list.rs`, `sections.rs`,
  `trial_settle.rs`, `numbering.rs`
- `pubapp-doc/src/preflight.rs`, `project.rs`, `reflow/project.rs`, `command/service.rs`,
  `command/mod.rs`, and in `command/commands/`: `materialise_generated_list.rs`,
  `promote_variant.rs`
- `pubapp-vocabulary/src/content.rs` (list place, locator column), `request.rs`, `layout.rs`
- `pubapp-validation/src/emit.rs`, `typst_adapter.rs`, `rebreak.rs`, `fault_log.rs`, and
  `pubapp-validation/examples/apparatus_probes.rs` (probe X-6)
- `pubapp-harness/src/routes/export.rs`, `compose.rs`, `edit.rs`, `templates.rs`,
  `coordinator.rs`, `core/picture.rs`, `state.rs`, `gesture_routes.rs`
- Tests: `pubapp-doc/tests/apparatus.rs`, `numbering.rs`, `persistence.rs` (the settle calls);
  `pubapp-validation/tests/thread_captures.rs`, `thread_cache_inputs.rs`;
  `pubapp-harness/src/tests/scholarly_output.rs`; `verity-corpus/tests/spread_layout.rs`
- Notes: `archive/PUBAPP_APPARATUS_TRIAGE.md`, `archive/PUBAPP_LEDGERS_FULL_2026-08-31.md`,
  `PUBAPP_LEDGERS.md`, `tools/acceptance/workflows/long-book.json`,
  `docs/audit/workers/PROBE-12.md` and `docs/audit/logs/probe12-p12a1.log`
- `PUBAPP_OPEN_FINDINGS.md`: P8-310, 329, 354, 432, 437, 450, 456, 471, 559 to 562, 710, 712, 713
- `verity-layout/src/lib.rs`; cards K, Door 3, Door 4 and Text 3

Sources legend: [code] read from source; [test] read from a test; [note] a comment, document,
ledger row, log or commit message. "Open per the sweep" means listed in the saved sweep output.

Old words, given once: "settle" is the round that writes a list, asks for the pages again and
stops when nothing changes. "Folio" and "locator" are a page's shown number. "Story" is a text,
"chain" is the list of frames it runs through. "Pin" is the fixed width of a list's last column.

## L161. One pass of a contents list

**Short answer.** Nobody made the page map in any program. The settle asked its caller for it, and
every caller in the tree is a test that answers with made-up page numbers. The settle itself placed
nothing. So the round was built and tested as arithmetic on a list, and never ran on placed pages.

### Who made the map

- The map went from a block (and a place inside it) to the text of a page number. The settle took a
  function from its caller, and called it once in each pass with the document as it then stood
  [code: `settle_list`, `settle_contents`, `settle_section`].
- The plan was that the caller would place the document inside that function and read the pages off
  it [note: doc of `settle_list`].
- In the tree, the callers of `settle_contents`, `settle_index`, `settle_section` and
  `trial_settle` are only tests, in `pubapp-doc/tests/apparatus.rs` and `persistence.rs`. Every one
  of them ignores the document it is handed [test: searched the whole tree for the four names; note:
  the audit of 2026-10-01 found the same, `docs/audit/candidates/apparatus.jsonl`, item 030].
- A door in the harness could not have called the three that write: they need direct charge of the
  document's command service, and the harness holds the saved document around it [note: P8-559 says
  this of the note function; code: the argument types].
- The exporter, which does have placed pages, never built such a map [code: `export.rs`].

### One pass, as steps

The whole settle is one undo step; it is opened once, before pass 1 [code: `settle_list`; test:
`a_settle_undoes_as_one_gesture`].

1. **Ask.** Call the caller's function with the document as it stands. It gives back the page map.
   This is the only moment when anything could be placed. What to place was left to the caller.
2. **Gather.** Walk the list's source texts in their stated order, and each text's blocks in order.
   Read the words of each heading from the stored text. A tab or a line end in a heading becomes a
   space. A heading with no words is dropped.
3. **Look up.** Take each heading's page from the map, at the block's start. An index term is looked
   up at its own place in the block. A heading the map does not know is listed with an empty page.
4. **Write.** Join the rows and hand them to the document as one ordinary command, with the pin.
   The whole text of the list's block is replaced.
5. **Compare.** The command compares the new rows and the pin with what the block holds. If both are
   the same, the list is settled and the round ends. Otherwise the pass is counted and step 1
   comes again.
6. **Stop.** After the 5th write the round ends as not settled. [code for all six]

- "Settled" carries the count of writes. A list that was already right counts 0; a new list with a
  steady map counts 1, and takes 2 asks [test: `settling_a_current_list_is_free`,
  `a_stable_document_settles_and_lists_its_headings_in_order`].
- **Trap in the count.** The 5th write is never checked. A list that came right on its 5th write
  would still be reported as not settled, since no 6th ask is made [code].
- If the caller fails in a later pass, the undo step is closed and the earlier passes' rows stay in
  the document [code: `settle_list`, `end_transaction`]. The test covers a failure in pass 1 only,
  where nothing had been written [test: `a_caller_that_cannot_compose_leaves_the_document_alone`].

### Did the list's own length count

- **In the round, yes, if the caller looked.** Each ask hands over the document with the rows just
  written in it, so a caller that placed it would see the longer list push the headings down [code].
  In the test's document the list stands first in the same text as its headings [test:
  `a_document_wanting_contents`].
- **No test shows it.** No test's map depends on the list's length [test: all callers, as above].
- If the list stands in another text than its headings, its length moves none of them. Each text has
  its own frames on pages that already exist, and frames were never added for it [code; card E].
- The map's first answer is for a document in which the list is still empty [code].

### Was every text placed again in each pass

- The settle did not say. It named no text to place; the caller had the whole document [code].
- Each write did mark the list's own text, and no other, as changed for placing [code:
  `composition_units_changed_by`]. No settle code and no caller read that mark. L164 gives the one
  place that did.
- Nothing settled two lists together. A contents and an index in one text would each be settled
  alone, and nothing asks again whether the second moved the first [code: `settle_section` takes one
  section; `generated_sections`, which names them all, is called only by a test].

**Newer engine:** no generated list and no shown page number (card K). Its sample magazine has a
contents page with page numbers typed as plain words; a test reads them and compares three of them
with the running feet: `the_contents_and_the_feet_agree_with_the_page_order` [test:
`verity-corpus`]. **Nesting prototype:** none [code: the four files of its `src`].

## L162. A number that moves what it cites

**Short answer.** It moved the list's own layout in one measurement. No test, note or log shows a
number moving a cited heading to another page. The lists that "swing" in the tests swing because the
test's map is told to. No real document was ever settled, so none failed to.

### What a wider number moved

- Text card 3, L137, gives the measurement (probe X-6): with the number column sized by Typst, its
  left edge moved 8.835 pt when one digit became three. The list stayed on one page.
- The probe printed page counts but placed nothing that the list cited [code:
  `apparatus_probes.rs`]. "A locator widening 9 to 10 reflows a page" is said in the notes as the
  danger, not as something seen [note: triage, section 3].

### The test in which a list swings

`a_list_that_will_not_settle_keeps_its_last_generation` in `pubapp-doc/tests/apparatus.rs` [test].

- **The document:** one text with six blocks: the list's block (a table), a heading, a paragraph of
  body copy, two more headings, and a last paragraph. The list is told to gather headings. It is
  pinned at 24 pt.
- **The swing:** the first heading is always on page 1 and the third on page 9. The second, with the
  id h-2, is on 5 at odd asks and 4 at even asks. The map does this by counting its own calls.
- **The count:** 5 asks, 5 writes, not settled.
- **The outcome:** it names the text and the block h-2. The last rows stay in the document, so the
  second heading stands at 5 [arithmetic on the fifth ask]. The test checks only that the list
  still begins with the first heading on page 1.
- The pin does not stop this swing, since the pages come from the test and not from widths.

Two more tests do the same with an index. The term "Meridians", at place 18 of its paragraph,
alternates between pages 8 and 7: `an_unsettled_index_names_the_block_the_term_sits_in` (5 passes)
and `a_trial_settle_reports_an_oscillation_a_single_pass_could_not_see`, which runs on a throwaway
copy and leaves the document as it was [test].

### Lists that fed on themselves

Two faults were lists that could never settle, not because of a page but because the list read its
own rows as an entry. Both were reproduced at 5 passes, not settled [note].

| Row | How | Now |
|---|---|---|
| P8-456 | The list's own block was linked as the caption of a figure the list gathers | Refused |
| P8-471 | A saved file said to gather the same kind of block as the list's own | Refused at open |

- The trap: the refusal looked at one way in only. For P8-456 it looked at the kind of block and not
  at the caption link; for P8-471 the command refused it and the file reader did not [note].
- Both rows say closed on 2026-09-17 and neither is listed in the sweep [note]. Found by audits, not
  by a test. Tests that hold the repairs:
  `linking_a_generated_list_as_the_caption_of_a_figure_it_gathers_is_refused`,
  `generating_a_list_into_a_block_that_is_already_a_caption_is_refused`,
  `a_checkpoint_generating_a_list_into_a_block_of_a_gathered_kind_is_refused` [test].

### Did a real document fail to settle

**Not found.** No real document was ever settled. The long-book check (411 pages) asks for a
contents list and its renewal after a late change, and records that no door gives either, under
P8-561 [note: `long-book.json`]. I searched all tracked files for settle, DidNotSettle, oscillat
and the blocking name. The triage expected 5 passes to be enough and called a failure "a rare case"
[note].

### What the author saw, and could he export

- **Nothing.** The blocking name was `apparatus-did-not-settle`, with: "The generated list was still
  changing after {n} passes, so the numbers on the page are the last iteration rather than a settled
  answer. Block {id} is where it was still moving." [code: `apparatus_preflight`].
- It was never shown. The exporter is the only program code that asks for these names, and it hands
  in an empty list of settle outcomes [code: `export.rs`]. A ruling wanted a notice on the screen
  too; no window code has one [note: DC-111; code: searched `pubapp-harness/web` and `src`].
- **He could export.** A document whose list was still moving "exports without complaint" [note:
  P8-310, open per the sweep]. Nor does the saved document say so: the outcome was only a returned
  value, stored nowhere [code].
- The reason written at the exporter: its check runs before anything is placed, while it holds the
  document's lock; a settle needs placed pages, and placing under that lock was forbidden [note].
- Had it fired, the export would be refused with status 409 and the error `export-blocked`, "1
  blocking preflight issue(s): apparatus-did-not-settle". The request could carry a field to go on
  anyway [code: `blocked_export`, `allow_blocked`].
- In fact no person could reach the state: no door made a list or settled one (P8-561, open). The
  one door that touched a list took it away: `clear-list`, from the package panel, for a list that
  names a block or text the document no longer holds (added, corrected 2026-12-10 by cross-check)
  [code: `routes/edit.rs`, `packages.js`].

### The pinned column

- The pin is a stated width from 0 to 432 pt, kept on the list's block. The last column gets it, and
  the other columns share the rest. A table with one column ignores it [code: `LocatorColumn`,
  `emit_table`; test: `a_single_column_grid_ignores_a_pin`].
- **A page number wider than the pin: nothing noticed.** No code compares the number with the pin.
  There is no warning, no refusal and no widening; the column stays as stated, so its digits cannot
  move the titles beside it [code: searched for every reader of the pin]. Whether the digits then
  stuck out or broke: **not found**. No test, probe or note used a number too wide for its pin. The
  tests use 24 pt and up to four digits; a comment says 24 pt "holds four digits at this body size"
  [test, note].
- An index entry can hold several pages in one cell, joined by a stated separator such as a comma
  and a space [code; test: `one_heading_merges_its_locators_and_deduplicates_a_page`]. What a
  pinned column did with more of them than fit: **not found**, same search.
- A comment says the settle chooses the pin "from the generation it writes". The code does not. It
  passes on what the caller gave, or what the block already had [code; test:
  `the_settle_does_not_invent_a_pin_the_block_never_had`].
- "A pinned list settles in one step" was an expectation. The probe showed the column at 0.000 pt of
  movement; no test ran a settle on placed pages to show the one step [note: DC-99, DC-134; test].
- No door let a person set the pin [code: searched `pubapp-harness/src`; only tests name it].

**Newer engine, nesting prototype:** no such list, so neither question arises [code; card K].

## L163. Shown numbers inside a line

**Short answer.** Only one kind existed: the raised number of a note. Its digits were made before
placing, from the order of the text, so the text was placed once and the digits could not move. No
reference showed a page or a figure number, and no list item showed a number on a page.

### Each kind

| Shown number | In a body line? | Where the digits were made | Rounds |
|---|---|---|---|
| A note's number | Yes | `note_markers`, when the request is built | None needed |
| A reference to a page | No such thing (P8-560) | - | - |
| A reference to a figure | No such thing | - | - |
| A list item's number | Not on a page | The e-book reader draws it | - |
| A page in a contents list | Own column of a table | The settle's caller (L161) | Up to 5 |

1. **A note's number.**
   - It is counted from the stored text: blocks in order, then places in a block. Pages are not
     looked at [code: `note_markers`]. So placing cannot change it, and one ask is enough.
   - The digits stand in the line at 0.62 of the text's size and take room there. Going from 9 to
     10 can move that line's breaks. The number is an input of the line breaker like the text
     itself [code: `emit.rs`]. No test goes from one digit to two in a line (searched the tests
     that declare a note number) [test].
   - In a text that runs through linked frames, the count is over the whole text and each frame gets
     the same digits [code: `thread_request`; test: `capture_note_markers_crossing_a_seam`,
     `capture_a_note_marker_in_the_last_line_before_a_seam`].
   - The digits were part of what a kept page was filed under, so a renumbered note placed the text
     afresh [code; test: `every_input_a_pass_reads_is_in_its_address_or_its_digest`, the case "a
     note marker numbered ahead"].
   - The quick way to redo one paragraph after a typed letter was refused for any text that holds a
     note. Such a text was always placed by the full way [code: `rebreak.rs`, `guard`].
   - On the page, the note's own text showed no number [code: `add_note` puts none; the body is a
     plain text].
2. **A reference.** A link to a heading adds no character: the words it covers are the author's own
   [code: `note_markers`, the link arm]. P8-560 (SHOULD FIX, open per the sweep): it "states no
   page, and the PDF carries none of it" [note]. "See page 12" and "see Figure 3" were a row in a
   work plan, not built [note: triage].
3. **A list item's number.** The page shows an indent and no number or bullet. A comment calls the
   marker "owed" [code: `emit.rs`, the list item arm]. So it could not widen a line. Card K gives
   the e-book and PDF tags.

### A count that did not match between outputs

When a document counts notes from text to text (the scope "section"), the page shows the running
number. The e-book output counts from 1 in every text and never asks for the scope [code:
`note_apparatus` in `reflow/project.rs`; searched `pubapp-doc/src/reflow` for the scope: no hit].
No ledger row and no test: none caught it.

### When the line breaker's own round did not end

- **The old system kept the last answer.** Typst tries up to 5 times and then gives its fifth layout
  with a warning. The old code took the pages and wrote the warning to its log. It did not refuse,
  and told the author nothing [code: `lay_out_with`, `engine_warnings`; note: `fault_log.rs`].
  Before 2026-09-16 the warning was thrown away (P8-450, says closed) [note].
- **It did happen.** An audit's log of 2026-10-01, at an older commit (0cf7ca6), holds it: "document
  did not converge within five attempts | value of the page counter did not converge" [note:
  `probe12-p12a1.log`, line 47; `PROBE-12.md`].
  - The document: a text of one line, in a list of two whole-page frames. The first page was 400 by
    500 pt and the second 481.89 by 680.31 pt.
  - The cause was not a shown number. At a change of page shape the old code adds page breaks until
    Typst's own page counter reaches the wished page (Text card 3, L134, L137). So a hidden count
    fed the layout that it counted.
  - The result: two pages where there had been one, the second empty. The save and the reopening
    were both accepted [note].
  - How such a list of frames came to be: making a trial design live for one text resized a page
    that another text also used. The direct command refuses that [note]. In the code read, the trial
    path still does not ask about other texts [code: `promote_variant.rs`].
  - Ledger (corrected 2026-12-10 by cross-check; the first version said no row was found). No row
    tells this fault. The audit calls it EX-120 and ties it to P8-362, which says closed 2026-09-18
    and is not in the sweep. That row is about a comment that named too few writers of a page's
    size. It was closed on the ground that each writer gets a size already checked for one shape in
    the list. The audit says this case contradicts that closing and asks to reopen the row [note:
    `defect_dossier_v2.md`, EX-120; the row].
- **Tests.** No test makes Typst's round fail to end. `a_warning_the_engine_raises_reaches_the_log`
  feeds invented warnings to the log [test].
- For pages of unlike shape the old system also had a round of its own: the text was placed twice,
  first to find which block reaches each change of shape, then with the changes put in [code:
  `lay_out`]. It stopped at two on purpose. A ruling says: "An iterated layout pass that might not
  converge is not" a working contract; the estimate was to be called an estimate [note:
  `PUBAPP_LEDGERS_FULL_2026-08-31.md`].

**Newer engine:** no shown number. It asked Typst once for each piece, with an empty place-finder,
so nothing in the text could ask for a page or a count, and there was no round to end [code:
`layout_regions`]. **Nesting prototype:** no number; any Typst warning stopped it (Text card 3).

## L164. One text showing something of another

**Short answer.** There was no order of need. At export the texts were placed one after another, in
the order their frame lists were made. That did no harm, since no text read another's placing. Each
request was built afresh from the whole document, and its inputs, digits included, were compared.
The stale answers came from what was stored: a contents list and a note's frame.

### The order

- **Export, and a page drawn for the native window:** one job for each list of frames that holds a
  text, taken in number order, which is the order they were made in. Each waits for the one before
  [code: `export_chain_jobs`, `built_export_union`, `page_picture`]. A note's body made after its
  main text has a later number, so it comes later; nothing arranges this.
- **The browser's placing request:** only one text, the one in the frame list on view [code:
  `p6_compose_value`; note: doc of `session_story`].
- All jobs are built from one state of the document before any is placed. If the document has
  changed when they are done, all is done again, up to 3 times (Door card 4) [code].
- The one thing that needs two texts placed is the check that a note stands on its number's page. It
  runs after all are placed, and refuses; it moves nothing (Text card 3, L136) [code].

### How a running count crossed texts

- With the scope "section", a text's first note takes the count of notes in the texts before it in
  that section. This is counted from the stored document each time a request is built, not from a
  placing [code: `notes_before`; test: `a_scope_decides_where_a_sequence_restarts`, two texts with
  one note each: 1 and 1, then 1 and 2].
- A text in two sections is refused: "story {id} is held by more than one section, so notes
  restarting per section have no sequence to belong to" [code; test:
  `an_arrangement_the_scope_cannot_read_is_refused`].
- No door let a person choose the scope [code: searched `pubapp-harness/src` for its command]. A
  saved design could carry one as an offer. Applying the design did not set it, and only tests read
  the offer (added, corrected 2026-12-10 by cross-check) [code: `apparatus_offer`].

### What told the system that a second text had changed

Two things, and only the first decided anything.

1. **The request's own inputs.** The digits are part of them. A new request with another digit does
   not match a kept page, and a result whose inputs moved while it was being placed is not shown
   [code: `is_current`, `InputIdentity`].
2. **A list of texts to place again, given by each command.** Who read it: only the preview of a
   design about to be applied, which shows it to the author [code: `templates.rs`, `library.js`;
   searched for the field's name]. No code used it to skip or order a placing.

| Command | Texts it named | What it left out |
|---|---|---|
| Add a note | The marked text and the note's body | Later texts of the same section |
| Delete a note | The marked text | The same |
| Change the count's scope | Every text | - |
| Change which texts a section holds | None, "repaints" only | Texts whose numbers change |
| Write a contents list | The list's own text | - |
| Edit a heading's words | The heading's text | The list that shows those words |

- All read from [code: `composition_units_changed_by`, and the table of what each command makes out
  of date in `command/mod.rs`].
- The gaps are in the "section" scope. A comment beside "change the scope" says that moving a
  boundary renumbers every later text; the same thought is not at "add a note" [note]. Because the
  list decided nothing, no stale page came of it that I found. No test covers it and no ledger row
  names it (searched the ledger for the scope, its ruling and the commands).
- No door sent "change which texts a section holds" [code: searched `pubapp-harness/src`].
- The last line of the table did leave something old: nothing said that a list had grown old. A mark
  of the state it was built from was ruled and not built [note: DC-99, DC-137; code: no such
  field].

### Faults that left the second text stale

| Row | What stayed old | Status | Caught by |
|---|---|---|---|
| P8-561 | A contents list after any edit | Open per the sweep | Long-book check, not a test |
| P8-310 | A list still moving is exported | Open per the sweep | None; filed by its builders |
| P8-559 | A note's frame when its number moves page | Open per the sweep | Long-book check |
| P8-329 | The same, exported unseen | Says closed; sweep lists it | See below |
| P8-712 | A list that a mark was put into | Open per the sweep | Review; test ignored |
| P8-713 | Old rows left behind a placed figure | Open per the sweep | Review; no test |
| P8-354 | A list whose texts were gone came out empty | Says closed 2026-11-13 | Audit |

- P8-329: the trap was a rule written down and checked nowhere. Now held by
  `paginated_export_blocks_a_note_body_on_the_wrong_composed_page`, with the number on page 1 and
  the body on page 2 [test].
- P8-712: the next write of the list is refused: "block {id} carries apparatus marks, and a
  generated list replaces its whole text: every offset into the text being replaced would be
  stranded, so the apparatus marks must be cleared before this block can hold a generated list"
  [note]. Its test,
  `a_mark_minted_into_a_working_lists_destination_does_not_stop_the_next_generation`, is ignored
  and fails when run.
- P8-713 was read in the code by the reviewer, not run [note].
- A neighbour, P8-432 (raised 2026-09-11; its row says closed and gives no date; the sweep still
  lists it; corrected 2026-12-10 by cross-check): a note's body text could be deleted while its
  number still stood. Now refused; test: `a_note_body_story_cannot_be_deleted_beneath_its_marker`
  [note].

### Placed again without need

- P8-311 (its row says acceptable debt, 2026-08-22; the sweep lists it): in a text that does not run
  through linked bounded frames, any edit made every kept page of that text unusable, pages before
  the edit too. Editing the last of 150 blocks lost page 1 [note]. This is inside one text;
  Placement card 2 covers kept answers.
- Adding a note names the body text as changed, though nothing shown in the body depends on the
  number. As nothing that places reads the list of names, this cost no placing [code].
- No row was found of a second text placed again for nothing because it cites a first (searched the
  ledger for generated list, locator, marker, renumber, cross-reference and folio).

**Newer engine:** no text showed anything of another, so the question does not arise. Door card 4
gives what it placed again. **Nesting prototype:** one fixed sentence; not applicable [code].
