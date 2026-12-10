# Package card 3: shared files, versions, regeneration and tests

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed.

## What I read

- The lookback list; cards K, O, P, Q, door 3, 5 and 6, text 4, script 1 and script 3 (L187); parts
  of cards J, shape 1 and script 2.
- `pubapp-harness`: `routes/library.rs`, `templates.rs`, `save.rs`, `merge.rs`, `jobs.rs`,
  `assets.rs` (Fountain), `profiles.rs` (head), `export/writer.rs`, `http/routing.rs`, `wire.rs`
  (identity and defaults), `gesture_routes.rs` (rollover, stack of edits), `derivative_store.rs`,
  `snapshot_adapter.rs`; `web/panels/library.js`, `properties.js` (libraries), `web/templates.js`,
  `preflight.js` (designs); tests `tests.rs`, `tests/currency.rs`, `tests/lifecycle.rs`,
  `packaged.rs`, `web/harness.test.mjs` (the cases named).
- `pubapp-doc`: `basis.rs`, `capability.rs`, `asset.rs`, `asset_edits.rs`, `linked_data.rs`,
  `template.rs`, `apparatus/generated_list.rs`, `persistence/mod.rs`, `source_package.rs`, the
  commands for a design, a style, a swatch, a list and a stack of edits; tests `template.rs`,
  `pins.rs`, `saved_bytes.rs`, `persistence.rs`, `asset_fixture.rs`, `model.rs`,
  `repro_rescue_payloads.rs`, `geometry_migration_history.rs`.
- `pubapp-import` (`idml/apply.rs`, `docx.rs`), `pubapp-worker` (forms and versions).
- `verity-shell`: `native/source_import.rs`, `saved_pour.rs`, `new_engine.rs` (opening, changes),
  `inspector.rs`, `pdf_export.rs`, `route_sentences.rs`, `publication_cases.rs`,
  `pdf_import/audit.rs`, `tests/packaged.rs`; `verity-package` (`lib.rs`, `source_import.rs`,
  `diary.rs`, `tests.rs`); `verity-witness` (`page_diary.rs`, `recovery_inputs.rs`);
  `verity-engine/src/distributor.rs`; `verity-journal/tests`.
- `tools/acceptance/` (the runner's head, the three workflows), `tools/idml_transparency_census.mjs`
  through P8-654, `VERIFY.bat`, `.github/workflows/geometry-cross-platform.yml`.
- Notes: `journal/11-templates-and-teaching.md`, `docs/SYSTEM_ARCHITECTURE.md`,
  `docs/PUBAPP_WORKER_RUNTIME_CONTRACT.md`, `docs/architecture/PROGRAM_INVENTORY.md`,
  `docs/audit/defect_dossier_v2.md`, `archive/PUBAPP_TEMPLATES_AND_PLACEMENT.md`,
  `archive/PUBAPP_PLATFORM_CONTRACT.md`, `proposals/templates/` and the plugin plan at HEAD.
- `PUBAPP_OPEN_FINDINGS.md`: every row named here, and the search of L199; the saved sweep output.

This card holds no old code.

Sources: [code] read from source; [test] read from a test; [note] read from a comment, document,
ledger row or commit message. "Closed" is the row's own word; "open per the sweep" is the sweep's.

Two things about the tests named here. Browser cases and some server tests were archived by the
owner's ruling of November 2026; where a test I name is one of them, the card says so. The window's
node tests (`web/harness.test.mjs`) are in the tree, but the gate no longer starts that file [code:
`VERIFY.bat`].

Words used here once: a "design" is the old "template"; a "fingerprint" is a hash; a "stamp" is the
commit and state of the tree a program was built from; the "gate" is the project's full check.

## L195. The library: what it was, how it came in, and what happened on a clash

**Short answer.** The older system had two different things called a library. Neither was a package
in the guide's sense: neither stated what it needed, and neither could be checked against a list
of needs. The newer engine has no library and no template [code: search of every `verity-*` Rust
file for library and template; the only hits are Typst's own library and Rust's].

1. **The design library**: one JSON file that the browser window wrote as a download and read back
   through a file picker. This is the one of P8-243.
2. **The machine's libraries**: JSON files kept in one folder on the machine, each holding styles,
   swatches and lesson templates. Here a person took one entry at a time.

### 1. The design library (older system, browser window)

- **One file or several.** One file. It held every design (old word: "template") of the open
  document [code: `exportLibrary` in `panels/library.js`].
- **What it held.** For each design: its name, figure width, page size by name, columns and gutter,
  palette by name, a map from kinds of block to style names, a note, the line-length band, and the
  seven type settings. It held no style, no colour value and no font; it named them [code:
  `template_json`; note: the palette is "a reference, never a hex value"].
  - A design's rules for notes and generated lists (old word: "apparatus") were not in the file.
    The server's written form of a design leaves them out, and no route could set them [code:
    `template_json`, `template_payload_from`]. Nothing said so.
- **Who could make one.** Anyone with a document open in the window. The file's own head calls
  itself "a development artifact, not an interchange format. No migration path, no compatibility
  promise. Do not build anything on this shape." [code].
- **Looking it over first.** Not possible. Choosing the file started the import. No list, no
  preview, no choice of entries and no cancel [code: `importLibrary`; note: P8-81].
- **A version.** Yes: the number of the save's own version, on the file and again on each entry. It
  had to equal the running program's number exactly; older and newer were both refused. So every
  new save version ended the use of every library made before it. The words [code:
  `durableLibraryProblem`]:
  - "library is schema vN; this build reads vM. Refused rather than migrated."
  - "N entries carry a schema other than vM -- a hand-merged file, refused entry by entry rather
    than trusted by its envelope." One bad entry refuses the whole file, in spite of the words.
  - "that file does not hold a library"; "the library carries no templates array"; "That file is
    not JSON: " and the reason.
  - An earlier form has its own sentence: "that is a TEMPLATE_SCHEMA_VERSION 3 library -- the
    browser-model format died when the browser store did (s11 5c). Re-export from a current build;
    there is no migration path, as its own header said."
  - The build that wrote the file was named too. Nothing read that name [code].
- **What it needed.** Not stated. A style a design names, or a font family, could be missing; the
  import did not check [code: `template_payload_from` keeps the roles as given].
