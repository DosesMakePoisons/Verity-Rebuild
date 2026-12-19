# Second check, part 05: SWEEP_3, DEEP_UI_B and SEAMS_FABLE_NUMBERS_TEXT findings

**Who asked and why (roster A9):** on 2026-12-18 the owner asked that every criticism in the AI-written fault audit be checked for soundness, and that each sound one get a recommended fix, without the code being changed. This part covers 36 findings: SWEEP_3-01 to -14, DEEP_UI_B-01 to -11 and SEAMS_FABLE_NUMBERS_TEXT-01 to -11 (shortened below to SEAMS-NN).

**Model:** Opus 5.5 (`claude-opus-5-5`), as my system prompt names it.

**Method:** read-only. I ran no cargo, tests, builds or scripts. I used git only for `diff`, `log` and `show`. Line numbers are from the live working tree, which has uncommitted changes against `7addd1a`. Where I disagree with a finding, I say which part fails.

**Files read**
- Rules: `docs/CODE_STANDARD.md` (all of it); `docs/BUILD_GUIDE.md` sections 4, 9, 11, 19 and 20; `docs/plans/STUDIO_SHARED_TOOLS_2026-12-17.md` lines 340–435.
- Audit: the three filed reports (my batch only). I did not open VERIFIED_FINDINGS.md or SUMMARY.md.
- Studio: `crates/studio/src/{lib.rs, code.rs, code/parse.rs, code/plan.rs, code/units.rs, pages.rs, pages/commands.rs, pages/dockets.rs, pagination.rs, pagination/allocation.rs, pagination/flow.rs, pagination/output.rs, pagination/session.rs}`, plus parts of `settle.rs` and `allocation/linked.rs`.
- Placement and window: `crates/placement/src/{lib.rs, placed.rs}`; `crates/window/src/{lib.rs, input.rs, input/edit.rs}` and part of `raster.rs`; `crates/window/examples/page.rs` (part).
- Engines and seam: `crates/stand-in/src/lib.rs`; `crates/text-seam/src/cache.rs` and part of `cursor.rs`.
- Numbers: `crates/numbers/src/{lib.rs (head), measure.rs (head)}`, plus parts of `rounding.rs` and `unrounded.rs`.
- Document and shapes: parts of `crates/document/src/{publication.rs, story.rs, change.rs, model.rs, fixtures.rs}`; parts of `crates/shapes/src/{grids.rs, interval.rs}`.
- Tests: `crates/studio/tests/*` (by search, and `code.rs` and `cases.rs` in part); `crates/stand-in/tests/cases.rs`, `crates/placement/tests/cases.rs`, `crates/text-seam/tests/cases.rs` (heads); `crates/window/tests/cases.rs` and `cases/input.rs` (parts).
- Desktop: parts of `desktop/src/{editor.rs, editor/editing.rs, editor/resize.rs, editor/tools.rs, editor/formatting.rs, editor/publication.rs, editor/tests.rs, book/pages.rs, book/form.rs, book/form.ps1, book/library.rs, book/assets.rs, book/native.rs, book/native/ownership.rs, book/native/linked.rs, book/native/gestures.rs, font.rs, font/composition.rs}`.

## Summary table

| ID | Filed severity | Verdict | My severity | Ruling first? |
|---|---|---|---|---|
| SWEEP_3-01 | Low | sound | Low | no |
| SWEEP_3-02 | Low | partly sound | Low | yes |
| SWEEP_3-03 | Low | sound | Low | no |
| SWEEP_3-04 | Low | partly sound | Low | no |
| SWEEP_3-05 | Low | partly sound | Low | no |
| SWEEP_3-06 | Low | sound | Low | no |
| SWEEP_3-07 | Medium | sound | Low (differs) | no |
| SWEEP_3-08 | Low | sound | Low | no |
| SWEEP_3-09 | Medium | partly sound | Low (differs) | no |
| SWEEP_3-10 | Low | sound | Low | no (differs from the filing: not a published surface) |
| SWEEP_3-11 | Low | sound | Low | yes |
| SWEEP_3-12 | Low | sound | Low | yes (X3 is proposed) |
| SWEEP_3-13 | Low | sound | Low | no |
| SWEEP_3-14 | Low | partly sound | Low | no |
| DEEP_UI_B-01 | Medium | sound | Medium | no |
| DEEP_UI_B-02 | Medium | sound | Medium | no |
| DEEP_UI_B-03 | Medium | sound | Low (differs) | no |
| DEEP_UI_B-04 | Low | sound | Low | no |
| DEEP_UI_B-05 | Medium | sound | Low (differs) | no |
| DEEP_UI_B-06 | Low | partly sound | Low | no |
| DEEP_UI_B-07 | Low | sound | Low | no |
| DEEP_UI_B-08 | Low | sound | Low | no |
| DEEP_UI_B-09 | Low | sound | Low | no |
| DEEP_UI_B-10 | Low | sound | Low | no |
| DEEP_UI_B-11 | Low | partly sound | Low | no |
| SEAMS-01 | Medium | sound | Medium | yes |
| SEAMS-02 | Medium | sound | Medium | yes |
| SEAMS-03 | Low | partly sound | Low | no |
| SEAMS-04 | Low | sound | Low | yes |
| SEAMS-05 | Low | sound | Low | owner must say whether N7 binds desktop |
| SEAMS-06 | Low | sound | Low | yes (which refusal name) |
| SEAMS-07 | Medium | sound | Medium | yes (new refusal name) |
| SEAMS-08 | Low | sound | Low | yes (S1/S2 proposed, open 6) |
| SEAMS-09 | Low | sound | Low | no |
| SEAMS-10 | Medium | sound | Medium | no |
| SEAMS-11 | Low | sound | Low | yes (new refusal names) |

