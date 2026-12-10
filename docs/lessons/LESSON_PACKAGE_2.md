# Package card 2: what a document needed that was not inside it

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed, built or run.

## What I read

- Newer engine: `verity-shell/src/native` (`pictures.rs`, `new_engine.rs`, `pdf_export.rs`,
  `saved_pour.rs`, `print_output.rs`, `picture_profile.rs`, `publication_cases.rs`, parts of
  `words.rs`, `model.rs`, `worker.rs`, `source_import.rs`, `mod.rs`); `verity-shell/src/pdf_import`
  (`paint.rs`, parts of `audit.rs` and `audit/rebuild.rs`) and `pdf_import.rs` (the report);
  `verity-package/src` (`lib.rs`, `pictures.rs`, `witness.rs`, `diary.rs`, `tests.rs`);
  `verity-witness/src/checked_frame.rs`; `verity-fonts/src/widths.rs` (one function).
- Older system: `pubapp-harness/src` (`lib.rs`, `derivatives.rs`, `derivative_store.rs`,
  `core/picture.rs`, `pdf_raster.rs`, parts of `gesture_routes.rs` and `state.rs`, and of
  `routes/assets.rs`, `export.rs`, `profiles.rs`, `fonts.rs`, `library.rs`, `merge.rs`,
  `package.rs`, `prefs.rs`, `scan.rs`); its `web/` (`paint.js`, `engine.js`, `resilience.js`,
  `panels/assets.js`, `panels/properties.js`, `panels/fonts.js`); `pubapp-doc/src` (`asset.rs`,
  `asset_edits.rs`, `registry.rs`, `package.rs`, `persistence/asset_doors.rs`,
  `preflight/figure_checks.rs`); `pubapp-vocabulary/src/ratio.rs`; `pubapp-prefs`;
  `verity-shell/src` (`main.rs`, `lib.rs`, `seam.rs`: the older window).
- Tests named below, each checked in the tree. Scripts: `PACKAGE_DESKTOP.bat`, `VERIFY.bat`,
  `RUN.bat`, `tools/browser_behaviour.mjs`.
- Notes: `journal/09-preferences-and-run-modes.md`, `DESKTOP_README.txt`, `fonts/README.md`,
  `PUBAPP_OPEN_FINDINGS.md` (status from the saved sweep), `PUBAPP_LEDGERS.md`,
  `archive/ADR_0006_GEOMETRY_PRECISION_FULL_2026-09-11.md`; commits 53b47bf40, c2a9bbf01,
  528ae3ab1, 97b94daff.
- Earlier cards: J, P, G, K, Q, Door 5, Script 1, LESSON_TEXT_4.
- The nesting prototype was not asked about and is left out.

This card holds no old code.

Sources: [code] read from source or build files; [test] read from a test; [note] read from a
comment, document, ledger row or commit message. A row called open is open per the sweep; the others
are closed by their own text. No timing is given. "Read, not run" marks what follows from the code
and was not seen to happen.

## L191. What each act needed from outside the save

Short answer. Opening a save needed no outside thing in either system, with one exception: the older
system refused the whole save when any picture file listed in it was gone from its own folder.
Showing text needed the fonts (L140). Export was the strict act: it refused, with the name of what
was missing, where the screen had shown a stand-in. A save made in a poor state kept every stored
name, path and fingerprint. Three things could still be lost or added: a damaged picture stopped the
newer engine from saving at all; a save there wrote a poorer page diary over a good one; and the
answer to one question about the placing became a record.

### Newer engine, thing by thing

1. **A font of the machine** (L140, LESSON_TEXT_4, gives the words for the missing font).
   - Open: whole. Show: the words in that font are not placed and the reason is said. Export:
     refused with the frame's name and the reason, or "text at scalar N could not be placed: " and
     the reason [code: `write` in `verity-shell/src/native/pdf_export.rs`].
   - Edit and save: if the saved pages had been placed, opening finds that the fresh placing differs
     and asks a question. This is so for text set by the pour (Typst's lines). For text set by the
     simple placer the difference is only reported, and edits and saves go on (corrected 2026-12-10
     by cross-check) [code: `Snapshot::changed`; card P, L83]. Until it is answered every edit and
     every save is refused with: "Open Last reopen verification in the Inspector to keep the
     recorded placement or fit the document anew." [code: `take`, `apply_typing` and `package` in
     `native/new_engine.rs`]
   - Keeping the old placing needs the same font, so it is refused: "The saved frame geometry cannot
     be replayed on this computer." Fitting anew is the only way on [code; test:
     `publication_explains_an_unavailable_recorded_face_and_allows_refit`,
     `native/publication_cases.rs`]. The test changes the saved fingerprint of the font; it does not
     take the font away.
   - What the save then changes: the words, marks and font names stay as they were. The answer is
     added as one record, which an undo can take back, and the record carries the old placing,
     packed, whichever answer was given [code: `ChooseTextPlacement`, `Snapshot::encode`]. The page
     diary beside the save is written again from what this machine could place. For words with no
     font it holds no lines, and the reason [code: `page_diaries`].
   - The trap on the way back: on a machine that HAS the font, that diary differs from the fresh
     placing. The window then shows the recorded state first, which is the refusal, until the author
     chooses to fit anew [code: `Snapshot::changed`, `Snapshot::restore`, read and not run]. A test
     of it: **not found** (searched `publication_cases.rs` and `new_engine.rs`).
