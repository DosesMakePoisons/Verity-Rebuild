# Second check of the AI fault audit: are the criticisms sound, and how to fix them

**Who asked and why (roster A9):** the owner, on 2026-12-18, asked for every criticism in this folder's audit to be
checked for soundness, with a recommendation for fixing each sound one, and for no code to be changed.

## 1. How this was checked, and its limits

- **All 322 findings were re-checked against the live working tree**, not the audit's snapshot. That includes the
  246 Low findings the audit never verified. Line numbers in the part reports are live as of 2026-12-18 afternoon.
- **Two rounds.** Round one: four checkers took the audit's Medium findings by area, and the lead re-read the
  top items by hand. Round two: ten checkers each took one batch of reports, every severity, and wrote a verdict and
  a fix for each finding (`second-check/PART_01.md` to `PART_10.md`). No checker opened the audit's own
  `VERIFIED_FINDINGS.md` or `SUMMARY.md`. Where the rounds disagreed, the lead settled it by reading the code (section 4).
- **Reading only.** Nothing was built, run or tested. No source file changed: no file in the repository was modified
  after the round-two checkers started (checked by file time). Five sound findings have a sub-question only a run can
  settle: SWEEP_2D-18, DEEP_UI_C-05, DEEP_UI_C-06, DEEP_UI_C-12 and DEEP_UI_D-08. NEW-03-2 needs a Quick gate run.
- **Not other-family review.** Every checker was Opus 5.5, the same family as the audit. Roster rule A3 is not met here.
- **Brief given to every round-two checker:** `second-check/BRIEF.md`.

## 2. The answer in numbers

| | Count |
|---|---|
| Findings checked | 322 (76 filed Medium, 246 filed Low) |
| Sound | 243 (5 with an open sub-question that needs a run) |
| Partly sound (some part of the claim fails; each part report says which) | 78 |
| Unsound | 1 (SWEEP_2A-11: rule X7, ruled 2026-12-14, allows a test to compute its expected result) |
| Medium after this check | 46, which is **38 distinct faults** once repeats are merged |
| Low after this check | 273 |
| Not a fault | 3 |
| Fixes that need an owner ruling first | 77 |
| New faults noticed in passing | 16 (NEW-01-1 to NEW-09-1, in the part reports) |

**Verdict on the audit as a whole:** it reads the code accurately. Almost every claim about what a line does holds.
It is weaker on **reach and weight**. Many Mediums are latent, are test gaps with no wrong behaviour, or rest on a
premise that fails. Section 3 gives the patterns.

## 3. Where the audit is systematically wrong

1. **It largely missed `desktop/`'s tests.** `desktop/` is its own Cargo workspace with in-source and test-only
   modules. Several "no test covers this" claims are false because the test is there: SWEEP_2D-14, SWEEP_2A-12 (in
   part), SWEEP_3-09, SWEEP_1B-07, SEAMS_FABLE_NUMBERS_TEXT-10. The real gap behind them is that **the xtask gate
   does not run desktop's tests**, and several of those tests need Windows fonts.
2. **It applies the guide and the standard to `desktop/` without saying they bind it.** The build guide never names
   `desktop/`, which has no `[lints]` table. Findings that rest on N5, N6, G1, H2, H9, H12 or code-standard sections 7
   and 9 in desktop code need that ruling first (section 5, ruling 1).
3. **Reach is often overstated.** Examples: Door cannot originate `SetPageRole` (DEEP_CORE_A-10); the fail-open guard
   paths are never reached by the shipped wiring (SWEEP_4A-02, DEEP_TOOLING-14's panic claim, since both wirings
   turn any exit code other than 0 or 2 into a block); `publication_base` is only ever used on the bundled template
   (SEAMS_FABLE_SAVE_PATH-02).
4. **Some premises are simply false.** `clippy.toml` exists and sets `too-many-arguments-threshold = 4` (SWEEP_2B-03,
   SWEEP_2C-09). `append_on` is the fault-injection seam, not a one-caller pass-through (SWEEP_2B-16). The "missing
   build folder" case cannot happen through `cargo xtask` (SWEEP_4A-01's scenario, though a real one exists; see
   item 19). C11-1 and C11-2 are this rebuild's own earlier formats, not old-system files (SEAMS_FABLE_DESKTOP_CORE-04).
