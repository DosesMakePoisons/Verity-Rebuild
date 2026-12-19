# Second check, part 09: desktop against the core crates, and desktop's test-only modules

**Who asked and why (roster A9):** on 2026-12-18 the owner asked that every criticism in the AI-written fault audit be checked for soundness, with a recommended fix for each sound one, and with no change to the code. This part covers SEAMS_FABLE_DESKTOP_CORE-01 to -18 and SWEEP_4E-01 to -09 (27 findings).

**Model:** Opus 5.5 (`claude-opus-5-5`).

**Method:** read-only. Nothing was built or run. Line numbers are from the live tree on 2026-12-18.

**Files read:** `docs/CODE_STANDARD.md` (whole); `docs/BUILD_GUIDE.md` §2 (words), §3 (G1–G7), §4 (N1–N7), §8 (R1–R12), §9 (parts table), S2–S7, §19 (H1–H14), §20 (X1–X7), §24 rows 8 and 14. Desktop: `Cargo.toml`, `README.md` (searched), `src/main.rs` (77–200, 517–535, 946–954), `src/book.rs` (1–380, 493–503, 622–661, 840–861), `src/book/native.rs` (whole), `native/ownership.rs` (head), `src/book/pages.rs` (1–60, 120–160, 309–350), `src/book/art/movement.rs` (95–158), `src/book/docks/rows.rs` (110–131), `src/book/threads.rs` (298–315), `src/book/library.rs` (165–176), `src/book/transform.rs` (44–90), `src/book/insert/trial.rs` (1–60, 90–115), `src/book/insert/dialog.rs` (1–35), `src/editor.rs` (18–30, 95–112, 550–570), `src/editor/history.rs` (whole), `editor/editing.rs` (120–226), `editor/publication.rs` (18–90, 195–300), `editor/binding.rs` (28–55), `editor/resize.rs` (170–250, 340–460), `src/keyboard.rs` (184–191). Desktop tests: `book/tests.rs` (1–30, 100–215, 218–260), `book/regression.rs` (10–30, 75–100, 200–216, 753–860, 915–945, 1081–1086, 1218–1245, 2027, 2620–2635, 3040–3090), `regression/ownership.rs` (1–14, 105–120), `regression/growth.rs` (56–78), `overflow/comparison.rs` (10–30), `native/linked.rs` (66–78), `editor/formatting_tests.rs` (106–118), plus counts by `grep`. Core: `crates/record/src/publication_session.rs` (whole), `append_io.rs` (1–80), `write/staging.rs` (head), `publication.rs` (search hits, 255–278); `crates/door/src/lib.rs` (125–160), `story.rs` (search hits), `story/editing.rs` (50–160), `story/linked.rs` (70–110); `crates/document/src/replay.rs` (84–92), `story.rs` (95–180), `story/session.rs` (40–90), `publication.rs` (40–175), `values.rs` (140–175), `fixtures.rs` (search hits), `change.rs` (search hits); `crates/text-seam/src/cursor.rs` (38–62); `crates/studio/src/code/units.rs` (whole), `code.rs` (102–103); `crates/numbers/src/measure.rs` (15, 30), `angle.rs` (search hits); `crates/window/src/input.rs` (1–35), `lib.rs` (60–63); `crates/stand-in/src/lib.rs` (search hits); `maps/ARCHITECTURE.md` (1–40); root `Cargo.toml` (members); `crates/door/tests/fixtures/README.md`.

**Whether the guide binds `desktop/`:** the build guide never names `desktop/`. `desktop/Cargo.toml` has its own empty `[workspace]` and no `[lints]`, so H1–H9, the lint table and X1–X6 reach it only if the owner rules that desktop is "The program" row of §9, or that it is otherwise under the standard. The xtask gate does not run desktop's tests. Each finding below says whether its rule plainly binds desktop.

## Summary table

