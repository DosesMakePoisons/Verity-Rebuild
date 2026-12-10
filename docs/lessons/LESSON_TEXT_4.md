# NOT FULLY ANSWERED: L141 (inner parts), L142 (values of defaults). Text 4: fonts and settings

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed.

## What I read

- Newer engine: `verity-fonts/src` (installed, names, seal, width, widths, lib) and its tests by
  name; `verity-layout/src` (lib, derive, pour, recorded, wrapped) and `tests/`; parts of
  `incremental.rs`; `verity-engine/src/distributor.rs`; `verity-shell/src/native` (new_engine,
  poured, saved_pour, route, route_census, words, tables, source_import, publication_cases);
  `verity-witness/src` (page_diary, checked_frame, recovery_inputs); `verity-view` headers.
- Older system: `pubapp-validation` (Cargo.toml, build.rs, `src/typst_adapter.rs`, `src/emit.rs`,
  `src/font_registry.rs`, tests named below); `pubapp-vocabulary/src` (fonts, identity,
  typography, layout, seam); `pubapp-import/src/substitution.rs` and `loss.rs`;
  `pubapp-harness/src` (lib, doors, routes/fonts, routes/assets) and `web/preflight.js`;
  `pubapp-doc/src/persistence` and `placement.rs`.
- Build and history: `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`, `VERIFY.bat`; `git log`
  over the package and lock files, the written-out source's number and `verity-*`.
- Notes: `PUBAPP_OPEN_FINDINGS.md` (status from the saved sweep), `PUBAPP_LEDGERS.md`,
  `fonts/README.md`, `docs/adr/0003`, `docs/audit` (domain laws v3, defect dossier v2,
  PROBE-ENGINE), `archive/` (platform contract, full ledgers, gap bundle map, deferred Typst
  adaptation), `journal/09`.
- Nesting prototype: `src/proof.rs`, `src/main.rs`, `Cargo.toml`, `Cargo.lock`; its evidence folder
  by name.
- Earlier cards: Shape 1, Record O and P, Document F.

This card holds no old code.

Sources: [code] read from source or build files; [test] read from a test; [note] read from a
comment, document, ledger row or commit message. A unit is one quarter-EMU, 1/50,800 point.
The sweep lists P8-313, P8-618, P8-649 and P8-662 as open. The other rows below are closed by
their own text.

## L140. Where the fonts came from, how one was named, and what happened without one

Short answer. Both systems named a font by family name and kept its file fingerprint beside it.
The newer engine read the fonts of the machine, plus the fonts an imported PDF carried in the
save. The older system used only fonts built into the program, plus one folder a person named. A
family nobody held was refused by name in both, at the point of setting text. Neither quietly put
in another family at that point. The older system's importers did, openly, from a table. A letter
the font lacked stopped the text in the newer engine, and was drawn from another font or as an
empty box in the older one.

### Where the fonts came from

Newer engine:
- The machine. On Windows three folders are walked: the Fonts folder under Windows, and the
  local and roaming Fonts folders of the person signed in [code: `verity-fonts/src/installed.rs`
  `system_font_folders`]. They are walked once, when the session opens, and not again. A font
  put in while the program runs is not seen until a new walk [note: `verity-fonts` header].
- A font registered with Windows by a path outside those folders is not found. The comment
  calls this debt [note: `installed.rs`].
- The save. An imported PDF's own fonts travel in its package. On opening they are put in place
  of any earlier private fonts, each under a private family name and always as a regular face
  [code: `widths.rs` `set_embedded`; `new_engine.rs` `apply_package_fonts`]. A document that was
  not imported carries no font: "fonts carried inside a document" is on the "left out on
  purpose" list [note: `verity-fonts` header].
- A named folder in place of the machine, for tests and for the PDF tools [code].
- Typst itself was handed only the bytes of the faces each text asks for. Its own search for
  fonts is not used, and it cannot open a file [code: `verity-layout/src/lib.rs` `FontWorld`].

Older system:
- Built in: 17 faces in 4 families (New Computer Modern, New Computer Modern Math, Libertinus
  Serif, DejaVu Sans Mono), from Typst's own font package [code: `embedded_font_set`; note:
  P8-174]. Libertinus Serif is the default [code: `substitution.rs`].
- One folder, named by a setting of the process (`PUBAPP_FONTS_DIR`), read at start. Each family
  has its own folder with its licence text, or a written claim by the person. The load is
  all or nothing: one refusal and the program stops at start [code: `pubapp-harness/src/lib.rs`
  `session_font_set`; note: `fonts/README.md`]. Of 466 real commercial families tried, 464 were
  refused for want of a licence text, which is why the written claim was added [note:
  `fonts/README.md`].
