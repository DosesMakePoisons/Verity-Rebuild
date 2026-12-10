# Lesson card K: values and formulas

Date: 2026-12-04

Repository read: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9 (read through `git show HEAD:` and `git grep HEAD`).

## What I read

- `pubapp-doc/src/pagination.rs` (page numbering, run walk, roman numerals)
- `pubapp-doc/src/kinds/pages.rs` (numbering restart on the wire)
- `pubapp-doc/src/model.rs` (the page's numbering field), `pubapp-doc/src/model/sections.rs`
  (the generated-section specification and selector)
- `pubapp-doc/src/command/commands/set_page_numbering.rs`
- `pubapp-doc/src/apparatus.rs` and `pubapp-doc/src/apparatus/numbering.rs`,
  `generated_list.rs`, `sections.rs`, `trial_settle.rs`
- `pubapp-doc/src/preflight.rs` (apparatus preflight codes)
- `pubapp-doc/src/linked_data.rs` (linked-data refresh planning)
- `pubapp-doc/src/lesson.rs`, `pubapp-doc/src/calendar.rs` (teacher planning values)
- `pubapp-vocabulary/src/generated.rs` (generator register), `pubapp-vocabulary/src/content.rs`
  (list place, locator column)
- `pubapp-validation/src/emit.rs` (the list-item arm of the Typst emitter)
- `pubapp-harness/src/routes/merge.rs` (data merge), `pubapp-harness/src/pdf_text.rs` (list tags)
- `pubapp-import/src/csv.rs` (dataset parser), `pubapp-import/src/idml/story.rs` (what the IDML
  door counts as lost)
- `verity-engine/src/docket_text.rs` (mark kinds and values), `verity-engine/src/tables.rs`,
  `verity-engine/tests/ids.rs`, `verity-shell/src/native/tables.rs`
- Test names in `pubapp-doc/tests/apparatus.rs`, `pagination.rs`, `persistence.rs`,
  `numbering.rs`, `which_parts_move.rs`, `template.rs`
- `PUBAPP_OPEN_FINDINGS.md` rows P8-269, P8-310, P8-354, P8-437, P8-459, P8-560, P8-561,
  P8-562, P8-710, P8-712, P8-713, P8-351
- `PUBAPP_LEDGERS.md` (DC-81 lines), `archive/PUBAPP_APPARATUS_TRIAGE.md`,
  `docs/audit/workers/DOM-APPARATUS.md` (an audit written at an older commit, 0cf7ca6)
- Searches over every `verity-*` crate for page number, numbering, folio, counter, footnote,
  variable, field, formula, cross reference, running head, data merge, placeholder

This card holds no old code.

Sources legend: [code] read in shipped source; [test] read in a test or its doc comment;
[note] a comment, document, ledger row or commit message. Ledger status is given as written
in the row; I did not run `tools/ledger_sweep.py`.

Old words used here, given once:
- "apparatus" (older system): notes, index terms, links, generated lists and folios together.
- "folio": a page's displayed number. "locator": the page number written beside a contents or
  index entry.
- "materialise": write a generated list's rows into a block as ordinary stored text.
- "settle": repeat generate-and-write until the written text stops changing.
- "mark" means two different things: in the older system an anchored note, index term or
  link; in the newer engine a run of text formatting (font, size, bold and so on).

## L59. Named pieces of data that text or objects could show or use

### Newer engine (verity-*)

- **Not found.** No variable, field, page or figure number, or outside-fed value exists.
  Searched `verity-engine`, `verity-shell`, `verity-journal`, `verity-package`,
  `verity-layout`, `verity-witness`, `verity-placer`, `verity-view` for page number,
  numbering, folio, counter, footnote, variable, field, formula, cross reference, running
  head, data merge, placeholder. The hits are ids, journal record fields and test helpers.
- Text carries only formatting marks: sixteen kinds (font, size, bold, italic, colour,
  paragraph, spacing, ligatures, justification, indents) [code: `MarkKind`, `MarkValue` in
  `verity-engine/src/docket_text.rs`]. None names or shows a value.
- A table cell holds formatted text and a role (data, row header, column header), not a
  number [code: `TableCell` in `verity-engine/src/tables.rs`]. Cell count is capped at
  65,536 [code: `MAX_CELLS`].
- A page has a stored id number from a per-kind counter; it is an identity, not a displayed
  page number [code: `verity-engine/src/ids.rs`; test: `untouched_by_other_kinds` cases in
  `verity-engine/tests/ids.rs`, whose comment says the counters are kept apart so page
  numbering does not jump when other things are made].
- The one decimal type is `DecimalPoints` in `verity-shell/src/idml_recovery/grid.rs`
  (answered on an earlier card; not re-answered here).

### Older system (pubapp-*)

1. **Page numbering restart** (per page).
   - Stored: an optional `NumberingRestart` on a page: a policy, a start and a prefix [code:
     `pagination.rs`, `model.rs`]. Written to the checkpoint as a policy name (text), a
     start (32-bit unsigned whole number) and a prefix (text, left out when empty) [code:
     `NumberingRestartWire` in `kinds/pages.rs`]. Every field is in the state hash [test:
     `every_field_of_a_numbering_restart_moves_the_state_hash`].
   - Policies: arabic from one, lower roman from one; wire names "arabic" and
     "lower-roman" [code: `NumberingPolicy`].
   - Limits: start 0 is an error; start above 9,999 is an error; prefix above 8 characters
     or holding a control character is an error [code: `NumberingRestart::new`,
     `MAX_NUMBERING_START`, `MAX_NUMBERING_PREFIX_CHARS`]. An unknown policy name in a file
     is an error at open, not a default [code: `numbering_from_wire`, refusal
     `PageNumberingPolicyUnknown`].
   - Who points to it: nothing in text. Set by the command `SetPageNumbering` and by
     `AddPage` [code]. P8-562 (SHOULD FIX, open as written) says `SetPageNumbering` has no
     route and the add-page route always passes none [note].
   - Unit, uncertainty, significant figures, power of ten: none [code].
2. **Displayed page number** (derived, see L60). Not stored [code: module doc of
   `pagination.rs` says nothing in it is persisted]. Held in `PageProjection` as a string
   plus a numbering-context label [code].
3. **Note numbering scope** (per publication): story or section; wire names "story",
   "section"; default story, written as zero bytes [code: `NumberingScope` in
   `apparatus/numbering.rs`; note: DOM-APPARATUS table]. Set by `SetNoteNumbering` [code].
   A story held by two sections under section scope is refused [code:
   `numbering_scope_fault`, `StoryHeldByTwoSections`].
4. **Note marker number** (derived, see L60). The mark itself stores an anchor and a body
   story and no number [code: module doc of `apparatus.rs`].
5. **Marks** (anchored data in text): note, index term, link, keyed by story, block and byte
   offset [code: `apparatus/numbering.rs` match on `MarkRole`; note: DOM-APPARATUS table].
   An index term is text of at most 200 bytes with an optional category; a link points to
   an outside address or to an inside story and block [note: DOM-APPARATUS table, older
   commit]. A link to a heading shows no page number: P8-560 (SHOULD FIX, open as written)
   [note].
6. **List place** (per list item block): a level 1 to 9 and an "ordered" flag; a level
   outside 1..9 is an error [code: `ListPlace::new` in `content.rs`]. The marker style (which
   numeral, restart) is deliberately not stored [code: doc of `ListPlace`].
7. **Generated-section specification** (per editorial section, optional): ordered source
   stories, a destination story and block, and a selector (what to gather, an optional hop
   to a figure's caption, grouping each occurrence or by title with a stated locator
   separator, order by document or by title) [code: `GeneratedSectionSpec`,
   `GeneratedSelector` in `model/sections.rs`]. All text and ids; no numbers.
8. **Locator column pin** (per grid block): a width held as a double in points, checked
   finite and in range, snapped to the layout grid; written as the exact grid form from
   schema 64 [code: `LocatorColumn` in `content.rs`]. Out of range is an error [code].
9. **Data-merge placeholders** (older system only).
   - Stored: as plain characters in block text, a name between double braces; the binding is
     derived by reading the text, no schema and no command [code: module doc and
     `placeholders_in` in `pubapp-harness/src/routes/merge.rs`]. A figure binds by its alt
     text naming exactly one placeholder; two in one alt is reported as ambiguous [code].
   - The values: a CSV dataset kept in a `data/` sidecar beside the package, never in the
     state hash [code: merge.rs module doc]. Every value is text; no type inference and no
     locale numbers, on purpose [code: module doc of `pubapp-import/src/csv.rs`]. Bounds:
     2 MiB (2,097,152 bytes) and 500 rows; above either is an error, nothing clipped [code:
     `MAX_CSV_BYTES`, `MAX_CSV_ROWS`]. A column named "variant" is reserved to pick a design
     [code: `binding_json`].
   - Unit, uncertainty, significant figures, power of ten: none; values are text [code].
10. **Linked-data refresh catalog** (older system, planning only). Records of text fields from
    an outside snapshot, mapped to template placeholders with a policy per field (source
    wins, keep local, conflict); each generated field keeps its last source value, its
    current value and an optional local edit, all optional text [code:
    `pubapp-doc/src/linked_data.rs`]. Its module doc says the snapshot is not document truth
    [code]. No model, persistence or route file names it; its only callers outside the file
    are tests in `pubapp-import/src/csv.rs` [code: grep of `GeneratedCatalog`,
    `plan_refresh`].
11. **Lesson fields** (education, DC-81). A lesson holds a title and a map from a validated
    key to a text value, at most 64 fields, values up to 4,000 characters, and an optional
    expected time in whole minutes up to 600 [code: `Lesson`, constants in `lesson.rs`].
    Over a bound is an error [code: `LessonError`]. Nothing in text points to a field: no
    hit for "lesson" in the emitter, reflow, vocabulary or PDF text writer [code: grep].
12. **Calendar statements** (education). Dates as three typed whole numbers (year 1900 to
    2999), weekly meeting minutes (whole, up to 600 per meeting), interruptions [code:
    `CivilDate`, constants in `calendar.rs`]. Not shown in text [code: same grep].
13. **Workflow job variables**: a name-to-text map on a job definition, read by conditions
    such as output equals pdf [code: `pubapp-doc/src/workflow.rs`,
    `workflow/checkpoint.rs`]. These belong to jobs, not to the document's text.

Not found in the older system: a user text variable (InDesign's text variables), a running
head, a printed folio, figure or table numbers, a page list. Looked in: `pubapp-*/src` for
variable, running head, folio drawing; the DOM-APPARATUS audit states the same after a grep
of `running.?head` [note]. The generator register's doc names "Figure 1" and "Chapter 3" as
the class of derived text it admits, but its role type has one variant, the note marker
[code: `GeneratedRole` in `generated.rs`]. The IDML door reads no `TextVariable` (no hit in
`pubapp-import/src` or `verity-shell/src`), counts cross-references, hyperlinks and index
page references as unsupported losses, and counts list paragraphs whose number InDesign
generates as `ListMarker` losses [code: `idml/story.rs`]. The Word door reports a footnote
reference as unsupported [test: `docx-footnote-reference-unsupported` in
`pubapp-import/src/docx/tests.rs`].

## L60. Things worked out from other stored things

### Newer engine (verity-*)

- **Not found**: no formula, numbering, or worked-out field. Same search as L59.

### Older system (pubapp-*)

No formula or expression language was found: no hit for formula or expression in
`pubapp-*/src` outside comments; the only arithmetic over stored values is fixed code below.

1. **Displayed page number.**
   - Instruction stored as: the per-page restart (L59 item 1); the rule itself is code.
   - Worked: by `project_pages`, walking the authored page order once; a page with a restart
     starts a run, every later page counts one further into that run; with no restart in
     force, the default policy counts from one [code: `pagination.rs`].
   - Arithmetic: whole numbers. The label adds the place in the run to the start with a
     saturating add, so a too-large sum **stopped at the limit** [code:
     `NumberingRestart::label`]. With no restart the place is narrowed to 32 bits by a plain
     cast, which **wrapped** in principle [code]. Roman numerals: 0 renders as an empty
     string; above 3,999 it falls back to arabic digits [code: `lower_roman`].
   - When worked again: on every read; never saved [code: module doc]. The page-order digest
     is also never saved [code: `OrderDigest`].
   - Loop or missing input: no loop possible. A missing page in the order is skipped [code:
     `filter_map` over `page`].
   - Tests: `a_folio_counts_within_its_run_and_not_from_the_front_of_the_book`,
     `a_publication_with_no_restart_numbers_as_it_always_did`,
     `every_field_of_a_numbering_restart_moves_the_state_hash` (its comment: deleting the
     prefix from the hash reddened nothing until this test; found by mutation; no ledger row
     named), `deletion_restores_page_numbering`, `the_frozen_v59_bytes_carry_a_numbering_restart`
     [test].
   - Fault: the number reaches no output. No folio is drawn, the PDF writes no page labels
     and the EPUB no page list: P8-562 (SHOULD FIX, open as written) [note].
2. **Note marker numbers.**
   - Instruction: none stored; the count is code. Order is the story's block order, then
     byte offset within a block; only notes advance the count, index terms and links do
     not [code: `note_markers`, `notes_in`]. Under section scope the count starts after the
     notes in the stories the section holds ahead of this one [code: `notes_before`].
   - Arithmetic: 32-bit whole numbers; counts are narrowed from a length by a plain cast
     [code]. Rendered as arabic digits only [code].
   - When: once per composition request; never saved [code: module doc of `apparatus.rs`].
     The digits are an input hashed into the composition's input identity, not the state
     hash [code: module doc of `generated.rs`].
   - Missing input: a story that does not exist gives an empty register, not an error
     [test: `a_story_that_does_not_exist_generates_nothing`].
   - Tests: `inserting_a_note_ahead_of_another_renumbers_it_and_costs_the_hash_nothing`,
     `a_scope_decides_where_a_sequence_restarts`,
     `changing_the_note_numbering_moves_only_the_document_part` [test].
3. **List item numbers.** Not worked out on the fixed page: the emitter draws the indent
   and no bullet or number [code: list-item arm in `pubapp-validation/src/emit.rs`, whose
   comment says the marker is owed and not done]. The reflow output writes ordered or
   unordered list tags and the reading system draws the numbers; tagged PDF states decimal
   or none per list [code: `reflow/xhtml.rs`, `pdf_text.rs`; ledger P8-440 named in the
   comment].
4. **Generated lists: contents, index, list of figures.**
   - Instruction stored as: the section's generated specification (L59 item 7) [code].
   - Worked: gather entries from the sources, take a page string for each from a folio map
     the caller supplies (keyed by block and byte), join locators under one title with the
     stated separator, write the rows as tab-separated, newline-joined text [code:
     `apparatus/generated_list.rs`, `apparatus/sections.rs`]. Locators are strings the
     caller gives; this crate does no number arithmetic on them [code].
   - Answer saved: yes. `MaterialiseGeneratedList` writes the rows as the destination
     block's stored text, in the state hash, undoable as one transaction [code:
     `settle_list`; test: `a_settle_undoes_as_one_gesture`]. A preview that writes nothing
     also exists [code: `projected_rows`].
   - Loop: the settle repeats up to 5 passes (`APPARATUS_SETTLE_BUDGET`, taken from Typst's
     relayout budget). A write that changes nothing ends it. At the budget it **stopped at
     the limit**: the last pass is kept and the outcome `DidNotSettle` names the first
     moving block; the preflight turns it into the Blocking code
     "apparatus-did-not-settle" [code; test:
     `a_list_that_will_not_settle_keeps_its_last_generation`]. A pinned locator column was
     added so a settle needs one step [code: doc of `LocatorColumn`; note: triage, probe X-6].
     That one step was expected and never shown: no test or program ran a settle on placed pages,
     and every caller in the tree hands back made-up page numbers (corrected 2026-12-10 by
     cross-check) [test: every caller of the settle functions; placement card 3, L161, L162].
     `trial_settle` runs the whole settle on a throwaway copy [test:
     `a_trial_settle_does_not_touch_the_document`,
     `a_trial_settle_reports_an_oscillation_a_single_pass_could_not_see`].
   - When worked again: only when a caller runs a settle. P8-561 (SHOULD FIX, open as
     written): no route generates a contents or refreshes it after an edit, and no harness
     code calls the settle doors [note]. So a stored list keeps its old locators until
     someone settles it.
   - Missing input: a list naming a story or block the document lacks is kept as written and
     treated as cleared; a missing source adds no entry [code: doc of `in_force`,
     `generated_list_gaps`].
   - Faults giving a stale or wrong answer:
     - P8-310 (SHOULD FIX, row says half built): the export door passes an empty set of
       settle outcomes, so a contents still moving when the budget ran out exports without
       complaint [note]. Test pinning the half built:
       `a_trial_settle_reports_an_oscillation_a_single_pass_could_not_see` [test].
     - P8-712 (SHOULD FIX, open): a mark minted into a working list's destination makes the
       next materialise refuse, so the list stops regenerating. Reproducer
       `a_mark_minted_into_a_working_lists_destination_does_not_stop_the_next_generation` in
       `pubapp-doc/tests/persistence.rs`, ignored, fails when run [note].
     - P8-713 (SHOULD FIX, open): a figure inserted at a cursor inside the destination splits
       it; the next generation leaves a stray block of old rows. No reproducer [note].
     - P8-710 (SHOULD FIX, open, narrowed): naming a block holding a person's words as a
       destination replaces them at the next settle without warning [note].
     - P8-437 (closed 2026-09-16 by DC-169): a contents naming figures generated nothing,
       silently; closed by the caption hop [note]. Test
       `a_list_of_figures_that_captions_nothing_still_settles` [test].
   - Faults that differed after reopening:
     - P8-354 (closed 2026-11-13): the restore door admitted a specification naming missing
       stories or blocks, folded the dangling ids into the state hash, and a settle then gave
       an empty contents instead of a refusal [note]. Closed by keeping the list as written
       and treating the missing parts as cleared at every reader [note].
     - P8-459 (closed 2026-11-13): a legacy contents naming only figures did not open in the
       newer build [note]. Closed by reading it as a figure-only list held as written [note].
5. **Data merge.**
   - Instruction stored as: the placeholder names in block text and figure alt [code].
   - Worked: per dataset row, each complete placeholder whose name is a column becomes that
     row's value through ordinary `SetBlockText` commands; the run exports one PDF per row,
     stamped with the state hash it composed from, then undoes the row [code: merge.rs
     module doc]. Text replacement only; no arithmetic.
   - Missing input: a placeholder with no matching column passes through untouched; the
     binding report marks it unbound and lists unused columns [code: `substituted`,
     `binding_json`; test:
     `substitution_replaces_known_names_and_leaves_the_rest_verbatim`]. Corrected
     2026-12-10: the first version said the run never refuses. Before it starts any row, the
     run collects every placeholder, in text and in figure alt, that has no column of that
     name. If there is one, it refuses the whole run with a 409 whose words are "the document
     binds", the names in braces, then "and the dataset has no such column" [code: `p6_merge`
     in `pubapp-harness/src/routes/merge.rs`; script card 3, L186]. A document with no
     placeholder is refused as binding nothing [code]. After that, a row is refused only when
     its export refuses, and is reported by name while the run goes on [note: merge.rs doc].
   - Answer saved: the outputs and a run record go to a `merge/` sidecar; the document is
     walked back [code].
   - Faults: P8-351 (SHOULD FIX as written): the walk-back counted undo items rather than
     naming them, so a concurrent edit could be undone with the row [note]. The current code
     reverses the row's own item by identity and stops the run otherwise [code: doc of
     `reverse_row_item`]. P8-352: the merge route did not settle an open typing burst first
     [note].
6. **Linked-data refresh.** `plan_refresh` compares the stored catalog with a new snapshot
   and proposes per-field outcomes: added, unchanged, updated, local kept, conflict, removed,
   orphaned [code: `RefreshResolution`]. Text comparison only. A deleted record with a local
   edit is orphaned and blocks acceptance [test:
   `deletion_with_a_local_edit_is_orphaned_and_blocks_acceptance`]. The plan is repeatable
   [test: `identity_survives_reorder_and_the_plan_is_repeatable`]. Not wired to the document
   (L59 item 10).
7. **Calendar capacity** (education). Scheduled, lost and usable meetings and minutes are
   worked out by walking the declared date range [code: `Term::capacity` in `calendar.rs`].
   Arithmetic: 32-bit whole numbers. Never stored; worked on every read, the walk bounded by
   1,000 days [code: module doc, `MAX_TERM_DAYS`]. A term longer than 1,000 days is an error
   [code: error fields days and limit].

Stale-answer summary for the older system: derived values (folios, note numbers, calendar
capacity) were never saved and so were never stale [code]. The one saved worked-out answer,
a materialised generated list, is stale until a settle runs, and no route runs one (P8-561,
P8-310) [note].