2. **A linked picture's file** (card J, L56; L193 for the small copy).
   - Open: whole, with the notice "Original missing", "Source file changed" or "Original could not
     be read or verified". Show: the small copy, or none. Export: refused.
   - Save: allowed. The path, fingerprint and crop are kept as they were [code: the save in
     `verity-package/src/lib.rs` reads no linked file; test:
     `native_pictures_keep_their_storage_choices_geometry_and_witness_across_save_as`].
3. **A picture whose own bytes in the save are damaged.**
   - Open: whole, with the notice above and "Embedded original unavailable" where a link is kept as
     well [code: `decode` in `verity-package/src/lib.rs` leaves the picture out of those found].
   - Save: refused, over the old file or under a new name: "The saved image data for FINGERPRINT is
     unavailable." [code: `MissingPictureData`]. It is raised for a picture that any record names,
     also one since deleted or undone [code: the loop over all records]. So the author's later work
     could not be saved. The way out is to choose a file with the same bytes as the picture's source
     again [code: the source arm of `prepare` and `settings` in `native/pictures.rs`]. It needs the
     picture to be still on a page.
   - Test: a save with no picture bytes at hand is refused and the old file is unchanged (the test
     named in 2). A test that opens a save with a damaged original and saves it: **not found**
     (searched `verity-package/src/tests.rs` and `new_engine.rs`). Ledger row: none found.
4. **A colour profile.** A picture's or a swatch's profile travels in the save. So does the print
   profile, at most 8 MiB, inside the records [code: `PrintSettings`; test:
   `the_profile_bytes_and_print_options_reopen_and_undo_independently`, `verity-package` tests].
   - Missing profile of a picture or swatch: opens whole, shown from its numbers as they are, with
     no word. Export: refused, "the picture's colour profile is missing" or "the swatch's colour
     profile is not in the file" [code; tests:
     `a_picture_whose_stored_profile_is_missing_is_refused_by_name`,
     `a_swatch_whose_profile_is_not_in_the_file_is_refused_by_name`].
   - Save: allowed. The fingerprint and the numbers stay; the missing bytes are left out without a
     word [code; tests: `a_swatch_whose_profile_is_missing_never_stops_a_save`,
     `a_picture_whose_mask_and_profile_are_missing_never_stops_a_save`]. The comment gives the
     reason: else "the person's other work would be stranded with it" [note]. Damaged bytes of a
     profile, a mask or a carried small copy are thus gone for good after the next save [code].
   - A document with a print profile chosen could not be exported at all: "Print profile: ICC output
     conversion is not available in this PDF writer" [code]. The profile served only a check of one
     swatch.
5. **The two files beside the save** (card P, L82 and L83). Missing or damaged: opens whole, with a
   notice. The next save writes both again [test:
   `missing_stale_and_damaged_diaries_leave_the_saved_journal_readable`].
6. **Outside programs.** Open, show, edit, save and export start none [code: searched every place
   that starts a program]. The PDF import starts `pdftocairo`, and the audit starts two more (L180).
7. **Settings.** None are needed; the newer engine has no settings file (L192).

### Older system, thing by thing

1. **A picture file of the save itself.**
   - Gone when the save is opened: refused. "asset NAME names bytes at PATH which the package does
     not contain" [code: `read_manifest` in `pubapp-doc/src/package.rs`; test:
     `a_missing_package_copy_refuses_the_open_by_name`, `tests/asset_fixture.rs`]. The check covers
     every picture in the list, used on a page or not [code]. The comment says it is "worth having
     at open time" [note].
   - Gone or replaced later: opens or stays open, and export is refused: "Package bytes for NAME are
     missing." or "Package bytes for NAME hash to X; the manifest records Y." [code; test:
     `swapped_bytes_in_a_reopened_package_are_caught_at_the_ask`].
   - On opening, the width and height in a replaced file's header take the place of the recorded
     ones in memory [code; note: P8-342]. A later write of the list puts them in the save, with the
     old fingerprint kept [code: `write_manifest` writes the records held].
2. **The original a picture came from.** Never needed (card J).
3. **A font.** The open asks for none, and so cannot refuse for one [code: `DurableDocument::open`
   takes a folder and limits only]. Show: the whole story is refused with the family's name and the
   list of those held (L140). Export: refused as "chain-not-composed" [code: `LossCause` in
   `pubapp-harness/src/routes/export.rs`]. Edit and save: allowed; the save holds no placed line
   (card P), so it changes nothing but what was edited [code]. Pinning picture sizes to the line
   height ("refit") is refused [code: `routes/edit.rs`].