- The machine's fonts were left out on purpose, because they "would put a path-dependent fact
  behind a hash that is supposed to describe a document" [note: `typst_adapter.rs`]. A later
  panel could scan the machine's folders and copy a family in; it changes the named folder, not
  the running session [note: `pubapp-harness/src/routes/fonts.rs`].
- No font was stored in a save: **not found** (searched `pubapp-doc/src` and the package
  routes for font bytes).

Nesting prototype: one font file compiled into the program, the older system's repaired New
Computer Modern Regular, with Typst's fallback turned off [code: prototype `src/proof.rs`].

### How a question named a font

Newer engine:
- The text holds a family name, and the marks bold and italic [code: `distributor.rs` `Look`].
- The name is the one Windows shows in its menus (name 1 in the font), in any language the font
  gives, capitals ignored, nothing else loosened [code, note: `verity-fonts/src/names.rs`].
- There are four styles only. A face's style comes from its own bold and italic bits. If its two
  sets of bits disagree, it has no style and is never used [code: `style_from_bits`].
- The question to Typst carries the bytes, the place in the file and the family name. The
  label kept with the placing carries the file's full BLAKE3 fingerprint and place in the file
  [code: `poured.rs`, `FaceLabel`]. Typst is told bold as weight 700 or regular as 400, and
  italic or normal [code: `paragraph_content`].

Older system:
- The document holds a family name; weight (100 to 900) and slant are added [code: `emit.rs`
  `push_type_args`]. The name is matched exactly, capitals included, against the family name
  inside the font file. A face whose stated family differs from its file is refused when the
  composer is built [code: `FontSet::has_family`, `load_faces`].
- A face is known by the first 8 bytes of a BLAKE3 over its place in the file, its length and
  its bytes. The whole set has one fingerprint, which is part of the engine's identity and of
  each cache key [code: `pubapp-vocabulary/src/fonts.rs`; `engine_identity`].
- Typst takes the nearest weight, not only an exact one [note: `tests/face_axes.rs`]. So a
  family with no bold answered a request for bold with its regular face and no refusal. The
  comments say the weight is then faked when drawn [note]. Whether Typst fakes it needs Typst's
  source; not settled here. Three built-in text families ship real bold and italic [note:
  `emit.rs`].

### A font that was missing

Newer engine: no stand-in, ever, neither another family nor another style [note: `verity-fonts`
header]. The words, each shown to the author [code: `widths.rs` `WidthRefusal`]:
- "The font NAME is not on this computer, so these words cannot be placed yet."
- "The font NAME is on this computer, but not in STYLE, so these words cannot be placed yet."
- "The font NAME is on this computer, but not in STYLE; it has a face WORDS whose own marks for
  bold and italic disagree with each other or cannot be read, so this program cannot tell its
  style, and these words cannot be placed yet."
- "No font is named for these words, so they cannot be placed yet."
- The text before the missing font is placed; the rest is not. The window says "Text placement
  stopped at letter N." and then the sentence, and marks the frame [code: `poured.rs`
  `description`; test: `the_open_places_the_words_with_the_fonts_found_and_says_so`].
- Stopping is at the start of the paragraph, not at the letter: with one word of a paragraph
  asking for a missing bold, the report names letter 1 [test: `route_census.rs`, the case
  `a_second_look`].
- Tests: `a_missing_font_is_said_plainly`, `a_missing_style_is_said_plainly`,
  `another_family_is_never_handed_back` (verity-fonts `tests/`).
- Text with no font mark gets the default, Times New Roman, so a machine without it places
  none of that text [code: `new_engine.rs`].

Older system, setting text: a refusal, "font family "NAME" is not in the loaded font set
(LIST)", where LIST is every family held [code: `seam.rs`]. Nothing is set: the whole
composition is refused [code: `lay_out_with`].
- P8-457 (closed 2026-09-18, 6ffc22670): the family was checked for the story and for a block,
  and not for a few words inside a block. Those words were set in another face and the
  composition passed; only an engine warning told of it. Found by an audit. Held now by
  `a_run_asking_for_a_family_the_set_does_not_ship_is_refused_like_a_block` (pubapp-validation
  `tests/run_level_family.rs`) [note, test].

Older system, importing: a stand-in was chosen at the import and written into the document as
its family from then on [note: `pubapp-import/src/substitution.rs`].
- A table lists, for each wanted family, stand-ins in order; the first one held is used. If none
  is held, or the family is not in the table, Libertinus Serif is used [code: `resolve`].
- The report says, for example: "the file names NAME, which this session cannot serve, so the
  story is set in GIVEN (CLAIM): REASON" [code: `loss.rs`].