| ID | Filed | Verdict | My severity | Ruling first? |
|---|---|---|---|---|
| SEAMS_FABLE_DESKTOP_CORE-01 | Medium | sound | Medium | no |
| SEAMS_FABLE_DESKTOP_CORE-02 | Medium | sound | Medium | yes (G2, S5, R2 proposed; new core interface) |
| SEAMS_FABLE_DESKTOP_CORE-03 | Low | sound (G4 point is a stretch) | Low | yes (saved format; G3 proposed) |
| SEAMS_FABLE_DESKTOP_CORE-04 | Low | sound (R11 misapplied) | Low | yes (which headers stay readable) |
| SEAMS_FABLE_DESKTOP_CORE-05 | Medium | sound | Medium | yes (R5 open 3; step layout is saved) |
| SEAMS_FABLE_DESKTOP_CORE-06 | Medium | sound | Medium | yes (G3 proposed; saved format) |
| SEAMS_FABLE_DESKTOP_CORE-07 | Low | partly sound | Low | no |
| SEAMS_FABLE_DESKTOP_CORE-08 | Low | sound | Low | no |
| SEAMS_FABLE_DESKTOP_CORE-09 | Low | sound | Low | no |
| SEAMS_FABLE_DESKTOP_CORE-10 | Low | partly sound | Low | no |
| SEAMS_FABLE_DESKTOP_CORE-11 | Low | sound | Low | partly (Record recovery changes a reader) |
| SEAMS_FABLE_DESKTOP_CORE-12 | Medium | sound; proposed fix incomplete | Medium (latent) | yes (saved format; unit of story fields) |
| SEAMS_FABLE_DESKTOP_CORE-13 | Low | sound | Low | yes for a core rule (bleed); no for the desktop step |
| SEAMS_FABLE_DESKTOP_CORE-14 | Low | sound | Low (latent) | no |
| SEAMS_FABLE_DESKTOP_CORE-15 | Low | sound | Low | yes (saved format; does N5 bind desktop JSON) |
| SEAMS_FABLE_DESKTOP_CORE-16 | Low | sound | Low | yes (S3 proposed, open 8) |
| SEAMS_FABLE_DESKTOP_CORE-17 | Low | sound | Low | yes (H8 and lints for desktop) |
| SEAMS_FABLE_DESKTOP_CORE-18 | Low | sound | Low | no |
| SWEEP_4E-01 | Low | sound | Low | no |
| SWEEP_4E-02 | Low | sound (closures are near copies, not exact) | Low | no |
| SWEEP_4E-03 | Low | sound | Low | no |
| SWEEP_4E-04 | Low | sound | Low | no |
| SWEEP_4E-05 | Low | partly sound | Low | no |
| SWEEP_4E-06 | Low | sound | Low | no |
| SWEEP_4E-07 | Medium | partly sound | Low (differs) | no |
| SWEEP_4E-08 | Low | sound | Low | no |
| SWEEP_4E-09 | Low | sound | Low | yes (does CODE_STANDARD §7 bind desktop) |

Counts: 21 sound, 4 partly sound (CORE-07, CORE-10, 4E-05, 4E-07), 0 unsound, 0 unresolved. Two of the sound ones (CORE-03, CORE-04) cite a rule wrongly, and CORE-12 is sound but its proposed fix is incomplete.

## Findings

### SEAMS_FABLE_DESKTOP_CORE-01 Save As replaces the file with desktop's own steps
- **Verdict:** sound.
- **Evidence:** `Book::write` (`desktop/src/book.rs:312-362`) gets bytes from `magazine::base` (`crates/record/src/publication_session.rs:150`). It then creates `path.<uid>.tmp` (book.rs:340-342), writes and checks it (343-348), copies `path` over `path.bak` with no sync (349-353), and renames (354). Any `?` or the early return at 347 leaves the temp file behind. A failed rename leaves `.bak` equal to the live file. Neither step claims the file through Record. On Windows, another session's `open_locked` (`append_io.rs:37-61`, share mode READ only) makes the copy or the rename fail. On Unix the rename succeeds silently.
- **Reach:** live today, on any I/O failure during Save As or a first save. The only desktop test of a failed backup, `failed_backup_leaves_live_frame_retryable` (regression.rs:753-812), goes through the append route and never reaches this code.
- **Severity:** Medium.
- **Fix:** add `magazine::replace(path, doc, parts) -> io::Result<[u8;32]>` to `publication_session.rs`. It owns the temp name, removes the temp on every error path, and syncs the parent folder after the rename. Make `.bak` by renaming the old file, not copying it, so the older backup survives a failed replace. Desktop then calls only this. Test: a Record case where `path.bak` is a directory. Today the temp file is left; after the fix no `*.tmp` is left and `path` is unchanged.