4. **A press colour profile.** The document keeps a name and a fingerprint, never the bytes [code:
   `OutputCondition`]. The bytes are looked for in the machine's colour folders at each export.
   - Open, show, edit, save: whole; nothing is changed. The colour panel shows the refusal that an
     export would meet [code: `routes/profiles.rs`, `web/panels/colour-panel.js`].
   - Export to PDF: refused, the plain PDF as well as the press one: "this document exports against
     the output condition "NAME", whose profile digests to X, and this machine's profile library
     holds no such profile; exporting against a different one would put this condition's name on
     another condition's separations, so it refuses -- install the profile, or re-apply the
     document's profile against one this machine holds" [code: `export_posture`,
     `resolve_condition`; test:
     `a_condition_whose_profile_is_absent_refuses_by_name_and_substitutes_nothing`, pubapp-harness
     `src/tests.rs`]. A file changed since is refused too.
   - A document with a condition named and no fingerprint (before save version 74) exports as before
     [code, test: the same].
5. **The file of rows** (card K). It lies in a folder inside the save's folder, outside the state.
   Open: whole, with no word. Show: the named places stand in the text between double braces. An
   ordinary export prints them so [note: P8-574, open]. Merge: refused, "no dataset loaded; post CSV
   to /api/p6/dataset first" [code: `routes/merge.rs`]. A save changes nothing in either.
6. **Outside programs.** Only reading a scanned page: PowerShell with Windows' own text reader. "the
   recognizer could not start: REASON" [code: `routes/scan.rs`]. No stored thing depends on it
   later. The older system's window needs Microsoft's WebView2: "the WebView2 runtime is not
   available (REASON); install the Evergreen runtime from ADDRESS and start again" [code:
   `verity-shell/src/lib.rs`; test:
   `a_missing_runtime_is_a_typed_refusal_naming_the_evergreen_bootstrap`].
7. **A setting.** A missing or refused settings file gives the standard layout of the window; no
   document is touched (L192).

### Did a save in that state drop, replace or change anything stored

- Font names: no, in either. The one thing that did write another font name was an import (L140).
- Newer engine: the diary and the choice (1), bytes already lost (4). Older system: the picture
  sizes of a replaced file (1). Nothing else was found [code: searched the save paths of both].
- Faults with a ledger row for this: none found beyond those named here (searched
  `PUBAPP_OPEN_FINDINGS.md` for missing, absent, font, profile and save).

## L192. What the programs kept on the machine, outside any document

Short answer. The older system kept one small settings file, with a list of recent saves, and a
working save made afresh at each start. The newer engine kept only small copies of pictures. Neither
let a setting into a document. Two machine facts changed what was seen or exported: the fonts and,
in the older system, the colour profiles. There was no installer, and no start asked the network.

### Newer engine

- **Small copies of pictures**: `%LOCALAPPDATA%\Verity\PicturePreviews\2`, where 2 is the number of
  the recipe. At most 24 files, the oldest deleted first; a file over 2 MiB is not read. Each holds
  the picture's fingerprint and its own, both checked on reading; a bad one is taken as absent
  [code: `LocalPreviews` in `verity-shell/src/native/pictures.rs`].
  - Effect: with the original gone, one machine shows a small copy and another shows none. Export is
    the same on both: refused (L193).
- **Fonts**: read from the machine, never copied to it (L140).
- **Temporary files** for the PDF import, the audit and the side of a save, in the temp folder or
  the save's own folder, removed when done [code].
- **Settings, window size, recent files**: none. **Not found** (searched every write to disk in
  `verity-*/src`: the save and its two side files, the PDF, the small copies, temporary files and
  test evidence are all there is). The program is told everything on its command line.
- The native program, when it shows an OLDER document, is set to use no settings and to make its
  working save in the temp folder [code: `core_config` in `native/mod.rs`].

### Older system

| What | Where | Could it change a document or export |
|---|---|---|
| Settings file | `%APPDATA%\Verity\prefs.json` | No |
| Libraries of styles and colours | a folder beside the settings | Only by an act |
| Working save of each start | `%LOCALAPPDATA%\Verity\sessions` | It is the document |
| Window's browser profile | `%LOCALAPPDATA%\Verity\WebView2` | No |
| Folders to look for lost pictures in | the browser's own store | No |
| Scaled pictures | only a folder the operator names | No |
| Fonts | only a folder the operator names | Yes: text set or refused |
| Press profiles | Windows' two colour folders | Yes: export allowed or refused |

- All [code: `pubapp-harness/src/lib.rs`, `pubapp-prefs/src/lib.rs`, `derivative_store.rs`,
  `routes/library.rs`, `routes/profiles.rs`, `verity-shell/src/seam.rs`, `web/panels/assets.js`].
- The two homes are used only when the program is started as a person's app (`--desktop` or the
  window). Started from a command line it keeps no settings, and works in the temp folder [code].