- **A limit.** 100 designs. One more is an error, for the whole file: "the library carries N
  templates; this build imports at most 100 in one file, because each import is one undoable step
  and a larger file would evict your undo history on the way in. Split the file." (P8-81, P8-119,
  both closed; tests: "templates: the durable library reader checks envelope and every entry" and
  "P8-119: the import refusal names the cap the check applied", in `web/harness.test.mjs`.)
- **A clash of identities.** Could not happen. The file's ids were never read; each design got a
  new id from the document's counter [code: `importMintBody`; test: "templates: an import body
  carries the posture whole and never an id"]. Reason recorded: an id belongs to one document, so
  a library's ids "would point into whatever document is open" [note: P8-64, closed].
- **A clash of names.** Not checked. Two designs with one name stood side by side [code:
  `MintTemplate` judges nothing].
- **A second import of the same file, or of a changed one.** Every design was added again beside
  the first, each with its own undo step. Nothing compared them [code]. The first import had no
  effect on the second.
- **Did the document need it afterwards.** No. Each design was copied in. A story also kept a full
  copy of what was applied to it. A deleted design gives the notice: "The applied values are intact
  -- the story keeps a full copy, which is what makes a publication self-sufficient on a machine
  with no library. Only Re-apply is unavailable." [code: `preflight.js`; the dash is the card's].
- **What one refused entry did.** It was counted and the loop went on; at the end the window said
  "N entries refused; see the evidence events." The accepted ones stayed [code; door card 3, L96].

Faults in this library, all closed, all older system [note unless marked]:

| Row | What went wrong | What caught it |
| --- | --- | --- |
| P8-243 | 12 designs in, 1 arrived, 11 refused as out of date | reading; see below |
| P8-140 | the gutter went through millimetres; the copy's fingerprint differed | an audit |
| P8-70 | a measured line length crossed from a page the new document never set | an audit |
| P8-68 | every imported design's figure width fell back to full column | an audit |
| P8-67 | a starter design applied twice was added twice | an audit |
| P8-21 | the form changed, its number did not; old files came in and failed later | reading |
| P8-81 | no bound on entries; a big file pushed out the whole undo history | an audit |

- **P8-243.** The test its row asked for, two designs in and two arrived, was never written. What
  was written is a scan that the loop calls one named function
  (`every_durable_write_through_records_its_undo_growth`, pubapp-harness). The row says so:
  "nothing here observes the twelve-entry import behaving", since no test could drive a file
  picker. A search of `tools/browser_behaviour.mjs` at this commit finds no import case [code].
- **P8-140.** The fingerprint that differed (shape card 1). The page printed the same. Over 601
  whole-millimetre page edges the two conversions disagreed on 116. The mend: points cross as
  points, untouched. Test: the gutter check in "templates: an import body carries the posture
  whole and never an id" [test].
- **P8-21** is the one that bears on versions. The number is moved by hand, so a change to the form
  that forgets it lets old files through. The pin is a literal in a test, put there as "the
  reminder" [note].

### 2. The machine's libraries (older system)

- **One file or several.** One file for each library, in a folder named by a setting or kept with
  the machine's preferences. With neither: "no libraries home: set PUBAPP_LIBRARIES_DIR, or run
  with a prefs home (--desktop or PUBAPP_PREFS_DIR)" [code: `routes/library.rs`].
- **What it held.** Styles, swatches and lesson templates. Not designs, not fonts. Adding designs,
  with every style and swatch they name, was proposed and not built [note:
  `proposals/templates/VERITY_TEMPLATE_CREATION_PLAN.md`, a draft].
- **Who could make one.** Anyone: "Publish" copied one style, swatch or lesson out of the open
  document. The library was made if it was not there. An entry with the same id or name was
  replaced, with no question and no history [code].
- **Looking it over first.** Yes. The panel listed each entry with one of three words: "current"
  (the document holds the same), "diverged" (the same name with another value; which side moved
  "is deliberately not claimed" as nothing records it), and "not adopted" [code].
- **A version.** None. The file had a name, a time of saving and, worked out on reading, a
  fingerprint of its bytes, which was shown and never compared with anything [code]. An old file
  with no list of lesson templates was given one when published to [code].
- **What it needed.** Not declared as a list. Two needs were met at the time of taking an entry:
  - A style based on another that the document lacks: refused by the document's own rule.
  - A style filled with a swatch the document lacks: taken, with no fill, and the window said " --
    the fill names a swatch this document lacks; adopt the swatch and re-adopt" [code]. Test:
    `a_styles_fill_re_links_by_name_and_reports_when_it_cannot` [test].
  - A missing font family was not looked for [code].
- **A clash.** The name was the identity across documents: a style's id, a swatch's name. Where the
  document held that name with another value, the button read "Adopt (overwrite)" and the whole
  entry replaced the document's, in one undoable step. Nothing said how many objects used it
  [code]. A lesson template never clashed: each taking made a new lesson, under a title the person
  had to give.
- **Afterwards.** The document did not need the library. Values were copied in, and no record was
  kept of where they came from [code; note: module head].
- **A changed library, a second time.** Nothing moved by itself. The word turned to "diverged" and
  the person could take it again. An unchanged entry offered no button, and taking it through the
  server was a change that did nothing [code: `DeclareStyle`, `SetSwatch`]. Test:
  `a_styles_verdict_moves_when_the_document_diverges` [test].

Faults, all closed unless marked:

- **P8-464 (MUST FIX).** A style lost its weight, slant, language and kind on its way into the
  file. The three words compared the same shortened form, so it read "current" on both sides. The
  trap: each new field was added to the document and to the window's form, and not to the
  library's. Found by planning work, not by a test. Test now:
  `a_styles_kind_language_and_face_cross_the_library_and_the_verdict_sees_them` [test].
- **P8-465.** An entry the build could not read was taken as a bare style, and the answer was
  success. The first mend still let a weight of minus one through, since "wrong" read the same as
  "absent". Test: `an_entry_this_build_refuses_is_refused_by_name_and_never_adopted_diminished`,
  with ten bad entries [test].
- **P8-467.** The two forms were then compared one way only; the other way was wrong. Test:
  `every_key_the_wire_row_carries_crosses_the_library_entry_or_is_excused_by_name` [test].