### SEAMS_FABLE_DESKTOP_CORE-02 Desktop changes the Document by building rows and calling `replay`
- **Verdict:** sound.
- **Evidence:** `Live::sync` (`desktop/src/book/native.rs:312-390`) copies each changed story into `Text`. It builds rows with `story_rows` (44-101), using desktop's own identity scheme (`STRIDE`/`FRAME`, 32-33), diffs them (`diff_rows`, 618-649) and calls `full.replay(..)` (369-371). Load reverses the conversion (`project_story`, 483-524). Desktop also calls `replay` or `Document::open` from `native/history.rs:64,136,220`, `reflow_history.rs:29`, `gestures.rs:99,138` and `ownership.rs:131`. The door's `Story` "has no write path" (`crates/door/src/story.rs:61`).
- **Reach:** latent. Adding a paragraph field means editing both conversions, or the field is silently dropped. The load guard "Stored rows do not match the editor projection" (book.rs:254-256) only catches this after the file is written.
- **Severity:** Medium. G2, S5 and R2 are proposed, so only the shape argument stands without a ruling.
- **Fix:** ruling first, on whether the door owns "commit this story edit to the Document". Until then, a small step: add a desktop test that builds a `Text` with every `ParagraphData` field set to a non-default value, runs `story_rows` and then `project_story`, and asserts equality. Remove one field from `story_rows` and the test fails.

### SEAMS_FABLE_DESKTOP_CORE-03 Most page state is saved as JSON parts the core never reads
- **Verdict:** sound. The G4 point is a stretch: G4 is about the project journal, and this desktop magazine is not that journal.
- **Evidence:** `Live::parts` writes `page/{i}` as serde JSON, plus `asset/`, `floor/` and `step/` parts (native.rs:394-434). `page-slots` is written in `ownership.rs:29`, `detached/…` and `detached-owner/…` in `native/history.rs:166-171`, `art/{side}` in `art.rs:40`, and `inline` and `linked-selection` in `book.rs:319-321`. A search of `crates/**/*.rs` for those key prefixes finds nothing. Record stores `Parts` as opaque bytes (`publication_session.rs:15`).
- **Reach:** live today. Objects, reading order, angles and field roles live only in JSON whose shape only desktop knows.
- **Severity:** Low.
- **Fix:** ruling first (saved format; G3 proposed): which of these facts are document state. The step that needs no ruling: list every part key and its JSON shape in one desktop module comment, and point to it from the Record `Parts` comment.

### SEAMS_FABLE_DESKTOP_CORE-04 Desktop recognises three file headers and checks two seals itself
- **Verdict:** sound. R11 is misapplied: `Verity-C11-1` and `Verity-C11-2` are earlier formats of this rebuild's desktop, not files from "the old system" that R11 covers.
- **Evidence:** `OLD_MAGIC`/`MAGIC` are at `desktop/src/book.rs:152-153`. `file_body` (845-861) and `check_legacy` (628-641) each check the 32-byte seal with `fingerprint`. Record knows only `Verity-C11-3` (`publication_session.rs:13`), although the VPUB body is decoded by `verity_record::publication::decode` (publication.rs:277).
- **Reach:** live today. The JSON route (book.rs:181) reaches desktop with no core check.
- **Severity:** Low.
- **Fix:** ruling first: keep reading C11-1 and C11-2 or not. If kept, move both header checks into one `magazine::open(bytes)` in Record that returns the document, the parts and the version it read. Desktop keeps no magic constants. Test: a Record case with a C11-2 file that has one bad seal byte is refused, which today only desktop does.

### SEAMS_FABLE_DESKTOP_CORE-05 Each keystroke is an undo step, saved as a whole publication, with no limit
- **Verdict:** sound.
- **Evidence:** `insert_key` sends each typed character as one `Command::Text` (`keyboard.rs:184-191`). `commit_text` records one `Step::Text` for each accepted change (`editor/editing.rs:191-193`). The core `Session::accept` pushes onto an uncapped `past` (`crates/document/src/story/session.rs:67-80`). At save, `encode_stack` (native.rs:525-561) turns each new step into a complete `Issue`. That goes through `encode`, then `build`, then `foundation`, so every step carries the whole capture base and eight pages. The result is base64-encoded and stored as one part each (`store_stack`, book.rs:1135). On open, `restore_history` builds a full `Editor` (fonts, layout) for every step (`editor/history.rs:141-172`). Nothing merges or caps the steps.
- **Reach:** live today. The file grows by roughly (base + story) × 4/3 per keystroke. Open time grows with the number of steps. No test covers it (`last_bytes` is checked only in regression.rs:845-856, for artwork).
- **Severity:** Medium.
- **Fix:** ruling first (R5 open 3; the step layout is saved). The core part: add a burst-aware accept to `document::story::Session`, for example `accept_into_last`, used by the door's `Story::accept` when the previous step is a typing step at the same caret. Desktop then skips `record` for that keystroke. The save part: store a step as that story's rows only (`story_rows`), not a full publication. Test: type 100 characters and save. Today there are 100 `step/` parts; after the fix there are at most a few.