Counts: 28 sound, 8 partly sound, 0 unsound, 0 unresolved.

## Per-finding sections

### SWEEP_3-01 `header()` always returns `Row::Header`, so three refusal branches cannot be reached
- **Verdict:** sound.
- **Evidence:** The only `Ok` of `header` builds `Row::Header` (`crates/studio/src/code.rs:54-70`). The else-branches at `code.rs:77-79` ("Expected a docket"), `code/plan.rs:114-116` ("Missing header") and `plan.rs:63-65` (`rename`) cannot run. `rename` has one caller, at `plan.rs:135`, which passes that same row.
- **Reach:** comment only. These are dead branches (CODE_STANDARD §9: no defensive check for what the type rules out).
- **Severity:** Low.
- **Fix:**
  - Make `header` return `(&LiveRow, usize, &DocketFacts)`.
  - `format_docket` and `plan_with_verified_empty_pages` read the facts directly.
  - Build the `Row::Header` once, inside `DocketPlan::rename`, which is the only place a `Row` is needed (for `DocketEdit::apply`).
  - Delete the three strings.
  - No behavioural test is possible. The existing `crates/studio/tests/code.rs` suite must stay green.
- **Duplicate of:** none. The same family includes NEW-05-2.

### SWEEP_3-02 The docket parser accepts a second, short grammar that the formatter never writes
- **Verdict:** partly sound.
- **What holds:** `Parser::policy` takes an early return on `first_number` (`code/parse.rs:106-112`). That branch sets only `numbering` and keeps the other fields from `prior`. `format_docket` always writes the nine-field form (`code.rs:85-97`).
- **What fails:**
  - This is not "additive patching". It is a planned legacy input: the plan says "Map legacy `first_number` to an explicit start and preserve existing facing" (`docs/plans/STUDIO_SHARED_TOOLS_2026-12-17.md:429`).
  - `desktop/src/book/tests.rs` does not use the short form. It plans from `format_docket` output (`:240-249`). Only `crates/studio/tests/code.rs:118,244,300,344` use the short form.
- **Reach:** live as an accepted input, with no product caller.
- **Severity:** Low.
- **Fix:**
  - Ruling first: is the B12 short form still an accepted author input? If not, delete the branch and rewrite the four tests in the full form.
  - If it stays, add one test that a short-form plan changes only `numbering`. The test would be named for X9: "a round trip does not prove the outward step".
- **Duplicate of:** the DEEP_UI_B incidental at parse.rs:106 (not filed).

### SWEEP_3-03 `extend` uses one index both to walk and as the insertion place
- **Verdict:** sound.
- **Evidence:** `at` advances only beside `hosts.push` (`crates/studio/src/pagination/allocation.rs:151-165`). After the loop it becomes the insertion base (`:175`). The behaviour is correct today.
- **Reach:** comment only. This is a clarity cost.
- **Severity:** Low.
- **Fix:**
  - In `extend`, keep `start` (the position after `last`).
  - Collect the adopted pages with `take_while`.
  - Use `let insert_at = start + adopted` for `AddPage`.
  - Existing tests at `crates/studio/tests/allocation.rs` pin the positions. They must stay green, and no new test is needed.
- **Duplicate of:** none.

### SWEEP_3-04 `Placed::collect` and `Plan::place_cached` repeat the overrun check and the struct build
- **Verdict:** partly sound.
- **What holds:** the duplication is real (`crates/placement/src/placed.rs:35-50` against `:285-294`). The overrun branch of `place_cached` is untested: the only `Error::Overrun` assertion goes through `place` (`crates/placement/tests/cases.rs:235`).
- **What fails:** "the copy that ships is the untested one" overstates it. `place_cached` is Door's path (`crates/door/src/story.rs:266,280`), and Door and window tests exercise it through `Story::place` and `trial_place`.
- **Reach:** test gap (the cached overrun branch).
- **Severity:** Low.
- **Fix:**
  - Change `Placed::collect` to take `(rows: Arc<[Row]>, remainder, engine)`.
  - `place` passes `answer.rows.into()`. `place_cached` calls `collect` with the `Checked` fields. `&'a Draft<'doc>` coerces to `&'a Draft<'a>`.
  - Add a placement case that runs the `cases.rs:235` overwide group through `place_cached`. It must return `Err(Error::Overrun(0))`.
- **Duplicate of:** none.

### SWEEP_3-05 The same test fixture is copied into each crate's test program
- **Verdict:** partly sound.
- **What holds:** `crates/placement/tests/cases.rs:9-47` and `crates/stand-in/tests/cases.rs:9-47` are the same.
- **What fails:** there are two copies, not three. The text-seam fixture shares only the title "Rig notes". Its values differ (size `508_000`, leading `609_600`, non-zero indents: `crates/text-seam/tests/cases.rs:20-40`).
- **Reach:** test upkeep.
- **Severity:** Low.
- **Fix:**
  - Add a named `seam_fixture()` to `verity_document::fixtures`, which sits behind the existing `test-fixtures` feature (`crates/document/src/lib.rs:63-64`).
  - Import it in both test programs and delete the copies.
  - No new test is needed.