- **The settings file**: version 4, reads 1 to 4. It holds at most 10 recent saves, the window's
  layout, and folders to look for fonts in. A field it does not know, or a file it cannot read, is
  refused and the file left alone: "PATH does not parse as a prefs file and was NOT replaced:
  REASON" [code; test: `a_corrupt_file_is_refused_rather_than_silently_replaced`,
  `pubapp-prefs/tests`]. Nothing can be written until a person mends it [note: `journal/09`]. The
  crate knows nothing of documents, by rule [note].
- **What the settings did to a document**: nothing stored, set or exported. The layout decides which
  pages and panels show; a memory setting could change how much is kept in memory, and no control
  ever set it [note: `journal/09`; code: `routes/prefs.rs`].
- **The working save**: folders over three days old are deleted at the next start, unless a living
  program holds them. Before that rule, more than 230 of them, about 260 MB, with people's text in
  plain form, lay in the temp folder [note: `pubapp-harness/src/lib.rs`].
- **Scaled pictures on disk**: at most 512 MB, each with its length and fingerprint checked on
  reading. The name holds a label for the way they are made, so a changed way ignores and deletes
  the old ones. The comment says why: twice in one week the making changed, for P8-168 and P8-169,
  and only the loss of the store at each stop hid it [note, code: `derivative_store.rs`]. Any file
  there without that label is deleted, whoever put it there [code: `sweep`].
- **Run modes** (named settings of the process, most read at start), among them: fonts, copies of
  the save, settings home, working folder, a door that makes a test refusal, another way of editing
  text, the store for scaled pictures, libraries, profiles [note, checked: `journal/09`]. Only fonts
  and profiles bear on a document.
  - Two traps the journal names, with no ledger row: a switch counts as on when it is present, even
    with the value 0; and a worker and a server started with other fonts disagree, so an approved
    job is refused: "this worker's font and engine set differs from the approved engine identity"
    [code: `snapshot_adapter.rs`].

### How tests kept away from the machine's real settings

- P8-289 (closed 2026-08-18), the fault. The browser tests started the program with no settings home
  named, so it used the real one.
  - The tests wrote panel widths and folded sections into the person's settings, and the next run
    read them back as if they were the program's own standard.
  - The trap: the test file's first lines said it "owns nothing durable". Found when the list of
    standard folds was emptied on purpose and no test failed [note]. No test caught it.
  - Mended by a fresh settings folder for each run, deleted after, on failure too [code:
    `tools/browser_behaviour.mjs`]. Those browser tests have not run in the gate since
    2026-11-15. The scripts that start and that package the older window still run them [code:
    `VERIFY.bat`, `PACKAGE_DESKTOP.bat`].
- The library tests make a program with no settings home unless the test names one [code: the test
  maker in `pubapp-harness/src/tests.rs`].
- The window's tests start themselves again as a second process whose two Windows homes and temp
  folder are scratch, with the operator's settings removed. Test:
  `the_window_keeps_its_preferences_and_working_package_in_the_per_user_homes` (in
  `verity-shell/src/lib.rs`); the packaged copy:
  `a_copied_shell_checks_itself_outside_the_repository_and_closes_in_order`
  (`verity-shell/tests/packaged.rs`).
- The newer engine's small copies: in a test build there is no folder, unless the test gives one
  [code: `LocalPreviews::default`, `use_preview_folder`].
- What did read the real machine: tests that need a press profile look in the real colour folder and
  pass with the word SKIPPED-BY-ENVIRONMENT when it is not there [code]; and font tests (L140).

### Installer and first run

- **No installer.** A script makes a folder to be copied whole: three programs, the window's web
  files, a read-me and two start files [code: `PACKAGE_DESKTOP.bat`]. A signed installer and updates
  are listed as not done [note: `docs/IMPLEMENTATION_STATUS.md`]. The script packages the older
  system and its window; the newer engine is inside `VerityWindow.exe`, reached by two options
  [code: `verity-shell/src/main.rs`], and no start file uses them.
- The trap: for a time the package worked only on the machine that built it.
  - The program looked for its web files, and then for its first story, by the full path of the
    folder it was built in. Mended 2026-08-27 and 2026-09-03. "nothing caught it because no gate
    runs the package" [note: the script's comments].
  - Held now for the window by the packaged test above. The like test for the server,
    `a_copied_executable_starts_outside_the_repository_with_no_story_file_beside_it`, is archived
    and no longer runs [test].