### SEAMS_FABLE_DESKTOP_CORE-06 Deleting a page changes only desktop's sequence; the Document keeps the page
- **Verdict:** sound.
- **Evidence:** `Action::Delete` only calls `seq.remove(n)` (`desktop/src/book/pages.rs:318-321`, 38-41). No desktop code uses `Change::DeletePage` (`crates/document/src/change.rs:51`). A move reaches the Document only through `commit_move` (`art/movement.rs:130-158`), and only when both pages are in the same docket and neither is an automatic page. Desktop's own "Dockets (read only)" panel lists `verity_studio::pages::dockets::ordered(&live.document)` (`docks/rows.rs:119-130`), so it still shows a deleted page.
- **Reach:** live today. A visible mismatch in desktop's own panel, and a wrong page list for any core reader of the saved file.
- **Severity:** Medium.
- **Fix:** ruling first (G3 proposed; which list is the reading order). The step that needs no ruling: make the read-only dock panel filter by `Book.order` and label the remaining pages "not in the reading order", so it stops contradicting itself. Test: a desktop test that deletes page 3 and asserts the panel's rows. After a ruling, express delete as `Change::DeletePage` (or a "removed" page fact).

### SEAMS_FABLE_DESKTOP_CORE-07 Story text is held in four places, kept in step by a desktop counter
- **Verdict:** partly sound. The shape is real (`Live::sync` compares `versions` with `Editor.revision`, native.rs:318-321). Two parts fail. First, there are three places that bump the counter, not two: `record` (history.rs:22), `history` (history.rs:48) and `install_rect` (resize.rs:458). Second, the proposed alternative, "derive from the door's stamp", would miss frame-plan changes, which live in the desktop-owned `Editor.plan` and which the counter also covers. The door's `adopt_hosts` (`crates/door/src/story/linked.rs:84-96`) also moves the stamp during a live resize preview (resize.rs:183), so the stamp would publish previews.
- **Evidence:** as above.
- **Reach:** latent. A future edit path that mutates the story or the plan without one of the three bumps is never saved. I found none.
- **Severity:** Low.
- **Fix:** make the counter impossible to forget. Give `Editor` one private `fn changed(&mut self)` that every story or plan mutation goes through (`record`, `history`, `install_rect` and any new path), and make `revision` private. Test: none needed beyond the existing round-trip tests. A review rule replaces it.

### SEAMS_FABLE_DESKTOP_CORE-08 Desktop's undo stacks must match the core's entry for entry
- **Verdict:** sound.
- **Evidence:** `Editor::history` calls the core's undo or redo for each non-geometry step (`editor/history.rs:38-40`). `export_history` pairs the two stacks by position and fails with "Missing text version" (`history.rs:109-116`). `record_scale` works out what the core did from whether desktop's own stack grew (`resize.rs:366-375`). The core's stack is one entry deeper from construction (`publication.rs:51` and `editor.rs:106` accept with no desktop step), which is harmless only because pairing walks from the top.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** make `commit_text` and `title_size` return the `bool` from `Story::accept`, and have `record_scale` take that `bool` instead of comparing `undo.len()`. Test: a desktop test where scaling a title is a no-op for the text; assert that undo then restores only the plan.

### SEAMS_FABLE_DESKTOP_CORE-09 A change the door accepted is reported as declined when publishing fails, and is not undone
- **Verdict:** sound (as a shape; the audit says so too).
- **Evidence:** `App::input` routes the event and then calls `Book::publish` (`desktop/src/main.rs:530-533`). `input_event` shows any error as "Change declined: …" (946-953). Nothing rolls back the story edit that `Story::accept` already took (`editing.rs:191`). `Book::write` publishes first (book.rs:316), so every save then fails the same way.
- **Reach:** latent. I found no input that `replay` refuses after `accept` allowed it.
- **Severity:** Low.
- **Fix:** in `App::input`, keep `editor.revision` from before `route_input`. If `publish` then fails and the revision moved, call `self.editor.history(false)`, drop the redo entry this creates, and return the error. Test: a test-only hook that makes `Live::sync` fail once. Assert that the editor text is unchanged and `dirty` is false.

### SEAMS_FABLE_DESKTOP_CORE-10 Errors are flattened to strings and "does not fit" is found by text search
- **Verdict:** partly sound. Flattening (`book.rs:33-35`, `editor.rs:21-23`) and control flow on substrings (`threads.rs:310`, `pages.rs:344`, `main.rs:948`, and the rewrites at `library.rs:173` and `navigation.rs:146`) are real. What fails: in `capacity` and `fit_fragment` the word matched is desktop's own message `format!("Overflow at {:?}")` from `restore_bound` (`editor/publication.rs:55`), not a core refusal. The core's only `Overflow` types are a pagination policy (`document/src/pagination.rs:84`) and an input policy (`window/src/input/edit.rs:23`), and I found no path that prints either into these errors. `main.rs:948` does match the core's `InputError::Overset` debug text (`window/src/input.rs:28`).
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** have `restore_bound` return a small desktop enum, `Restore::Overflow(Position)` or `Restore::Other(String)`, and have `capacity` and `fit_fragment` match the variant. At `main.rs:948`, test for `InputError::Overset` before flattening. Test: an existing `capacity` case still passes. Changing the overflow message text no longer breaks it.