5. **Test gaps were filed as Medium.** Most were lowered to Low here: SWEEP_3-07, SWEEP_4D-11, SWEEP_4D-12,
   SWEEP_4E-07, SWEEP_4B-15, SWEEP_4C-12.
6. **Some proposed fixes would break things.** Skipping only the top-level `target` in the hygiene walk would break the
   gate, because `desktop/target` holds generated `.rs` files (SWEEP_4A-06, DEEP_TOOLING-12). Making trial placement
   "cold" would compose every keystroke twice (DEEP_CORE_C-01). Tracking changes by Door's stamp would miss frame-plan
   changes (SEAMS_FABLE_DESKTOP_CORE-07). Converting units only at desktop's edge is incomplete (item 22).

## 4. Disagreements between checkers, settled by the lead

| Finding | Dispute | Settled by reading | Result |
|---|---|---|---|
| SEAMS_FABLE_SAVE_PATH-02, DEEP_CORE_C-08 | Part 04: desktop never checks replay coverage. The audit's checker and round one: it does. | `main` calls `editor::sample` → `Capture::story`, which runs `check_read(.., Replay::Complete)` (`crates/door/src/story.rs:90`) before the editor exists | **Low.** A partly replayed template stops start-up. The guard is incidental (it hangs on the sample story), so making `publication_base` check for itself is still a sound Low fix. |
| DEEP_CORE_A-10 | Part 02: a Door client can set a page role. Round one: it cannot. | `DraftChange` has no page-role variant (`crates/door/src/draft.rs`). Door only handles `SetPageRole` when it rebinds a recorded group (`crates/door/src/proposal.rs:307`) | **Low, latent.** The core gap is real; the fix stays the same (item 23's neighbour, below). |
| SEAMS_FABLE_DESKTOP_CORE-06 | Part 09: the "Dockets (read only)" panel still lists a deleted page. Round one: it lists dockets only. | The panel pushes `facts.name` for each docket (`desktop/src/book/docks/rows.rs:121-130`) | **Low.** Keeping the page in the Document matches desktop's soft delete. The two page lists remain a ruling. |
| DEEP_CORE_B-01, B-02 | Is the whole-file refusal of a torn tail a bug? | `desktop/src/book/regression.rs:610-615` asserts it on purpose, and `save_magazine` syncs `.bak` before it appends | **B-01 Medium** (no truncate after a failed write). **B-02 Low,** needs an R9 ruling: is manual recovery from `.bak` enough? |

## 5. Rulings the owner needs to make

These questions block the most fixes. Settle them first.

1. **Does the build guide and code standard bind `desktop/`, and should the gate run desktop's tests?** About 30
   findings turn on this, plus DEEP_TOOLING-10 (the gate judges `desktop/` and `experiments/` manifests that are not
   workspace members) and NEW-03-2 (H9's 400-line limit over desktop files).
2. **The unit of stored story lengths** (T2). Numbers and Studio's code formatter use 50,800 units per point. Document's
   own story fields (the `u8` line advances accepted from 8 to 96, tracking, style slots) and desktop use about one unit
   per point. This is not a desktop-only habit. Rule before saved files build up.
3. **Undo history: depth and burst rule** (T1, R5 open 3). Every keystroke is its own step, saved as a whole encoded
   publication, with no cap.
4. **R9 and a torn magazine tail** (DEEP_CORE_B-02). Refuse and point to `.bak` (today, tested), or open the intact prefix?
5. **R10 through the magazine path** (T4). Should Record's own refusal names reach the user, and with what wording?
6. **Interior mutability in core** (T5, DEEP_CORE_C-01). Is a `Mutex`-backed composition cache allowed in `text-seam`
   and in Door's `Story`, under conditions like the `OnceLock` ruling?
7. **A stale gate lock** (DEEP_TOOLING-05, B7). May the guard ignore a lock with no live holder, or must a person clear it?
8. **Reader and writer limits** (DEEP_CORE_B-03, SEAMS_FABLE_SAVE_PATH-07).
9. **Smaller ones:** characters allowed in stored paragraph text (DEEP_CORE_A-05); the "inherit" sentinel and sign rules
   for style slots (T3); a new fixed refusal name for a non-positive line advance (SEAMS_FABLE_NUMBERS_TEXT-07);
   right-to-left in the seam's stop contract (DEEP_UI_A-06); whether `AVG` skips blank cells (SWEEP_4D-12; today a
   blank counts as 0); whether Door should own a story-commit path so desktop stops building raw rows
   (SEAMS_FABLE_DESKTOP_CORE-02).

## 6. The 38 Medium faults, with recommended fixes

Each fix is a small, single-purpose task with a test that fails today and passes after. "Ruling" names the question
in section 5. The full reasoning and alternatives are in the part reports.

### A. Crashes, data safety and wrong behaviour (no ruling needed unless marked)

1. **DEEP_UI_E-07: scroll panic with one page** (`desktop/src/book/scroll.rs`, `Book::constrain`). With one row and an
   odd spare height, `lower` is `upper + 1` and `i64::clamp` panics, in release builds too. *Fix:* `let lower =
   (room - margin - …).min(upper);`. *Test:* delete down to one page (as `pages_delete_to_one_and_restore` does), set an
   odd canvas height, scroll and zoom; expect no panic and the offset at the margin.
2. **DEEP_CORE_B-01: a failed magazine append leaves a torn tail** (`crates/record/src/publication_session.rs`,
   `Verified::append`). *Fix:* route the write, sync and truncate through `crate::disk::Disk`, as `append_io::commit`
   does; on any error after the write starts, check then truncate as `append_io::rollback` does; keep `closed = true`
   only if that rollback fails. *Test:* a `Disk` that writes half the block and fails; the primary must equal its
   bytes before the save, and `magazine::read` must succeed.
3. **SEAMS_FABLE_SAVE_PATH-01: `save_magazine` appends a block no reader has replayed.** *Fix:* before `mirror`, decode
   the delta, `apply` it to the prior rows and parts, call `open_document`, and require equality with `doc` and
   `parts`; share the helper with `read`'s loop. *Test* (`crates/record/tests/folios.rs`): save a paragraph with
   provenance offset `1 << 63`; today it returns `Ok` and the file no longer opens, and the next save poisons `.bak`.
4. **SEAMS_FABLE_DESKTOP_CORE-01: Save As leaves its temp file and loses the older backup on failure**
   (`desktop/src/book.rs`, `Book::write`). *Fix:* add `magazine::replace(path, doc, parts)` to Record. It owns the temp
   name, removes it on every error path, makes `.bak` by renaming the old file (not copying), and syncs the parent
   folder after the rename. Desktop calls only that. *Test:* a Record case where `path.bak` is a directory; no `*.tmp`
   is left and `path` is unchanged.
5. **SWEEP_2A-04: `publication::invalid` findings depend on row order** (`crates/document/src/publication.rs`).
   *Fix:* two passes: first count every child claim with no short-circuit, then judge each story and child. *Test:*
   in `stored.rs`, two stories sharing a paragraph, opened in every rotation of the rows (as `check_row_orders` does),
   give the same findings each time.
6. **DEEP_UI_B-01: docket code reordering promotes pages the author did not move** (`crates/studio/src/code/plan.rs`,
   `plan_with_verified_empty_pages`). *Fix:* move only the survivors outside the longest run whose order is unchanged.
   *Test:* `[A,C1,C2,C3]` → `[C1,C2,C3,A]` gives exactly `[MovePage(A, 3)]`, and C1 to C3 stay continuation pages.
7. **DEEP_UI_B-02: `field_text` is not idempotent** (`crates/studio/src/lib.rs`). `("ab cd", 3)` gives `"ab "`, which
   desktop's form then reads as a rename. *Fix:* drop non-whitespace control characters first (keep `\t` as a
   separator), then split, join, `take(limit)`, `trim_end`. *Test:* `field_text(field_text(x)) == field_text(x)` over
   all existing inputs, plus `("ab cd",3) == "ab"`.