- **First run.** No file of settings is made by starting; a missing one is taken as first run and
  the standard values are used [code]. Nothing asks the network: the read-me says "No network access
  is required or performed, except the optional free-font fetch you trigger yourself" [note].
  - That fetch is the only outward call of the app. The browser part makes it, to GitHub's copy of
    Google Fonts, after a click; the font is checked for its licence in a side folder, then moved in
    or deleted [code: `web/engine.js`, `routes/fonts.rs`]. It is used from the next start.
  - The job worker speaks to the server named in its own settings file, over HTTPS if so named
    [code: `pubapp-worker/src/https.rs`].
  - The newer engine has no network code: **not found** (searched `verity-*/src` for sockets, HTTP
    and web addresses; the one address is WebView2's, printed in a refusal of the older window).

## L193. Every case where something poorer stood in for the real thing

Short answer. In both systems the poorer copies were for the screen, and the code that printed read
the real file. A poorer copy never wrote over the real thing in a save. What went wrong was round
the edges: a mark that was left off when a picture was small, a camera's turn applied on the screen
and not in print, colour profiles lost on the screen, and pictures printed at 8 bits.

Each case says whether the copy was shown or printed, whether the author was told, and whether it
was saved over the real thing.

### Newer engine

1. **The small copy of a placed picture** (old word: "thumbnail").
   - What: at most 512 pixels a side, and never more than half the picture's own size; a PNG. The
     author chose one of three: none, kept on this machine, or carried in the save. Local was the
     default [code: `ThumbnailChoice`, `preview` in `verity-shell/src/native/pictures.rs`].
   - Shown: when the original cannot be read and checked, the screen draws the small copy, stretched
     to the same place and crop. With no copy it fills the frame with a pattern that means missing
     [code: `Pictures::draw`; test:
     `a_picture_with_no_image_fills_its_frame_with_the_missing_pattern`, `native/words.rs`]. Pages
     that are near but not on the screen are drawn from it first, then drawn again when they come on
     screen [code: `preview_only` in `native/model.rs`].
   - Printed: no. "A carried or local preview never enters this path" [note:
     `verity-package/src/pictures.rs`]. The PDF is refused with the picture's name and one of:
     "Original missing", "Source file changed", "Original could not be read or verified" [code].
   - Told: a dark label on the picture reads PREVIEW, or MISSING where there is no copy; opening
     gives a notice with the page, the picture and the same words [code; test]. The trap: the label
     is left off where it does not fit. PREVIEW needs 47 by 13 pixels of the picture on screen, so a
     small picture, or a page seen small, shows the copy with no label [code: `picture_badge` in
     `native/words.rs`; the 47 is arithmetic]. A test of that: **not found** (searched the tests of
     `words.rs`, `pictures.rs` and `new_engine.rs` for the badge).
   - Saved over the real thing: no. They have separate fingerprints. A changed picture drops its
     carried copy and makes a new one only if carrying was chosen. A damaged carried copy is left
     out, and the original still reads [code, test].
   - Test for all of it:
     `native_pictures_keep_their_storage_choices_geometry_and_witness_across_save_as`
     (verity-shell `native/new_engine.rs`).
2. **A drawing from a PDF kept as a rendered picture** (card G, L47).
   - What: any graphic of a source PDF that is not a plain rectangle, and any image that cannot be
     held by its own bytes, is drawn by an outside program at 144 dots an inch and kept as a PNG.
     When the page would pass 16,000,000 pixels the density is halved until it does not [code:
     `Preview` in `verity-shell/src/pdf_import/paint.rs`].
   - Shown: yes, always; the screen has nothing else.
   - Printed: not by the usual export. While the source's own drawing is in the save and the picture
     still has the rendering's fingerprint, the PDF is written from the source's drawing, moved,
     cropped and turned as the picture has been. Otherwise the rendering itself is printed [code:
     `write` and `source_picture` in `native/pdf_export.rs`]. So the screen showed the poorer one
     and the print held the better one.
   - Told: the import's report lists each IMAGE kept so, with the reason, such as "the image is
     turned or sheared" [code: `images_kept_as_renderings` in `verity-shell/src/pdf_import.rs`]. A
     form kept so is not in that list; it is only counted among the kept graphics [code]. The window
     says nothing of it: **not found** (searched `picture_panel.rs`, `new_engine.rs`, `model.rs`).
   - Saved: the rendering is what the document holds as the picture, with the source's drawing
     beside it as evidence.
   - The audit of an import holds such a page: "the picture is a rendering of the source image, not
     its own bytes" [code: `audit/rebuild.rs`]. Test:
     `a_picture_that_is_a_rendering_of_its_source_holds_the_page`.
   - P8-775 (open per the sweep): the picture depends on a program Verity "neither ships nor seals",
     against the owner's direction. P8-774 (open per the sweep, MUST FIX): words inside such a form
     are lost with no mention when the form paints nothing; 44 letters in the case tried. Both came
     from reviews; no test caught them [note].
   - A trap named in the code: a PDF that copies the source's own drawing says what was kept, not
     what was rebuilt. So the audit also writes a PDF from Verity's own pieces alone, where the
     rendering is what is drawn [note: comments on `write` and `export_pdf_as`].
3. **Colour on the screen.** A picture whose stored profile is missing is shown from its numbers as
   they are, with no label; the PDF is refused: "the picture's colour profile is missing" [code:
   `Pictures::decoded`; test: `a_picture_whose_stored_profile_is_missing_is_refused_by_name`,
   `native/pdf_export.rs`].
4. **A missing mask.** The picture is shown whole with the label MISSING; the PDF is refused: "the
   picture's mask is missing" [code; test: `a_picture_whose_mask_is_missing_is_refused_by_name`].
5. **Samples cut to 8 bits in print.** A PNG of more than 8 bits a channel is written to the PDF at
   8 bits, and nothing says so [code: `picture` and `fitted_picture` in `pdf_export.rs`]. The
   comment there says the samples "lose nothing" [note].

### Older system

6. **The small picture of card J** (old word: "witness"; L56).
   - What: at most 96 pixels on the long side and 32 KiB, made by the browser when a picture was
     brought in, never larger than the picture [code: `web/resilience.js`, `registry.rs`].
   - Shown: only in the list of assets, at 48 pixels wide, and only when the real bytes were gone.
     The page itself did not use it [code: `web/panels/assets.js`, `web/paint.js`].
   - So it could be seen only where the bytes went while the document was open. A save whose picture
     file is gone is refused at opening (L191), so the small picture could not help there [code].
   - Printed or exported: never [note: `store_witness`; code: no use of it in `routes/export.rs`].
   - Told: "package bytes missing - shown from the witness exhibit", or "package bytes missing - no
     preview was captured" (the dash stands for a raised dot) [code].
   - Saved over: no. It has a folder of its own and is not in the list of assets [test:
     `a_witness_stores_by_convention_and_witness_path_finds_it`, pubapp-doc `tests/registry.rs`].
   - P8-108 (closed 2026-08-07): from the day it was written, every one was refused before it was
     stored, since only one address was allowed to take picture bytes, and the browser threw the
     refusal away. Found by an audit [note].
   - P8-115: a small picture torn by a power cut would have been shown as whole, since its name is
     the fingerprint of the real picture and not its own [note]. It is now written aside and renamed
     [code]. Its own contents are still not checked when shown [code].
7. **The scaled copy for the screen** (old word: "derivative").
   - What: a PNG at one of four widths, 256, 512, 1,024 or 2,048 pixels, the smallest that covers
     the place. The native window of the older system had a fifth, 4,096, and a limit of 16,777,216
     pixels [code: `derivatives.rs`, `core/picture.rs`]. Above the ladder the original was used.
   - Shown: yes. Printed: no; the export reads the file in the save [code]. Saved: never in the
     document. Kept in memory, and on disk only if the operator named a folder (L192).
   - Told: not in the browser window, as the copy was meant to have enough pixels. In the native
     window two notes went to the console: "picture-not-derived" and "picture-reduced" [code; test:
     `a_picture_not_derived_or_reduced_is_named_on_the_page`, pubapp-harness
     `src/tests/core_page_picture.rs`].
   - A copy that could not be made was replaced by the original. Until P8-267 that was said only on
     the console; a line in the reply's head now says "derivative refused: " and the reason [test:
     `a_refused_derivative_is_disclosed_on_the_response_and_not_only_on_stderr`]. The browser window
     does not read it: **not found** (searched `web/*.js` for that head).
   - The copy is kept under the fingerprint written in the list of assets, and the file it is made
     from is not checked against that fingerprint [code: `serve_p6_asset_value`]. So a copy made
     from a swapped file would be kept, and shown, under the real picture's name (read, not run).
     Export of such a file is stopped (L191). Ledger row and test: **not found** (searched
     `PUBAPP_OPEN_FINDINGS.md` and the tests of both stores).
   - P8-168: the copy dropped the colour profile, so a wide-colour photograph showed dull on the
     screen while print was right. Raised by the owner. Since then the profile is copied into the
     copy, and a picture with four inks is sent as it is [note; test:
     `four_component_sources_step_aside_and_profiled_ones_derive_with_their_profile`,
     `src/tests/torture.rs`].
   - The copy at first dropped the camera's turn, so a photograph lay on its side on the screen and
     was right in the export. Held now by
     `a_derivative_applies_exif_orientation_before_it_sizes_and_encodes` (`src/tests.rs`) [note,
     test].