### SEAMS_FABLE_DESKTOP_CORE-11 A refused file at start-up opens the template in its place
- **Verdict:** sound.
- **Evidence:** `main` puts the refusal in `app.bar.message` and calls `Book::load(&cap, None)` (`desktop/src/main.rs:173-179`). A path argument that is not a file is dropped with no message at all (169-172). `magazine::read` refuses the whole chain on any bad block (`publication_session.rs:98-146`).
- **Reach:** live today. R9 (ruled) binds documents generally; whether it binds this desktop is the open question of whether desktop is "the program".
- **Severity:** Low.
- **Fix:** in `main`, when a path was given, never open the template. Show the refusal, or "File not found: …" for a non-file, as the window content with no book. Test: none at unit level; check by hand with a damaged file. Ruling first only for the larger R9 step, letting `magazine::read` return the last verified prefix with a report, because that changes what a reader accepts.

### SEAMS_FABLE_DESKTOP_CORE-12 Desktop's page and frame numbers are points; the ruled unit is 1/50,800 pt
- **Verdict:** sound. The proposed fix ("convert at desktop's edge") is incomplete, because the Document's own publication-story fields already assume about one unit per point.
- **Evidence:** desktop adds pages of `Length::new(640)` by `Length::new(840)` (`native.rs:124-127`) and passes frame, size and leading values straight through (`editor.rs:24-26`, `editor/publication.rs:206-216, 237-258`). The README says "72 page units as an inch". The ruled scale is read in only two places: `UNITS_PER_POINT` (`crates/numbers/src/measure.rs:15`) and Studio's code units (`crates/studio/src/code/units.rs:18,43`, used by `format_docket` at `code.rs:102-103` and by the parser at `parse.rs:245`). The core also assumes the point scale in places. A stored line advance is a `u8` (`document/src/publication.rs:91`, `story.rs:172`) that Document only accepts from 8 to 96 (`valid_advance`, `publication.rs:126-128`). That is a range in points. The text seam turns it into units one for one (`text-seam/src/cursor.rs:46-47`). `FormatSpan.tracking` is "in the editor's integer units" (`publication.rs:54`). Document fixtures mix scales: size 508,000 next to space_before 3 (`document/src/fixtures.rs:44-54`). The stand-in engine is scale-free.
- **Reach:** latent. Every desktop file stores the point-scale numbers. Today the only core reader that shows them is a desktop test (`book/tests.rs:222-257`), which asserts nothing about size.
- **Severity:** Medium.
- **Fix:** ruling first: "Are publication story advances, tracking, style lengths and frame rects `Length` in ruled units?" If yes: in Document, widen `advances` to `Length` and give `valid_advance` a `Length` range. In the text seam, drop the 1:1 cast at cursor.rs:47. In desktop, add one `points(n) -> Result<Length, String>` that scales by `UNITS_PER_POINT` through Numbers, plus its inverse, used in `foundation`, `restore_plan`, `restore_paragraph`, `story_rows` and `project_story`. Then a new magazine header with a converter for C11-3. Test: `format_docket` on a page desktop added reads `640pt`. Today it reads about `0.012598pt`.

### SEAMS_FABLE_DESKTOP_CORE-13 "A frame lies inside its page" is checked only in desktop, against literals
- **Verdict:** sound.
- **Evidence:** `restore_plan` refuses any frame outside 48–640 by 28–840 (`desktop/src/editor/publication.rs:204-211`). `Frame::valid` checks only the key, positive size and overflow (`crates/document/src/publication.rs:109-117`). The same literals appear in `paper_size: (640, 840)` (`book/studio.rs:78`) and in the camera (`publication.rs:67`). There are 41 non-test lines in desktop with `640`.
- **Reach:** latent. A frame row from any other writer, or a page of another size, makes the whole file refuse at load.
- **Severity:** Low.
- **Fix:** the desktop step needs no ruling. `restore_plan` takes the page size from `binding.doc.page_facts(slot)` instead of 640 and 840. Test: load a document whose added page is 700 wide, with a frame at x=650. Today it is refused; after the fix it opens. Moving containment into Document needs a ruling first, because bleed frames that pass the page edge are normal in page layout.
- **Duplicate of:** related to CORE-12 (the same literals).