- **P8-305.** Both routes had shipped with no test on either side.
- **No row:** two kinds of swatch could be put into a library and not taken out: a spot ink and a
  tint (a percentage of another swatch). Both answer: library swatch "NAME" declares no colour
  [code: `p6_library_adopt_reply`]. A bad colour number in a swatch was read as zero, not refused;
  the ten bad entries of P8-465 are all styles [code]. None caught either.

### Other things called a library (older system)

- The colour profiles a machine holds were called its profile library. It was a list made by
  scanning folders, not a shared file. L191 and L192 ask about it.
- Folders of pictures, remembered by the browser, were called library roots [code: `assets.js`].

## L196. How an outside tool learned what it could ask, and what broke when that changed

**Short answer.** By reading the code. No list of the ways in was ever written for a tool, and none
carried a version. The older system's architecture note says so: the local ways in "are an internal
boundary, not automatically a stable public SDK", and a later plugin kit "must declare its own
stable route subset before compatibility is promised". None was declared [note:
`docs/SYSTEM_ARCHITECTURE.md`]. The one part made for a program of another kind, the job worker,
was the one part with versions.

### What there was to read, older system

- **A table in the code.** One function names every way in that changes or asks something, 148 at
  this commit by my count, and sorts them into six classes by what they touch: 107 change the
  document, 17 only read, 8 write beside it, 8 touch the machine, 7 replace the open document, 1
  is the typing lane. Two families for jobs and pictures are named by their beginning. There are 21
  more that only read [code: `route_class`, `route`]. No tool could ask for this table.
  - It was made in October 2026. Before it, whether a request had to name the state it was made
    against was decided by how the path was spelled (P8-588, closed; door card 6).
  - Test: `every_dispatched_route_declares_its_currency_class` (pubapp-harness
    `tests/currency.rs`) compares the table with what the server answers, both ways, and sends each
    changing request with no state named [test]. It is archived and no longer runs (P8-588).
- **Two replies a tool could ask for.** One gave the build's engine, its fonts and their licences.
  One gave the defaults, the limits and the words allowed in a field, among them the names of all
  125 kinds of change [code: `identity_json`, `defaults_json`]. That is the nearest thing to a list
  a tool could ask for. It named kinds of change, not the ways in nor their fields, and it had no
  version. The browser window used it; no tool that drove the server read the list of
  kinds [code: search of `tools/`].
- **A refusal of unknown fields.** Each way in kept its own list of field names and refused any
  other, so a tool with an old field was told by name. A field left out was told by name too
  [code: `body_with_known_keys`; door card 6, P8-52 and P8-240].
- **Nothing told a tool that a reply had changed.** A field gone from a reply was simply absent
  [code]. See P8-654 below.
- **A list of what a person may do.** Every kind of change was sorted into one of seven kinds of
  authority, for a use that was never built: "There is no `who` in this crate" [note:
  `capability.rs`].
- A generated index of the program, for its own builders, named handlers and which tests read them
  [note: `docs/architecture/PROGRAM_INVENTORY.md`]. Tools did not read it.

### The worker's forms, older system

Each form carries a whole number, and a reader names what it takes [code; note:
`docs/PUBAPP_WORKER_RUNTIME_CONTRACT.md`]:

| Form | Version now | Older ones read |
| --- | --- | --- |
| the worker's settings file | 4 | 2 and 3 |
| a stored job | 5 | 1 to 4 |
| a job's stored progress | 2 | 1 |
| what an adapter is handed | 5 | none |
| what an adapter answers | 1 | none |
| the checked copy of the save | 1 | none |
| the settings for who may control jobs | 1 | none |

- A wrong number is an error: "worker manifest schema is absent or unsupported", "adapter input
  schema is absent or unsupported" [code]. It does not say which number was found or is wanted.
- An older settings file is read with less allowed: version 2 only on the same machine, version 3
  only one action at a time. A stored job is rewritten in version 5 on its next change [note].
- An unknown field is refused in each of these forms [code: `exact_fields`].

### Newer engine

- A command line. A bad one gives the reason and then one usage line (door card 5, L100). No list,
  no version of the form, no way to ask [code: `pdf_import.rs`, `native/mod.rs`].
- Other Rust code calls its functions; the compiler is the list. The kinds of change are numbered
  by hand, 1 to 27, and a test pins number and word (door card 6, L104) [test].

### When a way in was renamed, removed or changed, older system

| Change | What broke in the tools | How it was found |
| --- | --- | --- |
| the state moved from a header to a field (P8-650) | nothing: both were read a while | a search |
| a reply's counts moved one level down (P8-654) | one tool measured nothing | a review |
| the window's panels learned to fold (P8-288) | 7 of 39 browser cases | the suite, as red |
| a way in lost its last caller (P8-231) | nothing used it; it was deleted | a test's list |
| ways in with no caller at all (P8-126) | 4 of 39 in August | a search, then a test |

- **P8-650 (closed 2026-10-05).** The browser window had moved to the new field two days before. A
  note said the old header would go in "the next commit"; none did it, and nothing said when it
  should. Nine tool files and the project's own raw tests still sent it. The trap: an old
  spelling kept for a while, with no end written down, stays. All senders were moved first, then
  the header was refused. One of the 9, `author_template.mjs`, was deleted as dead, so 8 were
  moved. Test: `a_mutation_naming_its_revision_only_in_the_retired_header_is_refused_as_naming_none`
  [note; test]; archived since, so it no longer runs.
- **P8-654 (open per the sweep).** A tool that counts see-through items in import files read the
  counts from the top of the reply. They had already moved inside it. The tool printed "NOT
  MEASURED" for every file, from the commit that said it mended this until October. A note said it
  was fixed. Later a second count changed its meaning under the same name, and the tool's label
  was then false. What would close the row: "a test or check that fails when a census reads a key
  the reply does not carry". None exists [note].
- **P8-288 (closed).** "Nothing was wrong with the product." The tool found controls by their words
  and their place; the words gained an arrow and the place was folded away. It now asks the window
  which part hides a control [note].
- **The test that kept the list.** `every_p6_route_has_a_caller_or_a_named_reason` fails when a way
  in has no caller in the window and no written reason. It looks for callers in the window only,
  not in the tools [test]. At this commit it names one way in with no caller (deleting a design)
  and five used only from outside the window: the SVG export, two for EPUB and two for jobs.