8. **P8-746** (open per the sweep): the reverse. A photograph taken with the camera on its side is
   upright on every screen and "prints sideways and squeezed in the PDF".
   - The numbers: a file of 1,200 by 800 with a turn of 90 degrees was placed as 800 by 1,200, and
     the PDF held it as 1,200 by 800 inside that place. The export's report then calls it a lowered
     resolution, when nothing was lowered [note].
   - The trap: the copy for the screen had the turn in its pixels, and the original passed through
     to the PDF untouched, where no reader applies the turn. Found by a blinded review; no test
     caught it. The window half is mended and held by
     `a_picture_whose_file_asks_for_a_turn_is_embedded_turned_at_every_screen_scale`. The PDF half
     is not: no word on a turn is in `pdf_raster.rs` [code].
9. **A lower resolution asked for at export.** Off unless asked for, as a number of pixels an inch;
   line art is allowed four times it. Printed: yes. Told: "colour-raster-downsampled" with both
   sizes [code; test: `a_picture_carries_its_sources_own_grid_unless_an_export_asks_otherwise`,
   `src/tests/colour_stage2.rs`]. The document is unchanged.
10. **8 bits, and ink turned into colour.** A picture of more than 8 bits prints at 8, and a JPEG of
    four inks prints from colours the decoder made. Both are told on the export's report, as
    "colour-raster-depth-reduced" and "colour-raster-space-converted" [code]. A picture changed by
    an edit stack is already at 8 bits, so it raises no such note (arithmetic on L194) [code].