- **Duplicate of:** none.

### SWEEP_3-06 `allocate` takes a whole `Limits` but reads only `pages`; `allocate_contents` invents `passes: 4`
- **Verdict:** sound.
- **Evidence:** `plan` reads only `limits.pages` (`allocation.rs:284-290`). The only `passes` in the file is the literal at `:254`. The callers that build `Limits` for `allocate` are `flow` (`pagination/flow.rs:29`), the tests and `desktop/src/book/native/linked.rs:9-12,227,244`. That desktop module is `#[cfg(test)]` (`native.rs:143-144`).
- **Reach:** comment only (an unused option, CODE_STANDARD §9).
- **Severity:** Low.
- **Fix:**
  - Change `plan` and `allocate` to take `pages: usize`. `flow` passes `remaining.pages`.
  - Remove the `Limits` literal in `allocate_contents`. For that function, see DEEP_UI_B-10.
  - Update the test callers. No new test is needed.
- **Duplicate of:** DEEP_UI_B-10 (the `passes: 4` part).

### SWEEP_3-07 Refusal tests assert only `is_err()`
- **Verdict:** sound.
- **Evidence:**
  - `crates/studio/tests/code.rs:310-318` feeds six bad sources and asserts only `is_err()`.
  - No test anywhere asserts "Unclosed docket name" (`parse.rs:203`), "Only quotes and backslashes may be escaped" (`:222`), "Docket changed…" (`commands.rs:167`) or `Unsupported("direction or alignment")` (`stand-in/src/lib.rs:25`).
  - The right-to-left check at `stand-in/tests/cases.rs:196` asserts only `is_err()`.
  - Live counts: allocation 5, code 2, dockets 7, folios 4, pages 7, protection 6, reservations 5, stand-in 2, window input 1.
- **Reach:** test gap.
- **Severity:** Low (filed Medium). No wrong behaviour is shown.
- **Fix:**
  - In `code.rs`, pair each bad source with its expected reason: `""` and `"page"` → "Expected docket"; missing id → "Expected #d followed by a decimal identity"; then "Unclosed docket name"; then the escape message; then "Expected }". Use `assert_eq!` on `.err().map(|d| d.reason)`.
  - In stand-in, assert `Some(Failure::Unsupported("direction or alignment"))` for both right-to-left and justified text.
  - Do the same at the other `is_err()` sites that have a known reason.
  - Prove it by planting the swap of the two parser strings (X6). The new assertions catch it and the old ones did not.
- **Duplicate of:** none.

### SWEEP_3-08 The zoomed drawing is checked only for being non-blank
- **Verdict:** sound.
- **Evidence:** `crates/window/tests/cases.rs:209-214` checks size and `assert_ne!(chart(&small), blank)`. The crop case at `:111-116` pins an exact chart.
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:**
  - Replace the `assert_ne!` with `assert_eq!` against the 6×5 chart that the current code draws.
  - A person checks that chart by hand first (X7).
  - Plant a wrong divisor in `Camera::pixel` (`crates/window/src/lib.rs:118-126`). The new test must catch it.
- **Duplicate of:** none.

### SWEEP_3-09 The `dedicated_first` mode used by the desktop has no test
- **Verdict:** partly sound.
- **What holds:** no test under `crates/` mentions `dedicated`. The uncached `Plan::place` forwarding at `crates/placement/src/lib.rs:111` is reached by no test.
- **What fails:** "no test anywhere" is wrong.
  - Desktop `title_stays_separate` (`desktop/src/editor/resize.rs:247-266`) builds `sample` with `.dedicated_first(true)` (`desktop/src/editor.rs:71`).
  - It asserts `c.source.0 == 0` exactly when `c.frame == 1`, through Door's `place_cached`.
  - That test is in the desktop workspace. xtask's gate does not run it, and it needs Windows fonts.
- **Reach:** test gap, in the gated tests and on the uncached path.
- **Severity:** Low (filed Medium).
- **Fix:**
  - Add a placement case that composes a two-paragraph draft with `dedicated_first(true)` through both `place` and `place_cached` (with a `Cache`).
  - Assert that every row of paragraph 0 has `slot.room == 0` and that paragraph 1 starts in room 1.
  - Plant `dedicated: false` at `placed.rs:279`. The new case must catch it.
- **Duplicate of:** none.

### SWEEP_3-10 `Layout::blanks` is checked and compared, but nothing writes it
- **Verdict:** sound, with one correction. The finding files the field as a published surface. It is an in-memory field of an internal crate, not a save field, refusal name or command-line option, so no compatibility ruling is needed.
- **Evidence:** the field is declared at `crates/studio/src/pagination.rs:63-64`. It is read only in `settle.rs:87-92` and `:116`. Nothing in `crates/` or `desktop/src` writes it, and no test mentions it.
- **Reach:** latent. A measurer would have to start filling it.
- **Severity:** Low.
- **Fix:**
  - Preferred: delete the field and its two readers. `output_plan` is the single plan for parity blanks, per the Studio plan's "Resolve a single ordered output plan".
  - Otherwise, have `flow` fill it from `output_plan`, and add a test that `settle` refuses a duplicate blank.
- **Duplicate of:** none.