- **Not found:** any test that ran a tool against an older or newer server than its own (searched
  `tools/`, `VERIFY.bat` and the `pubapp-harness` tests for a version check between a tool and the
  server). The tools lived in the same repository as the server.

### The acceptance tool's steps with no way in

**13**, in three workflow files of 62 steps in all [code: counted in
`tools/acceptance/workflows/`]. All were written on 2026-09-23, before the runs. Each had to name
an open ledger row and say what was wanted, or the whole run was refused; the report shows it as
not run, never as passed [code: `workflow_problems`; test:
`test_a_step_no_door_performs_names_an_open_row_and_what_it_wanted`].

| File | Steps | No way in | What was wanted (row) |
| --- | --- | --- | --- |
| a long book | 21 | 6 | facing pairs of parent pages (P8-563); footnotes, and an endnote |
| | | | (P8-559, two steps); title, identifier and date (P8-565); a |
| | | | contents made and made again (P8-561); page numbering (P8-562) |
| a designed report | 19 | 3 | a table cell across two columns (P8-568); a named ink |
| | | | (P8-569); overprint on a heading (P8-537) |
| a catalogue from data | 22 | 4 | a tint of a named ink (P8-569); records placed in the document |
| | | | itself, a record proofed for press, and a record's picture in |
| | | | its own frame (P8-574, three steps) |

- By kind: 7 want something set that no request could set (P8-565, P8-562, P8-563, P8-537, P8-568,
  and P8-569 twice); 3 want notes and contents set on pages (P8-559 twice, P8-561); 3 want more of
  the data merge (P8-574).
- All nine rows are open per the sweep. P8-559 and P8-568 lack more than a way in: nothing moves
  a note's body when its mark moves, and the model has no cell that spans another [note].
- The tool learned each way in by its author reading the code and "from probes of the doors on
  harness build" so-and-so; two of the three files record the build [note].

## L197. Stored results that named their maker's version, and what happened when it had changed

**Short answer.** No single rule. On a mismatch an approval was refused in words, a saved page was
offered to the author, a small cached picture was deleted and made again, and an ordinary page of
the older system was made again with no word at all. The version of every program part, 0.1.0, and
of Typst, 0.15.1, stood still for the whole history (card text 4, L141), so most of this was proved
by tests that edit the saved name, not by a real change. One name did move all the time: an
approval also named the commit the program was built from.

### Older system

Its maker's name is one value of four parts: Typst's version, the font set's fingerprint, the
number of the written-out Typst source (15) and of the reading-back rules (7). It is called the
engine below.

| Stored result | What it named | When the maker had changed |
| --- | --- | --- |
| an approval | the engine, and the program's own build | refused, in words |
| a job and each file it made | the same, from the approval | refused, in words |
| the copy without history (card Q) | the same | refused if not the approved one |
| a figure's line height | the engine, and a fingerprint of the type | kept; a warning |
| a design's line height | the engine | kept; a warning in the window |
| a data-merge run's record | the engine | kept as history; never compared |
| a delivery's record | the engine | kept as history |
| a screen-size picture on disk | a named policy, version 1 | deleted, made again, no word |
| the identifier inside an exported PDF | for press, the colour engine and the colour rule (2) | a |
| | | new file has a new one |
| the document's fingerprint | its own edition (18) | never equal to an older edition |
| pages held in memory | the engine | not found under the new name; made again |

- **Not named at all.** Lines and pages are not saved, so they were set again at every open by
  whatever engine was there, and the author was not told if they moved (card P, L83). A picture
  made from a stack of edits or a crop recipe kept its recipe and no name or version of the code
  that worked it [code: `AssetRecipe`, `asset_edits.rs`]. The rounding in that code was therefore
  never changed, since a changed result would not be found again (L198, item 5; L194). No importer
  left its name or version (L184).
- **An approval.** Checked before anything was made from it. The words: the approval "NAME" speaks
  for the engine that composed it, and the engine composing now is another, so nothing was made
  from it; approve this engine's composition [code: `moved_refusal`]. A changed document and a
  changed kind of output have their own words. One function answers all such questions, in the
  order document, engine, output [code: `Basis::moved`].
  - **What it named was more than it was meant to.** The ruling was "An approval speaks for an
    engine, not for a commit" [note: DC-107]. But the text compared is the whole reply that
    describes the engine, and that reply also holds the build stamp: the commit, and whether the
    tree was clean [code: `identity_json`, `facts.engine`, `verified_approval`]. So any new build
    made every earlier approval stale (card script 2, L182), and a worker built from another commit
    refused the job. An
    audit ran it: changing only the stamp gave the refusal (register EX-24) [note]. No ledger row.
    The tests of the comparison use a made-up engine with no stamp in it, so they pass [test:
    `basis_tests` in `save.rs`].
  - An approval from before the kind of output was recorded is read as one for the screen, and
    refuses a press file by name [test:
    `an_approval_recorded_before_posture_existed_delivers_media_neutral_and_refuses_press_by_name`].
- **A job on another machine.** "this worker's font and engine set differs from the approved engine
  identity" [code: `snapshot_adapter.rs`].
- **A figure's line height.** The warning is called `figure-basis-stale` and names both engines.
  The number stays until the author asks to fit the figures again [code; note: P8-643].
- **A design's line height.** The window says: "NAME" was measured under a different engine build,
  so its measurement is not comparable with this page. It adds that the design still applies
  [code: `preflight.js`]. The server's own check of the same number compares numbers and not the
  engine, so the two can disagree: P8-649, open per the sweep.
- **The screen-size picture.** The note on it says why the name is there: the pixels had changed
  twice in one week for the same source (P8-168, colour profiles; P8-169, turned photographs), and
  a store on disk without the name would have served the old ones "indefinitely, with no signal".
  "The risk is not hypothetical; it already happened twice and only the cache's mortality hid it."
  The name has stayed at 1 since [note: `derivative_store.rs`; git history].

### Newer engine

| Stored result | What it named | When the maker had changed |
| --- | --- | --- |
| the page diary beside the save | Typst's version, the rules' name, each font by seal | see below |
| an imported PDF's placing | the program's and Typst's versions, the rules' name | not used |
| an imported shape or picture | the form of its seal, version 1 | not used |
| a turned picture's outer box | a method number, 1 (card shape 1, L108) | a sentence |
| a placing by the engine's own rules | the rules' name and number, 8 | kept beside, compared |
| the PDF audit's report | each outside tool's version and fingerprint | the tool is refused |