11. **Pictures printed as screen colour in a press file** (P8-502, closed 2026-09-20): every
    photograph went into a press PDF as plain red, green and blue. It was reported, and the file
    then made no claim to the standard [note]. A picture inside a shape with see-through, blend or
    turn still does: "colour-raster-not-converted" [code; test:
    `a_shape_the_assembly_cannot_split_keeps_its_losses_and_withholds_the_claim`].
12. **An empty box for a picture not yet there** (old word: "placeholder").
    - Shown: a box with the size and the word "placeholder". Printed: a box is drawn in the PDF. It
      is told only as a warning, "A declared placeholder has no picture bytes.", which does not stop
      the export [code: `figure_checks.rs`, `append_export_layer`]. The EPUB is refused: "figure
      asset NAME is a placeholder and has no bytes" [code].
    - A broken picture draws a dashed, unfilled box, so that the two cannot be taken for each other
      [test: `a_fault_witness_is_visibly_not_a_reserved_box`, pubapp-doc `tests/render.rs`].
13. **A page shown in another font**: P8-494, given in L140 (LESSON_TEXT_4). Shown wrong, printed
    right, not told.
14. **Pictures from an IDML file** (P8-572, open): nothing stood in. The picture was named as a loss
    and left out, 24 in the case tried [note; card J, L56].

### Was a poorer copy ever saved over the real thing

- No case was found in either system: the real bytes are stored under their own fingerprint, and no
  code writes a small or scaled copy under that name [code: searched every caller that stores
  picture bytes in `verity-package`, `verity-shell` and `pubapp-doc`]. The nearest are number 2,
  where the rendering is the document's only picture of a drawing, and the 8-bit picture of an edit
  stack (L194), which takes the source's place on the page while the source stays in the save.

## L194. The asset made from a stack of edits

Short answer. The made picture was saved, as an ordinary asset with its own file. It was never
made again on opening. It was made again only when the author changed or cleared the edits, and then
only to find, by fingerprint, which saved picture the figures were wearing. If that remake gave
other bytes, the figures were left wearing the old picture, with no word to the author. Screen and
print both used the saved one. The newer engine had no edits on a picture's pixels.

### Newer engine

- None. A picture's changes there are its frame, its crop, its fit and its turn, all worked out when
  it is drawn [code: `PictureWork` in `verity-shell/src/native/pictures.rs`]. Searched `verity-*`
  sources for edit stacks, exposure, levels, saturation and adjustment: **not found**.

### Older system: what was saved

- Two ways made an asset from another asset [code: `p6_asset_edits_reply` in
  `pubapp-harness/src/gesture_routes.rs`; `p6_derive_reply` in `routes/assets.rs`]:
  - **The edit stack**: at most 32 steps of 8 kinds (exposure, levels, two flips, crop, quarter
    turn, brightness with contrast, saturation). The old word for its result is "composite".
  - **The recipe** (old word: "derived asset"): one crop, one turn and one flip.
- The steps of the stack are in the document: journalled, in the state's fingerprint and undone with
  an ordinary undo. They are kept against the SOURCE picture [code: `SetAssetEdits`].
- The made picture is a PNG, brought in through the same door as an upload. It has a file of its own
  in the save, named by its fingerprint, and a line in the list of assets [code:
  `apply_asset_edits` in `pubapp-doc/src/persistence/asset_doors.rs`].
- The figures are then moved to the made picture, in the same undo step [code; test:
  `one_asset_edit_undo_restores_the_recipe_and_all_wearers_before_the_next_edit`, pubapp-harness
  `src/tests/asset_action.rs`].
- For the recipe, the list of assets names the source and the recipe beside the made asset [test:
  `a_derivation_survives_the_manifest_round_trip`, pubapp-doc `tests/registry.rs`]. For the stack it
  names nothing: the made asset looks like any upload, and nothing stored ties it to its stack
  [code: `import_bytes` is called and `mark_derived` is not].
- The source stays in the save, unchanged [test:
  `the_composite_asset_edit_door_returns_a_state_that_already_reports_its_composite`, pubapp-harness
  `src/tests.rs`].
- What was lost in the making, with no word in the reply: each channel is cut to 8 bits, whatever
  the source held, and a JPEG becomes a PNG. The source's colour profile is copied across whole
  [code: `apply_stack` in `pubapp-harness/src/derivatives.rs`].