- How far the lines moved is recorded as the width of set text. Libertinus Serif against Times
  New Roman: +6.0%. Against Arial: -3.4%. Against Myriad Pro: +1.8%. Liberation Serif against
  Times New Roman, and Liberation Sans against Arial: 0.0% [note: P8-174, `substitution.rs`].
- P8-174 (closed 2026-08-18): 68 of 80 template files named 102 faces in 15 families; the
  product held none of them. In a census of 71 documents, 707 of 707 stories were set in a face
  they had not asked for. 24 cases of text left over were put down to stand-in widths [note].
- Two traps in that work. The first importer gave every story Libertinus Serif at 11 pt and
  said nothing. The first table matched nothing, since it spelled a family "MyriadPro" where the
  file says "Myriad Pro". Both were found by the census on real files, not by a test [note].
- A figure measured on Arial in place of Myriad Pro (+0.7% for New Computer Modern) was false;
  against Myriad Pro itself it is +6.1% [note: `substitution.rs`].

Nesting prototype: one font, so none could be missing. A saved proof whose font fingerprint
differs is refused: "companion package or font mismatch" [code: prototype `src/main.rs`].

### Another file of the same name

Newer engine:
- Two faces with the same family and style are used only if the files are the same byte for byte
  and the place in the file is the same. Otherwise: "The font NAME in STYLE is given by more than
  one face, and they are not all the same font: PLACES; this program will not choose between
  them, so these words cannot be placed yet." [code: `alone`]. Tests:
  `different_fonts_of_the_same_name_are_refused`, `the_same_font_installed_twice_is_answered`.
- A file changed since the walk is refused when first read ("it has changed since the fonts were
  found: ..."), as is a damaged or cut file [code: `FileProblem`; test:
  `a_file_changed_since_the_scan_is_refused`]. Once read, the bytes are kept, so a later change
  on disk is not seen in that session [code: `read_file`].

Older system:
- The same family from two different files: both faces are held, and Typst picks between them.
  No refusal or warning exists for it: **not found** (searched `font_registry.rs`, `fonts.rs`,
  `typst_adapter.rs`). The order faces are offered in is fixed by fingerprint, so the folder
  order cannot change the pick [code: `FontSet::new`; test:
  `discovery_order_does_not_change_the_hash`].
- The same bytes in two folders are one face (P8-280, card F). The refusal for two unlike
  licence claims on it is held by `one_face_admitted_under_two_disagreeing_declarations_is_refused`
  (pubapp-validation `tests/font_registry.rs`) [test].
- A list of pinned fingerprints could sit in the fonts folder. With it, a missing or an extra
  face stops the program at start. The words for a missing one: "the manifest pins NAME (DIGEST)
  and the loaded set does not hold it; composing without it would quietly change every layout
  that used it" [code: `ManifestError`]. Without that list, a set of fonts that shrank or grew
  was used as it was [code: `session_font_set`].

### A letter the font did not hold

Newer engine:
- Typst's own search in other fonts is turned off for every text [code: `paragraph_content`,
  `Recorder::with_markers`].
- Text set through Typst, the usual path: the text is placed up to the line before and then
  stops. The author reads "Text placement stopped at letter A. the font has no shape for letter
  B.", where A is the first letter of that line and B the missing one [code: `poured.rs`
  `project`; test: `route_census.rs`, the case `right_to_left`, a Hebrew letter in the font
  Antonio]. The lines before are kept; the whole line holding the letter is not [code: `place`,
  which drops lines from that point].
- Text set by the engine's own simple placer, used where Typst cannot take a mark or a tab from an
  imported PDF: the letter is given a width of one em, a box in a dark red is drawn in that space,
  and the rest goes on. A character that draws nothing, such as a joiner, gets width zero [code:
  `words.rs` `PreviewWidths`]. Test: `a_typed_missing_glyph_is_marked_without_hiding_the_story`.
- So the two paths of one engine gave two answers to one fault. That test runs with Typst
  switched off; the window runs with it on [code: `with_fonts`, `opened`].

Older system:
- Typst's fallback is never turned off: no source in `pubapp-validation` names it [code: grep].
  A missing letter is taken from another held face, and if none has it, from the empty-box shape.
- Measured with three scripts pasted into the fixture: 3 empty boxes in 38,596 shapes, all in
  DejaVu Sans Mono, "a family the document never asked for" [note: `layout.rs` `GlyphCoverage`].
- For a long time nothing said so. Later a count was reported and the author read "N characters
  in M blocks could not be drawn by any available face." and "NAME was used as a fallback and
  drew nothing but empty boxes." [code: `pubapp-harness/web/preflight.js`].
- A letter found in another face is not reported as such; only empty boxes are [code].
- P8-313 (open per the sweep): Devanagari text had a shape for every character, in a maths font,
  and no joined forms, so it read wrong with zero empty boxes and no message [note].