- **The page diary.** On opening, the page is set afresh and compared with the saved one.
  - Same places, another rules' name: the page opens, and the report says which: "Page N, frame F
    used X with Y. The current layout uses X with Z." No question is put [test:
    `publication_reports_a_rule_change_that_keeps_every_position`].
  - Any place, font or line differs in text set by the pour (Typst's lines), with every drawn shape
    saved: the saved page is shown and the author must choose: "Keep recorded placement" or "Fit
    document anew". In text set by the simple placer a difference is only reported (corrected
    2026-12-10 by cross-check; card P, L83) [code: `Snapshot::changed`]. Until then every edit and
    every save is refused with "Open Last reopen verification in the Inspector to keep the recorded
    placement or fit the document anew." [code: `new_engine.rs` `take`, `package`]. The choice is a
    record in the journal, so it can be undone and is saved [test:
    `publication_reopen_ruling_survives_save_history_and_reexport`].
  - The saved page cannot be drawn, as a font file is not the one recorded: "Exact replay is
    unavailable." and the reason; only fitting anew can be chosen [test:
    `publication_explains_an_unavailable_recorded_face_and_allows_refit`].
  - A diary too old to hold the places is reported and the page is set afresh, with no choice [test:
    `publication_reads_the_real_v2_package_and_preserves_its_source`, on real saved files].
- **An imported PDF's placing.** The versions are folded into one seal with the text, the frame and
  the fonts. If the seal differs, the kept places are not used and the text is set by the ordinary
  rules. The reason given is "Not replayed: the text, its marks, its frame or its fonts changed
  after the import." After a change of program version that sentence would be false: nothing in it
  names the version [code: `placement_inputs`, `route_sentences.rs`]. No ledger row says so, and no
  test changes the version (searched the ledger and the `verity-*` tests).
- **An outside tool's version.** The audit asks for two exact versions, one program at 26.07.0 and
  the other at 25.07.0: "PATH must identify itself as VERSION." [code: `checked_tool`]. P8-781, open
  per the sweep, notes that they differ. The program that makes pictures during an import is not
  asked its version, and none is saved with the picture [code: `paint.rs`; P8-775; L180].

### Faults of a result made again, or trusted, without a word

All older system. "Closed" is by the row; none of these is listed as open unless said.

- **P8-233 (closed).** Letters given a new face were drawn by the engine and left out of the key of
  the stored page, so the page from before the change was served. It was the same fault as P8-228,
  "one commit later on the same struct". None caught it; found by reading.
- **P8-138 and P8-150 (closed).** The version stamped into results could have named an engine the
  program did not use (card text 4).
- **P8-117 (closed).** A fifth part added to the engine's name would have compiled everywhere and
  been carried nowhere. No test can ask about a part that does not exist, so the mend is a compile
  error.
- **P8-460 (closed, MUST FIX).** The gate compared the label of a stored page fingerprint and never
  its value, so the old value stood under the new number for three weeks. Test now:
  `test_a_wrong_value_under_the_right_label_is_refused` [note].
- **P8-320 (open per the sweep; its row says closed).** A document gave one page fingerprint as the
  check to run; two later changes of number meant no build could make it, and a healthy program
  looked broken.
- **P8-59 (closed).** The check for "another engine" read a field the server never sent, so it could
  never fire.
- **P8-49 (closed).** A check compared a result with a stamp made from the same request, so it could
  refuse nothing.
- **P8-643, then P8-648 (both closed).** The warning on line heights first fired after every edit;
  the mend then missed a real change (body size doubled, 12.141 pt to 24.282 pt).
- **P8-642 (closed) and P8-550 (closed).** The reverse kind: an edit made during a delivery, and a
  press file held to a screen approval, were both reported as the engine giving two answers to one
  question. Neither was.
- **P8-647 (open per the sweep).** Four replies carry no name of their maker: the SVG, PDF and
  Fountain exports and the list of overlaps.

## L198. Making content again over content a person could have changed

**Short answer.** Four ways were used to tell a person's change from the program's own output: a
lock, so that no change could be made (the generated list); a fingerprint of the thing as first
made (the newer engine's PDF import); a kept copy of the last value (designs, and a plan for data
that was never wired in); and nothing (the rest). Only the newer engine's reopened page and the
unwired plan ever put the choice to the person. Where nothing was kept, the older system mostly
added beside and did not replace.

### Older system

**1. A generated list** (contents, index, figures), written into a block as plain words.
- How it told: it did not compare. It locked the block's words, and at the next making it replaced
  the whole text. If the new text and the pinned column were the same, nothing was recorded [code:
  `materialise_generated_list.rs`]. The face, alignment and place in a list stayed as the person
  set them [code].
- The refusal of an edit: "block B is generated by section S, so its text is written by the machine
  and an edit here would be replaced by the next generation: change what it is generated FROM
  instead -- the heading, the index term, or the specification itself" [code].
- A list that makes nothing now still locks its block: "...it still owns the block, so an edit here
  would be replaced if the list came back into force", with two ways out [code]. The owner ruled
  that: "lock it and add the control" [note: P8-710].
- What got past the lock, all open per the sweep:
  - **P8-710.** Naming a block that already holds a person's words as the list's place is accepted
    with no word, and the next making writes over them. Measured: "My own reading list" became an
    empty line. Its test is ignored and fails when run:
    `naming_a_block_holding_a_persons_words_as_a_lists_destination_is_not_silent`.
  - **P8-712.** The lock is asked by two commands only. A mark put in the list's block is taken,
    and every later making is refused: "block B carries apparatus marks, and a generated list
    replaces its whole text: every offset into the text being replaced would be stranded, so..."
    The list stops being made again. Test, ignored, fails when run:
    `a_mark_minted_into_a_working_lists_destination_does_not_stop_the_next_generation`.
  - **P8-713.** A figure put in at the cursor splits the block; the next making leaves the second
    half as a stray block of old rows. No test.
  - The rows name 14 commands that take a block and do not ask the lock [note].
- **P8-456 (closed).** A list could be made the caption of a figure it gathers, and then fed its own
  words back to itself: 5 passes and not settled. Refused now, both ways round.
