# Second check, part 08: SWEEP_4C and DEEP_UI_D

**Who asked and why (roster A9):** the owner asked on 2026-12-18 that every criticism in the AI-written fault audit be
checked for soundness, with a recommended fix for each sound one, without changing the code.

**Model:** Opus 5.5 (claude-opus-5-5).

**Method:** read only; no cargo, tests, builds or scripts were run. Line numbers are from the live working tree
(uncommitted changes present; `book.rs` is now 1172 lines, not 1146).

**Files read:** docs/CODE_STANDARD.md (whole); docs/BUILD_GUIDE.md sections 3, 8, 9, 14, 19, 20, 21;
audit files SWEEP_4_CLI_DESKTOP_XTASK.md (SWEEP_4C part) and DEEP_UI_D.md; desktop/Cargo.toml, desktop/README.md,
desktop/Recheck.ps1 (grep); desktop/src/book.rs (lines 60-1172); book/threads.rs, book/navigation.rs,
book/verification.rs, book/pages.rs (1-340) in full; book/native.rs 180-580; book/overflow.rs 30-280;
book/library.rs 125-175, 340-440; book/assets.rs 95-170; book/studio.rs 55-100, 200-250, 405-430;
book/workspace.rs 278-310, 411-436, 505-571; book/scroll.rs 150-240; book/fields.rs 1-32, 55-75, 236-306;
book/docks/rows.rs 75-90, 184-225; book/insert/trial.rs (whole); book/art.rs 54-70, 198-215;
book/transform/render.rs 27-77; book/object.rs 24-37; book/regression.rs 470-645 (save tests);
editor/history.rs 1-86; editor/editing.rs 170-196; main.rs 100-200, 230-275, 428-450, 505-535, 645-702, 940-954;
crates/studio/src/lib.rs 80-95; crates/document/src/story/session.rs 60-140; crates/door/src/story/editing.rs 121-130;
crates/record/src/publication_session.rs 209-249.

**Scope note for every finding that cites the code standard.** `desktop/` is its own Cargo workspace
(`desktop/Cargo.toml` has `[workspace]` and no `[lints]`), and the build guide never names it. Code standard
section 2 speaks of "every crate in the workspace"; whether sections 5, 6, 7 and 9 bind `desktop/` is for the owner
to rule. Where a finding rests only on such a rule, I say so. Desktop tests live in-source (`book/regression.rs`,
`book/tests.rs`, `book/docks/tests.rs`, `book/native/linked/*`) and run under `cargo test` in `desktop/`
(README, Recheck.ps1); the xtask gate does not run them.

## Table

| ID | filed severity | verdict | your severity | ruling first? |
|---|---|---|---|---|
| SWEEP_4C-01 | Medium | partly sound | Low | no |
| SWEEP_4C-02 | Low | partly sound | Low | no |
| SWEEP_4C-03 | Low | sound | Low | no |
| SWEEP_4C-04 | Low | sound | Low | yes (saved format) |
| SWEEP_4C-05 | Low | sound | Low | no |
| SWEEP_4C-06 | Low | partly sound | Low | no |
| SWEEP_4C-07 | Low | sound | Low | no |
| SWEEP_4C-08 | Low | sound | Low | no (only to change the wording) |
| SWEEP_4C-09 | Low | sound | Low | no |
| SWEEP_4C-10 | Low | sound | Low | no |
| SWEEP_4C-11 | Low | partly sound | Low | standard scope |
| SWEEP_4C-12 | Medium | sound | Low (test gap) | no |
| SWEEP_4C-13 | Low | sound | Low | no |
| SWEEP_4C-14 | Low | partly sound | Low | yes (command-line options) |
| DEEP_UI_D-01 | Low | partly sound | Low | standard scope |
| DEEP_UI_D-02 | Low | partly sound | Low | no |
| DEEP_UI_D-03 | Low | sound | Low | no |
| DEEP_UI_D-04 | Medium | sound | Medium | no |
| DEEP_UI_D-05 | Low | sound | Low | no |
| DEEP_UI_D-06 | Medium | sound | Low | no |
| DEEP_UI_D-07 | Low | partly sound | Low | no |
| DEEP_UI_D-08 | Low | sound (reach unresolved) | Low | no |
| DEEP_UI_D-09 | Medium | sound | Medium | yes (history depth, step format) |
| DEEP_UI_D-10 | Low | partly sound | Low | yes if a new outside crate |
| DEEP_UI_D-11 | Low | partly sound | Low | yes (meaning of an absent sequence) |
| DEEP_UI_D-12 | Low | sound | Low | no |