- The Go to button on that message did not work, as it read another field name (P8-662, open per
  the sweep with a code signal; the message now writes the name the button reads) [note, code].

Nesting prototype: fallback off; its one paragraph uses plain letters. What it did with a missing
letter: **not found** (searched all four files of its `src`).

### Faults that followed from a placing depending on the machine's fonts

The newer engine:
- A light face answered for the plain one. With Candara's regular file absent, Candara Light was
  given for Candara, because the reader grouped them by the wider family name. Mended in
  c863d4342 (2026-11-18), found by a review, no ledger row. Held by
  `candara_without_its_regular_is_not_given_the_light` (verity-fonts `tests/names.rs`) [note, test].
- A saved placing could not always be shown on another machine. On opening, the text is set
  again and compared with the saved pages (card P, L83). To keep the saved placing, every face
  must be found by name and have the same fingerprint. If not, the author reads "Exact replay is
  unavailable." with "Saved face NAME is unavailable." or "The recorded NAME face FINGERPRINT is
  unavailable.", and the choice to keep is refused: "The saved frame geometry cannot be replayed
  on this computer." [code: `saved_pour.rs` `faces`; `new_engine.rs` `package`].
- A font file with new bytes but the same widths still counts as a changed placing, since the
  fingerprints are part of the comparison [code: `CheckedFrame::same_placement`].
- The test of keep or place afresh changes a saved position by 2 units, not a font. Another test
  opens a save whose recorded font differs (corrected 2026-12-10 by cross-check; the first version
  said none was found): `publication_explains_an_unavailable_recorded_face_and_allows_refit` in
  `publication_cases.rs`. It changes the font's fingerprint in the saved page record. The notice
  names the missing font, keeping is refused, fitting anew is taken, and after a save the next
  opening has no notice [test]. The font itself stays in place. A test that opens a save on a
  machine without a font it was placed with: **not found** (searched every use of the saved-file
  opening and every font folder in the tests of `verity-shell` and `verity-package`).
- A placement fix kept from an imported PDF goes stale with "font changed" when the fingerprint
  differs [code: `source_import.rs` `stale_placements`].
- Tests of the machine's own fonts pass over themselves where a font is absent, so some checks
  ran only on this machine; the fixed tests use a folder with one font [note: `new_engine.rs`
  test comments].

The older system (its fonts were in the program or a named folder):
- P8-494 (closed 2026-09-19): two built-in New Computer Modern files broke a browser rule over
  one letter shape, so the screen drew that family in a system serif at the engine's positions.
  The page was set right and shown wrong. The program swapped in repaired copies; the set's
  fingerprint moved from 48fc167028c9ab8b to a79107c4b613b2a7 and the line height did not move
  [note]. Caught by no test then; held now by
  `no_embedded_face_applies_a_hint_mask_before_a_stem_hint` (pubapp-validation
  `tests/font_hint_masks.rs`) [test].
- P8-102 (closed 2026-08-07): a font file that could not be listed was dropped without a word,
  so text would be set from a smaller set [note].
- P8-96 (closed 2026-08-07): a licence file named in small letters loaded on Windows and would
  stop the program on Linux [note].
- P8-495 (closed 2026-09-20): the browser measured text with a font before it had loaded; the
  test window hung [note].
- A server and a worker started with different fonts disagree on identity, and an approved job is
  refused [note: `journal/09-preferences-and-run-modes.md`].

## L141. How Typst's version was pinned, used and changed

Short answer. Every commit on the main line uses Typst 0.15.1, as released. The version never
moved, so nobody ever saw what a move does to lines, pages or saves. What did move was the old
systems' own code round Typst, and that is given below as what it is.

### How it was pinned

- One lock file at the top of the repository names each outside package with version and checksum,
  all from the public registry. No changed copy, no fork and no replacement is set up anywhere
  [code: `Cargo.lock`; `Cargo.toml` and `.cargo/config.toml`, searched for patch, replace and
  source]. The build works offline [code: `.cargo/config.toml`].
- Older system: its own file asks for "0.15.1", which allows a later 0.15; only the lock file
  holds it [code: `pubapp-validation/Cargo.toml`]. Newer engine and prototype: exactly 0.15.1
  [code: `verity-layout/Cargo.toml`; prototype `Cargo.toml`].
- Older system: the version is read from the lock file when the program is built and stamped in.
  The build stops if it is absent, if two are found, or if Typst and its layout part differ
  [code: `pubapp-validation/build.rs`]. Tests: `one_engine_version_is_resolved`,
  `two_engine_versions_are_rejected_as_ambiguous`,
  `the_repository_resolves_through_exactly_one_lockfile` (pubapp-validation
  `tests/version_identity.rs`). The gate also fails on two Typst packages in one build [code:
  `VERIFY.bat`].