### SEAMS_FABLE_DESKTOP_CORE-14 A colour outside desktop's palette makes the whole file refuse to open
- **Verdict:** sound.
- **Evidence:** `palette` returns "Unsupported text colour" for any `ColorSpec` not among the sRGB `COLORS` (`desktop/src/book/native.rs:25-29`). It is called from `project_story` (498), which load calls, so the error aborts `Book::load`. The core accepts CMYK, Lab, spot and tagged RGB (`document/src/publication.rs:16-45`).
- **Reach:** latent. Only desktop writes these rows today.
- **Severity:** Low.
- **Fix:** keep the stored `ColorSpec` on the run. Add `colors: Vec<ColorSpec>` beside `runs` in `ParagraphData`, skipped by serde, so `story_rows` writes back the original. Show an out-of-palette colour as the nearest swatch, marked. Test: a Document with one Lab run loads, saves and reloads with the Lab value unchanged.

### SEAMS_FABLE_DESKTOP_CORE-15 Rotation is saved as tenths of a degree, beside the ruled nanodegree `Angle`
- **Verdict:** sound.
- **Evidence:** `Page.angles: BTreeMap<String, i32>` (`desktop/src/book.rs:90-91`) is checked by `(-1800..1800)` (`book/transform.rs:65-70`) and saved in the page JSON. The Numbers `Angle` is a count of nanodegrees (`crates/numbers/src/angle.rs:25-30`). Desktop uses only `verity_numbers::length`, `ratio` and `rounding`.
- **Reach:** live today. The unit is in the saved format.
- **Severity:** Low.
- **Fix:** ruling first: does N5 bind desktop's page JSON, and may it change? If yes, hold `Angle` in `Page.angles`, serialised as nanodegrees under a new field name, and read the old `i32` field once by multiplying by 100,000,000 through `Angle::new`. Convert to tenths only in the inspector. Test: an old file with 450 reopens as 45,000,000,000 nanodegrees.

### SEAMS_FABLE_DESKTOP_CORE-16 Desktop is its own text engine and compiles Typst directly
- **Verdict:** sound.
- **Evidence:** `desktop/Cargo.toml` pins four Typst crates. `book/insert/typeset.rs:3-10,63-74` uses Typst types and `typst::compile`. `impl Engine for Fonts` reports `("latin_toolbar", 2)` (`desktop/src/font/composition.rs:168-177`). The window crate's `Camera::draw` refuses any engine except `("stand_in", 1)` (`crates/window/src/lib.rs:61-62`). There is no text-engine crate in `crates/`.
- **Reach:** live today as structure. No wrong behaviour is shown.
- **Severity:** Low.
- **Fix:** ruling first (S3 proposed, open 8, and whether desktop is "the program"). If ruled: move `font/composition.rs` and `insert/typeset.rs` into a new `verity-text-engine` crate behind the seam. Desktop then hands that engine to the door. Test: the S3 gate test (no `typst` outside that crate) passes.

### SEAMS_FABLE_DESKTOP_CORE-17 Desktop is outside the workspace and uses two crates it does not declare
- **Verdict:** sound.
- **Evidence:** root `Cargo.toml:3` members omit `desktop`. `desktop/Cargo.toml` has `[workspace]` and no `[lints]`. Desktop uses `verity_door::story::measure::…` (`font.rs:6`, `bar.rs:7`, `editor/typography.rs:125`) and `story::placement::…` (`editor.rs:351`). These are the door's re-exports of whole crates under other names (`crates/door/src/story.rs:200,239`), which CODE_STANDARD §7 ("No re-export mazes") forbids in the door itself. The map's `verity-c11` row lists only the declared dependencies (`maps/ARCHITECTURE.md:38`).
- **Reach:** live today as structure.
- **Severity:** Low.
- **Fix:** without a ruling, declare `verity-text-seam` and `verity-placement` in `desktop/Cargo.toml` and import from them, and import `Length` from `verity_numbers`. Ruling first on two points: bringing desktop under H8 and the lint list, and removing the door's `pub use … as measure` and `as placement`, which are a package interface.