- A source with four ink channels, or a profile that cannot be carried whole, is refused: "this
  source's colour cannot survive a re-encode (four-component or unreadable profile); edit an sRGB
  source" [code].

### When it was made again

- On opening, showing, printing and exporting: never. The code that applies a stack has one caller
  in the product, the act of declaring or clearing edits; the code that applies a recipe has one,
  the act of deriving [code: searched every `pubapp-*` source for both functions]. If the made
  picture's file is missing the program does not remake it, though it holds source and stack. The
  save is refused at opening, as for any picture (L191); if the file goes while the document is
  open, "Package bytes for NAME are missing." stops the export [code: `read_manifest`,
  `pubapp-doc/src/preflight/figure_checks.rs`].
- On declaring or clearing edits: the OLD stack is worked again on the source, the result is
  fingerprinted, and the list of assets is searched for it. The asset found is taken to be what the
  figures wear [code: `p6_asset_edits_reply`]. This is the check that the brief calls re-derive.

### Could the bytes differ, and what then

- Yes. The bytes depend on the program's crop rounding, its 32-bit arithmetic and power function,
  and the PNG writer of an outside package (image 0.25.10 by the lock file). No version number says
  which of these made an asset [code; note: `pubapp-vocabulary/src/ratio.rs`, "no version field owns
  it yet"].
- If they differ, nothing is refused or said [code, note: commit c2a9bbf01]:
  - The search finds no asset, so the program takes the source as what the figures wear.
  - No figure wears the source, so none is moved. The reply counts 0 figures moved.
  - The new stack, or its absence, is stored. The figures go on wearing the old made picture, which
    the stored stack no longer describes.
- It happened once, for one commit. On 2026-09-04 the crop was moved to an exact rounding
  (53b47bf40) and moved back the same afternoon (c2a9bbf01). No
  ledger row was found for it (searched `PUBAPP_OPEN_FINDINGS.md` and `PUBAPP_LEDGERS.md`).
  - The numbers: a crop of 0.15 of 10 pixels is 2 by the old rule and 1 by the exact one. A crop of
    0.15 of 1,050 pixels is 158 by the old rule and 157 by the exact one. On the window's own steps
    of 0.05, the two part on pixel counts of 5, 10 or 15 above a multiple of 20 [note: c2a9bbf01].
  - The trap: the change was written down as a change "in a derived output". The made picture was
    also the key by which it was found [note].
  - None caught it: the tests below came with the repair and after it [note].

### The tests that hold it now (all pubapp-harness `src/tests.rs`, none ignored)

- `the_crop_window_is_the_one_that_cut_the_composites_already_on_disk`: 15 crops, bytes compared
  with a second spelling of the old rule. Its limit: both sides use the same PNG writer, so a change
  of writer passes [note: the test's own comment].
- `the_historical_composite_digest_is_pinned_against_an_immutable_source`: a source of 403 bytes
  written into the test and one written-in fingerprint for the result, so a change of PNG writer
  fails too. One crop only.
- `a_composite_cut_before_the_arithmetic_moved_is_still_rebound`: change, then clear; one figure
  moves each time.
- `a_composite_cut_before_the_arithmetic_moved_survives_a_save_and_reopen`: the same across a real
  save and a second session.
- The first draft of one test passed with the fault in place, since its crop did not fall on a tie
  [note: c2a9bbf01].
- Not held: the bytes of the seven other kinds of step. Tests use a flip, but no test compares any
  of the seven with a stored result: **not found** (searched every test that applies a stack).
- The recipe has only a test that two runs in one program agree:
  `a_recipe_crops_then_turns_and_the_dimensions_prove_the_order`.

### Which one print and export used

- The made picture, read from its file in the save, for the window and for export alike [code:
  `append_export_layer` in `pubapp-harness/src/routes/export.rs`; `serve_p6_asset_value`].
- A shape filled with the same source picture was not moved. It went on showing and printing the
  picture without the edits [code: `replace_figure_asset.rs` walks figures only; card J, L58]. A
  test of that case: **not found** (searched `asset_action.rs` and `src/tests.rs`).

### Could it be shown and printed where the making code had changed

- Yes. Showing and printing read the saved file and never run the making code [code]. Only the next
  change or clearing of the edits met the difference.
- A build before save version 45 refuses the document. A build at 45 refuses a stack holding a kind
  of step added at 46 [note: `PUBAPP_LEDGERS.md`, v45 and v46].

### One more fault

- P8-594 (open per the sweep): when the pixel work refused an edit, the step had already been stored
  and was then undone. The revision moved from 209 to 211, the journal grew by 442 bytes, and a redo
  was left that would apply what had been refused. Found by review [note]. The code now does all
  pixel work before any change (97b94daff, 2026-11-14), held by
  `a_materialisation_refusal_preserves_the_complete_asset_footprint_and_redo` (`asset_action.rs`)
  [code, test]. The row's own text still describes the older code.