### SWEEP_3-11 `DocketAction::check` is a placeholder gate that no production caller uses and that `apply` bypasses
- **Verdict:** sound.
- **Evidence:**
  - `check` refuses everything except `Toggle` (`crates/studio/src/pages/commands.rs:137-144`).
  - `DocketEdit::apply` calls `resolve`, not `check` (`pages/dockets.rs:60-64`).
  - `desktop/src` uses no `DocketAction`. The only `DocketEdit` use there is in `desktop/src/book/docks/tests.rs:42`.
  - `crates/studio/tests/pages.rs:175` pins the placeholder text, while `dockets.rs:74` applies `Rename` successfully.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:**
  - Ruling first: does plan B12 ("continues to reject unsupported edits until the corresponding checks exist", plan line 429) still hold for docket edits?
  - If yes, route `DocketEdit::apply` through the same rule, and add a test that `Rename.apply` refuses.
  - If no, delete `check` and its placeholder.
- **Duplicate of:** none.

### SWEEP_3-12 Studio has ten test programs
- **Verdict:** sound.
- **Evidence:** `crates/studio/tests/` holds ten top-level `.rs` files. `FRONT`, `DEFAULTS`, `LIMITS`, `Test` and `id` are redefined in up to seven of them (for example `code.rs:13-18` and `protection.rs:11-17`). Also, `crates/record/tests` has three programs.
- **Reach:** test upkeep.
- **Severity:** Low.
- **Fix:**
  - Ruling first: guide X3 and CODE_STANDARD §7 are proposed or draft.
  - If ruled, add `tests/cases.rs` with the current files as modules, and move the shared constants into `support`.
- **Duplicate of:** none.

### SWEEP_3-13 Test string literals are mojibake
- **Verdict:** sound.
- **Evidence:**
  - `crates/studio/tests/code.rs:62,75,300` hold UTF-8 that was decoded as cp1252 several times over.
  - Decoding line 300 by hand, three times, gives `é` followed by U+1F9C0. That suggests the astral case (a 4-byte UTF-8 character) was intended and is now lost.
  - The literals were corrupt when the file was first added (`7addd1a`). The original text is inferred.
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:** write the literals with escapes: `"R\u{e9}sum\u{e9}"` at lines 62 and 75, and `"\u{e9}\u{1f9c0}"` at line 300. The column assertion at `:305-306` then exercises a 4-byte character.
- **Duplicate of:** none.

### SWEEP_3-14 Window tests open the fixture by a path relative to the working directory
- **Verdict:** partly sound.
- **What holds:** there are two helpers for one fixture (`crates/window/tests/cases.rs:39-41` and `cases/input.rs:8-12`).
- **What fails:** the risk claim. The relative path is the workspace convention (`crates/cli/tests/cases.rs:7`, `crates/door/tests/cases.rs:39-43`), and Cargo and nextest run integration tests from the package root. The example uses `CARGO_MANIFEST_DIR` because `cargo run --example` keeps the caller's working directory.
- **Reach:** test upkeep.
- **Severity:** Low.
- **Fix:** keep the relative path. Have `sample` call `input.rs`'s `capture()`, moved into `cases.rs`. No new test is needed.
- **Duplicate of:** none.

### DEEP_UI_B-01 Reordering by docket code moves, and so promotes, pages the author did not move
- **Verdict:** sound.
- **Evidence:**
  - When `same_order` is false, every survivor gets `MovePage(existing, position)` in draft order (`crates/studio/src/code/plan.rs:142-153`).
  - `move_page` promotes a `Continuation` page whenever the move writes anything (`crates/document/src/change.rs:185-198`; `model.rs:186-188`).
  - I walked the case by hand. Docket `[A, C1, C2, C3]` with draft `[C1, C2, C3, A]` gives three real moves, and C1–C3 become `Authored`. `MovePage(A, 3)` alone would promote nothing.
- **Reach:** latent. The only callers of `plan_docket_edit` are tests, including `desktop/src/book/tests.rs:224`.
- **Severity:** Medium. The result is wrong roles on the function's main path.
- **Fix:**
  - In `plan_with_verified_empty_pages`, compute the longest increasing run of survivors' old positions.
  - Issue `MovePage` only for the survivors outside it, each placed after its draft predecessor in the current trial.
  - Test 1: for `[A, C1, C2, C3]` → `[C1, C2, C3, A]`, `changes()` must equal `[MovePage(A, 3)]` and C1–C3 must stay `Continuation`. This fails today.
  - Test 2: keep the adjacent-swap case (`protection.rs:97-106`), plus a full reversal mixed with one insertion.
- **Duplicate of:** none.

### DEEP_UI_B-02 `field_text` is not idempotent
- **Verdict:** sound.
- **Evidence:**
  - `field_text` joins on spaces before filtering and cutting (`crates/studio/src/lib.rs:105-114`). So `("ab cd", 3)` gives `"ab "`, and `"a \0 b"` gives `"a  b"`.
  - In `desktop/src/book/form.rs:34-35`, the dialog values are cleaned and compared with the stored ones.
  - A WinForms TextBox keeps a trailing space (`form.ps1:20-24,46`). So a library name stored as, for example, `"Spring catalog "` (15 characters, `library.rs:445,459-463`) comes back changed after an unchanged OK. That is a spurious rename.
  - I inferred this behaviour and did not run it.