8. **SEAMS_FABLE_NUMBERS_TEXT-07: lines overprint when the line advance works out to zero or less**
   (`crates/text-seam/src/cursor.rs`, `slot`). Size 19, height 25%, advance 8 gives −3, silently made 1. *Ruling:*
   new refusal name. *Fix:* compute with `Length::plus` and return a `Failure` when not positive. *Test:* a stand-in
   composition of that paragraph returns the new failure.
9. **DEEP_UI_C-10: the Leading control clamps to 96 while size changes write up to 258**
   (`desktop/src/editor/formatting.rs`, `tools.rs`). At leading 123, "+" drops it to 96. *Fix:* one constant
   `LEADING: RangeInclusive<i64> = 8..=258`, used by the Leading arm, the size-follow rule and `Gap::dragged`.
   *Test* (`formatting_tests.rs`): size 120, then `Leading(124)` gives 124; today it gives 96.
10. **SWEEP_4D-01: a drag past the page edge snaps back and its refusal is discarded**
    (`desktop/src/book/transform/ui.rs`, `CursorMoved` arm and `drag_key`). *Fix:* on a refused `candidate`, keep the last
    good trial and hold the message in a new `Drag.refusal`; show it in the hint; on release, commit the last good
    trial and report the refusal in the bar.
11. **SWEEP_4B-01: a file argument that is not an existing file silently opens the template** (`desktop/src/main.rs`).
    *Fix:* a `file_argument` helper: no argument or a `--` flag gives
    none (`Recheck.ps1` passes `--check=…`), an existing file opens, anything else reports "File not found: …" in the
    bar and opens the template; under `--check=` the program returns the error. Refusing to start would need a ruling.