### SEAMS_FABLE_DESKTOP_CORE-18 Every publication starts from a door test fixture
- **Verdict:** sound.
- **Evidence:** `capture()` opens `shared.bin` beside the executable, or else `CARGO_MANIFEST_DIR/../crates/door/tests/fixtures/shared.bin` (`desktop/src/main.rs:77-90`). `foundation` (`native.rs:122`) and `Binding::temporary` (`editor/binding.rs:29`) both start from `cap.publication_base()`. `Binding::temporary` takes its page size from the capture's first page (binding.rs:45), while `foundation` uses 640 by 840. I did not open the binary, so the capture's page size is unread.
- **Reach:** live today. A change to the door fixture changes what desktop saves.
- **Severity:** Low.
- **Fix:** build the base with `Document::new(ProjectStart{…})` (`crates/document/src/document.rs:27`) in one desktop `fn blank_base()`. Keep `Capture` for tests only. Test: a desktop test that builds a book with no `shared.bin` present.

### SWEEP_4E-01 Redundant `#[cfg(test)]` on one test
- **Verdict:** sound.
- **Evidence:** `desktop/src/book/tests.rs:132` carries `#[cfg(test)]` on `page_four_keys`. The module is already gated (`book.rs:842-843`). It is the only one in the file.
- **Reach:** comment only (no behaviour).
- **Severity:** Low.
- **Fix:** delete line 132. No test needed.

### SWEEP_4E-02 Copied event, view and fixture blocks in desktop tests
- **Verdict:** sound. The `mouse`/`button` closures are near copies, not exact ones: they take `f64` and different offsets (for example `y - 188.` at regression.rs:206-209), so `move_pointer` (1223-1231) needs an offset argument first.
- **Evidence:** regression.rs:3068-3075 repeats `asset_render` (3079-3089) exactly. The `App` literal appears twice (regression.rs:13-27, `book/tests.rs:144-158`). "Apply and expect Done" appears three times (`native/linked.rs:74-78`, `regression/ownership.rs:6-11`, `overflow/comparison.rs:13-29`).
- **Reach:** test upkeep.
- **Severity:** Low.
- **Fix:** replace 3068-3075 with `let pixels = asset_render(&b, &e)?;`. Move `issue`-style `App` construction and one `apply_done` helper into a shared `#[cfg(test)]` support module under `book/`. No new test; the existing ones must still pass.

### SWEEP_4E-03 Tests that assert nothing about what they name
- **Verdict:** sound.
- **Evidence:** `boundary_trace` (`book/tests.rs:105-131`) has no assertion, and `Editor::trace` only prints (`editor.rs:550-569`). `load_issue` (tests.rs:3-27) only paints. `all_faces_and_sizes` (`editor/formatting_tests.rs:106-118`) never changes a size. `page_four_keys` (tests.rs:133 onward) asserts the same boundary edits.
- **Reach:** test gap (false coverage). X6 ("a test that cannot fail is removed") is proposed and does not plainly bind desktop.
- **Severity:** Low.
- **Fix:** delete `boundary_trace`. Rename the render-only tests `*_smoke`. In `all_faces_and_sizes`, either loop over sizes or rename it `all_faces`. Turn printed measurements into assertions, as regression.rs:393 does.

### SWEEP_4E-04 Assertions that hold by construction
- **Verdict:** sound.
- **Evidence:** `workspace_pixels` sizes its own `Vec` (regression.rs:935-944), and `workspace` takes `&mut [u32]` (`workspace.rs:338-343`), so `len() > 1000` (regression.rs:2027) cannot fail. Only the `?` can. regression.rs:3067 repeats `captioned != raw` after the reopen, on unchanged locals.
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:** at 2027, keep the call for its `?` and replace the assertion with a pixel check at the compact size, for example that the dock strip is not all background. At 3067, compare `asset_render` of the reopened book with `captioned` over the whole page.

### SWEEP_4E-05 Refusal tests accept any error
- **Verdict:** partly sound. The `is_err()` habit is real: `grep -c` gives 25 lines in regression.rs, 9 in object_actions.rs, 7 in ownership.rs and 2 each in growth.rs and book/tests.rs, 45 in all. The example at regression.rs:87 is weak, though: `let _ = type_in(..)` is followed by an assertion that the bytes did not change (88), which is the behaviour that test names.
- **Evidence:** `ownership.rs:109-116`. Exact-text checks exist in `regression/keyboard.rs`.
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:** add one helper `refuses(result, words)` that asserts `Err(e)` and `e.contains(words)`, and use it in `ownership.rs:112-116` ("Invalid slots", growth refusals) and the other 44 lines. After CORE-10, match a variant instead. Test: plant a different early `Err` in `native::unpack`. The helper catches it; `is_err` does not.
- **Duplicate of:** related to CORE-10 (string errors make exact refusal checks fragile).