- **Reach:** live (inferred).
- **Severity:** Medium.
- **Fix:**
  - Drop non-whitespace control characters first, with `filter(|c| !c.is_control() || c.is_whitespace())`, so that `\t` still separates words.
  - Then split on whitespace, join, `take(limit)` and `trim_end`.
  - Add cases to `crates/studio/tests/cases.rs`: `("ab cd", 3) == "ab"`, `"a \u{0} b" → "a b"`, and `field_text(field_text(x)) == field_text(x)` over all existing inputs.
- **Duplicate of:** none (the SWEEP_3 incidental on `field_text`).

### DEEP_UI_B-03 `Interaction` caret state is mirrored by the desktop, and the sticky-column rule is duplicated
- **Verdict:** sound.
- **Evidence:**
  - `Editor::current` rebuilds an `Interaction` and reseeds it with two `point` calls. Each call sets `preferred` to that caret's x (`desktop/src/editor.rs:173-177`; `crates/window/src/input.rs:128-139,166-172`).
  - Up and Down go to the desktop's own `move_vertical` (`editor.rs:339-358`).
  - Only `crates/window/tests/cases/input.rs:82-93` uses `press(Key::Up|Down)`.
- **Reach:** comment only. Today the desktop's own rule is correct.
- **Severity:** Low (filed Medium). There is one host and no wrong behaviour.
- **Fix:**
  - Add an owned `CaretState { anchor, focus, preferred }` to window.
  - Add `Interaction::resume(story, plan, engine, state)`, which checks both carets and keeps `preferred`, and `fn state(&self)`.
  - The desktop stores `CaretState`, sends Up and Down to `ui.press`, and deletes `move_vertical`.
  - Test: a window case where `resume` with a stored `preferred` and two Down presses through a short line returns to the original column.
- **Duplicate of:** overlaps SEAMS-09.

### DEEP_UI_B-04 `Session::mark_saved` clears `dirty` without naming the revision that was saved
- **Verdict:** sound.
- **Evidence:** `mark_saved(&mut self)` sets `dirty = false` (`crates/studio/src/pagination/session.rs:86-88`), although a per-revision `Arc` exists (`:38,144`). `Session` is used only in tests, including `desktop/src/book/native/linked/spill.rs:287`, which is under `cfg(test)`.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:**
  - Replace `dirty: bool` with `saved: Option<Arc<()>>`.
  - Add `pub fn revision(&self) -> Revision`, an opaque clone.
  - Make `mark_saved(&mut self, saved: &Revision)`, and let `dirty()` be "not `ptr_eq` with the current revision".
  - Test: apply r1, take its token, apply r2, then `mark_saved(token1)`. `dirty()` must stay true.
- **Duplicate of:** none (the SWEEP_3 incidental at session.rs).

### DEEP_UI_B-05 `Edit::check` takes three positional bools
- **Verdict:** sound.
- **Evidence:** `check(&self, dragging: bool, library_source: bool, keeps_page: bool)` (`crates/studio/src/pages/commands.rs:55-71`) consults no document. Its one production caller computes the last-page rule itself (`desktop/src/book/pages.rs:100-113`), and that computation is correct today.
- **Reach:** comment only (CODE_STANDARD §5, "a swap waiting to happen"; guide §9 gives Studio "command availability").
- **Severity:** Low (filed Medium). There is one caller and it is correct.
- **Fix:**
  - Replace the bools with a struct literal `PageFacts { gesture: Gesture, library_source: bool, pages_after_delete: usize }`, with a `Gesture::{Idle, Dragging}` enum.
  - Let `check` derive "keep at least one page" from the count.
  - Test: the existing pages tests, plus a case where `pages_after_delete: 0` refuses with "Keep at least one page".
  - Apply the same shape to `ObjectKind::check(linked: bool, ..)` (`lib.rs:83`) when it is next touched.
- **Duplicate of:** none.

### DEEP_UI_B-06 `Review` drops the checked trial layout
- **Verdict:** partly sound.
- **What holds:** `review_with` keeps only `remainder` (`crates/window/src/input/edit.rs:105-119`). The desktop places the same plan again in `commit_text` (`desktop/src/editor/editing.rs:180-183`).
- **What fails:**
  - Typing text does not go through `review`. `Command::Text` goes straight to `apply` → `commit_text`, so there is one trial (`editing.rs:112-121`).
  - For Break, Delete and Backspace, the second `trial_place` of an identical draft is a Door cache hit under the desktop's engine (`crates/text-seam/src/cache.rs:72-80`). It is a full composition only when the draft has paragraph rules.
  - So "three full compositions per keystroke" is overstated.
- **Reach:** live, with bounded cost.
- **Severity:** Low.
- **Fix:**
  - Keeping a `Placed` inside `Review` would make it self-referential, because `Placed` borrows the plan.
  - Instead, the desktop's `edit` uses the existing `review_with(command, |placed| resolve the two carets)`, and passes the carets to a `commit_text` variant that skips the trial.
  - Test: an existing Break or Delete editor test still passes, and the editor test helper counts one `trial_place`.
- **Duplicate of:** none.

### DEEP_UI_B-07 `Camera::draw` builds highlights for the whole selection on every page
- **Verdict:** sound in its facts. Its reach is narrower than stated.
- **Evidence:** `placed.highlights(a, b)` covers every selected line, and a new image is allocated on each call (`crates/window/src/lib.rs:72-78`). But `draw` refuses any engine other than `("stand_in", 1)` (`:61-63`), so the desktop, which uses its own font engine, can never reach this path.
- **Reach:** latent (tests and examples only).
- **Severity:** Low.
- **Fix:**
  - None needed while the window crate is diagnostic only.
  - If it becomes a product path, add `Placed::highlights_on(page, a, b)` limited to that page's lines.