12. **SWEEP_4B-02: Knuth-Plass and Balanced fall back to greedy above 300 break points, silently**
    (`desktop/src/font/composition.rs`). *Fix:* name the bound once (`MOST_BREAKS = 300`), count break opportunities,
    and add "N paragraphs too long for Knuth-Plass: greedy used" to the bar report. *Test:* a 301-word paragraph set
    to Knuth-Plass names itself in the report.
13. **DEEP_UI_C-02: the IME path and the key path disagree on when text may be typed** (`desktop/src/keyboard.rs`).
    They disagree on `drag` and, as round two found, on an open menu. *Fix:* one `accepts_typing()` predicate used by both; the owner decides whether `drag` and an open menu block
    typing. *Test:* with `drag` set and with a menu open, a key press and an IME commit of "x" give the same text.
14. **DEEP_UI_E-06: a transform of two frames of one story installs plans that overwrite each other**
    (`desktop/src/book/transform.rs`, `prepare`). Latent: the UI never puts two frames of one story on a page, but a
    loaded file could. *Fix:* group the frames by story and build one plan per story.
15. **DEEP_UI_E-08: repeated quarter turns of a group drift** (`transform.rs`). Two turns of 90 give A `[121,101]`;
    one of 180 gives `[121,100]`. *Ruling 1* (desktop also stores tenths of a degree, not N5 units). *Fix
    either way:* for multiples of 900, work in half-units, with the pivot taken from the exact unrotated union, and
    round each top-left once, half away from zero.

### B. Tooling and guards

16. **DEEP_TOOLING-05: a killed or timed-out gate leaves `target/gate.lock`**, and the guard then blocks every command
    in that worktree, with the wrong message "a gate is running". Deep runs (239 to 272 s) exceed the Bash tool's
    120 s default timeout. *Ruling 7. Fix:* hold the lock with `std::fs::File::lock` (stable since 1.89, no outside
    code). The guard calls `try_lock`, so a lock whose holder died is stale. *Test:* a plain lock file with no holder
    reads as not running; a held lock reads as running.
17. **DEEP_TOOLING-09: fault planting diffs against `main`'s tip, not the merge base** (`xtask/src/faults.rs`). *Fix:*
    `git diff --merge-base main --`. *Test:* advance `main` after branching; a file changed only on `main` must not
    appear.
18. **DEEP_TOOLING-13: the lead-only guard misses branch-moving commands** (`xtask/src/hook.rs`, `HISTORY_WORDS`):
    `branch -f/-D/-M`, `checkout -B`, `switch -C`, `fetch x:y`, and `gh pr merge` (the check requires `git`). *Fix:*
    parse the subcommand after `git` and its global options, and block those plus `gh pr merge` and `gh api`.
    *Test:* one `lead_cases` case per command, expecting exit 2.
19. **SWEEP_4A-01: a gate lock that cannot be written only prints a line** (`xtask/src/gate.rs`, `GateLock::take`).
    This is reachable with an outside `CARGO_TARGET_DIR` in a fresh tree, as isolated snapshot runs use. *Fix:*
    `create_dir_all` first, then return `Result` and stop the gate on failure.
20. **DEEP_TOOLING-10: the gate judges every `Cargo.toml` on disk**, including the non-member `desktop/` and
    `experiments/` manifests (26 standing quick-gate failures are already compared by hand). *Ruling 1. Fix:* read
    `members` from the root and report any other manifest once, by name.

