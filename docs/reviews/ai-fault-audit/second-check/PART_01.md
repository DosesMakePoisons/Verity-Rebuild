# Second check, part 01: SWEEP_1A, SWEEP_1B and DEEP_UI_A (38 findings)

**Who asked and why (roster A9).** On 2026-12-18 the owner asked that every criticism in the AI fault audit be confirmed as sound and that a fix be recommended for each sound one, without changing the code. This part covers the 38 findings with prefixes SWEEP_1A-, SWEEP_1B- and DEEP_UI_A-.

**Model.** Opus 5.5 (`claude-opus-5-5`), as my system prompt names it.

**Method.** Static reading of the live working tree only. Nothing was built, run or tested, and git was used only for `status`/`diff`. I judged every finding myself and did not open VERIFIED_FINDINGS.md or SUMMARY.md. Line numbers are live. The live tree has uncommitted work in text-seam: a new `crates/text-seam/src/cursor/rules.rs` (247 lines, untracked), `Row.advance`, `Clearance::same_page`, and a `constrained` test in `Cache`. As a result, cursor.rs has grown from 601 to 609 lines and some of its lines have shifted.

**Files read.**
- In full: `docs/CODE_STANDARD.md`; `docs/BUILD_GUIDE.md` sections 4, 5, 6, 9, 11, 19, 20, 21, 24 and 25; the brief.
- In full: text-seam `cursor.rs`, `cursor/rules.rs`, `cache.rs`, `flow.rs`, `lib.rs`, `spacing.rs`; shapes `grids.rs`, `exact.rs`, `transform.rs`, `bounds.rs`, `strip.rs`, `obstacle.rs`, `path.rs`, `compact.rs`; `crates/stand-in/src/lib.rs`.
- In part: shapes `interval.rs` (136-175 and 290-344); placement `lib.rs` (130-187) and `placed.rs` (95-140 and 255-296); door `story.rs` (205-290); numbers `child_steps.rs`, `length.rs`, `grid.rs`, `ratio.rs` and `rounding.rs` (cited parts); document `story.rs` (98-180), `story/actions.rs` (85-125), `publication.rs` (125-175) and `values.rs` (140-175); numbers tests `seeded.rs`, `fault_draws.rs`, `repeat_cases.rs`, `placement_cases.rs`, `no_double_cases.rs`, `rounding_cases.rs`, `general_cases.rs`, `interface_scan.rs`, `build_cases.rs`, `numeric_boundary_cases.rs`, `fault_cases.rs` and `support.rs` (cited parts); shapes tests `cases/placement.rs`, `cases/reverse.rs`, `cases/geometry.rs`, `cases/wrap.rs` and `internal/bend.rs`; text-seam `tests/flow/check.rs` (300-343).
- In part, desktop: `desktop/src/font/composition.rs` (160-200), `desktop/src/font.rs` (185-240), `desktop/src/book/regression.rs` (365-420), `desktop/src/editor/resize.rs` (380-415) and `desktop/src/book/native/linked/measurement.rs` (140-185).
- Searches with `grep` over `crates/`, `desktop/`, `xtask/` and `docs/`.

## Table

| ID | Filed | Verdict | Mine | Ruling first? |
|---|---|---|---|---|
| SWEEP_1A-01 | Low | sound | Low | yes (non-positive line advance) |
| SWEEP_1A-02 | Low | partly sound | Low | no |
| SWEEP_1A-03 | Low | sound | Low | no |
| SWEEP_1A-04 | Low | sound | Low | no |
| SWEEP_1A-05 | Low | sound | Low | no |
| SWEEP_1A-06 | Medium | partly sound | Medium | no |
| SWEEP_1A-07 | Medium | partly sound | Low | yes (`KeepBefore`) |
| SWEEP_1A-08 | Low | partly sound | Low | no |
| SWEEP_1A-09 | Low | sound | Low | no |
| SWEEP_1A-10 | Medium | sound | Low | no |
| SWEEP_1A-11 | Low | sound | Low | no |
| SWEEP_1A-12 | Medium | sound | Medium | no |
| SWEEP_1A-13 | Medium | sound | Low | no |
| SWEEP_1A-14 | Low | sound | Low | no |
| SWEEP_1A-15 | Medium | sound | Low | no |
| SWEEP_1A-16 | Medium | partly sound | Medium | yes (code standard section 4) |
| SWEEP_1A-17 | Medium | sound | Low | yes (H7 proposed; refusal names) |
| SWEEP_1A-18 | Low | sound | Low | yes (the `#[path]` pattern is repo-wide) |
| SWEEP_1A-19 | Low | sound | Low | no |
| SWEEP_1A-20 | Low | sound | Low | no |
| SWEEP_1B-01 | Low | sound | Low | no |
| SWEEP_1B-02 | Low | sound | Low | no |
| SWEEP_1B-03 | Low | sound | Low | no |
| SWEEP_1B-04 | Low | sound | Low | no |
| SWEEP_1B-05 | Low | sound | Low | no |
| SWEEP_1B-06 | Low | sound | Low | no |
| SWEEP_1B-07 | Medium | partly sound | Low | no |
| SWEEP_1B-08 | Low | partly sound | Low | no |
| DEEP_UI_A-01 | Medium | sound | Medium | yes (code standard section 4) |
| DEEP_UI_A-02 | Low | sound | Low | no |
| DEEP_UI_A-03 | Low | sound | Low | no |
| DEEP_UI_A-04 | Low | sound | Low | no |
| DEEP_UI_A-05 | Low | sound | Low | yes (N7 reading) |
| DEEP_UI_A-06 | Medium | sound | Medium | yes (S2 stop contract) |
| DEEP_UI_A-07 | Medium | sound | Low | no |
| DEEP_UI_A-08 | Low | sound | Low | no |
| DEEP_UI_A-09 | Low | sound | Low | no |
| DEEP_UI_A-10 | Low | sound | Low | no |