## Findings

### SWEEP_4C-01 Canvas silently paints stored text when a generated field fails
- **Verdict:** partly sound. The silent fallback is real; "with no message" and "the canvas and export disagree" overstate it. The design says so (`navigation.rs:2` "Resolve only when proofing or exporting"), Preview shows "Preview unavailable / {err}" (`workspace.rs:564-569`), export refuses (`studio.rs:61-71`), and the Publication checks panel warns for shared links and Reference/Paragraph/Running/inline fields (`docks/rows.rs:203-219`).
- **Evidence:** `book.rs:1010-1011` `book.field(i).unwrap_or_else(|_| book.editing_link(..))`; `threads.rs:158-160` `.ok().flatten()`; `book.rs:998` and `library.rs:135` `unwrap_or_default()`. The panel's `link` test (`rows.rs:209-212`) leaves out Contents, Continue, Template and Number roles, so those failures have no canvas-side warning.
- **Reach:** live today, bounded to display.
- **Severity:** Low (filed Medium). Stored data is untouched, and Preview and export catch the error.
- **Fix:** in `docks/rows.rs` `page_warnings`, widen `link` to every story that `field` resolves (`b.role(t).is_some() || b.has_inline(i) || b.value(t).is_some()`) and add a row for `b.check_overflow()` errors. Test in `book/docks/tests.rs`: empty a heading listed by a contents frame, then assert that a "Check reference" row appears. That test fails today.

### SWEEP_4C-02 Results and refusals discarded in UI handlers
- **Verdict:** partly sound. `apply_swatch` loses a designed refusal. The `caption` `let _ =` loses nothing today. The other three cases are latent.
- **Evidence:** `studio.rs:420-426`: with a picture selected, `check_object(i, Fill)` gives "Select a shape" (`crates/studio/src/lib.rs:90`) and neither branch runs. `assets.rs:154`: `rotate_text` fails only if `draw` fails (`transform/render.rs:43-44,63`), and this `draw` always returns `Ok`. `navigation.rs:175-176`, `library.rs:372`, `threads.rs:42-45` are as filed.
- **Reach:** swatch: live today. Caption: comment-only. link_at, entry and location: latent.
- **Severity:** Low.
- **Fix:** `apply_swatch`: when an object is selected, call `b.check_object(i, ObjectAction::Fill)?` and then set the colour, so the refusal reaches `bar.message`. Regression test: select a picture, click a swatch, assert `Err("Select a shape")`. `caption`: return `R<()>` and use `?` at `book.rs:975`. `location`: return `Option` for a `Some(j)` that has no position. Whether `let _ =` is banned in desktop is a standard-scope question.

### SWEEP_4C-03 `rank` reports page 1 for any page outside the reading order
- **Verdict:** sound as a shape. Visible wrong output is narrow: the app moves off hidden pages (`main.rs:438-439`, `art.rs:206-207`).
- **Evidence:** `overflow.rs:43-48` `unwrap_or(0)`; callers include `navigation.rs:111-115` (Folio), `fields.rs:58,239` (page-number fields), and the error text at `navigation.rs:149` and `library.rs:170-175`. Export checks stories with *any* frame in order (`studio.rs:62-71`), so an error for a thread whose first frame is on a removed page names "page 1".
- **Reach:** latent / narrow.
- **Severity:** Low.
- **Fix:** have `rank` return `Option<usize>` and make each caller choose: "–" for folios (as `Kind::Number` does at `navigation.rs:109`), or the first in-order frame for error text. Test: delete the page holding a thread's first frame, make that story's field fail, and assert that the export error does not say "page 1".
- **Duplicate of:** overlaps DEEP_UI_D-11 (its last sentence).