- **Duplicate of:** none.

### DEEP_UI_B-08 `rows_with_defaults` drops `Side.docket` and matches pages to dockets by count
- **Verdict:** sound.
- **Evidence:** the sides are reduced to `(id, folio, visible)` (`crates/studio/src/pages.rs:77-79`) and then cut by `take(page_count)` (`:91`). Both walks agree today (`pagination/output.rs:84-128`). The only callers are tests and `desktop/src/book/docks/tests.rs:37`.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:**
  - Keep `docket` in the iterator, and take members with `next_if(|s| s.docket == docket)`.
  - Return `Refusal::WorkingFault` if the count differs from `page_count`.
  - Prove it by planting an extra real-page side in `output_plan` (X6). The planted fault must give a refusal instead of shifted spreads.
- **Duplicate of:** the SWEEP_3 incidental at pages.rs:77-91.

### DEEP_UI_B-09 The example writer leaves a truncated BMP on a mid-write error
- **Verdict:** sound.
- **Evidence:** `File::create_new(path)` runs before any pixel is written, and the `?` paths do no cleanup (`crates/window/examples/page.rs:152-154`).
- **Reach:** live, in a manual example only.
- **Severity:** Low.
- **Fix:** in `main`, on an `Err` from `bitmap` or `flush`, call `std::fs::remove_file(&path)` and then return the error. This is an example, so no test is needed.
- **Duplicate of:** none.

### DEEP_UI_B-10 `allocate_contents` sets its page budget to the demand
- **Verdict:** sound.
- **Evidence:** `Limits { passes: 4, pages: run.ends.len() }` (`allocation.rs:253-256`). With `hosts` empty, `needed ≤ ends.len()`, so the check at `:167` can never refuse. The product caller is `desktop/src/book/native/ownership.rs:168`.
- **Reach:** live, but bounded: growth is linear in the measured demand.
- **Severity:** Low.
- **Fix:**
  - Add a `pages: usize` parameter to `allocate_contents`. The desktop passes the same budget as its other growth (`gestures.rs:104-107` uses 128).
  - Remove `passes`.
  - Test: a contents demand that needs three new pages with a budget of 2 returns `Err(Error::PageLimit)`.
- **Duplicate of:** SWEEP_3-06 (the `passes` part).

### DEEP_UI_B-11 The overset approval rule is enforced only in `Review::finish`
- **Verdict:** partly sound.
- **What holds:** Door's `accept` checks only the stamp (`crates/door/src/story/editing.rs:57-61`). The desktop's `apply` → `commit_text` checks the remainder itself (`desktop/src/editor/editing.rs:180-183`).
- **What fails:** the `publication.rs` example is not a fault. `restore_bound` accepts into a local story and returns an error on overflow, which drops that story (`desktop/src/editor/publication.rs:51-56`).
- **Reach:** comment only.
- **Severity:** Low.
- **Fix:** none needed in code. Door has no frames, as the finding itself grants. Keep the two desktop checks.
- **Duplicate of:** none.

### SEAMS-01 One `Length` type, two unit scales
- **Verdict:** sound.
- **Evidence:**
  - `foundation` makes 640 × 840-unit pages (`desktop/src/book/native.rs:124-127`).
  - Numbers fixes 50,800 units to the point (`crates/numbers/src/measure.rs:15`), and Studio formats with it (`crates/studio/src/code/units.rs:14-35`).
  - The Studio plan itself warns that "a raw length count of 640 and a width of 640pt differ by a factor of 50,800" (plan line ~362).
- **Reach:** live in saved desktop files. It clashes with Studio only in the desktop test (`desktop/src/book/tests.rs:240-249`).
- **Severity:** Medium. Desktop files save counts whose meaning breaks ruled rule N1.
- **Fix:**
  - Ruling first: which scale desktop saves, and what happens to files already saved.
  - Then the desktop converts at one named edge: `fn points(n: i64) -> Result<Length>` multiplies by `UNITS_PER_POINT.top()`, and the camera step becomes 50,800 units per pixel.
  - Test: in `desktop/src/book/tests.rs`, `format_docket` of the foundation contains `size: 640pt x 840pt`. This fails today.
- **Duplicate of:** none. Root of SEAMS-04.

### SEAMS-02 Lengths in published text rows are bare `i64` that Document never checks
- **Verdict:** sound.
- **Evidence:**
  - `valid_paragraph` reads only `style[0..2]` (`crates/document/src/publication.rs:132-136`).
  - `Frame::valid` checks only sign and overflow (`:108-116`).
  - The `i64::MIN` "inherit" sentinel appears only in the desktop (`desktop/src/editor/publication.rs:127,238`).
- **Reach:** live for a damaged or outside-edited file. Document accepts the row, and the desktop refuses it later with a `String`.
- **Severity:** Medium.
- **Fix:**
  - Ruling first: this is a saved row format and a sentinel.
  - Name the sentinel as a Document constant.
  - Have `valid_paragraph` require each of slots 2–8 to be the sentinel or `Length::new` within range, and apply the sign rules (size > 0).
  - Have `Frame::valid` check `Length::new` on all four values.
  - Test: `style = [0, 0, 1 << 60, 20, 0, 0, 0, 0, 0]` gives `valid() == false`. It is true today.