Counts: 31 sound, 7 partly sound, 0 unsound, 0 unresolved.

## Findings

### SWEEP_1A-01 Seam arithmetic refusals become "does not fit", and a non-positive leading is raised to 1
- **Verdict:** sound.
- **Evidence:**
  - `Cursor::next` (`crates/text-seam/src/cursor.rs:18-25`) uses `.ok()?`. At `slot` L56-60, `None` means a room change.
  - L55 clamps the leading with `.max(1)`.
  - The clamp can be reached from a valid document. `valid_height` allows 25-250 % (`crates/document/src/publication.rs:130-132`), `valid_advance` allows 8-96 (`:127-129`), and a base leading may be 1 unit (`values.rs:159-161`). A line height below 100 % at a large size therefore drives `leading + extra` below 1.
- **Reach:** the clamp is live. The `.ok()?` part is harmless today: every term is non-negative, so only upward overflow happens, and an overflowing baseline is past any room.
- **Severity:** Low.
- **Fix (ruling first):** should a non-positive computed advance be refused, and under what fixed name, or is a floor intended?
  - Then in `slot`, replace `.max(1)` with a refusal (or keep the floor and write the rule into the comment).
  - Make `Cursor::next` return `Result<Length, Failure>` and compare with `room.height` explicitly.
  - Test: a seam case with leading 1 unit, size 609,600 and `LineHeight` 25. Today it composes at 1 unit; after the fix it gets the ruled refusal.