- Tests of the lock: `the_destination_of_a_list_with_no_source_left_stays_locked`,
  `the_destination_of_a_figure_only_list_stays_locked` (pubapp-doc) [note].

**2. A design applied** to a story that already has one, or that a person has changed since.
- How it told: the window kept the values it had applied and compared each with the page now. It
  said "N fields differ" and listed old and new, up to four, or "no drift" [code: `library.js`].
  That copy lived in the window only; after a reload it was gone [note: journal 11; no row].
- What it did: replaced. Before it, the person saw a strip with every value as now and after, and
  the server's answer to a trial: "Would change: ..." with counts, or "The document already holds
  this design, so applying it would change nothing and record nothing." [code]. Then it set the
  story's type and the size of every figure in it, also figures a person had sized one by one; the
  strip gave only their count [code: `apply_template.rs`].
- The notice on a changed page: "Drift is the editing mechanism, not a warning about one: change
  what you like, then Update template to keep it or Re-apply to discard it." [code].
- One undo step put all of it back [test: `re_applying_the_same_design_changes_nothing` holds the
  no-change case; door card 3 has the group].
- **P8-77 (closed).** While the strip stood open the person changed a margin; Apply then put the old
  margin back, as the values were frozen when the design was picked. Found by an audit.
- **P8-61 (closed).** "Update template" changed the window's copy and not the server's, so a later
  apply put back the design the person had replaced, "as a counted success".

**3. A second import of a file.**
- How it told: nothing was kept to compare with. Word, PDF, IDML, scan and Fountain imports all add
  a second copy; none looks for what an earlier run brought [code: the importers' story ids take the
  first free number; note: "the import is additive, never a replacement"].
- Two places took care not to replace: Fountain makes a style only where the document has none, "so
  an import can never overwrite what a person authored" [note: `assets.rs`]; a picture with the
  same bytes is kept once [test: `importing_the_same_bytes_twice_returns_one_id`]. IDML colours
  were made again each time as new swatches, but a named ink already held is refused (card script 3,
  L187, which takes each maker in turn) [code: `idml/apply.rs`].
- **P8-195 (closed).** Story ids restarted at zero in each run, so a second import refused every
  text frame it held: "frame 0: story idml-0 already exists". Test:
  `a_second_import_mints_story_ids_the_document_does_not_already_hold` (pubapp-import). It asks for
  two stories, since counting refusals alone would pass a mend that dropped the second.

**4. A data merge.** It put each row's words in, exported, and took them out, so it made nothing
again. It told its own change from a person's by the name of its own undo step: if another is on
top, "the top of the undo stack is X and this row's own item is Y, so the run will not reverse it:
something else wrote to the document while the row was composing", and the run stops [code]. Before
that it counted steps, and a person's typing could be undone with the row (P8-351; open per the
sweep, its row says closed). It then checks that the document is back where it was [code].

**5. A picture's stack of edits.** The whole stack is stated each time and worked from the first
picture, never on top of the last result. Every figure wearing the old result is moved to the new
one in one step. The old result is found by working the old stack again and looking for a picture
with those bytes. If none is found, the program takes the first picture as the one worn, and
figures wearing the old result are then left as they were, with no word [code:
`p6_asset_edits_reply`]. That would happen if the code that works a stack ever gave other bytes, so
its rounding was held still by tests: `a_composite_cut_before_the_arithmetic_moved_is_still_rebound`
and `a_composite_cut_before_the_arithmetic_moved_survives_a_save_and_reopen` (pubapp-harness). The
old result in them is cut by code written apart from the product's, on sizes where the two ways of
rounding part [test].

**6. Taking a library entry again.** Compared by value against the document, with "Adopt
(overwrite)" for a difference (L195).

**7. A term rolled over to the next year.** The order of lessons and the pacing of the new term are
replaced, with no look at what was there. Changes to lessons go in only where the person approved
one that the program itself proposes: "T proposes no KIND for lesson L" [code].

**8. Refresh from outside data: planned, never wired in** (card K). It kept for each made field the
last value from the source, the value now and the person's own. Seven answers: added, unchanged,
updated, local kept, conflict (both changed), removed, and orphaned (the record is gone but the
person changed it, which stops acceptance) [code: `RefreshResolution`; test:
`deletion_with_a_local_edit_is_orphaned_and_blocks_acceptance`]. It is the only three-way
comparison found in either system.

### Newer engine

- **No generated list, no design, no merge** (card K; card text 4).
- **A second PDF import** makes a new file and refuses a name already in use, so it never meets an
  earlier import [code: `pdf_import.rs`, create mode].
- **An imported thing a person may have changed, on export.** Three fingerprints, each taken at
  import and again at export:
  - Text in a frame: text, marks, frame, fonts, colours and the two versions. Differs: set by the
    ordinary rules, with one of 22 reasons shown, such as "Not replayed: the text, its marks, its
    frame or its fonts changed after the import." [code: `route_sentences.rs`].
  - A plain shape: its box, and its fill colour. Differs: drawn from the stored shape [code].
  - A picture holding the source's own bytes: frame, crop, bytes, size, profile and turn. Differs:
    drawn from the stored picture [code].
  - For shapes and pictures nothing is said to the author [code: `pdf_export.rs`].
- **A page set again on reopening:** kept, compared and offered (L197).
- **A linked picture whose file changed:** previewed and confirmed by the person (card J, L58).

## L199. Tests of the trip, tests of every field, tests that missed, and the other faults

**Short answer.** No test carried a save from one machine to another, and none had an older build
open a newer save. What was tested: a second process, a copied folder, real old files kept in the
tree, and a copied program. Every stored field of the older system was walked by tests that read
the list of fields from the source. The newer engine has no such walk.

### Tests that carried a document from one place or build to another, and what each compared

Older system:
- **Old files kept in the tree**, 74 of the 75 versions of the save that can be read (version 26
  has none, P8-186). One or more tests open each; most compare the document's fingerprint with one
  kept beside the file. `every_readable_schema_version_has_a_fixture_and_a_reader` fails when a
  version has no file or no test [test: pubapp-doc `tests/pins.rs`].
- `every_fixture_replays_and_second_saves_without_displacement`: each old file is opened, changed,
  saved, opened and saved again; the second save must equal the first byte for byte [test].