### C. Fixes that wait on a ruling

21. **T1, undo history** (SEAMS_FABLE_DESKTOP_CORE-05, DEEP_UI_C-09, DEEP_UI_D-09, DEEP_CORE_A-06). *Ruling 3. Fix:* a
    burst-aware accept in `document::story::Session` used by Door's `Story::accept` for consecutive typing at one caret;
    store a saved step as that story's rows only; cap the saved depth. Also, one bad saved step currently fails the
    whole load (`desktop/src/book.rs:885`); drop history, not the document. *Test:* type 100 characters and save; today
    there are 100 `step/` parts.
22. **T2, unit scale** (SEAMS_FABLE_DESKTOP_CORE-12, SEAMS_FABLE_NUMBERS_TEXT-01). *Ruling 2.* If ruled units apply:
    widen Document's `advances` to `Length`, drop the 1:1 cast in `cursor.rs`, add one `points(n)` conversion in desktop
    used at every edge (`foundation`, `restore_plan`, `restore_paragraph`, `story_rows`, `project_story`), and give the
    magazine a new header with a converter for C11-3. *Test:* `format_docket` on a desktop page reads `640pt`; today it
    reads about `0.0126pt`.
23. **T3, stored style lengths unchecked** (DEEP_CORE_A-11, SEAMS_FABLE_NUMBERS_TEXT-02). *Ruling 9. Fix:* in
    `Paragraph::valid`, require each slot to be `i64::MIN` or a `Length` that meets `style_problems`' sign rules.
    *Test:* a size of −1 is refused with `FormatOutOfRange`. (DEEP_CORE_A-10, now Low, has the matching fix:
    `set_page_role` calls `check_page_frames` for every non-authored role.)
24. **T4, one fixed sentence for every magazine refusal** (SEAMS_FABLE_SAVE_PATH-04, SWEEP_2B-02). *Ruling 5.* The
    `open_magazine` part needs no new wording: keep "Close other editors" only for `open_elsewhere` and reuse Record's
    existing sentences otherwise. *Test:* a missing path must not mention other editors.
25. **DEEP_CORE_B-03: the writer admits records 16 times larger than the reader opens** (latent behind the pilot cap).
    *Ruling 8. Fix:* one module of shared limits, checked in `change_size`, `check_snapshot` and `create_on` (NEW-03-1:
    `create_on` has no size check at all).
26. **SEAMS_FABLE_SAVE_PATH-07: Save As has a lower ceiling than ordinary saves.** *Fix needing no reader change:* have
    `base` write several chained blocks, which `read` already accepts.
27. **DEEP_CORE_A-05 (raised from Low): a script can store U+2028, which desktop then refuses to open.** *Ruling 9. Fix:*
    one `paragraph_text_allowed` predicate used by both `plain` and `Paragraph::valid`.
28. **SEAMS_FABLE_DESKTOP_CORE-02: desktop changes the Document by building raw rows and replaying them.** *Ruling 9.*
    Until then, add a round-trip test: every `ParagraphData` field set, `story_rows` then `project_story`, equal.
29. **DEEP_UI_A-06: the stop contract cannot express a right-to-left line.** Latent; both engines refuse RTL. *Ruling 9.*
30. **T5, the `Mutex` composition cache in `text-seam`** (DEEP_UI_A-01, SWEEP_1A-16). *Ruling 6.* If allowed, build the
    reuse key by destructuring `Flow`, so a new input fails to compile until it is keyed. The uncommitted work already
    had to add `!constrained(..)` by hand, which shows the risk.

### D. Shapes and costs

31. **SWEEP_2A-15: `Session::same` lists `Paragraph` fields by hand.** *Fix:* destructure, as `validation.rs` does. The
    working tree just added `rules` by hand, so this is live.
32. **DEEP_CORE_A-02: any text row forces whole-document revalidation on every structural edit.** *Fix:* make the local
    check additive, after indexing each frame's link to its page so Record replay still refuses removing an occupied
    page. *Test:* a copy of the cheap-replay cost test with one story present.
33. **DEEP_UI_D-04: generated and contents frames are re-typeset on every repaint, including caret blinks.** *Fix:* cache
    the generated editors next to `previews`, cleared where fields are already invalidated. Not measured.