- **Duplicate of:** none.

### SEAMS-03 The guide height is rounded on raw `i64` with no named rounding
- **Verdict:** partly sound.
- **What holds:** `guide_height(size: i64, percent: u8) -> i64` rounds half up by hand (`crates/document/src/story.rs:166-170`). It is used at `crates/text-seam/src/cursor.rs:51-53` and inverted by hand in `desktop/src/editor/tools.rs:290-298`. That conflicts with ruled rule N3.
- **What fails:** "silently could [saturate]". Within the N1 range, size × 1,000 is at most about 9.007e18, which fits in `i64`. So the saturation cannot fire.
- **Reach:** comment only. The values are the same as a nearest rounding for positive sizes.
- **Severity:** Low.
- **Fix:**
  - Make `guide_height(size: Length, percent: u8) -> Result<Rounded<Length>, Refusal>` call `size.scale(Ratio::new(4 * percent, 500)?, Rounding { direction: Nearest, cause: Cause::Scale })`.
  - Text seam then uses `.result()`.
  - Existing seam and stand-in tests must give identical rows.
- **Duplicate of:** none.

### SEAMS-04 Line advance and character size are stored as `u8`/`i8` and promoted straight to unit counts
- **Verdict:** sound.
- **Evidence:**
  - `Length::new(i64::from(n))` for the advance (`cursor.rs:47-48`), with Document allowing 8–96 (`publication.rs:126-127`).
  - `Ink.size: u8` and `tracking: i8` "in tenths" (`story.rs:97-108`).
  - At 50,800 units to the point, 96 units is about 0.0019 pt.
- **Reach:** live today only at the desktop's scale. It breaks if SEAMS-01 is ruled for N1.
- **Severity:** Low.
- **Fix:**
  - Ruling first, together with SEAMS-01: this is a saved format.
  - Then store the advance as a percent of the paragraph size (like `heights`) or as a `Length`, and the ink size as `Option<Length>`, each converted in one Document function.
- **Duplicate of:** consequence of SEAMS-01.

### SEAMS-05 The desktop engine carries counts of 1/10,240 unit inside `Length`
- **Verdict:** sound.
- **Evidence:** the `advance` closure builds `Length::new(x)` from the pen in sub-units and scales by `Ratio::new(1, Q)` (`desktop/src/font/composition.rs:395-403`, with `Q = SUBUNITS = 10240` at `desktop/src/font.rs:137` and `display.rs:30`).
- **Reach:** comment only. The rounding is named, and the result is honest.
- **Severity:** Low.
- **Fix:**
  - The owner must rule whether N7 binds desktop code, since the guide never names `desktop/`.
  - If it does, write a desktop helper `fn pen_to_length(x: i64) -> Result<Rounded<Length>, Refusal>` that is `Length::new(1)?.scale(Ratio::new(x, Q)?, line_place_nearest)`. Then no sub-unit count ever sits in a `Length`.
  - Existing desktop layout tests must stay identical.
- **Duplicate of:** none.

### SEAMS-06 The general-rotation walk relabels child steps as lengths, so one overflow has two refusal names
- **Verdict:** sound.
- **Evidence:**
  - `Coordinates::counts` turns `ChildSteps` into `Length` by count (`crates/shapes/src/grids.rs:25-30`).
  - The general path uses that and turns the result back with `ChildSteps::new(walk.point.x.count())` (`:193-205`).
  - The general path rounds through `double::length_from_bits` and `Length::plus` (`crates/shapes/src/interval.rs:159-172`).
  - Which name is actually reported on the general path is unresolved: it needs the run in the audit's hint.
- **Reach:** latent. It needs about 2^53 child steps, which is about 62 km.
- **Severity:** Low.
- **Fix:**
  - Ruling first: confirm `child_step_range` is the name for a child-grid result that is out of range.
  - Then carry the walk's point typed per grid. Minimally, round the general path's final child-grid point through the child-step conversion, so that its refusal is `ChildStepRange`.
  - Test: the hint's one-nanodegree case against the upright case gives the same refusal.
- **Duplicate of:** none.

### SEAMS-07 A line advance that works out to zero or less is silently made one unit
- **Verdict:** sound.
- **Evidence:**
  - `Length::new(leading.count().saturating_add(extra).max(1))` (`crates/text-seam/src/cursor.rs:54`).
  - Worked by hand: size 19, advance 8, height 25 gives extra −11 and a leading of 1.
  - Document validates the two values separately (`story/actions.rs:122-123`; `publication.rs:126-130`).
  - The desktop's gap tool offers both drags at those limits (`desktop/src/editor/tools.rs:192-207,285-289`).
- **Reach:** live (inferred, not run).
- **Severity:** Medium. Lines overprint with no evidence, and Undo recovers.
- **Fix:**
  - Ruling first: this needs a new fixed refusal name. Owner's wording.
  - In `slot`, compute the sum with `Length::plus` and return a `Failure` when it is not positive. A trial on the desktop then refuses the edit.
  - Test: a stand-in composition of that paragraph returns the new `Failure`. Today it returns rows with `baseline − top == 1`.
- **Duplicate of:** none.