- `a_fresh_process_replays_to_the_same_state_hash`: a second process on the same folder; the
  fingerprint only [test].
- `the_mirror_holds_a_second_recoverable_tree`: the second copy of the folder, opened as a document;
  the revision and the picture's bytes [test].
- `a_portable_source_package_is_deterministic_and_reopens_without_history`: unpacked in a new
  folder; fingerprint, picture bytes, no records (card Q) [test].
- `a_rescue_file_restores_typed_text_in_a_copy_taken_before_the_failure`: edits that could not be
  saved, put into an older copy of the folder; the typed words [test].
- `a_composite_cut_before_the_arithmetic_moved_survives_a_save_and_reopen`: an older build's result,
  made by hand, saved, and opened by a new session in another folder; which picture is worn [test].
- `complete_lifecycle_acceptance_fixture_reopens_and_delivers_one_snapshot`: edit, save, close,
  open, approve, run as a job from an unpacked copy, deliver; the fingerprint, the order of reading
  and the files [test].
- **The program copied to a clean folder.**
  `a_copied_shell_checks_itself_outside_the_repository_and_closes_in_order` starts and closes it.
  `a_copied_native_check_draws_a_page_of_a_real_package_the_same_in_two_processes`: two runs draw
  page 1 of a real save; both pictures equal, and equal to one kept from one machine (verity-shell
  `tests/packaged.rs`) [test]. The same test for the
  server, `a_copied_executable_starts_outside_the_repository_with_no_story_file_beside_it`, is
  archived and does not run.
- **The acceptance tool:** save, close and open, then the same export; equal file bytes [note].

Newer engine:
- `opens_in_another_process_with_lengths_marks_and_history` (verity-package): a second process; all
  records, pages, frames, chains and texts, then Undo, Redo and the next id [test].
- `publication_round_trip_keeps_three_sources_and_the_selected_unit` and
  `publication_preserves_magazine_and_long_paragraph_positions` (verity-shell): a second process;
  letter places in the window, the diary and the PDF. In the second process the first test looks at
  one letter only; the other compares every letter (corrected 2026-12-10 by cross-check) [test].
- `publication_reads_the_real_v2_package_and_preserves_its_source`: the one real save from an
  earlier build that is kept; the words only, as its places were not saved [test].

**Between machines.** A hosted check for three systems (Windows, and Linux on two kinds of
processor) was written to compare the document's fingerprint and the page's. It starts by hand, and
no result of it is in the tree: P8-292, open per the sweep. It measures sample documents; it does
not carry a save. An audit did run the tests of the older system on Linux: 17 failed, since saves
made on Windows held a claim file that Linux read as a live writer (register EX-20; P8-653, card P).
With the files removed all 17 passed [note].

**There and back.** Not found for either system: a newer save opened by an older build, or a save
changed by a second build and returned. Searched the test names of every `pubapp-*` and `verity-*`
crate and `tools/`. The refusal of a newer version is tested, by raising the number in the file:
`an_unknown_checkpoint_schema_is_refused_by_its_stable_code` [test]. The ledger says why it
matters: a newer journal meets an older reader as damage, not as "from a newer build" (P8-100).

### Tests that walked every stored field

Older system, all in pubapp-doc:
- `every_saved_field_holds_a_value_in_a_stored_file`: reads from the source every field of every
  type that is written to disk, nested ones too, and asks that each stands in a stored file with a
  value that is not empty. 14 fields are excused by name with a reason [test: `saved_bytes.rs`].
- `every_command_wire_field_appears_in_a_stored_record`,
  `every_checkpoint_kind_saves_its_stored_elements`: the same for each request, and for each kind
  of thing [test].
- `every_persisted_wire_structs_field_count_is_pinned`: a count for each saved type, 360 fields in
  74 types by its comment. It was written after a field was added with no new version and "the
  whole suite stayed green" [note].
- What these prove is that a field is **written**. That it comes **back** rests on:
  - `the_all_kinds_fixture_survives_a_checkpoint_and_reopen`: one document with every kind of
    thing; the fingerprint before and after [test].
  - `every_persisted_template_field_changes_the_reopened_document` (card O): designs only. One
    field is changed at a time; the two reopened documents must differ, and so must their
    fingerprints. 31 rows at this commit. The test is not a walk: its rows are written by hand, and
    the line-length band and the rules for notes and lists, both saved with a design, have no row
    [test]. Each is held by a test of its own (corrected 2026-12-10 by cross-check):
    `a_templates_measure_band_moves_the_state_hash`,
    `a_frozen_v35_package_holds_the_measure_band_its_template_declares` and
    `the_frozen_v73_bytes_carry_a_design_that_offers_apparatus` (same file) [test]. The comment says
    a new field is added "by discipline rather than by compiler".
  - Every field in the fingerprint: `every_typography_field_moves_the_state_hash` and its
    neighbours (card O).