- Newer engine: the version is asked of Typst at run time [code: `typst_program_version`].
- P8-138 and P8-150 (both closed, 2026-08-08 and 2026-08-09): there were four lock files, and the
  stamp was read from one that need not be the one the build used. Two documents set by two
  versions could have carried one identity. It never happened; all four agreed. Found by an
  audit. A test compared the four, then the four became one [note].

### Where the version went

- Older system: "typst 0.15.1" is one of four parts of the engine's identity, with the font set's
  fingerprint, the number of the written-out Typst source (15) and the number of the reading-back
  rules (7). It is in every cache key and beside every page fingerprint, not inside the page
  fingerprint [code, note: `identity.rs`].
- Newer engine: the version and the rules' names are written into the page diary beside the save,
  not into the save's own records [code: `new_engine.rs` `page_diaries`]. An imported PDF's
  placement fixes carry them too [code: `source_import.rs`].

### As released, or through inner parts

- Older system: the public way in. It writes Typst source, gives Typst a world with that one
  source and the fonts, and asks for the whole document [code: `typst_adapter.rs`]. It then walks
  Typst's finished pages. The file's header says the calls will change, "since these crates carry
  no stable third-party contract", so one file alone names Typst types [note].
- Newer engine: below the public way in. It builds Typst's text elements as values, with no
  source, sets up Typst's own working state by hand (its engine, its record of warnings, its
  route and an empty stand-in for page lookups), and calls the layout part's function for one
  piece of content in a list of regions [code: `verity-layout/src/lib.rs` `layout_regions`]. These
  are public names in the released packages. Whether Typst's makers mean them for outside use is
  not said in the old tree: **not found** (searched the `verity-*` crates, docs, archive and
  proposals for unstable, internal API and fork).
- Two things it did to get facts Typst does not hand over: it turned on Typst's line numbering,
  which draws nothing there but leaves a mark before each line; and it parsed a row of one-letter
  paragraphs to get real source marks, then put one on each piece of the author's text, so each
  drawn shape could be traced [code, note: `recorded.rs`].
- A limit met there: a source mark's offset has 16 bits, so one piece of text in one look over
  65,535 bytes is refused, or cut after a space [code: `text_children`, `recorded.rs`].
- Both empty Typst's memory of earlier work through a second package, comemo 0.5.1 [code].
- The nesting prototype uses the public way in, as the older system does [code: `proof.rs`].
- A plan to change Typst exists and is marked as not authorised; nothing was built [note:
  `archive/DEFERRED_TYPST_ENGINE_ADAPTATION_PROPOSAL.md`].

### Each change of version

- None. The history of every lock file and every package file on the main line, from the first
  commit (2026-08-08), shows 0.15.1 only; so do hypher 0.1.7 and the line-break data 2.2.0 [code:
  git history of `Cargo.lock` and `Cargo.toml`]. Adding the window's packages on 2026-11-12 was
  checked to leave all of them unmoved [note: 00da56149]. So these parts of the question have no
  answer: lines or pages moved by a new Typst, old code that had to change, saves refused after it.
- What the old code expected of one: the notes list tests that should go red, and an "upgrade
  checklist" in comments (a font with colour in it could bring colour onto the page; the saved
  picture of one page would change) [note: `typst_adapter.rs`, `tests/boundary.rs`].

### The nearest thing that was measured: one inner table changed

- An audit changed only the hyphenation package in a private copy, so that English no longer
  hyphenated. Typst's version and the engine's identity stayed byte for byte the same. The
  14-page fixture's fingerprint changed, and one long justified paragraph went from 4 hyphenated
  line ends to 0 [note: `docs/audit/domain_laws_v3.md` D-COMP-4; `defect_dossier_v2.md` EX-19].
- The audit's count: the identity names 2 of 248 outside packages that take part in layout, so a
  change in the others would leave caches and approvals looking current. That was by choice
  (P8-138). No test pins the fixture's fingerprint [note].

### Changes in the old systems' own rules round Typst

Older system, the number of its written-out source (1 to 15; the history in the repository starts
at 7):
- 12 (2026-08-22, 9015ca15b) is the only one recorded as moving the fixture's pages: 12 pages
  became 14, with the same 756 runs. Headings had sat 6.251 pt above the next line where body
  lines sit 12.141 pt apart, so every heading was overprinted. Found by looking at the exported
  page; the pinned fingerprint had held the fault as right [note: ledger DC-3 and its history].
- 4, 5, 7, 8, 9, 10 and 11 changed the source or its offsets; the notes say no page of the fixture
  moved. For 9, all 486 lines were compared and were the same [note].