### SWEEP_4C-04 Missing fragment floor in a journal file silently becomes 0
- **Verdict:** sound. The reader is strict about extra parts (`native.rs:478-480`) and lenient about a missing `floor/` part (`native.rs:463-471`), which `parts` always writes (`native.rs:415-421`).
- **Evidence:** git history shows `floor/` present since the file's first commit (2fe1d3c), so no journal written by this program lacks it. The `#[serde(default)]` at `native.rs:207` serves the older VPUB path. A floor of 0 makes `reserve_fragments` a no-op (`session.rs:134-139`), so identities spent on a discarded branch can be handed out again.
- **Reach:** latent: only a hand-made or foreign-written journal.
- **Severity:** Low.
- **Fix:** ruling first: is a journal story without `floor/` a damaged file? If yes, replace `.unwrap_or(0)` with `.ok_or("Missing fragment floor")?` in `unpack`. Test: remove one `floor/<base>` part from a saved file's parts and assert that `native::unpack` refuses.

### SWEEP_4C-05 Checks for cases that cannot occur, one of which would panic if reached
- **Verdict:** sound.
- **Evidence:** `verification.rs:328-332`: the else branch receives `b.order[page]`, and every order entry is below `doc.pages.len()` (`pages.rs:52`, `overflow.rs:258`). `doc.pages` only shrinks in rollbacks that also restore `order` (`overflow.rs:94-100`, `insert/trial.rs:28-31`). If reached, `book.rs:934` would panic. `navigation.rs:46-48` is the same impossible case (callers `workspace.rs:559` with `bar.proof` from `location` or `Do::ProofPage`). `native.rs:536-537` `.unwrap_or(8).max(8)` is redundant.
- **Reach:** comment only (dead code).
- **Severity:** Low.
- **Fix:** make `check_page` do only `b.go(e, page)?; b.paint(..)`; delete the guard in `section`; change line 536 to `.unwrap_or(0).max(8)` or drop the `unwrap_or` by using `max(8)` on a `chain(once(8))`. No behaviour change, so existing tests suffice.

### SWEEP_4C-06 Text-frame paint mode chosen by a stack of compound boolean predicates
- **Verdict:** partly sound. `paint_page`'s chain is hard to follow. The claim that `link_at` "restates the same predicate" is weak: it asks a different question (is the frame a clickable link), and the overlap is only "inline-linked Plain/Heading story".
- **Evidence:** `book.rs:986-1014` (`live` is six terms, `generated` a four-arm chain); `navigation.rs:165-174`.
- **Reach:** latent: a new role must be placed correctly in the chain.
- **Severity:** Low.
- **Fix:** in `book.rs`, add one `fn projection_kind(&self, i, interaction, published) -> Shown { Live, Generated, Stored }` (a private enum) holding the rules from lines 986-1009, and have `paint_page` match on it. Leave `link_at` alone, or let it call the same function for its inline case. Test: the existing paint regression tests (`regression.rs:2468`, `3075`) must still pass; no new behaviour.

### SWEEP_4C-07 Manual found flag and a `usize::MAX` sentinel
- **Verdict:** sound.
- **Evidence:** `verification.rs:309-320` sets a flag and then breaks. `pages.rs:318-321` returns `usize::MAX`, and `pages.rs:140` relies on `order.contains` being false for it; `pages.rs:147` uses `next` only for Add and Duplicate.
- **Reach:** latent: a new use of `next` (such as indexing) would panic.
- **Severity:** Low.
- **Fix:** `adjust_gap`: `return Ok(true)` inside the loop and `Ok(false)` after it. `change`: return `R<Option<usize>>` with `None` for Delete. In `page_action`, `next.filter(|n| b.order.contains(n)).unwrap_or(b.order[..])`, and line 147 can use `if let Some(next)`. The existing page-action regression tests cover it.