### SEAMS-08 The seam sizes a line from the paragraph size, while the desktop engine draws at the character size
- **Verdict:** sound.
- **Evidence:**
  - The desktop engine uses `Ink.size` when it is not zero (`desktop/src/font.rs:308-312`).
  - The seam uses only `formats().size` (`cursor.rs:51-53`).
  - The desktop patches this with a leading rule in one command (`desktop/src/editor/formatting.rs:232-236`).
- **Reach:** live (looser or tighter lines, not broken ones).
- **Severity:** Low.
- **Fix:**
  - Ruling first: this changes the seam's answer. S1 and S2 are proposed, with open question 6.
  - Then let the `Run` carry the size that governs the line, use it in `slot`, and delete the leading patch.
  - Test: a seam case with an engine that reports a larger size gives a taller strip.
- **Duplicate of:** none.

### SEAMS-09 The desktop keeps copies of placement carets and relies on a later refusal to notice they are stale
- **Verdict:** sound, as a design observation. I found no path that forgets to remap. Every place that installs a story or a plan sets `selection`: `editing.rs:160-166,191-194`, `history.rs:53,205`, `resize.rs:185-186,204-205,240-241,455-456`.
- **Evidence:** `Editor.selection` and `preferred` (`desktop/src/editor.rs:156-157`) are replayed through `point` (`:174-176`), which refuses a missing caret (`crates/window/src/input.rs:128-136`).
- **Reach:** comment only.
- **Severity:** Low.
- **Fix:**
  - Keep the selection as `(Position, affinity)` and the preferred x in a `CaretState` (see DEEP_UI_B-03). Derive carets from the current placement.
  - The existing desktop editor tests must stay green.
- **Duplicate of:** overlaps DEEP_UI_B-03.

### SEAMS-10 No workspace engine offers a cache token, so the seam's cache-reuse paths run only under the desktop's font engine
- **Verdict:** sound.
- **Evidence:**
  - The only `cache_token` override is the desktop's `Fonts` (`desktop/src/font/composition.rs:169-175`).
  - Without a token, `Cache::compose` never reuses an answer (`crates/text-seam/src/cache.rs:63-98`).
  - In release builds, a reused layout is checked only by `check_delta` (`:88-92`).
  - Desktop warm-against-cold tests exist (`check_geometry`, `desktop/src/editor.rs:573-580`, used 7 times; `check_resize_mode`, `resize.rs:378-390`). They are ungated and need Windows fonts.
- **Reach:** test gap on a product path.
- **Severity:** Medium. A fault in `compose_incremental`, `resize` or `check_delta` passes the gate.
- **Fix:**
  - Add a seam test engine in `crates/text-seam/tests` that wraps `StandIn` with `cache_token() -> Some(token)`.
  - Compose, edit, recompose and resize through `Cache` and `Plan::place_cached`, and compare each answer with a cold `Flow::compose`.
  - Plant a fault in `resume` (X6). The new test must catch it.
- **Duplicate of:** none.

### SEAMS-11 The stand-in answers for paragraphs whose character attributes and composition mode it does not read
- **Verdict:** sound.
- **Evidence:** `break_line` reads only `formats().size`, `hyphenation` and the text (`crates/stand-in/src/lib.rs:43-60`). `supports` does not refuse non-default `Ink` or non-greedy composition (`:23-36`).
- **Reach:** test gap. Stand-in tests cannot see attributes that fail to arrive.
- **Severity:** Low.
- **Fix:**
  - Ruling first: these are new fixed `Unsupported` names, the words are the owner's, and S1 and S8 are proposed.
  - Have `supports` return `Failure::Unsupported(...)` for any non-default `Ink` and for any composition other than greedy.
  - Test: composing with `Action::Ink(.., Ink { size: 40, .. })` refuses by that name. Today it gives the same runs.
- **Duplicate of:** none.

## New faults noticed in passing

### NEW-05-1 The Numbers measures' Used-by lines are stale
- **Verdict:** sound (comment only).
- **Evidence:**
  - `crates/numbers/src/measure.rs:8,14,19,24` say "Used by: none yet".
  - In fact Studio's `code::units::points` uses `UNITS_PER_POINT`, and `code::units::length` uses all three unit measures (`crates/studio/src/code/units.rs:5,18,44-46`).
  - `crates/numbers/src/lib.rs:20` leaves out Studio, which depends on and uses Numbers (`crates/studio/Cargo.toml`; `code/parse.rs:8`, `code/units.rs`). It also leaves out the desktop.
- **Severity:** Low.
- **Fix:** correct the lists. Do not drop them.
  - Measure file: "Used by: Studio's docket code".
  - `UNITS_PER_POINT`: "Used by: `code::units::points`, `code::units::length`".
  - `UNITS_PER_INCH` and `UNITS_PER_MILLIMETRE`: "Used by: `code::units::length`".
  - `lib.rs`: add Studio, and the desktop program.
- **Duplicate of:** a SEAMS incidental (not filed).

### NEW-05-2 An unreachable refusal on `writeln!` into a `String`
- **Verdict:** sound.
- **Evidence:** `.map_err(|_| "Cannot write page")` (`crates/studio/src/code.rs:112`). `fmt::Write` for `String` never fails.
- **Severity:** Low.
- **Fix:** use `push_str(&format!(...))`, or keep `writeln!` and follow the owner's 2026-12-10 ruling for unreachable branches (`working_fault`). No test is possible.
- **Duplicate of:** the DEEP_UI_B incidental (not filed). Same family as SWEEP_3-01.