- For 13 the page fingerprint moved and a table kept the old value under the new number for three
  weeks (P8-460, closed 2026-09-18) [note]. 14 and 15 did not move the fixture [note].
- No save is refused for any of them: the number is not a save version. A cached page no longer
  matches its key, and an approval names the engine it was given under (card O) [code, note].

Newer engine, the rules of text set through Typst across frames: number 1 to number 2 on 2026-11-24
(28c231951).
- 1 placed each shape with the engine's own placer and checked it against Typst; 2 takes Typst's
  places and rounds each to a unit. How many lines moved is **not found** (the commit has no text;
  searched docs and the ledger). The nearest count is of the day before: of 587 justified test
  lines the two differed by 1 unit in 5, and by nothing in 582 (text card 2, L131; added
  2026-12-10 by cross-check) [note, outside]. One fixture letter's place is 6,117,502 under 2
  [test].
- A save made under 1 opens. Its pages are compared with the fresh ones; where a place differs the
  author is asked to keep or to set afresh (card P, L83) [code: `saved_pour.rs`].
- A diary from before shape places were saved cannot be kept: "Page N, frame F has no saved
  checked glyph and source map for exact replay." [code: `page_diary.rs`]. Test:
  `publication_reads_the_real_v2_package_and_preserves_its_source`.

### The template's measured line height, and the two refused save versions

Older system only.
- What it was: the distance from one body line to the next, in points. It is the font's capital
  height plus the leading, times the size, read from the font as Typst reads it [code, note:
  `body_line_in`]. For the default type it is 12.141 pt [note].
- A design (template) kept it so that figures could be whole numbers of lines tall. It is kept in
  thousandths of a point with the engine's identity and the revision it was measured at [code:
  `placement.rs` `SizingBasis`].
- Save versions 4 and 5 stored the bare number, with no engine named. Version 6 stores the whole
  record. A bare number could be brought forward only by making up which engine had measured it,
  so both are refused for good [note: P8-2; `persistence/mod.rs`]. The words: "checkpoint schema
  N; this build reads [LIST]. v4 and v5 are inside that span and are deliberately not readable:
  their templates carry a bare line height that cannot be promoted to a sizing basis without
  inventing the engine that measured it" [code: `refusal.rs`].
- The refusal came from that missing name, not from any change of Typst. The readable versions
  are a list and not a range, so a later step cannot let the two back in [note].
- Test: `a_v4_checkpoint_is_refused_because_its_measure_cannot_be_promoted` (pubapp-doc
  `tests/template.rs`). It tries version 4 only; a test of version 5 was **not found** (searched
  `pubapp-doc/tests` and `src/persistence/tests.rs` for the version and the refusal).
- Faults round it, all older system:
  - P8-59 (closed 2026-08-04): the browser read the engine's name from a field that was never
    sent, so every captured design stored no engine and the check for "another engine" could
    never fire [note].
  - P8-643 (closed 2026-10-04): the warning that a figure's line height was stale fired after any
    later edit, since it compared revisions [note].
  - P8-648 (closed 2026-10-04): the mend for that then missed a real change: body size doubled,
    line 12.141 pt to 24.282 pt, no warning. The record now also holds a fingerprint of family,
    size and leading. Held by `a_refit_basis_is_stale_once_the_typography_it_measured_has_moved`
    (pubapp-doc `tests/p6.rs`) [test].
  - P8-649 (open per the sweep): a second check compares the numbers within a tolerance and not
    the engine, so the two can disagree [note].
- The newer engine has no template and no such number: **not found** (searched `verity-*` for
  template and basis).

## L142. Which settings were stated, which were left, and what went wrong

Short answer. The older system stated a fixed list for every story and wrote its own rules for
headings, quotes and gaps. The newer engine stated a shorter list for each paragraph and stacked the
lines itself, so leading and lone lines were never put to Typst. Both left several things to
Typst's defaults, and most faults came from a default nobody had looked at, or from a rule of the
older system that sat closer to the words than the author's own setting. The hyphenation and
line-break tables came inside Typst's outside packages, held by the lock file, and named in no
fingerprint.

### Newer engine: text in frames

Stated for every paragraph [code: `derive.rs` `derive_geometry`, `lib.rs` `paragraph_content`]:
- Family, size, bold or regular, italic or normal, letter and word spacing where marked, joined
  letters on or off, and no search in other fonts.
- Language: always English. The default is "en" and the window never gives another [code:
  `ParagraphSettings`, `poured.rs`]. The document has no mark for language: **not found**
  (searched `verity-engine` and `verity-journal` for language).
- Justifying: off, unless the paragraph is marked. Centred and right-aligned text is not justified
  [code: `pour.rs` `ParagraphFormat`].