### SWEEP_4C-08 The "See page " label and its length 9 are spelled out in five places
- **Verdict:** sound, with a sixth site.
- **Evidence:** `threads.rs:118, 150, 232, 254, 382-383`, plus `fields.rs:302` (the Reference field's text). Saved `Inline.offset`/`digits` (`threads.rs:7-15`) work only while the stored text starts with this prefix (`locate`, `threads.rs:382`). Changing the wording would silently drop existing links through `find_link`'s `filter_map`.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** add `const LINK_PREFIX: &str = "See page ";` in `threads.rs`, use `LINK_PREFIX.len()` in place of `9`, and `format!("{LINK_PREFIX}{}")` at the two `format!` sites. This is a pure refactor with no ruling. Changing the words later needs a ruling, because saved inline links depend on them. Existing inline-link regression tests cover it.

### SWEEP_4C-09 Pixel-to-PNG conversion block copied four times
- **Verdict:** sound.
- **Evidence:** `studio.rs:83-93`, `verification.rs:19-29, 78-88, 284-294`, plus a fifth copy in test code at `tests.rs:65`.
- **Reach:** latent upkeep.
- **Severity:** Low.
- **Fix:** add one `fn save_png(path: &Path, pixels: &[u32], (w, h): (u32, u32)) -> R<()>` in `book.rs` and call it from the four sites and the test. Export tests and the Recheck run cover it.

### SWEEP_4C-10 Full `Page` struct literal repeated for every new page
- **Verdict:** sound, now with four sites.
- **Evidence:** `native.rs:538-549`, `overflow.rs:120-132`, `pages.rs:219-230`, and a new one at `native/gestures.rs:268`. The `paper: 0` at `native.rs:547` is for history-only pages that are never drawn, so this drift is harmless.
- **Reach:** upkeep only. The compiler catches a missing field.
- **Severity:** Low.
- **Fix:** add `fn Page::new(id: String, name: String, paper: u32) -> Page` in `book.rs` with the empty maps, and let callers set `fields` or `auto` afterwards. No new test.

### SWEEP_4C-11 Pass-through wrappers, two used only by tests and the self-check
- **Verdict:** partly sound. `import` (callers: `verification.rs:233`, `regression.rs:829,832`), `import_named` (`regression.rs:2992,2997,3115` only) and `inline_field` (one caller, `navigation.rs:134`) only pass their arguments on. `render_page` fixes `published = false` and has four production callers (`book.rs:481`, `scroll.rs:233,236`, `studio.rs:263`); only its `?; Ok(())` is redundant. `jump_heading` builds `Dest(i, None)` for two production callers (`workspace.rs:427`, `library.rs:433`).
- **Reach:** upkeep. Tests exercise `import_named`, not the UI path `import_reply` → `import_photo` (`assets.rs:107-118`).
- **Severity:** Low.
- **Fix:** delete `import` and `import_named` and point tests and the self-check at `import_photo(data, Photo::new(..))`. Inline `inline_field`. In `render_page`, return `paint_page(..)` directly. Keep `render_page` and `jump_heading`. Whether section 9 binds desktop is a standard-scope question.

### SWEEP_4C-12 Legacy sealed-file load and overwrite refusals have no test
- **Verdict:** sound.
- **Evidence:** `book.rs:845-861` (`file_body`) and `628-641` (`check_legacy`, called at `338`). A grep of `desktop/` and `crates/*/tests` for `MAGIC`, `OLD_MAGIC`, `Verity-C11`, `file_body`, `check_legacy`, and the four refusal texts finds only the definitions. `regression.rs:507-520` tests only the bare VPUB `native::decode`, and `regression.rs:576-645` tests the journal path. The README says versions 1 and 2 are still read, so this path is live.
- **Reach:** test gap. No test exists; the gate would not run one anyway.
- **Severity:** Low (filed Medium). No wrong behaviour is shown, but the guard protects user data, so it is the most worthwhile test in this batch.
- **Fix:** one case-list test in `book/regression.rs`. Build `MAGIC + fingerprint(vpub) + vpub` from `native::encode`, then check: it loads; a flipped body byte gives "Damaged publication"; `OLD_MAGIC` with a VPUB body gives "Mismatched file version"; after `fs::write` changes the file, `write` to the same path fails with "File changed on disk" and the disk bytes are unchanged.

### SWEEP_4C-13 Two patterns for "the book is open" in `App` handlers
- **Verdict:** sound, and wider than filed: 43 `book.as_(mut|ref)().unwrap()` sites outside the test and self-check code (including `transform/*.rs`, `docks/*.rs`, `insert.rs`), against 8 `ok_or("Open a publication")`.
- **Evidence:** `assets.rs:206` and `216` in one function; `workspace.rs:415` checks once in `execute`; `navigation.rs:194-201` checks separately before `jump_dest`.
- **Reach:** latent: an entry point that skips `execute` would panic.
- **Severity:** Low.
- **Fix:** add `fn book_mut(&mut self) -> R<&mut Book<'a>>` (refusal "Open a publication") on `App` and replace the `unwrap` sites in handlers, file by file in small commits. Where the borrow conflicts with `self.editor`, pass `&mut Book` down from `execute` instead. No behaviour test is needed. A clippy `unwrap_used` for desktop would need an owner ruling, since the standard's scope does not name desktop.

### SWEEP_4C-14 Self-check harness with `assert!` and hidden flags inside the shipped binary
- **Verdict:** partly sound. The facts hold (`verification.rs:32, 62` read `env::args`; `assert!` at 36, 38, 48, 50, 57, 146, 148 and more; `mod verification;` is not `cfg(test)`, `book.rs:844`). But `main.rs` has no single argument parse to hide them from: it checks `env::args().any(..)` ad hoc at `main.rs:106-184`. And moving the harness to the test program would lose the second-process reopen that `Recheck.ps1:21-22` depends on.
- **Reach:** latent: a failed check panics instead of returning an error.
- **Severity:** Low.
- **Fix:** ruling first: are `--check=`, `--continue` and `--exercise` published options or internal Recheck switches? Then, in `verification.rs`, replace each `assert!`/`assert_eq!` with a small `fn require(ok: bool, what: &str) -> R<()>`. Parse the two flags in `main.rs` beside `--check=` and pass them as a `Check { reopen: bool, exercise: bool }` argument. Recheck.ps1 is the test.

### DEEP_UI_D-01 Two import entry points and render_page only forward to the next layer
- **Verdict:** partly sound. Right for `import` and `import_named`. Wrong for `render_page`: "the one paint caller" is false, since it has four production callers and fixes the `published` flag (see SWEEP_4C-11).
- **Evidence:** `book.rs:429-434`, `483-491`; callers as in SWEEP_4C-11.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** as SWEEP_4C-11.
- **Duplicate of:** SWEEP_4C-11.

### DEEP_UI_D-02 `dirty` is stored although it is derived, and is written directly from outside publish
- **Verdict:** partly sound. The parallel-vector part is sound. The `dirty` part shows no disagreement: `insert_link` sets both `history_dirty` and `dirty` true (`threads.rs:261-262`), which matches the formula at `book.rs:300`, and `App::input` publishes right after (`main.rs:531-532`). Computing `dirty` on demand would also move the deep `saved_pages != doc.pages` comparison into every footer paint (`workspace.rs:285`).
- **Evidence:** stories, editors, pages, observed and previews are grown or truncated in step at `book.rs:423-424`, `pages.rs:191-195`, `overflow.rs:139-143`, and the rollbacks at `overflow.rs:94-100` and `insert/trial.rs:28-34`.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** delete `b.dirty = true` at `threads.rs:262`, so `dirty` is written only in `publish` and `mark_saved`. Add `fn push_page(&mut self, page, observed, stories, editors)` and `fn truncate_to(&mut self, pages, stories)` on `Book`, used by `create_page`, `overflow::append` and both rollbacks. Existing page-add and insert-trial tests cover it.

### DEEP_UI_D-03 Save target is spread over `file`, `journal`, `writer`, `disk_hash` and `last_bytes`
- **Verdict:** sound. In practice `journal == true` implies `file.is_some()` (a template load sets `journal` false at `book.rs:167`), but no type says so. `last_bytes` is only a status figure (`book.rs:1086-1089`) and is not part of the state.
- **Evidence:** `book.rs:114-117, 131-132`; branch at `book.rs:323-361`; `claim_writer` at `622-627`.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** add a private `enum Target { Template, Legacy { path, hash }, Journal { path, hash, writer: Option<RecordSession<..>> } }` in `book.rs` replacing `file`, `journal`, `writer` and `disk_hash`, and match on it in `write`. Do it after SWEEP_4C-12's test exists, and let that test plus the journal tests (`regression.rs:576-645`) guard the change.

### DEEP_UI_D-04 Generated and contents frames are re-typeset on every repaint, including caret blinks
- **Verdict:** sound.
- **Evidence:** the blink timer requests a redraw (`main.rs:650-674`). `paint_page` calls `field(i)`, `styled_live` or `live_inline` per frame per paint (`book.rs:995-1011`). `field` builds an editor through `live.editor` → `Editor::restore_bound` (`native/ownership.rs:116-119`). For contents, `flow` → `capacity` does a binary search with a full `Editor::restore` per probe (`threads.rs:298-315`), per chain frame. Only thumbnails are cached (`previews`).
- **Reach:** live today. Actual cost is unresolved: needs a timing run on a long contents page.
- **Severity:** Medium (cost grows with contents size, paid on every blink).
- **Fix:** add a `generated: RefCell<BTreeMap<usize, Result<Option<Editor>, String>>>` cache on `Book` beside `previews`. Fill it in `paint_page`'s non-live arms, and clear it in `invalidate_fields`, `invalidate_shared_text` and wherever `publish` sees `changed || pages_changed`. Test: a regression case that paints one contents page twice with a test-only counter on `live.editor` calls and asserts the second paint adds none.

### DEEP_UI_D-05 Every input event deep-compares all pages twice
- **Verdict:** sound.
- **Evidence:** `main.rs:531-532` publishes after every routed event, including `CursorMoved`. `art.rs:55` compares `pages == self.observed`, and `book.rs:300` compares `saved_pages != doc.pages`.
- **Reach:** live: cost only, linear in page and object data, no wrong behaviour.
- **Severity:** Low.
- **Fix:** in `publish`, recompute the `saved_pages` comparison only when `changed || pages_changed`, or when the gesture just ended. Otherwise keep `dirty = history_dirty || dirty`. A page revision counter is the fuller fix. Existing `dirty` assertions (`tests.rs:254`, `docks/tests.rs:69`) guard it.

### DEEP_UI_D-06 Embedded images cross raw and base64 three times, and every save decodes all of them
- **Verdict:** sound.
- **Evidence:** `Issue.assets: BTreeMap<String, String>` (`book.rs:103`); `unpack` encodes (`native.rs:447`), `load` decodes (`book.rs:189`), `import_photo` encodes (`book.rs:464`), `parts` decodes every asset on every save (`native.rs:407`), and the record session then keeps the parts (`publication_session.rs:225`).
- **Reach:** live: linear time and about 3x memory per asset, paid on explicit saves.
- **Severity:** Low (filed Medium). The cost is linear and comes only at an explicit save, and there is no wrong behaviour.
- **Fix:** change the in-memory type to `BTreeMap<String, Vec<u8>>` with a serde adapter that writes the same STANDARD base64 string, so the JSON template and VPUB forms are unchanged and no ruling is needed. `unpack` keeps the raw bytes and `parts` clones them. Test: the existing asset round trip (`regression.rs:2986`) plus an assertion that `parts["asset/k"]` equals the imported file's bytes.

### DEEP_UI_D-07 Full-rewrite save leaves the temp file behind on failure and replaces `.bak` before the new file is in place
- **Verdict:** partly sound. The stranded temp file and the early backup rotation are right. "Sync the directory" does not carry over to Windows, where std offers no directory fsync, and this code is Windows-only (`book.rs:566`).
- **Evidence:** `book.rs:340-354`: any `?` after `create_new` leaves `path.<uid>.tmp`. `fs::copy(path, .bak)` runs before `fs::rename(temp, path)`. The in-memory book still holds the data.
- **Reach:** live on a failed rename (a locked target) or a failed read-back.
- **Severity:** Low.
- **Fix:** in `write`, put the post-create steps in a block whose error path removes the temp file. If removal also fails, add its name to the message rather than using `let _ =`. Copy the old file to `.bak.<uid>.tmp`, rename the new file into place, then rename the copy to `.bak`. Test (desktop is Windows-only): open the target with `OpenOptionsExt::share_mode(0)`, call `write`, then assert `Err`, no `*.tmp` left, and old `.bak` bytes unchanged.

### DEEP_UI_D-08 Inserting a page reference types the label before the step that can refuse
- **Verdict:** sound as a shape. Whether the two error arms can be reached is unresolved: it needs a run that drives the caret into such a paragraph.
- **Evidence:** `threads.rs:233-234` edits and publishes. Then `242` ("Missing reference origin") or `252` ("Reference changed during insertion") can return before `b.inline.push` (`253`), which leaves plain text that will not renumber.
- **Reach:** latent / unresolved. R7 is still marked proposed.
- **Severity:** Low.
- **Fix:** the origin exists only after the edit, so on either error call `self.editor.history(false)?` to undo the typed label before returning the error. Move the origin lookup into `fn link_origin(p: &ParagraphData, end: usize, len: usize) -> R<(u64, usize)>` and unit-test it with crafted `origins` that have no covering span, which should give `Err`.

### DEEP_UI_D-09 Text undo history is unbounded and every step is persisted as a full story publication
- **Verdict:** sound. Every accepted keystroke is its own step: `commit_text` records once per `accept` (`editing.rs:191-192`), with no merging.
- **Evidence:** `editor/history.rs:21-26` pushes with no cap; `session.rs:74-76` pushes the whole draft. `History::update` encodes each new step as a full VPUB publication in base64 (`native.rs:217-225, 525-561`). On load, every step is decoded and re-typeset (`book.rs:884-886` → `import_steps`, `editor/history.rs:73-85`).
- **Reach:** live: file size and open time grow with every keystroke ever typed in a story.
- **Severity:** Medium.
- **Fix:** ruling first, on two questions: (1) how deep persisted undo may be (R3 and R5 bear on it), and (2) whether `step/` parts may change form. Then: cap the persisted `past`/`future` in `History::update` at the ruled depth, raising `floor` to cover the dropped steps, and restore steps on first undo instead of at load. Test: type 500 characters, save, reopen; assert the stored step count is at most the cap and undo still works to the cap.

### DEEP_UI_D-10 File dialogs block the window thread with no timeout
- **Verdict:** partly sound. Blocking the event-loop thread is real (`book.rs:598-601`, `.output()`): the main window stops repainting, and Windows marks it "Not responding" while a user browses. "No timeout" is the wrong remedy, since a timeout would cancel a user who is still choosing.
- **Evidence:** `book.rs:565-606`.
- **Reach:** live.
- **Severity:** Low.
- **Fix:** `spawn()` the child and wait on a worker thread that posts the result through an `EventLoopProxy` user event. While a dialog is pending, ignore canvas input (the dialog is modal) and keep painting. A native dialog crate would be outside code, and whether H14 binds desktop is for the owner to rule. Test: a unit test of the pending-dialog state (input ignored, result applied once).

### DEEP_UI_D-11 A missing page sequence defaults to pages 0 to 7 whatever the page count
- **Verdict:** partly sound. The extra manual pages do drop out of the reading order. "Misnumbered" is not visible, because pages outside the order are not shown. The program always stores a sequence once it adds a manual page (`pages.rs:136-138`, `insert/trial.rs:89`).
- **Evidence:** `pages.rs:11-18` `Default`, used by `initial` (`58-61`) and `Book::sequence` (`156-158`); `load` accepts `pages.len() >= 8` (`book.rs:183`).
- **Reach:** latent: a hand-made or foreign file.
- **Severity:** Low.
- **Fix:** ruling first: what does an absent `sequence` mean? Recommended: "all manual pages in index order". Remove `impl Default for Sequence` (code standard section 4: no `Default` where it is a silent decision) and add `fn Sequence::of(doc: &Issue)` returning the non-`auto` page indices. Test: load a JSON issue with ten manual pages and no sequence, and assert `order.len() == 10`.

### DEEP_UI_D-12 A failed dialog shows PowerShell's raw stderr as the error message
- **Verdict:** sound. The trust half is also right: every script is a fixed literal (`book.rs:567-597`).
- **Evidence:** `book.rs:602-604` returns stderr verbatim. On close, it lands in the window title (`main.rs:696`). Elsewhere it lands in the bar.
- **Reach:** live when PowerShell fails.
- **Severity:** Low.
- **Fix:** return a fixed refusal, "The file dialog could not open", keeping the first stderr line only when it is short, or dropping it. Unit-test the mapping as a pure function `dialog_error(status_ok: bool, stderr: &[u8]) -> Option<String>`. See also NEW-08-1.

## New faults noticed in passing

### NEW-08-1 A dirty publication cannot be closed if the close dialog fails
- **Verdict:** sound (by reading).
- **Evidence:** `main.rs:689-697`: `CloseRequested` → `b.close` → `dialog("close")?` (`book.rs:662`). An `Err` only refreshes the title and never exits, and there is no discard path, so while PowerShell keeps failing the window will not close until the process is killed.
- **Reach:** latent: needs a failing PowerShell, for example a constrained language mode or a missing assembly.
- **Severity:** Low.
- **Fix:** in `main.rs`, on `Err` from `close`, show the plain refusal and offer an exit on a second close request within a short time. Or fall back to saving to a recovery file beside the document and then exiting. Test: inject a failing dialog through a test seam and assert that a second `CloseRequested` exits.