- **Duplicate of:** none (DEEP_UI_A's incidental note on L51).

### SWEEP_1A-02 Numbers refusals collapsed into `Range` at shape boundaries
- **Verdict:** partly sound. The cause is dropped, but no misleading diagnosis is shown:
  - `strip.rs:91-94` `grid` in `sweep` (L207-208) only converts values between two valid `Length`s, so it cannot fail there.
  - In `Obstacle::exclude` (`obstacle.rs:105-106`), `QueryError::Range` is documented as "A grid conversion ... exceeded its range" (`strip.rs:41`), which is the right meaning.
  - In `enclose_axis` (`transform.rs:174`), `mid_i` lies between two `i64`s, so `try_from` cannot fail.
  - The L166 `if let Ok` swallow is harmless: `outward` repeats `check` and rounds outward, so it fails whenever `nearest` failed for range.
- **Evidence:** as above. Also seen: `placement/src/lib.rs:159` maps every `QueryError` to `Failure::Clearance`.
- **Reach:** comment-level shape; only the cause name is lost.
- **Severity:** Low.
- **Fix:** small. In `enclose_axis`, match `Err(Failure::Uncertain)` explicitly and pass other errors on (`?`). Give `QueryError::Range` a `Number(Refusal)` partner only if a caller ever needs the cause; until then none needed.
- **Duplicate of:** none.

### SWEEP_1A-03 Unreachable states reported as `Failure::Range`
- **Verdict:** sound.
- **Evidence:** the following branches cannot be reached:
  - `bounds.rs:83`, after the `is_none()` return at L80.
  - `bounds.rs:114`: `Path::new` refuses an empty run (`path.rs:50-52`) and `Packed` comes only from a `Path`.
  - `exact.rs:59`: `level` comes from `enumerate`.
  - `grids.rs:151` and `:278`: both axes come from one `to_child`, and the origin variant follows `level.offset`.

  `grids.rs:84` and `:111` use `Refusal::WorkingFault` for the same impossible mismatch.
- **Reach:** latent. It would misdirect diagnosis only if a later change made one of these branches reachable.
- **Severity:** Low.
- **Fix:**
  - Owner ruling 2026-12-10 / cross-brief choice 5: a branch no input can reach returns `working_fault`. Use `Failure::Number(Refusal::WorkingFault)` at all five sites.
  - In `primitive`, use `let Some(matrix) = self.matrix else { return self.corners(..) }`.
  - No behavioural test can fail before. Add an X6 row instead: plant a variant swap in `GridVal::scale_into` and confirm `long_proof_x10_grid_nesting` refuses with `working_fault`.
- **Duplicate of:** none.

### SWEEP_1A-04 The dedicated-first room is patched into `slot` as special cases
- **Verdict:** sound.
- **Evidence:**
  - `cursor.rs:37-41` and `:43-45` hold the two branches. The live tree adds a third special case (`rules::forced`, L34-36).
  - The flag is a public `bool` mode setter (`flow.rs:185-190`; `placement/src/lib.rs:91`), which code standard section 3 forbids ("a public parameter that picks a mode is a named enum").
  - No test under `crates/*/tests` uses `dedicated_first`. Only desktop does (`desktop/src/editor.rs:71`, `editor/resize.rs:33`), and the gate does not run desktop.
- **Reach:** upkeep, plus a test gap.
- **Severity:** Low.
- **Fix:**
  - Replace the bool with an enum (for example `FirstRoom::Shared | Reserved`) on `Flow` and `Plan`.
  - Move the two checks into one helper returning the rooms a paragraph may use, and have `slot` loop over that range.
  - First add a seam case in `crates/text-seam/tests/flow/check.rs`: two paragraphs and three rooms with Reserved. Paragraph 1 starts in room 1, and paragraph 0 overflowing room 0 leaves a remainder. It must pass before and after.
- **Duplicate of:** none.

### SWEEP_1A-05 Identity `match` arm repeated in two loops
- **Verdict:** sound.
- **Evidence:** `cursor.rs:105-108` (`compose`) and `:571-574` (`recompose`) are the same up to the receiver.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** write `if layout.remainder.is_none() { layout.remainder = fill(..)?; }` at both sites, or put it in one helper both loops call. Existing seam cases and the desktop hot/cold comparison must stay green. No new test is needed (behaviour is unchanged).
- **Duplicate of:** none.

### SWEEP_1A-06 Two copies of the N7 working-limit walk
- **Verdict:** partly sound.
  - The duplication is real. `AxisStep::apply` / `GridVal::round_working` / `rounded_position` (`grids.rs:97-113`, `230-281`) re-implement `Walk::scale` / `walk` (`exact.rs:50-109`). Steps are recorded as `(usize, bool, Loss)` tuples, not as `Step`. N7 (ruled) says placement calls "that same walk".
  - The claim that the copies "already differ in direction policy" fails today. `place_across` has no direction and always rounds Nearest, and `side()` returns Nearest unchanged, so both copies agree for the one direction grids supports.
- **Evidence:** as above. `place_across` has no production caller (only shapes tests).
- **Reach:** latent: the copies will diverge at the next correction of the walk, or when child placement (step 9) needs Down/Up.
- **Severity:** Medium (a shape that makes a fault likely at the next change).
- **Fix:**
  - Make the exact walk run over `GridVal` (one `Walk` holding a direction). `exact::walk` becomes the units-only call, and `place_across_upright` calls the same `Walk` with Nearest.
  - Report working-limit steps with one type.
  - Test: a child-grid case through `place_across` that forces the working-limit fallback (ratios near 2^63, as in `wide_grid_crossing_rounds_only_at_destination`). Assert the same loss and level as `Chain::place` on the equivalent unit levels. It passes both before and after, and it guards the merge.
- **Duplicate of:** DEEP_UI_A incidental note on `grids.rs:164`.

### SWEEP_1A-07 Paragraph spacing written twice; composer does not follow the inspector
- **Verdict:** partly sound.
  - Sound: the rule has two encodings (`spacing.rs:49-53` versus `cursor.rs:18-25`), and nothing in composition produces `Boundary::KeepBefore`.
  - Unsound: "composition drops spacing after an obstructed strip". `Cursor::skip(baseline)` (`cursor.rs:437-445`) records a baseline that already includes `after + space_before` (L21-22). Clearing `after` stops the space being added twice; it is not lost.
  - Within ↔ after+before and Natural ↔ 0 (room change clears `after`, L56-60) agree with `spacing`.
- **Evidence:** callers of `spacing` are `door/src/story.rs:215-221` and tests only. No production code passes `KeepBefore`.
- **Reach:** comment and upkeep only. No wrong value is shown for the two boundaries composition uses.
- **Severity:** Low (filed Medium).
- **Fix (ruling first):** should a forced frame start (`rules::forced`) keep `space_before`, which is what `KeepBefore` describes?
  - If no, delete `KeepBefore`.
  - If yes, have the composer apply it.
  - Either way, factor `fn applied(after: Option<Length>, before: Length, boundary) -> Result<Length, Refusal>` and call it from both `spacing` and `Cursor::next`.
  - Test: a seam case comparing `spacing(.., Within).applied` with the baseline difference of two composed paragraphs.
- **Duplicate of:** none.

### SWEEP_1A-08 Re-derived child-grid factor and a repeated upright predicate
- **Verdict:** partly sound.
  - Sound: the predicate is duplicated (`grids.rs:174-176`, `transform.rs:93-95`).
  - Fails: the proposed fix, "use a public measure from numbers". `CHILD_STEPS_PER_UNIT` is private on purpose (`crates/numbers/src/grid.rs:28-30`: "a case that used it would agree with a build that had it wrong"), so deriving it through `to_child_steps` (`grids.rs:180`) fits Numbers' design.
- **Evidence:** as above.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:**
  - Add `pub(crate) fn is_upright(&self) -> bool` on `Level` and `GridLevel`, used by `Chain::new` and `place_across`.
  - Keep the factor derivation but bind it once with a comment giving the reason. Better still, fold it into the typed conversion of DEEP_UI_A-05.
  - No new test: existing shapes cases cover both callers.
- **Duplicate of:** none.

### SWEEP_1A-09 Pass-through wrapper, a function standing for a constant, a narrating comment
- **Verdict:** sound.
- **Evidence:**
  - `strip.rs:236-238` only forwards to `classify` (L240), its sole caller.
  - `interval.rs:299-301` is `fn remainder() -> Band` with constant literals (one use, L200).
  - `cursor.rs:144` restates L145-154.
- **Reach:** comment only / upkeep (code standard sections 8 and 9).
- **Severity:** Low.
- **Fix:**
  - Move the `classify` body into `Fill::classify`.
  - Make `const REMAINDER: Band = Band(-1e-28, 1e-28);` (shapes allows floats in `interval.rs`).
  - Replace the comment with the reason, or delete it.
  - No test (behaviour unchanged).
- **Duplicate of:** none.

### SWEEP_1A-10 Debug and test builds re-run the full check, so `check_delta` is never proved alone
- **Verdict:** sound.
- **Evidence:**
  - `cache.rs:88-91`: `#[cfg(any(test, debug_assertions))] flow.check(..)` follows `check_delta`.
  - Integration tests and desktop's dev profile keep debug assertions (`desktop/Cargo.toml:28-29` only sets `debug = 0`). So the desktop hot/cold comparisons (`desktop/src/book/regression.rs:373`, `desktop/src/editor/resize.rs:~380-415`) also run the full check, and no test can observe a gap in `check_delta`.
- **Reach:** test gap.
- **Severity:** Low. No wrong answer is shown: the reuse paths are compared against cold composes in desktop.
- **Fix:**
  - Under `debug_assertions`, run both checks and return a distinct failure when they disagree, so a weaker delta verdict is named rather than masked:
    ```rust
    let delta = flow.check_delta(..);
    #[cfg(debug_assertions)]
    if delta.is_ok() != flow.check(..).is_ok() {
        return Err(Failure::Invalid("delta check"));
    }
    delta?;
    ```
  - Add an X6 row: plant a wrong index shift in `rejoin` (`cursor.rs:546`) and confirm a seam cache case (see SWEEP_1A-12) fails with that name.
- **Duplicate of:** DEEP_UI_A-09 (same fault).

### SWEEP_1A-11 Assertions that cannot fail
- **Verdict:** sound. One detail of the reasoning is wrong: if `size` were `Err`, `rect` would carry the same `Err` and `assert_ne!` would fail. It cannot fail only because L81 already proves `size` is `Ok`.
- **Evidence:**
  - `crates/shapes/tests/cases/geometry.rs:86` compares Rectangle against Ellipse.
  - `crates/shapes/tests/internal/bend.rs:18` and `:20` use `.all()`, which is true on an empty `Vec`.
- **Reach:** test gap (X6: a test that cannot fail is removed).
- **Severity:** Low.
- **Fix:** delete L86. In `bend.rs`, bind `let events = project(curve, 12);`, assert `!events.is_empty()`, then the `all`. The new assertion fails if `visit` is planted to emit nothing.
- **Duplicate of:** none.

### SWEEP_1A-12 Cache reuse paths have no case in the gated tests
- **Verdict:** sound.
- **Evidence:**
  - No test under `crates/*/tests` builds a `Cache`.
  - The seam's test engine and the stand-in keep `cache_token` `None` (`flow.rs:126-128`), so Door's `place` / `trial_place` (`door/src/story.rs:266`, `:280`) never reuse.
  - The reuse paths are exercised only by desktop in-source tests: `desktop/src/book/regression.rs:373` (`incremental_matches_full_real_fonts`), `desktop/src/editor/resize.rs` and `desktop/src/editor/long.rs`. The xtask gate does not run them.
- **Reach:** test gap for live code that runs on every keystroke in desktop.
- **Severity:** Medium (a fault in `rejoin`/`refill` would surface as a refusal or a wrong layout, and only desktop could see it).
- **Fix:**
  - In `crates/text-seam/tests/flow/`, add a test engine with `cache_token` `Some`, and cases for:
    - inserting, deleting or editing a middle paragraph;
    - resizing one room;
    - an earlier remainder;
    - a mid-paragraph room end.
  - Each case compares `Cache::compose` rows and remainder with a cold `Flow::compose` plus `check`.
  - Today these paths have no gated test; the new cases must pass.
- **Duplicate of:** none.

### SWEEP_1A-13 The rotated/skewed branch of `place_across` is untested
- **Verdict:** sound.
- **Evidence:**
  - All five calls (`crates/shapes/tests/cases/placement.rs:293`, `:351`; `tests/cases/reverse.rs:60`, `:65`, `:68`) use angle 0 and skew 0, so they take `place_across_upright` (`grids.rs:174-179`).
  - Desktop has no call (grep).
  - The general branch is `grids.rs:180-218`.
- **Reach:** test gap for a function with no production caller.
- **Severity:** Low (filed Medium; latent until child placement uses it).
- **Fix:** add a case in `crates/shapes/tests/cases/placement.rs`. A level turned 30° crosses units → child, then child → units. Check it against an independently worked point (X7), and check that `child_levels` and the reported losses are right.
- **Duplicate of:** none (related to DEEP_UI_A-05, same branch).

### SWEEP_1A-14 Several shapes refusals are never asserted
- **Verdict:** sound.
- **Evidence:**
  - No test under `crates/*/tests`, `shapes/tests/internal` or `desktop/src` asserts `WrapError::Transform`, `WrapError::Intermediate` (`obstacle.rs:40-44`), the `QueryError::Range` from `sweep` (`strip.rs:211`) or the one from pad expansion (`obstacle.rs:103-108`).
  - The wrap helpers collapse setup errors into `Range` (`wrap.rs:6-8`, `:25`, `:199-208`).
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:** in `crates/shapes/tests/cases/wrap.rs`:
  - a chain whose ratios force a working-limit step, asserting `Obstacle::new(..) == Err(WrapError::Intermediate)`;
  - a strip and pad near ±(2^53-1), asserting `Err(QueryError::Range)` from `Strip::around`.
- **Duplicate of:** none.

### SWEEP_1A-15 Numbers used-by lists say "none yet" for items other crates call
- **Verdict:** sound.
- **Evidence:**
  - There are 69 "Used by: none yet." lines in `crates/numbers/src`. The checker H11 requires is not built: `xtask/src/maps.rs:6` says "used-by lists are true is not built yet".
  - The live uncommitted diff already corrects `Length::ZERO`, `plus`, `minus`, `scale` and `to_child_steps`. It does not correct `Length::new` (`length.rs:41`, still "`Length::plus`, `Length::minus`").
- **Corrected callers outside Numbers** (crate level, by name search; the owner writes the wording):
  - `Ratio::new`: Shapes, stand-in, Text Seam and desktop.
  - `Length::new`: Document, Placement, Record, Shapes, Text Seam, Window and desktop.
  - `Angle::quarter_turns`, `turn_lengths`, `turn_unrounded_lengths`, `turn_unrounded_child_steps`, `UnroundedLength::new` / `plus` / `scale` / `round`, `UnroundedChildSteps::*`, `scale_to_child_steps`, `scale_to_length`, `ChildSteps::new`, `ChildSteps::ZERO`, `Ratio::multiply` and `Ratio::turn_over`: Shapes.
  - `Rounded::lost`: Shapes.
  - `Rounded::cause`: Text Seam.
  - `Rounded::result`: Placement, Shapes, stand-in, Studio, Text Seam, Window and desktop.
  - `QuarterTurns::turn_child_steps`: no caller outside Numbers.
- **Reach:** comment only.
- **Severity:** Low by the brief's scale (filed Medium). It is high-value to the owner's study map and to B10a.
- **Fix:** correct the lists, never drop them. Build the H11 checker in `xtask/src/maps.rs` so the gate fails on a false list; its first run must flag these items.
- **Duplicate of:** none.

### SWEEP_1A-16 `Mutex` in a core crate without a ruling; poisoning swallowed
- **Verdict:** partly sound.
  - Sound: `cache.rs:3` and `:30` hold a `Mutex` in text-seam, which is core (`docs/BUILD_GUIDE.md` section 9: "the rows from Numbers to the door"). Code standard section 4 forbids that without a ruling, and the 2026-12-15 ruling covers only Door's `OnceLock`.
  - Fails: the poisoning harm. The lock is held only for an `Option<Arc>` clone (L65-69) or one store (L111-114). Neither can panic midway, so a recovered snapshot is always whole.
- **Evidence:** as above.
- **Reach:** a rule departure that is live today.
- **Severity:** Medium (see DEEP_UI_A-01).
- **Fix (ruling first):** same as DEEP_UI_A-01. Once ruled, the `PoisonError::into_inner` recovery can stay with a one-line reason.
- **Duplicate of:** DEEP_UI_A-01.

### SWEEP_1A-17 Several error enums per crate, no fixed names, string-carrying variant
- **Verdict:** sound.
- **Evidence:**
  - Text-seam has `Error` (`lib.rs:17`), `SpacingError` (`spacing.rs:64`), `BreakError` (`breaks.rs:9`) and `Failure` (`flow.rs:31`).
  - Shapes has `Refusal` (`lib.rs:18`), `Failure` (`transform.rs:36`), `QueryError` (`strip.rs:34`) and `WrapError` (`obstacle.rs:11`).
  - None has a `name()`.
  - `Failure::Invalid(&'static str)` carries 16 distinct strings in cursor.rs and rules.rs.
- **Reach:** upkeep and diagnosis.
- **Severity:** Low (filed Medium; no wrong behaviour).
- **Fix (ruling first):** H7 is "proposed", and fixed refusal names are a published surface (code standard section 9). Rule whether H7 binds shapes and text-seam now, and approve the names.
  - Then convert `Invalid(&str)` into named variants, each with `fn name()`.
  - Merge only where callers do not need the split.
  - Test: one case per variant asserting its fixed name, as `crates/numbers/tests/cases/refusal_cases.rs` does.
- **Duplicate of:** none.

### SWEEP_1A-18 Unit tests compiled into source files; cases that cite no rule
- **Verdict:** sound.
- **Evidence:**
  - `#[cfg(test)] #[path = "../tests/internal/..."]` appears at `bend.rs:105`, `bounds.rs:214`, `interval.rs:304` and `:308` (test-only `src/strict_bits.rs`), `obstacle.rs:169` and `strip.rs:271`.
  - The same pattern is in `door/src/{lib.rs:305, evidence.rs:190, trial.rs:212}`, `record/src/{lib.rs:53, append_io.rs:384, session.rs:295}`.
  - Most shapes case names cite no rule (for example `geometry.rs:15`, `:33`, `:52`).
- **Reach:** upkeep (code standard section 7, X3, X4).
- **Severity:** Low.
- **Fix (ruling first):** the pattern is repo-wide and looks deliberate, used to reach private items. Ask the owner to rule either an exception in code standard section 7 or a move to `pub(crate)` seams tested from the one program.
  - Separately, add the rule tag to each shapes case name or its leading comment.
- **Duplicate of:** DEEP_UI_A incidental note.

### SWEEP_1A-19 Text-seam root lacks the float lint and re-exports `Length`
- **Verdict:** sound. The gap is wider than reported: document, record, placement, door, stand-in and studio also lack `#![deny(clippy::float_arithmetic)]`. Only numbers and shapes carry it, and the workspace list (root `Cargo.toml`, `[workspace.lints.clippy]`) does not set it.
- **Evidence:**
  - `crates/text-seam/src/lib.rs:3-11`.
  - Importers of `verity_text_seam::Length`: `crates/stand-in/src/lib.rs:12`, `crates/placement/tests/cases.rs:8`, `crates/stand-in/tests/cases.rs:8`, `crates/text-seam/tests/cases.rs:8`.
- **Reach:** latent. A double added to any of these crates would pass the gate, against H3.
- **Severity:** Low.
- **Fix:**
  - Add `#![deny(clippy::float_arithmetic)]` to every core crate except shapes' allowed modules, or add it to the workspace list and allow it in shapes' `interval.rs` and in the text engine.
  - Remove `pub use ...Length` from text-seam and import it from `verity_numbers::length` at the four sites.
  - Test: an X6 row. Plant `let _x = 1.0_f64 * 2.0;` in text-seam and confirm the Full gate fails.
- **Duplicate of:** none.

### SWEEP_1A-20 `cursor.rs` over 400 lines, with imports midway
- **Verdict:** sound.
- **Evidence:** the file is now 609 lines. There is a second `use` block at `cursor.rs:477-482` and three `impl Cursor` blocks (L17, L83, L436).
- **Reach:** upkeep (H9, code standard section 7).
- **Severity:** Low.
- **Fix:** the live tree has begun splitting (`cursor/rules.rs`).
  - Move the reuse paths (`compose_incremental`, `resume`, `resize`, `rejoin`, `recompose`, `refill`) to `cursor/reuse.rs`.
  - Move verification (`check`, `check_delta`, `check_slice`, `validate`, `ordered`, `verify_*`, `equal_remainder`) to `cursor/replay.rs`.
  - Put the imports at the top.
  - Behaviour is unchanged, so the existing seam and desktop cases are the test.
- **Duplicate of:** DEEP_UI_A-02.

### SWEEP_1B-01 Test helpers turn failure into a plausible fallback
- **Verdict:** sound (latent).
- **Evidence:** fallbacks to `low`, a fallback item, `index` or `0` at:
  - `crates/numbers/tests/cases/seeded.rs:30-39` (`within(5, 4)` gives width 0, `checked_rem` gives `None`, so it returns 5);
  - `fault_draws.rs:111-117`;
  - `repeat_cases.rs:56-57`;
  - `placement_cases.rs:110`.
- **Reach:** latent: the current fixtures are in bounds.
- **Severity:** Low.
- **Fix:** the workspace denies `expect_used`, so the audit's `expect(..)` suggestion fails the lint.
  - Make `within` return `Option<i64>` and have callers push a named failure through the file's `expect`/`finish`.
  - Make `pick` take a non-empty slice type or return `Option`.
  - Test: a support case `within(5, 4) == None`, which fails before the change.
- **Duplicate of:** none.

### SWEEP_1B-02 Source walk drops unreadable entries silently
- **Verdict:** sound.
- **Evidence:** `crates/numbers/tests/cases/no_double_cases.rs:41` uses `entries.flatten()`, while the folder-level (L31-39) and file-level (L46-50) errors are recorded. `interface_cases.rs:200` and `trait_cases.rs:98` reuse the walk.
- **Reach:** latent: a weaker H3/X8 scan.
- **Severity:** Low.
- **Fix:** iterate `for entry in entries` and `match` on it, pushing `"H3 Gen 6 {folder} entry could not be read: {error}"` on `Err`. No practical failing test exists; review only.
- **Duplicate of:** none.

### SWEEP_1B-03 Case writer's own overflow reported as `NotFinite`
- **Verdict:** sound (latent).
- **Evidence:** in `crates/numbers/tests/cases/rounding_cases.rs:74-82`, `None` from `times` becomes `refused(Refusal::NotFinite)`.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** return a sentinel `Err((Refusal::WorkingFault, "case writer's working failed"))`, or push a failure, so the comparison can never match a real library refusal. No case reaches it today; review only.
- **Duplicate of:** none.

### SWEEP_1B-04 Duplicate helpers and name tables in test code
- **Verdict:** sound.
- **Evidence:**
  - `crates/numbers/tests/cases/interface_scan.rs:222-227` (closure) duplicates `:236-241` (fn).
  - The cause names are spelled in `rounding_cases.rs:230-243` and again in `general_cases.rs:245-253` (`published_name_of`).
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** use `.find(|word| is_name(word))`. Move `published_name_of` to `support.rs` beside `published_name` and drive `cause_name_cases` from it (see SWEEP_1B-07).
- **Duplicate of:** overlaps SWEEP_1B-07 (same fix).

### SWEEP_1B-05 Two-level tally treats "both missing" as agreement
- **Verdict:** sound (latent).
- **Evidence:** `crates/numbers/tests/cases/placement_cases.rs:190-203` compares `part` (`.ok()`, L235) with `worked`, and `None == None` records nothing. The case name at L297 claims "no step refused".
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** in `two_levels`, push a difference whenever `two_levels(..)` is `Err`, whatever `worked` is. No current fixture triggers it.
- **Duplicate of:** none.

### SWEEP_1B-06 Built-case parser silently reshapes unreadable cases
- **Verdict:** sound.
- **Evidence:**
  - `crates/numbers/tests/cases/build_cases.rs:39-44` (`filter_map` drops non-parsing words).
  - `:143-147` routes any two-number case to plus/minus.
  - `:319` uses `as_chunks().0`, which drops an odd word.
  - A misread mostly produces a mismatch ("nothing, as it cannot be read", L30). A silent misroute that still matches the expected answer is possible but unlikely.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:**
  - `numbers` returns `None` if any digit-bearing word fails to parse.
  - `walk_case` returns `None` on an odd remainder.
  - `count_case` checks for "plus" or "minus" before routing.
  - Test: a parser case with `99999999999999999999 units` expecting "cannot be read".
- **Duplicate of:** none.

### SWEEP_1B-07 Published cause name `line_place` never asserted
- **Verdict:** partly sound.
  - Fails: "no case would fail if that name were wrong". `crates/stand-in/tests/cases.rs:262` asserts `s.advance.cause().name() == "line_place"`, and the gate runs the stand-in tests.
  - Holds: Numbers' own name case (`rounding_cases.rs:229-249`) covers 4 of 5 causes and is not driven by `CAUSES` (`general_cases.rs:26`), so a sixth cause would escape it. H14 keeps Numbers' tests self-contained, so Numbers should prove its own published names.
- **Evidence:** as above.
- **Reach:** test gap inside Numbers only.
- **Severity:** Low (filed Medium).
- **Fix:** rewrite `cause_name_cases` to iterate `CAUSES` and compare `cause.name()` with the exhaustive `published_name_of`, moved to `support.rs`. The new `line_place` row fails if the name changes.
- **Duplicate of:** overlaps SWEEP_1B-04.

### SWEEP_1B-08 Two test files drift from the program's conventions
- **Verdict:** partly sound.
  - Holds: `numeric_boundary_cases.rs:68` returns `Result<(), Refusal>`, so its `?` setup aborts with a bare refusal. `fault_cases.rs:66` uses `assert_eq!`.
  - Fails: the case names do cite rules ("Chi 10", "Chi 11", L79-95, which are brief rules), and the `assert_eq!` message names "Gen 4 C16". X4 is met.
- **Evidence:** as above.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** build setup values with checked steps that push named failures (or `let Ok(..) else { failures.push(..) }`), and route the order check through `expect`/`finish`. No behaviour change.
- **Duplicate of:** none.

### DEEP_UI_A-01 Composition cache is hidden `Mutex` state behind `&self`, with a hand-kept key
- **Verdict:** sound.
- **Evidence:**
  - `crates/text-seam/src/cache.rs:30` holds the state. `compose(&self)` reads it at L65-69 and writes it at L111-114.
  - Door reaches it from `&self` `place` and `trial_place` (`door/src/story.rs:259-282`), which share one slot.
  - The key is eight conjuncts in `compatible` (L126-145). The live diff had to add `!constrained(..)` (L143-144) for paragraph rules, which shows that each new input must be remembered by hand.
  - I found no stale path today.
- **Reach:** live rule departure; the stale-key risk is latent.
- **Severity:** Medium.
- **Fix (ruling first):** interior mutability in core (code standard section 4). If the owner allows it, word the conditions like the OnceLock ruling: the cache must not change any answer, and every answer is checked.
  - Then build the key from one struct by destructuring `Flow` (`let Flow { draft, rooms, dedicated_first, direction, clearance } = flow;`), so that a new `Flow` field fails to compile until it is keyed.
  - Optionally give current and trial their own slots.
  - Test: a seam case that changes only a style and only `dedicated`, and asserts a recompose (rows differ from the cached answer).
- **Duplicate of:** SWEEP_1A-16.

### DEEP_UI_A-02 `cursor.rs` holds four jobs
- **Verdict:** sound.
- **Evidence:** as in SWEEP_1A-20.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** as SWEEP_1A-20.
- **Duplicate of:** SWEEP_1A-20.

### DEEP_UI_A-03 Obstructed cached placement re-sweeps every obstacle for every line
- **Verdict:** sound.
- **Evidence:**
  - `cache.rs:88-94`: when the plan is not `unobstructed()`, the full `check` always runs, even after `compose_incremental`.
  - `check_slice` calls `slot` per row (`cursor.rs:294`), which calls `available`, then `clear` (L460), then `Strip::around` (`placement/src/lib.rs:159`), then a per-obstacle sweep of every edge (`obstacle.rs:115-122`).
- **Reach:** live cost. It is bounded, and equals a cold compose's clearance work.
- **Severity:** Low.
- **Fix:** smallest first: keep per-ring vertical spans in `Obstacle` so `exclude` skips rings that miss the strip (`obstacle.rs:115` culls only whole objects). Extending `check_delta` to obstructed plans needs the geometry token equal and is a larger change. Test: none for correctness. Add a timing row only if B4 measurement wants one.
- **Duplicate of:** none.

### DEEP_UI_A-04 Byte offset passed where `Question::band` takes a line index
- **Verdict:** sound.
- **Evidence:** `cursor.rs:455` passes `byte` to `band(.., line: usize)` (`lib.rs:87-92`), which tests only `line == 0`.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** change the parameter to an enum, for example `LineStart::First | Continuation`. At `cursor.rs:455`, pass `if byte == 0 { First } else { Continuation }`. Update `crates/text-seam/tests/cases.rs:68-102` and `:298`. The existing band cases are the test.
- **Duplicate of:** none.

### DEEP_UI_A-05 The general branch of `place_across` carries child-step counts as `Length`
- **Verdict:** sound.
- **Evidence:**
  - `grids.rs:25-30` uses `Length::new(x.count())`, and `:199-207` uses `ChildSteps::new(walk.point.x.count())`.
  - The ranges coincide (`child_steps.rs:18-19`). The reachable symptom is that an out-of-range child result is refused as `length_range` (from the interval rounding), not as `child_step_range`.
- **Reach:** latent (the function has no production caller).
- **Severity:** Low.
- **Fix (ruling first):** does N7's "never mixed with a length" admit a 1:1 relabel inside shape work's general walk? If not, one named private conversion (`fn as_count_grid`) should map the destination refusal to `ChildStepRange` when the last level is child. Test: a turned level with a child destination near 2^53, expecting `child_step_range`.
- **Duplicate of:** none (same branch as SWEEP_1A-13).

### DEEP_UI_A-06 The stop contract cannot express a right-to-left line
- **Verdict:** sound.
- **Evidence:**
  - `validate` requires the first stop at advance 0 (`cursor.rs:382`), and `ordered` requires the advance never to decrease (`:421-427`).
  - `Stop.advance` is "Relative to the band's left edge" (`flow.rs:76`), and `Placed::project` adds it from band left (`placement/src/placed.rs:122-130`).
  - So physical RTL advances are refused, and logical advances mirror every caret.
  - Both engines refuse RTL (`stand-in/src/lib.rs:24`; `desktop/src/font/composition.rs:181`). The only RTL tests use the single character "a" (`tests/flow/check.rs:318-338`).
- **Reach:** latent, until an RTL engine (S8 and S10).
- **Severity:** Medium (a shape that guarantees a fault at that change).
- **Fix (ruling first):** S2's answer contract. Recommended: advances from the logical start, with `project`/`nearest` mirroring by `Plan.direction` (x = band.right − offset − advance). Test: a two-character RTL seam case with an RTL test engine, asserting byte 0's caret lies right of byte 1's. It cannot pass today.
- **Duplicate of:** none.

### DEEP_UI_A-07 Stand-in ignores per-character size and tracking instead of refusing them
- **Verdict:** sound.
- **Evidence:**
  - `crates/stand-in/src/lib.rs:23-36` never reads `paragraph().ink()`, and `break_line` uses `f.size` only (L49-50).
  - `Ink.size` and `Ink.tracking` exist (`document/src/story.rs:101-108`) and can be set with `Action::Ink` (`actions.rs:124`).
  - The engine contract says `supports` validates the whole paragraph (`flow.rs:131-134`).
  - The stand-in is used only by tests (dev-dependency of door and placement) and by the window crate (`crates/window/src/lib.rs:61`). Desktop uses its own `Fonts`.
- **Reach:** live in test and trial answers.
- **Severity:** Low (filed Medium; no product path draws with it).
- **Fix:** in `StandIn::supports`, refuse when any `Ink` has `size != 0` or `tracking != 0` (`Failure::Unsupported("character size")`). Test in `crates/stand-in/tests/cases.rs`: a draft with `Action::Ink(0, 0, 3, Ink { size: 48, .. })` expects `Unsupported`. It fails today.
- **Duplicate of:** none.

### DEEP_UI_A-08 Strip-skip budget counts over the whole story
- **Verdict:** sound.
- **Evidence:**
  - `Cursor::skip` (`cursor.rs:437-445`) only increments `skipped`. `advance` (L84-87) and room changes never reset it.
  - `resume` (L176-188) and the new `rules::retry` (`cursor/rules.rs:128-131`) start at 0, so a balanced `Flow::compose` can return rows whose own `check` replay counts more skips.
  - `SearchLimit` is documented as one search (`flow.rs:36-37`).
- **Reach:** live for long obstructed stories: about 65,536 blocked strips in total, for example a book with an obstacle blocking about 20 lines on each of 3,300 pages.
- **Severity:** Low (bounded; recoverable by splitting the story).
- **Fix:** reset `skipped` to 0 in `Cursor::advance`, so the budget bounds one search, as documented; compose and replay then count alike. Test: a seam case with two rooms, each needing 40,000 skips, composes. The existing single-search case at `tests/flow/check.rs:298-312` still fails at 65,537.
- **Duplicate of:** none.

### DEEP_UI_A-09 Release builds verify only the changed span
- **Verdict:** sound.
- **Evidence:**
  - `cache.rs:88-91`.
  - `check_delta`'s `same` (`cursor.rs:239-244`) trusts rows by `Arc<Run>`, start, slot and offset, without checking that the row's paragraph is unchanged.
  - The reuse paths only reuse `ptr_eq` paragraphs (L128-140), so no wrong row is shown.
- **Reach:** test gap / verifier shape.
- **Severity:** Low.
- **Fix:** as SWEEP_1A-10. In addition, pass the previous draft into `check_delta` and require `Arc::ptr_eq` of `prev.paragraphs()[row.start.0]` and `new.paragraphs()[row.start.0]` for trusted rows.
- **Duplicate of:** SWEEP_1A-10.

### DEEP_UI_A-10 Justified right-to-left lines placed flush left
- **Verdict:** sound.
- **Evidence:** `cursor.rs:502-510` puts `(Alignment::Justified, _)` with LTR Start at 0/1. `verify_alignment` (L520-525) enforces the same table. There is no Justified case in `tests/flow/check.rs:318-324`.
- **Reach:** latent (no engine supports RTL with justify).
- **Severity:** Low.
- **Fix:** move `Justified` into the Start arms: `(Start | Justified, RightToLeft) => 1/1` and `(Start | Justified, LeftToRight) => 0/1`. Test: add `(Alignment::Justified, Direction::RightToLeft, 88)` to `alignment_offsets_are_checked_in_both_directions`. It fails today, giving 0.
- **Duplicate of:** none.

## New faults noticed in passing

### NEW-01-1 Float lint missing on most core crates
- **Verdict:** sound.
- **Evidence:** only `crates/numbers/src/lib.rs:23` and `crates/shapes/src/lib.rs:6` carry `#![deny(clippy::float_arithmetic)]`. Document, record, placement, door, stand-in and studio do not, and the workspace list does not set it.
- **Reach:** latent breach of H3.
- **Severity:** Low.
- **Fix:** as SWEEP_1A-19.
- **Duplicate of:** extends SWEEP_1A-19.

### NEW-01-2 `dedicated_first` has no gated test
- **Verdict:** sound.
- **Evidence:** no file under `crates/*/tests` calls `dedicated_first`. Only `desktop/src/editor.rs:71` and `desktop/src/editor/resize.rs:33` do.
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:** the seam case in SWEEP_1A-04.
- **Duplicate of:** part of SWEEP_1A-04.