34. **DEEP_UI_E-02: the Output dock rebuilds editors for linked stories on every paint.** *Fix:* the same cache as item 33.
35. **DEEP_UI_E-01: the transform session holds dependent modes as parallel options, a bool and integer codes.** No
    panic today, since every path to the dialog has a selection. *Fix, smallest step first:* replace `dialog: bool` with `dialog: Option<(String,
    bool)>` so the dialog owns its text (removing both unwraps); then `enum Gesture { Move, Size, Rotate }` and
    `enum Axis { Free, X, Y }`.
36. **SWEEP_1A-06: two copies of the working-limit walk.** *Fix:* run one `Walk` over `GridVal`; add a child-grid case
    that forces the fallback, to guard the merge.

### E. Tests that would catch the faults above

37. **T6: no gated test reaches the text seam's cache-reuse paths** (SWEEP_1A-12, SEAMS_FABLE_NUMBERS_TEXT-10). *Fix:* a
    test engine with a `cache_token` in `crates/text-seam/tests/flow/`, with cases for middle-paragraph edits, room
    resize, an earlier remainder and a mid-paragraph room end, each compared with a cold compose.
38. **SWEEP_2A-12: no test opens damaged stored story, paragraph or frame rows.** *Fix:* cases in the document test
    program that open each damaged row kind and expect the named finding.

## 7. Found outside the audit's findings

- **Uncommitted encoding damage.** In the working tree's `desktop/src/book/insert.rs`, both en dashes in "Use 1–26
  columns and 1–500 rows" and in the column-width message have become `â€“` (UTF-8 read as Windows-1252). `HEAD` has
  them right. Restore those two lines before committing.
- **Older encoding damage, already in `HEAD`.** `crates/studio/tests/code.rs` lines 62, 75 and 300 hold a "Résumé"
  and a Unicode docket name that were encoded several times over. The test still runs, but it no longer tests the
  characters it was written for. Restore the intended text.
- **The sixteen NEW items** are in the part reports. The most useful: NEW-08-1 (if the close dialog fails, a
  publication with unsaved changes cannot be closed), NEW-01-1 (the float lint is missing from most core crates, not
  only `text-seam`), NEW-04-1 (most Door refusal enums have no fixed `name()`), NEW-03-1 (`create_on` has no size
  check).

## 8. Recommended order

1. Item 1 (scroll panic). Then items 2 to 4 (the save path), writing the test first each time.
2. Items 17, 18, 16 and 19 (tooling guards). Item 16 needs ruling 7.
3. Rulings 1 to 3, because they unblock the most work. Then items 22, 21 and 20.
4. The rest of group A, one task each.
5. Rulings 4 to 9 and the items that wait on them.
6. Groups D and E, then the 273 Low findings. Each Low has its fix in its part report. Most are Used-by corrections
   (the part reports give the right caller lists), `is_err()`-only assertions, and small duplications.

## 9. Files

| File | What it is |
|---|---|
| `SECOND_CHECK.md` | This summary |
| `second-check/BRIEF.md` | The brief every round-two checker followed |
| `second-check/PART_01.md` | SWEEP_1A, SWEEP_1B, DEEP_UI_A: numbers, text-seam, shapes, placement, stand-in |
| `second-check/PART_02.md` | SWEEP_2A, DEEP_CORE_A: document |
| `second-check/PART_03.md` | SWEEP_2B, SWEEP_2C, DEEP_CORE_B: record |
| `second-check/PART_04.md` | SWEEP_2D, DEEP_CORE_C, SEAMS_FABLE_SAVE_PATH: door and the save seam |
| `second-check/PART_05.md` | SWEEP_3, DEEP_UI_B, SEAMS_FABLE_NUMBERS_TEXT: studio, window, numbers and text seam |
| `second-check/PART_06.md` | SWEEP_4A, DEEP_TOOLING: xtask and cli |
| `second-check/PART_07.md` | SWEEP_4B, DEEP_UI_C: desktop shell and editor |
| `second-check/PART_08.md` | SWEEP_4C, DEEP_UI_D: desktop book, data side |
| `second-check/PART_09.md` | SEAMS_FABLE_DESKTOP_CORE, SWEEP_4E: desktop and core seam, desktop tests |
| `second-check/PART_10.md` | SWEEP_4D, DEEP_UI_E: desktop book, interaction side |

Where this summary and a part report differ (section 4's four settled disputes), this summary is right.