### SWEEP_4E-06 PowerShell dialog tests patch their script by silent `replace`
- **Verdict:** sound.
- **Evidence:** `book/insert/tests.rs:38,48,69,141` replace `$f.ShowDialog()`, which appears once (`editor.ps1:277`). `run_dialog` waits with no timeout (`insert/dialog.rs:24`).
- **Reach:** latent. A reworded script line makes the test open a real modal dialog and hang.
- **Severity:** Low.
- **Fix:** one test helper `headless(script, from, to)` that asserts `script.matches(from).count() == 1` before replacing. Test: change the target text in a copy, and the helper fails with a message instead of hanging.

### SWEEP_4E-07 The rollback test for a failed insert checks few restored fields
- **Verdict:** partly sound. The gap is real: `late_growth_failure_discards_all_parts` (`regression/growth.rs:56-78`) checks five things, while `install_trial` restores about fifteen (`insert/trial.rs:26-44`), and `order`, `stories`, `editors`, `history_dirty` and the image and metadata keys go unchecked. What fails: "that order is later saved". `Book.order` is rebuilt from `pages[0].sequence` (`reset_order`, `pages.rs` near 158; reload at regression.rs:2628-2629), and the test does assert `doc.pages`, which holds that sequence (growth.rs:75). A missed restore of `order` would be stale in memory only, though it could then index past `doc.pages`. Whether the failure happens after some growth is unresolved: it needs a run.
- **Reach:** test gap.
- **Severity:** Low. I differ from the filed Medium: no wrong behaviour is shown, and the restore code is correct today.
- **Fix:** snapshot and assert `order`, `doc.stories.len()`, `editors.len()`, `history_dirty`, and the `metadata` and `images` keys. Delete `self.order = order;` (trial.rs:30) as the planted fault.

### SWEEP_4E-08 Temporary evidence folders are never removed
- **Verdict:** sound.
- **Evidence:** `transform_dir` (`regression.rs:1081-1086`) has 41 call lines in regression.rs, 4 in growth.rs, 1 in object_actions.rs and 4 in ownership.rs, and no `remove_dir` of its result. Sibling tests clean up (regression.rs:640, 812, 888).
- **Reach:** test upkeep. The temp directory fills on every run.
- **Severity:** Low.
- **Fix:** return a guard whose `Drop` removes the folder unless `TYPE_PROOF` is set. Rename the helper `evidence_dir`. No new test.

### SWEEP_4E-09 Desktop test modules break the file-size and test-placement rules
- **Verdict:** sound. Non-test files also pass 400 lines (`main.rs` 1225, `book.rs` 1172, `editor.rs` 804, `book/native.rs` 649, `editor/tools.rs` 601, `book/studio.rs` 589).
- **Evidence:** `book/regression.rs` has 3371 lines and `editor/long.rs` 430. Tests sit inside source files (`book.rs:840-843`). CODE_STANDARD §7 and H9 (proposed) set the limits.
- **Reach:** upkeep. The guide does not plainly bind desktop.
- **Severity:** Low.
- **Fix:** ruling first: does CODE_STANDARD §7 bind `desktop/`? If yes, finish the split that `book/regression/` began, one subject per file, starting with saving, transforms and docks.

## New faults noticed in passing

### NEW-09-1 Used-by lines on desktop-facing core items are missing or incomplete
- **Verdict:** sound.
- **Evidence:** `Document::replay` says "Used by: `Document::apply`, Record and the Document cases" (`crates/document/src/replay.rs:91`). It is also called by the links `replay` (`crates/document/src/links.rs:216-217`), by Studio `pagination::Session::replay` (`crates/studio/src/pagination/session.rs:152-166`) and by desktop's `Live::sync` (native.rs:370), `replay_growth` (`native/history.rs:42-64`), `story_history` (`reflow_history.rs:5-29`) and `FlowHost::preview` (`gestures.rs:90-138`). `Capture::publication_base` has no Used-by line (`crates/door/src/lib.rs:140-143`). None of the public items in `crates/record/src/publication_session.rs` (`MAGIC`, `Parts`, `Tip`, `read`, `base`, `open_magazine`, `verified_bytes`, `save_magazine`) has one either. H11 is ruled.
- **Reach:** comment only.
- **Severity:** Low.
- **Fix:** correct the lists. `replay`: add `Links::replay`, Studio `pagination::Session::replay` and desktop `Live::sync` with the native history and flow previews. `publication_base`: desktop `native::foundation` and `Binding::temporary`. `magazine::read`, `base`, `MAGIC`, `open_magazine` and `save_magazine`: desktop `Book::load`, `Book::write`, `file_body` and `claim_writer`. `verified_bytes`: desktop regression tests only.