- Hyphenation: on only where the paragraph is marked justified, and off otherwise. The author had
  no separate choice [code: `ParagraphFormat::settings`].
- Punctuation hanging past the edge: off. Typst's default is on [code; note:
  `archive/PUBAPP_GAP_BUNDLE_MAP.md` C-5].
- Start, end and first-line indents, where marked [code].
- The way of breaking lines: left to Typst for a whole paragraph. The simple way (fill each line,
  then go on) is stated for text carried on at a new width, and for justified text over 4,096
  characters [code: `typst_paragraph`].

Done by the engine, not asked of Typst:
- Leading. Each paragraph is laid in one space with no end, and only the places across are used.
  Lines are then stacked by the engine's own rule: the letters stand 4/5 of the line's largest size
  below the line's top, and the next line starts 7/5 of that size lower [code: `line_box`, `Walk`].
  The author could not set it: **not found** (searched the mark kinds in `docket_text.rs`).
- No gap is added between paragraphs [code: `Walk`].
- A paragraph's lone first or last line: no rule at all. With no end to the space, Typst's own
  avoidance never acts, and the engine's walk has none [code: `derive_geometry`, `pour.rs`].

Left to Typst without a word: kerning, the direction of text, how much a word space may stretch
[code: none is named in `verity-layout`].

Table cells took another way in: family, size, bold, italic and no search in other fonts are
stated, and everything else, language, leading, hyphenation, hanging marks and breaking included,
is Typst's default [code: `compose_cell`, `content`]. So one document's cells and frames were
stacked by two rules. What each default is needs Typst's source; the old notes give only some.

### Older system

Stated once for each story, at the top of the written source [code: `emit.rs` `preamble`]:
- Family, size, letter spacing, hyphenation on or off, language, and region where there is one.
- Justifying, leading, first-line indent for every paragraph, and the gap between paragraphs set
  equal to the leading.
- Page size, four margins, columns and gutter.
- The default story: Libertinus Serif 9.5 pt, leading 0.62 of the size, indent 1.2 of the size, no
  letter spacing, justified, hyphenated, English [code: `editorial_default`].
A block or a few words could then state their own [code: `push_type_args`, `par_args`].

Rules the older system wrote in Typst source [code: `emit.rs`]:
- Titles: 7 percent of the page's height, and never under 2.3 times the body. Sections 1.37 times
  and subsections 1.05 times the body. All bold. Gaps above and below in whole body lines.
- A quote at 0.9 and an aside at 0.85 of the size, the aside slanted.
- Each paragraph in a box of its own whose space above is its own leading.
- Lone lines: nothing stated unless the author did. Then Typst's cost for a lone line was set to
  10,000 percent to avoid it, or 0 to allow it [code: `cost_args`]. Typst's default "already avoids
  both softly" [note].

Left to Typst: search in other fonts (on), hanging punctuation (on), the line's top and bottom
edges, the way of breaking lines, kerning, joined letters, and direction, which Typst takes from
the language [code: none is named in `emit.rs`; note: `BodyLineMeasurer` comments, DC-166].

### Nesting prototype

It stated the page's size and margin, the font, the size (9.37 pt) and no search in other fonts.
Everything else was Typst's default [code: `src/proof.rs`].

### Faults from a default that beat what was wanted

Older system:
- The gap between paragraphs was never stated, so Typst put 1.2 times the size in force between
  every two blocks. Setting it to zero was wrong too: lines 6.25 pt apart where they should be
  12.14 pt. It was set to the leading [note: `emit.rs`].
- ST-31 (closed 2026-08-05): the indent was given as a bare length, and Typst then skips it after
  any block such as a heading. A paragraph after a heading had no indent and no gap. The whole
  test suite stayed green both before and after the mend. Held now by
  `a_paragraph_after_a_heading_carries_the_first_line_indent` (pubapp-validation
  `tests/vertical_rhythm.rs`) [note, test].
- Hanging punctuation: a table carried on to a next frame measured its last column by where the
  text ended. Typst hangs a full stop or comma only on justified, centred or end-aligned lines, so
  a plain line read about 1.7 pt too narrow, and a line break moved in about a sixth of the cases a
  review swept. Found by a review. Held by `a_threaded_table_lays_its_cells_as_the_table_laid_whole`
  (pubapp-validation `tests/repro_thread_passes.rs`) [note, test]. No ledger row found.
- Search in other fonts left on: see L140.

Newer engine:
- Typst drops both indents when a piece of text is laid on its own and not as a paragraph, and
  takes a first-line indent only at the start edge. The engine wraps the text in a real paragraph
  and, for centred or right-aligned text, puts the indent in as a space [note: `derive.rs`]. Tests:
  `centered_first_line_reserves_one_offset`, `right_aligned_first_line_reserves_one_offset`
  (verity-layout `tests/checked_pour.rs`).