Newer engine: **none found** that reads the list of fields from the source, or that saves and
reopens each one (searched every `verity-*` test for every, field and walk). There is a walk written
by hand over the journal's records (corrected 2026-12-10 by cross-check): `verity-journal/tests/
seal_form.rs` changes one input of an action at a time, for the first 21 of the 27 kinds, and one
field of a record at a time, and asks that the bytes or the seal change; for example
`add_page_width` and `the_docket_is_sealed`. Swatches, shapes and pictures have cases of reading
back; tables and print settings only a case that tells their kind from the others [test]. What
stands beside it: every kind of change is recorded and replayed to an equal project (door card 6,
L104); a record with a missing or extra part is refused; and each feature has a test that saves,
opens and undoes it (tables, swatches, profiles, shapes, pictures) [test: verity-package
`src/tests.rs`].

### Tests that passed only because the thing at risk was not there

All older system unless said; all closed by their rows unless said [note].

| Row | What the prepared document lacked |
| --- | --- |
| P8-62 | no old file held an applied design, so the new reader of one was never tried |
| P8-1 | the test saved in full first, so the journal was never replayed |
| P8-37 | 25 opens fell back to an older save with no word; no test asked if one was refused |
| P8-212 | the document with every kind was never written to disk, only fingerprinted |
| P8-42 | "old" files were made by the new writer, so they changed as it changed |
| P8-166 | every speed figure came from a document with no picture |
| P8-236 | every page in the repeat tests had one shape, so the two-pass road was never run |
| P8-438 | two stories never shared a block's id, as any import of many frames does |
| P8-12 | the prepared design had no font family, so a missing family could not show |
| P8-159 | window tests spoke the old names; 239 passed while the screen read "NaN" |
| P8-591 | window tests gave the margins in a form the server never sends |
| P8-595 | the same, with an invented field (open per the sweep) |
| P8-222 | five changes put into the server's own code failed no test |
| P8-209 | five import files were kept as witnesses and no test read them |
| P8-139 | no old file held a carriage return, so git's rewriting of line ends was not seen |
| P8-780 | newer engine: no PDF held a space, so counting spaces wrongly passed (open) |

- The way out that the ledger names is the same each time: the prepared thing states what it must
  hold, and the test fails when it does not [note: P8-1, P8-295].
- **P8-65 and P8-86 (closed).** The tool that made the old files would, run as its own notes said,
  write today's form under an old version's name, and in one case the fingerprint beside it, so
  every test would still pass. Both now refuse to write over a file that exists.

### Other faults on plugins, jobs, libraries, outside programs and versions

**How they were looked for.** The ledger holds 818 rows. A search of every title, and of every
row's text for the worker, the library, the merge, the outside PDF programs and the version
numbers, matched 166 [note].
- 43 are named in the question list or in this card above.
- 72 are in earlier cards and are not told again. The ones on jobs and outside programs are P8-551,
  P8-652 and P8-664 (card script 2), P8-610, P8-611 and P8-419 (cards script 2 and 3), P8-430 and
  P8-604 (door card 6), P8-773 and P8-782 (door card 5), and P8-336, one save form for two products
  (card package 1).
- 51 are left. 27 are told below. 24 are set aside at the end, with the reason.
- **Plugins: none.** No row is about a plugin.

**Jobs, deliveries and libraries**
- **P8-612 (closed).** A library, the file of rows and a merge's marker were cut to nothing and
  written again in place. A crash there left a torn library: every entry lost, and every later
  publish refused as "not a library". A file of rows cut at a line's end reads as a shorter file.
  25 places wrote files by 8 ways of naming. Found by listing them all; none caught it.
- **P8-545 (closed, MUST FIX).** A press job with no print condition recorded was written with a
  screen colour profile over print inks, and handed on. Test now:
  `a_press_file_whose_output_intent_is_not_a_process_condition_is_blocked` [note].
- **P8-475 (closed).** The library's name, typed, was emptied by a redraw before the click.

**Outside files and programs**
- **P8-505 (closed, MUST FIX).** A grey or four-ink JPEG went into a PDF labelled as three-colour,
  with the wrong profile. In a reader, 65.6 per cent of the picture came out white. Files already
  made were not mended.
- **P8-692, P8-760, P8-761 (open per the sweep; the first says closed).** Fetching fonts: a fetch
  cut short left whole font files for ever; a folder that is a link is followed; a link put in place
  during the fetch is followed. The last was read, not run.
- **P8-97 (closed).** A picture's path with a line break in it (legal on Linux) made the save's list
  of pictures unreadable, "by bytes this build wrote", for good.
- **P8-79 (closed).** A measuring page was set to run at night and never tried: its request was
  refused, and two of three fields it read did not exist.

**Versions and their names**
- **P8-286 (closed, MUST FIX).** Four commits needed a file that was never committed. The program
  could not be built from what was stored, and every check was green, as each ran on a working
  folder that held the file.
- **P8-137 (closed, MUST FIX).** The second copy of a save kept the first list of pictures for ever,
  so after a picture was added the copy would not open. Same family as P8-92.
- **P8-72 (closed).** Two names that became one after trimming: the second silently won.
- **P8-14 (closed).** Two models of a design, one in the window and one in the server, disagreed on
  what was legal: all 7 starter designs were allowed by one and refused by the other.
- **P8-294 (closed).** A page fingerprint was sent with no name of the engine beside it, so it could
  be compared with one it must not be compared with.
- **ST-16 and ST-29 (closed).** The name written in a save said "v3" while the save's version was 6.
  It was decided that the name is the wrapper's and not the content's. It can never be corrected:
  it stands in every file.
- **A number copied into words goes stale.** P8-28, P8-39, P8-252, P8-255, P8-260, P8-366, P8-370
  and ST-33 (all closed), and P8-340 (open per the sweep; its row says closed). A guide stated the
  save's version, and was four behind two days after it was mended by hand. A list of what each
  version changed stopped at 29 while the version was 33. The check that saw a later gap printed it
  on every run and could not fail, so nobody read it. The mend each time: no number in words, or a
  test that reads both.
- **P8-364 (closed).** The one place that states the order of fields in the list of pictures gave 8;
  9 are written.
- **P8-335 (open per the sweep; its row says closed).** Asked before anything was built: two
  products writing one form of save, where one might write what the other cannot read. Ruled: one
  form.

**In the notes only.** An audit in October 2026 kept its own register. These have no ledger row, by
its own words, and the code at this commit still has the first four [note + code]:
- **EX-24.** An approval also names the program's build (L197).
- **EX-56.** A fault of the worker's own machine (a folder it cannot write, a program gone) is
  charged to the job. One badly set up worker used up all 3 tries of a job. The worker has no way to
  hand a job back.
- **EX-66.** One action that fails for good marks the whole job spent and drops the leases of the
  others, so their results are refused.
- **EX-57.** "Validate" answers done without asking if the worker's engine is the approved one;
  compose and export do ask.
- **EX-63.** The identifier in a press file does not take in the table of inks, so two files that
  differ only there could share one. Read, not run.
- **EX-119.** Saving the window's settings left out the choice of memory size, so each save reset
  it.
- EX-10, EX-33, EX-34, EX-64 and EX-118 are in card script 3.

**Set aside, 24 rows.** Their titles or text hold a search word and they are about something else:
- drawing and colour in the PDF: P8-506, P8-507, P8-516, P8-517, P8-525, P8-554, P8-557;
- the window, its settings and its server: P8-155, P8-268, P8-423, P8-661, P8-741;
- how the project kept its documents and checks: P8-253, P8-284, P8-327, P8-331, P8-333, P8-388,
  P8-26, P8-35, P4-19;
- the shape of the code, the order of writes in a save, and litter from tests: P8-427, P8-104,
  P8-707.