- In the first form of the text seam, where Typst filled the frames itself, its default moved a
  line the author could see room for: of two lines, with room for one, it left the first frame
  empty and put both in the next. A test states that as the behaviour, with no fault filed:
  `keeps_typsts_paragraph_boundary_decisions_and_reports_overwide_lines` (verity-layout
  `tests/settled.rs`) [test].

### Faults from the older system's own rules beating the author

- P8-449 (closed 2026-10-03): the heading rule put its own size and bold closest to the words. A
  title asked for at 14 pt was set at 35 pt; a section asked for at 20 pt was set at 13.015 pt.
  Found by an audit. Held by `a_headings_authored_size_and_weight_win_over_its_rank` (pubapp-doc
  `tests/type_resolver.rs`) [note, test].
- P8-614 (closed 2026-10-03): a style's bold, slant and language were stored and in the
  fingerprint and never reached the page, for all nine kinds of text. The code that joined a style
  to its parent listed seven settings by hand and left out three. So two documents with unlike
  fingerprints were set alike. Held by `a_styles_weight_and_slant_reach_the_page` and
  `a_styles_language_reaches_the_page` (same file) [note, test].
- P8-615 (same day): leading, indent and justifying were accepted on headings, quotes, asides and
  single words, where they did nothing: 33 of 400 tried cases. Now refused by name [note].
- P8-616 (same day): a plain table took none of its own type settings. The first mend then moved
  each cell's first line from 56.00 to 67.40 pt, since a stated leading brought the story's indent
  with it. Held by `a_grids_leading_moves_no_cells_first_line` (same file) [note, test].
- P8-617 (same day): the lone-line rule was written inside the paragraph, where Typst does not
  read it, so it changed the source and no line at any place tried. Held by
  `a_widow_or_orphan_rule_on_a_quote_or_a_paragraph_moves_a_line` (same file) [note, test].
- All of these were found by one sweep of 400 cases that changed one setting at a time and looked
  at the page: 135 reached the fingerprint or the source and not the page [note: P8-614 to P8-617;
  `docs/audit/domain_laws_v3.md` D-TYP-6].
- P8-618 (open per the sweep): once a German table's language reached Typst, a debug build could
  panic (shape card 1, L107) [note].

### Faults from a setting that moved lines and was in no fingerprint

Older system:
- ST-32 (closed, c07e8ca): the document's fingerprint held the family and four numbers and left
  out justifying and hyphenation; the key for a set page held all seven. Two documents unlike in
  justifying had one fingerprint, so a test of undo could pass on a wrong undo. Held by
  `every_typography_field_moves_the_state_hash` (pubapp-doc `tests/model.rs`), which builds the
  settings by position, so an eighth setting stops the build until the test has it [note, test].
- P8-228 and P8-233: a block's type, then a few words' type, reached the page and not the key
  (cards I and O). The test that listed what the key holds could not see what it left out [note].
- The hyphenation table: in no fingerprint (L141, the audit's trial) [note].
- The language is in both fingerprints only when it is not the default [code: `state_hash.rs`,
  `request.rs`].

Newer engine:
- The label saved beside a placing lists Typst's version, the rules' name, the default look and
  each font's fingerprint. It has no line for the fixed language, the link from justifying to
  hyphenation, or the tables; a change in those was to be shown by raising the rules' number by
  hand [code: `page_diaries`; note: `SETTLED_RULES` comment]. No fault was found from it (searched
  the ledger and the commits to `verity-layout`).

### Where the tables came from

- Hyphenation: the outside package hypher 0.1.7, which Typst's layout part calls with the
  language's code [code: `Cargo.lock`; note: `docs/audit/workers/PROBE-ENGINE.md`].
- Line and word breaks: the outside packages icu_segmenter 2.2.0 and its data 2.2.0 [same].
- Both were pinned by the lock file with a checksum, and unmoved since the first commit (L141).
  Neither old system named them in its own version stamp. The gate checks for two copies of Typst
  and says it does not check other packages [code: `VERIFY.bat`].
- The newer engine also asks for hypher itself, at exactly 0.1.7. It uses it to check each hyphen
  Typst added: a hyphen at a place the table does not allow is refused, and text stops there with
  "The terminal hyphen at byte N could not be proved." [code: `derive.rs` `allowed_hyphen`,
  `route.rs`]. Test: `a_terminal_item_at_an_unproved_break_is_refused`. It is a second reading of
  the same table, so a fault in the table itself would pass [code].
- No old system added a word list or a table of its own: **not found** (searched all crates for
  hypher and hyphenation exceptions).
