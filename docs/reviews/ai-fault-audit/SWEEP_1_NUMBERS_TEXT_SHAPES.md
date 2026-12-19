# SWEEP_1_NUMBERS_TEXT_SHAPES: Stage 1 broad sweep, slice 1: numbers, text-seam, shapes

**Index written by the lead. Everything below the index is the part reports, joined unchanged.**

Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available to this session. By the owner's decision of 2026-12-18 every part below was run by an Opus worker at medium effort as a substitute. Each worker reported itself as Opus 5.5 (`claude-opus-5-5`). These are not Sonnet results.

Each part was one fresh worker (agent type `general-purpose`, model `opus`, effort `medium`) that saw only its brief and its own files. The parts ran side by side and none saw another's report. The findings below are as filed; the verdicts on the Medium findings are in `VERIFIED_FINDINGS.md`. Low findings were not checked.

| Part | Read in full | High | Medium | Low |
|---|---|---|---|---|
| `SWEEP_1A` | `crates/numbers/src`, all of `crates/text-seam` and `crates/shapes` | 0 | 8 | 12 |
| `SWEEP_1B` | `crates/numbers/tests` | 0 | 1 | 7 |
| **Slice total** | | 0 | 9 | 19 |

---

<!-- part SWEEP_1A begins, unchanged -->

# SWEEP_1A: Stage 1 broad sweep, slice 1 part 1A (numbers, text-seam, shapes)

## Run record

| Field | Value |
|---|---|
| Stage | Stage 1, broad sweep (clarity-reader posture) |
| Slice | 1A: `crates/numbers/src`, all of `crates/text-seam` and `crates/shapes` (source and tests), as listed in `/tmp/audit_work/slices/SWEEP_1A.txt` |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| Model self-reported | Opus 5.5, model ID `claude-opus-5-5` (as stated in my own system prompt) |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result. |

## Files inspected

**Read in full** (all 52 assigned files, each opened with the file-reading tool from first to last line):

- `crates/numbers/Cargo.toml`
- `crates/numbers/src/angle.rs`
- `crates/numbers/src/bits.rs`
- `crates/numbers/src/child_steps.rs`
- `crates/numbers/src/decimal.rs`
- `crates/numbers/src/double.rs`
- `crates/numbers/src/fraction.rs`
- `crates/numbers/src/grid.rs`
- `crates/numbers/src/length.rs`
- `crates/numbers/src/lib.rs`
- `crates/numbers/src/measure.rs`
- `crates/numbers/src/quarter_turn.rs`
- `crates/numbers/src/ratio.rs`
- `crates/numbers/src/refusal.rs`
- `crates/numbers/src/rounding.rs`
- `crates/numbers/src/skew.rs`
- `crates/numbers/src/unrounded.rs`
- `crates/numbers/src/working.rs`
- `crates/shapes/Cargo.toml`
- `crates/shapes/src/bend.rs`
- `crates/shapes/src/bounds.rs`
- `crates/shapes/src/compact.rs`
- `crates/shapes/src/exact.rs`
- `crates/shapes/src/grids.rs`
- `crates/shapes/src/interval.rs`
- `crates/shapes/src/lib.rs`
- `crates/shapes/src/obstacle.rs`
- `crates/shapes/src/path.rs`
- `crates/shapes/src/point.rs`
- `crates/shapes/src/strict_bits.rs`
- `crates/shapes/src/strip.rs`
- `crates/shapes/src/transform.rs`
- `crates/shapes/tests/cases.rs`
- `crates/shapes/tests/cases/geometry.rs`
- `crates/shapes/tests/cases/paths.rs`
- `crates/shapes/tests/cases/placement.rs`
- `crates/shapes/tests/cases/reverse.rs`
- `crates/shapes/tests/cases/wrap.rs`
- `crates/shapes/tests/internal/bend.rs`
- `crates/shapes/tests/internal/bounds.rs`
- `crates/shapes/tests/internal/disjoint.rs`
- `crates/shapes/tests/internal/interval.rs`
- `crates/shapes/tests/internal/winding.rs`
- `crates/text-seam/Cargo.toml`
- `crates/text-seam/src/breaks.rs`
- `crates/text-seam/src/cache.rs`
- `crates/text-seam/src/cursor.rs`
- `crates/text-seam/src/flow.rs`
- `crates/text-seam/src/lib.rs`
- `crates/text-seam/src/spacing.rs`
- `crates/text-seam/tests/cases.rs`
- `crates/text-seam/tests/flow/check.rs`

**Read in part:** none.

**Assigned but not read:** none.

**Other files opened for reference** (read in full unless a range is given):

- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_1A.txt`
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (full)
- `docs/CODE_STANDARD.md` (full)
- `maps/ARCHITECTURE.md` (full)
- `docs/BUILD_GUIDE.md`: lines 217-346 (sections 4 to 6), 506-540 (section 11), 746-816 (sections 19 and 20); plus a heading list and a `grep` for "core" (line 142 defines the core as "the parts from Numbers to the door")
- `Cargo.toml` (root): the `[workspace.lints]` tables only
- `crates/document/src/story.rs` lines 159-171 (via `grep -A12` for `fn guide_height`)
- `crates/document/src/values.rs` lines 150-180 (format validation)
- `desktop/src/font/composition.rs` lines 160-175 (the `cache_token` of the desktop engine)
- Searches (read-only `grep`/`ls`) across `crates/`, `desktop/`, `xtask/` and `docs/`, quoted in the findings where they matter.

## Findings

### A1 Silent fallbacks and swallowed errors

### [SWEEP_1A-01] Baseline arithmetic refusals become "does not fit", and a non-positive leading is silently raised to one unit
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L17-L24` (`Cursor::next`), with `crates/text-seam/src/cursor.rs:L47-L57` (`slot`)
- **What the code does:** `Cursor::next` adds the previous baseline, the leading, the paragraph's space after and space before with `Length::plus(...).ok()?` (L19, L21), so a `length_range` refusal becomes `None`. In `slot`, `None` is read the same way as "baseline below the room" (L52 `filter(|&y| y <= room.height)`), and the cursor moves on to the next room (L53-L56). Separately, the computed leading is `Length::new(leading.count().saturating_add(extra).max(1))?` (L51), so a leading that the guide-height adjustment drives to zero or below is replaced by 1 unit with no refusal and no trace.
- **Why it is a fault / suboptimal:** A numbers refusal is turned into a layout decision (skip to the next room, eventually a remainder) instead of the `Failure::Number` that the rest of the file returns for the same arithmetic. For upward overflow the decision happens to match (an overflowing baseline is past any room), which is why this is Low; but the equivalence is an unstated coincidence. The `.max(1)` clamp is a made-up value: it stores a line advance of 1/50,800 pt for a paragraph whose line-height percentage is below 100, and neither the replay check nor the caller can tell that a clamp happened.
- **Human-idiomatic alternative:** Propagate the refusal from `Cursor::next` as a `Result`, and treat "past the room" as the one reason to change rooms. Make a non-positive computed leading a named refusal, or document the floor as a rule where it is ruled.
- **Verification hint:** Read `cursor.rs` L19-L21 and L51; confirm no other path in `slot` maps a `Refusal` to a room change; check `Paragraph::guide_height` (`crates/document/src/story.rs:L159-L163`) for a height percentage below 100 giving a negative `extra`.

### [SWEEP_1A-02] Numbers refusals are replaced by a generic "Range" at several shape boundaries
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/shapes/src/strip.rs:L91-L94` (`grid`)
- **What the code does:** `grid` maps both the `i64` conversion failure and the numbers `Length::new` refusal to `QueryError::Range` with `map_err(|_| QueryError::Range)`. The same habit appears in `crates/shapes/src/transform.rs:L174` (`enclose_axis`: `map_err(|_| Failure::Range)`), and `crates/shapes/src/transform.rs:L166` (`enclose_axis`: `if let Ok(pt) = band.nearest(origin)` drops whatever error `nearest` gave before retrying with `outward`). 3 locations.
- **Why it is a fault / suboptimal:** `Failure` already has `Number(Refusal)` to carry the numbers cause, but these paths throw the cause away, so a caller sees "the intermediate enclosure left the supported range" for a plain `length_range`. The cost is diagnosis, not a wrong stored value.
- **Human-idiomatic alternative:** Carry the numbers refusal through (`QueryError` could hold it as `Failure` does), and in `enclose_axis` branch only on `Failure::Uncertain`.
- **Verification hint:** Check that `QueryError` has no variant carrying a `Refusal` (`strip.rs:L34-L43`), and that `enclose_axis` would return `Ok` on its first branch for any `Ok`, while any `Err` (not only `Uncertain`) falls through.

### A2 Redundant defensive checks

### [SWEEP_1A-03] Unreachable states are reported as the user-facing `Failure::Range`
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/shapes/src/bounds.rs:L80-L83` (`Chain::primitive`)
- **What the code does:** After `if self.matrix.is_none() || ... { return ...; }`, the next line re-checks `self.matrix.ok_or(Failure::Range)?`. The same shape: `bounds.rs:L113-L114` (`Chain::path`: `cover.ok_or(Failure::Range)` although `Path::new` refuses an empty path, `path.rs:L51-L53`, so a turned chain always fills `cover`); `exact.rs:L59` (`Walk::scale`: `self.levels.get(level..)` where `level` comes from `enumerate()` over the same slice); `grids.rs:L151` and `grids.rs:L278` (grid mismatch arms that the loop's own origin bookkeeping rules out). In the same file the matching mismatch in `GridVal::plus_origin` and `round_working` (`grids.rs:L84`, `L111`) returns `Refusal::WorkingFault` instead. 5 locations at `Range`.
- **Why it is a fault / suboptimal:** Each check guards a state the code already excludes, and names it with a refusal that tells the user the working range was exceeded. If a later change makes one reachable, the report will misdirect the search; the file also uses two different names for the same impossible grid mismatch.
- **Human-idiomatic alternative:** Bind the matrix once (`let Some(matrix) = self.matrix else { return self.corners(...) }`), iterate the levels by slice pattern instead of `get(level..)`, and keep one internal-fault variant for the cases that cannot happen.
- **Verification hint:** For each location, trace the guard above it; confirm `grids.rs` uses `WorkingFault` at L84/L111 and `Range` at L151/L278 for the same mismatch.

### A3 Additive patching over reshaping

### [SWEEP_1A-04] The "dedicated first room" mode is patched into `slot` as two boolean special cases
- **Category:** A3
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L33-L41` (`slot`)
- **What the code does:** `slot` begins with `if flow.dedicated_first && index > 0 && cursor.room == 0 { cursor.room = 1; ... }` and, inside the room loop, `if flow.dedicated_first && index == 0 && cursor.room > 0 { return Ok(None); }`. The flag is set by `Flow::dedicated_first(enabled: bool)` (`flow.rs:L183-L188`, documented "in this prototype") and is also compared in the cache (`cache.rs:L138`).
- **Why it is a fault / suboptimal:** The room assignment rule is expressed as two exceptions inside the general strip search instead of as data (which paragraphs may use which rooms). Every later room rule will need another branch here and a matching branch in the replay, which shares this function.
- **Human-idiomatic alternative:** Give each paragraph a permitted room range computed once from the flow, and let the loop run over that range.
- **Verification hint:** Read L33-L41; confirm the flag is a bool mode parameter on a public builder (`flow.rs:L185`).

### A4 Awkward loops and state flags

### [SWEEP_1A-05] `remainder = match remainder { Some(p) => Some(p), None => fill(..)? }` repeated
- **Category:** A4
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L101-L104` (`Flow::compose`) and `crates/text-seam/src/cursor.rs:L563-L566` (`recompose`)
- **What the code does:** Both loops rewrite `layout.remainder` with a `match` whose `Some` arm returns the value unchanged, so the effect is "fill only while nothing is left over".
- **Why it is a fault / suboptimal:** The intent ("after the first overflow, only check support") is hidden in an identity arm, and the two copies must stay in step.
- **Human-idiomatic alternative:** `if layout.remainder.is_none() { layout.remainder = fill(...)?; }`, written once in a helper both loops call.
- **Verification hint:** Compare the two blocks; they are textually the same apart from the receiver.

### A5 Re-invented helpers and copy-pasted blocks

### [SWEEP_1A-06] Two copies of the working-limit walk fallback (N7) with different rounding policies
- **Category:** A5
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/shapes/src/grids.rs:L230-L250` (`AxisStep::apply`), duplicating `crates/shapes/src/exact.rs:L50-L77` (`Walk::scale`)
- **What the code does:** Both functions try `plus(origin)` then `scale(ratio)`, catch `Refusal::UnroundedRange`, round with `Cause::WorkingLimit`, record the step and re-scale. `Walk::scale` picks the rounding direction with `side(...)` so a down or up walk stays a bound (`exact.rs:L60`); `GridVal::round_working` hard-codes `Direction::Nearest` (`grids.rs:L98-L101`). The final rounding is also written twice (`exact.rs:L98-L103` and `grids.rs:L252-L281`), and the steps are recorded as `Step { level, vertical, rounding }` in one and as `(usize, bool, Loss)` tuples in the other (`grids.rs:L51`, `L136`).
- **Why it is a fault / suboptimal:** Build guide N7 says shape work builds "the exact walk" and placement "calls that same walk". Here the upright mixed-grid path has its own copy. Any correction to the ruled fallback (the direction rule, the losses handed on, the origin added after rounding) has to be made twice, and the copies already differ in direction policy and in what they report.
- **Human-idiomatic alternative:** One walk over an axis value that knows its grid (`GridVal`), used by both `exact::walk` and `place_across_upright`, taking the direction as a parameter.
- **Verification hint:** Diff the two match blocks; confirm `round_working` never consults the requested direction; confirm `place_across` has no direction parameter (`grids.rs:L167`) while `exact::walk` does (`exact.rs:L80`).

### [SWEEP_1A-07] The paragraph-spacing rule is written twice, and the composer does not follow the inspector's version
- **Category:** A5
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/text-seam/src/spacing.rs:L34-L59` (`spacing`), against `crates/text-seam/src/cursor.rs:L17-L24` (`Cursor::next`)
- **What the code does:** `spacing` reports the "applied" space between paragraphs as `after + before` for `Boundary::Within`, `before` for `Boundary::KeepBefore`, and zero for `Natural` (L49-L53). The composer computes its own spacing in `Cursor::next`: it adds `after + space_before` only while `cursor.after` is `Some`, which is set at a paragraph end (`cursor.rs:L80-L83`) and cleared on a room change (L53-L56) and on every skipped strip (`Cursor::skip`, L435). Nothing in the composer represents `KeepBefore`. `spacing` is exposed to Door's inspectors (`crates/door/src/story.rs:L214-L219`).
- **Why it is a fault / suboptimal:** Two encodings of one rule, with no shared code, already disagree: the inspector can report `KeepBefore` spacing that composition never applies, and composition drops spacing after an obstructed strip, which the inspector cannot express. A spacing review shown to the user can then differ from the placed lines.
- **Human-idiomatic alternative:** One function that decides the applied space from (previous end, boundary kind), called by both the composer and the inspector.
- **Verification hint:** Search `crates/text-seam/src/cursor.rs` for `KeepBefore` or `spacing(` (none); trace a paragraph end followed by a skipped strip through `Cursor::skip` to see `after` cleared.

### [SWEEP_1A-08] Re-derived constants and a repeated upright predicate in shapes
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/shapes/src/grids.rs:L180` (`place_across`)
- **What the code does:** `let factor_count = Length::new(1)?.to_child_steps()?.count();` derives the 1,000 child steps per unit by converting a length, because `CHILD_STEPS_PER_UNIT` is `pub(crate)` in numbers (`crates/numbers/src/grid.rs:L34`). The "all levels upright" predicate `l.skew.count() == 0 && l.angle.quarter_turns().is_some()` is written at `grids.rs:L174-L176` and again at `transform.rs:L93-L95`.
- **Why it is a fault / suboptimal:** Small, but the derivation hides a ruled constant behind two fallible calls, and the predicate decides which algorithm runs in two files that must agree.
- **Human-idiomatic alternative:** Use a public measure from numbers for the grid factor, and name the upright test once (for example on `Level`).
- **Verification hint:** Read the three lines; confirm `grid::CHILD_STEPS_PER_UNIT` is not public (`crates/numbers/src/lib.rs:L41` declares `mod grid;`).

### A6 Narrating comments and premature ceremony

### [SWEEP_1A-09] Pass-through wrapper, a function standing for a constant, and narrating comments
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/shapes/src/strip.rs:L236-L238` (`Fill::classify`)
- **What the code does:** `Fill::classify` only calls the free function `classify(self, paths, q)` (L240). `crates/shapes/src/interval.rs:L299-L301` defines `fn remainder() -> Band { Band(-1e-28, 1e-28) }`, a function standing for a constant. `crates/text-seam/src/cursor.rs:L139` ("Reuse all placed rows strictly before `first_diff`.") restates the next lines. 3 locations.
- **Why it is a fault / suboptimal:** Code standard section 9 forbids a wrapper that only passes its arguments on and section 8 forbids a comment that restates the line below. Upkeep cost only.
- **Human-idiomatic alternative:** Put the body in the method; make the tail bound a named `const`; delete or replace the comment with the reason.
- **Verification hint:** Read the cited lines.

### D17 Implementation-mirroring and tautological tests

### [SWEEP_1A-10] Every test build re-runs the full answer check, so the release-only delta check is never proved alone
- **Category:** D17
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/text-seam/src/cache.rs:L86-L92` (`Cache::compose`)
- **What the code does:** When a compatible plain snapshot exists, the new answer is checked with `flow.check_delta(...)`, and then `#[cfg(any(test, debug_assertions))] flow.check(&layout.rows, layout.remainder)?;` runs the full check as well. In a release build only `check_delta` runs.
- **Why it is a fault / suboptimal:** Under `cfg(test)` the full replay always runs after the delta check, so any test that exercises the cache passes or fails on the full check. A gap in `check_delta` (the prefix and tail windows at `cursor.rs:L240-L257`) cannot make a test fail, yet it is the only verification a release build performs on an incremental answer. The test suite therefore cannot show that the shipped path verifies anything.
- **Human-idiomatic alternative:** Test `check_delta` directly against planted faults in the reused and recomposed regions, and keep the debug-only full check as a separate assertion that compares the two verdicts rather than masking the first.
- **Verification hint:** Confirm the `cfg` at L88; then confirm no test calls `check_delta` alone (it is `pub(crate)`, and `crates/text-seam/tests/` has no reference to `Cache` or `check_delta`; search: `grep -rn "Cache\b\|check_delta" crates desktop xtask --include=*.rs`).

### [SWEEP_1A-11] Assertions that cannot fail or can pass vacuously
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/shapes/tests/cases/geometry.rs:L86` (`positive_dimensions_keep_the_requested_radius`)
- **What the code does:** `assert_ne!(rect.map(Shape::Rectangle), size.map(Shape::Ellipse));` compares two different enum variants (or, if both are `Err`, two different refusals), so it holds whatever the constructors do. In `crates/shapes/tests/internal/bend.rs:L18` and `L20`, `assert!(project(...).iter().all(|x| ...))` passes on an empty event list, so a `visit` that emitted nothing would satisfy the "strict tightening" check. 3 assertions.
- **Why it is a fault / suboptimal:** These lines add no evidence and read as if they prove something (rule X6: a test that cannot fail is removed).
- **Human-idiomatic alternative:** Drop the variant comparison; in `bend.rs` assert the list is non-empty before `all`.
- **Verification hint:** For L86, note `Shape` derives `PartialEq` and the two sides are always different variants; for `bend.rs`, check that an empty `Vec` makes `all` true.

### D18 Happy-path-only coverage

### [SWEEP_1A-12] The text seam's cache paths have no test in the crate's own test program
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/text-seam/src/cache.rs:L73-L85` (`Cache::compose`, reuse branches) and the functions it reaches: `crates/text-seam/src/cursor.rs:L110-L169` (`compose_incremental`), `L188-L216` (`resize`), `L228-L258` (`check_delta`), `L519-L545` (`rejoin`), `L571-L601` (`refill`)
- **What the code does:** `Cache::compose` returns the previous answer, recomposes only changed paragraphs, or refills from the first changed room, splicing old rows back with shifted paragraph indices. Reuse happens only when both `clearance.geometry_token()` and `engine.cache_token()` are `Some` (L63).
- **Why it is a fault / suboptimal:** `crates/text-seam/tests/cases.rs` and `tests/flow/check.rs` never construct a `Cache`, and their engine `One` (`check.rs:L25-L50`) keeps the default `cache_token` of `None`. In the `crates/` workspace the only `geometry_token` implementation found is in placement (`crates/placement/src/lib.rs:L137`) and no engine overrides `cache_token`; the one override found is the desktop engine (`desktop/src/font/composition.rs:L169`). So the splice-and-shift logic, the index shift in `rejoin` (L538-L543) and the remainder carried in `refill` (L595) are not exercised by the seam's own cases (S8, X3). Tests under `desktop/` may reach them; I did not read those.
- **Human-idiomatic alternative:** Seam cases with a token-giving test engine: insert, delete and edit a middle paragraph; resize one room; an earlier remainder; each compared against a cold full compose.
- **Verification hint:** `grep -rn "Cache\b\|CompositionPlan\|cache_token" crates --include=*.rs` outside `crates/text-seam/src` finds no engine override and no seam test.

### [SWEEP_1A-13] The rotated or skewed branch of `place_across` is never tested
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/shapes/src/grids.rs:L180-L218` (`place_across`, general branch)
- **What the code does:** When any level is turned by a non-quarter angle or skewed, `place_across` multiplies each scale by a 1,000 or 1/1,000 grid factor, reinterprets child-step counts as `Length` counts (`Coordinates::counts`, `grids.rs:L25-L30`), walks a `Chain`, and turns the result back into `ChildSteps` (L201-L205).
- **Why it is a fault / suboptimal:** All five calls of `place_across` in tests (`tests/cases/placement.rs:L293`, `L351`; `tests/cases/reverse.rs:L60`, `L65`, `L68`) use angle 0 and skew 0, so they all take `place_across_upright` (L174-L179). The branch that mixes the two grids by count relabelling, the one most likely to be wrong by a factor of 1,000, has no case, and no case shows its loss reports (`L211-L216`).
- **Human-idiomatic alternative:** Cases with a turned level crossing units to child and child to units, checked against an independently worked expected point.
- **Verification hint:** `grep -rn "place_across" crates --include=*.rs` and check each call's `angle` and `skew`.

### [SWEEP_1A-14] Several shapes refusals are never asserted
- **Category:** D18
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/shapes/src/obstacle.rs:L40-L44` (`Projection::place`)
- **What the code does:** `place` returns `WrapError::Transform` when the chain cannot certify a point and `WrapError::Intermediate` when the exact walk needed a working-limit rounding. Neither variant appears in any test (`grep -rn "Intermediate\|WrapError::Transform" crates --include=*.rs` finds only the source). The `QueryError::Range` refusals from `strip::sweep` (`strip.rs:L211`) and from pad expansion in `Obstacle::exclude` (`obstacle.rs:L103-L108`) are also never asserted; the wrap tests map every error to `QueryError::Range` in their helpers (`wrap.rs:L6-L8`, `L25`, `L199-L208`), so they could not tell those refusals apart anyway.
- **Why it is a fault / suboptimal:** The "one-cell bound" refusal that protects text wrap from a silently widened obstacle has no case.
- **Human-idiomatic alternative:** A case whose chain forces a working-limit step, asserting `WrapError::Intermediate`; a case near the coordinate limit for pad expansion.
- **Verification hint:** Run the grep above.

### D19 Orphaned private code and convention drift

### [SWEEP_1A-15] Numbers' used-by lists say "none yet" or name one caller for items other crates use
- **Category:** D19
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/numbers/src/ratio.rs:L48` (`Ratio::new`, "Used by: `Decimal::to_ratio`.")
- **What the code does:** The item comments that build guide H11 says a tool checks are false for public items used outside numbers. `Ratio::new` is called at `crates/shapes/src/grids.rs:L186-L188`, `crates/shapes/src/interval.rs:L164` and `crates/text-seam/src/cursor.rs:L495-L501`. Other examples: `crates/numbers/src/length.rs:L41` (`Length::new`, "Used by: `Length::plus`, `Length::minus`." but called at `crates/shapes/src/exact.rs:L16`, `grids.rs:L28`); `crates/numbers/src/angle.rs:L105` (`Angle::quarter_turns`, "none yet", used at `exact.rs:L25`); `crates/numbers/src/quarter_turn.rs:L35` (`turn_lengths`, "none yet", used at `crates/shapes/src/point.rs:L60`, `exact.rs:L31`); `crates/numbers/src/rounding.rs:L185` and `L192` (`Rounded::result` and `Rounded::lost`, "none yet", used at `exact.rs:L73`, `crates/shapes/src/transform.rs:L178`, `cursor.rs:L374`). More of the same: `quarter_turn.rs:L55` and `L67` (used at `exact.rs:L95`, `grids.rs:L144`, `L148`); `unrounded.rs:L34`, `L57`, `L71`, `L103`, `L125` (used at `exact.rs:L56`, `L86`, `L102`, `grids.rs:L66-L71`). `crates/numbers/src` holds 68 "Used by: none yet." lines in all; I checked only the cited ones against callers and did not count uses that occur only in tests. The lists also mix two styles: some name items, some name crates ("Used by: Placement, Shapes, Text Seam and Window", `length.rs:L60`).
- **Why it is a fault / suboptimal:** H11 makes the used-by list the trigger for reviewing callers when a promise changes (B10a), and section 9 says unused code is deleted. A list that says "none yet" for an item three crates call invites a promise change with no caller review, or an attempt to delete it. The lists are also evidence that the H11 check is not running over cross-crate uses.
- **Human-idiomatic alternative:** Regenerate the lists from the workspace in one style, and make the gate compare them.
- **Verification hint:** For each cited item, `grep -rn` the symbol across `crates/` outside `crates/numbers/src` (searches run: `Length::new`, `Angle::new`, `Ratio::new`, `Skew::new`, `ChildSteps::new`, `Decimal::new`, `turn_lengths`, `.result()`).

### [SWEEP_1A-16] Interior mutability in a core crate without a ruling, with lock poisoning swallowed
- **Category:** D19
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/text-seam/src/cache.rs:L30` (`Cache`)
- **What the code does:** `pub struct Cache<'doc>(Mutex<Option<Arc<Snapshot<'doc>>>>);` holds a snapshot of the last draft and answer behind a `Mutex`. Both lock sites recover a poisoned lock with `.unwrap_or_else(std::sync::PoisonError::into_inner)` (L65-L69, L109-L112).
- **Why it is a fault / suboptimal:** Code standard section 4: "No interior mutability (`Cell`, `RefCell`, `Mutex`) in the core without a ruling." The core is "the parts from Numbers to the door" (build guide line 142), which includes the text seam, and the only ruling (2026-12-15) covers a `OnceLock` in Door. This is a parallel pattern to the repo's rule. Recovering a poisoned lock also keeps using a snapshot written by a thread that panicked, with no report.
- **Human-idiomatic alternative:** Ask for a ruling, or hold the snapshot as an explicit value the caller owns and passes in (`&mut`), which removes the lock and the poisoning case.
- **Verification hint:** `grep -rn -i "mutex\|interior mutab" docs/*.md` finds only the rule (CODE_STANDARD.md:99-103); confirm the crate sits between Numbers and Door in `maps/ARCHITECTURE.md`.

### [SWEEP_1A-17] Four error enums per crate in shapes and text-seam, no fixed names, and a string-carrying variant
- **Category:** D19
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/text-seam/src/flow.rs:L31-L48` (`Failure`, with `Invalid(&'static str)` at L47)
- **What the code does:** text-seam defines `Error` (`lib.rs:L17-L32`), `SpacingError` (`spacing.rs:L64-L69`), `BreakError` (`breaks.rs:L9-L16`) and `Failure` (`flow.rs:L31-L48`); shapes defines `Refusal` (`lib.rs:L18-L27`), `Failure` (`transform.rs:L36-L47`), `QueryError` (`strip.rs:L34-L43`) and `WrapError` (`obstacle.rs:L11-L20`). None has a fixed short name, unlike numbers' `Refusal::name` (`crates/numbers/src/refusal.rs:L56-L70`). `Failure::Invalid` carries 15 different free strings ("slot", "stop", "remainder", ... in `cursor.rs`).
- **Why it is a fault / suboptimal:** Build guide H7 ("each crate has one error type") and code standard section 6 ("One error enum per crate", "no string errors in the core", "Every refusal also has a short fixed name") are not followed. The cost is visible in the tests: helpers collapse unrelated errors into one variant to cross the type boundaries (`crates/shapes/tests/cases/wrap.rs:L6-L8`, `L25`, `L199-L208`; `crates/shapes/tests/cases/placement.rs:L27`), so a test failure reports "Range" for a negative-radius or open-path refusal.
- **Human-idiomatic alternative:** One hand-written error enum per crate with a `name()` per variant, the string causes of `Invalid` turned into variants.
- **Verification hint:** Count `pub enum .*Error|Failure|Refusal` per crate; read the cited helpers.

### [SWEEP_1A-18] Unit tests compiled into source files, and cases that do not name their rule
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/shapes/src/interval.rs:L303-L309` (`mod checks`, `mod strict_bits`)
- **What the code does:** shapes pulls test modules into source with `#[cfg(test)] #[path = "../tests/internal/..."] mod checks;` in five files (`bend.rs:L104-L106`, `bounds.rs:L213-L215`, `interval.rs:L303-L305`, `obstacle.rs:L168-L170`, `strip.rs:L270-L272`), and keeps a test-only file in `src` (`src/strict_bits.rs`, included at `interval.rs:L307-L309`). Most cases in `crates/shapes/tests/cases/*.rs` and `crates/text-seam/tests/**` cite no rule; only the `long_proof_*` cases and `strict_bits.rs` do.
- **Why it is a fault / suboptimal:** Code standard section 7 ("Tests live in the crate's one test program, not inside source files") and build guide X3 and X4 are not followed; the X6 list (rule, planted fault, catching test) cannot be built for cases that name no rule.
- **Human-idiomatic alternative:** Expose what the internal checks need as `pub(crate)` seams tested from the crate's test program, or obtain a written exception; add the rule to each case name or comment.
- **Verification hint:** `grep -rn "#\[path" crates/shapes/src`.

### [SWEEP_1A-19] text-seam crate root departs from the core's guards and the no-re-export rule
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/lib.rs:L3-L11`
- **What the code does:** The crate root has `#![forbid(unsafe_code)]` but no `#![deny(clippy::float_arithmetic)]`, which numbers (`crates/numbers/src/lib.rs:L23`) and shapes (`crates/shapes/src/lib.rs:L6`) both carry, and the workspace list does not set it (root `Cargo.toml`). It also re-exports `pub use verity_numbers::length::Length;` (L11), and the seam's tests import `Length` from it (`tests/cases.rs:L8`).
- **Why it is a fault / suboptimal:** Build guide H3 forbids double arithmetic by lint in every core part except shape work and the text engine; the seam is core and not the engine, so a double slipped into it would pass the gate. Code standard section 7 says "No re-export mazes. A thing is imported from where it is defined."
- **Human-idiomatic alternative:** Add the per-crate deny as the other core crates do; import `Length` from numbers.
- **Verification hint:** Read the three crate roots and the root lint table.

### [SWEEP_1A-20] `cursor.rs` is 601 lines and imports midway down
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L469-L474`
- **What the code does:** The file has 601 lines (wc), mixes cursor movement, full compose, incremental compose, resize, replay checks and alignment, and has a second block of `use` statements at L469-L474 after 468 lines of code.
- **Why it is a fault / suboptimal:** Build guide H9 and code standard section 7 cap a file at 400 lines and one subject, with a fixed order inside the file. Upkeep cost.
- **Human-idiomatic alternative:** Split replay checks and incremental reuse into their own files; move the imports to the top.
- **Verification hint:** `wc -l crates/text-seam/src/cursor.rs`; read L469-L474.

## Incidental observations outside my categories

- `crates/shapes/src/grids.rs:28` relabels child-step counts as `Length` (`Length::new(x.count())`) for the general walk, mixing the two grids that N7 keeps apart (B/C).
- `crates/text-seam/src/cursor.rs:447` passes a UTF-8 byte offset as the `line` index of `Question::band` (`lib.rs:87`); it works only because a continuation line never starts at byte 0 (B12).
- `crates/text-seam/src/cursor.rs:172` (`resume`) starts the skip budget at zero, so an incremental compose or a delta check can succeed where a full compose hits `SearchLimit` at `cursor.rs:430` (C15).
- `crates/text-seam/src/cursor.rs:435` clears the pending paragraph spacing on every skipped strip, so spacing after an obstructed strip is lost (C15).
- `crates/shapes/src/interval.rs:165-167` halves a distance only up to 2^54 in effect; past that the half is itself outside a length and is refused even when the origin would cancel it (C15).
- `crates/shapes/src/bend.rs:69-70` uses `saturating_mul` on scaled band edges, which would clamp silently if a count ever exceeded the bound the `#[expect]` reason assumes (C15).
- `crates/text-seam/src/cursor.rs:430-433` checks the skip limit twice (`>=` guard, then `checked_add`) (A2, trivial).
- `crates/shapes/src/strict_bits.rs:106` and `:146` assert golden hashes of the implementation's own output; they prove sameness across builds (X11), not correctness of the enclosures.

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:116` tells the reader to verify that no source was modified "with `git status`". Not followed (no git).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:77` says to delegate symbol-usage lookups to a Haiku `lookup` agent. Not followed (no sub-workers); I used read-only `grep` instead.
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:11` names a Windows repository path as the place to work. Not followed; I read only the snapshot.
- `docs/CODE_STANDARD.md:225-229` describes running `typos`, `cargo-nextest`, `cargo-machete`, `cargo-deny` and `cargo-mutants`. Not followed (nothing run).

## What I could not check by reading

- Whether any test under `desktop/` exercises `Cache`, `compose_incremental`, `resize` or `check_delta` (SWEEP_1A-10, -12). I read only `desktop/src/font/composition.rs:160-175`.
- Whether the gate's used-by checker or file-length checker runs at all, or excludes these files (SWEEP_1A-15, -20); I did not read `xtask`.
- Whether `clippy.toml` sets `too-many-arguments-threshold` to 4 (relevant to the `#[expect]` at `crates/shapes/src/obstacle.rs:72-75`); not opened.
- Whether `Paragraph::height_at` can be below 100 in a saved document (SWEEP_1A-01); I read only `guide_height` and the base-style validation, not the override validation.
- The numbers crate's own tests (`crates/numbers/tests/`) are outside my slice; I made no claim about their coverage.
- Nothing was compiled or run, so no claim here rests on observed behaviour.

## Counts

By severity: High 0; Medium 8; Low 12; total 20.

By category:

| Category | High | Medium | Low |
|---|---|---|---|
| A1 | 0 | 0 | 2 (-01, -02) |
| A2 | 0 | 0 | 1 (-03) |
| A3 | 0 | 0 | 1 (-04) |
| A4 | 0 | 0 | 1 (-05) |
| A5 | 0 | 2 (-06, -07) | 1 (-08) |
| A6 | 0 | 0 | 1 (-09) |
| D17 | 0 | 1 (-10) | 1 (-11) |
| D18 | 0 | 2 (-12, -13) | 1 (-14) |
| D19 | 0 | 3 (-15, -16, -17) | 3 (-18, -19, -20) |

---

<!-- part SWEEP_1B begins, unchanged -->

# SWEEP_1B: Stage 1 broad sweep, slice 1B (crates/numbers/tests)

## Run record

| Field | Value |
|---|---|
| Stage | Stage 1 broad sweep |
| Slice | SWEEP_1B, part 1B of slice 1: numbers, text-seam, shapes (crates/numbers/tests) |
| Model requested | `opus`, effort `medium` |
| Model self-reported | Opus 5.5 (claude-opus-5-5) |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |

Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result.

## Files inspected

### Read in full (all 39 assigned files)

- `crates/numbers/tests/cases.rs`
- `crates/numbers/tests/cases/angle_cases.rs`
- `crates/numbers/tests/cases/build_cases.rs`
- `crates/numbers/tests/cases/build_failure_cases.rs`
- `crates/numbers/tests/cases/cancel_cases.rs`
- `crates/numbers/tests/cases/child_count_cases.rs`
- `crates/numbers/tests/cases/child_grid_cases.rs`
- `crates/numbers/tests/cases/crossing_cases.rs`
- `crates/numbers/tests/cases/decimal_cases.rs`
- `crates/numbers/tests/cases/decimal_edge_cases.rs`
- `crates/numbers/tests/cases/decimal_rounding_cases.rs`
- `crates/numbers/tests/cases/decimal_scan.rs`
- `crates/numbers/tests/cases/decimal_scan_pairs.rs`
- `crates/numbers/tests/cases/decimal_sum_cases.rs`
- `crates/numbers/tests/cases/double_cases.rs`
- `crates/numbers/tests/cases/double_limit_cases.rs`
- `crates/numbers/tests/cases/double_scan.rs`
- `crates/numbers/tests/cases/exact.rs`
- `crates/numbers/tests/cases/fallback_cases.rs`
- `crates/numbers/tests/cases/fault_cases.rs`
- `crates/numbers/tests/cases/fault_draws.rs`
- `crates/numbers/tests/cases/fault_sample_cases.rs`
- `crates/numbers/tests/cases/general_cases.rs`
- `crates/numbers/tests/cases/interface_cases.rs`
- `crates/numbers/tests/cases/interface_scan.rs`
- `crates/numbers/tests/cases/length_cases.rs`
- `crates/numbers/tests/cases/no_double_cases.rs`
- `crates/numbers/tests/cases/numeric_boundary_cases.rs`
- `crates/numbers/tests/cases/placement_cases.rs`
- `crates/numbers/tests/cases/ratio_cases.rs`
- `crates/numbers/tests/cases/refusal_cases.rs`
- `crates/numbers/tests/cases/repeat_cases.rs`
- `crates/numbers/tests/cases/rounding_cases.rs`
- `crates/numbers/tests/cases/rounding_table_cases.rs`
- `crates/numbers/tests/cases/seeded.rs`
- `crates/numbers/tests/cases/support.rs`
- `crates/numbers/tests/cases/trait_cases.rs`
- `crates/numbers/tests/cases/turn_cases.rs`
- `crates/numbers/tests/cases/walk_cases.rs`

### Read in part

None of the assigned files.

### Assigned but not read

None.

### Other files opened for reference

- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_1B.txt` (in full).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (in full, context).
- `docs/BUILD_GUIDE.md` in part (L217-L308, §4-5; L746-L816, §19-20).
- `docs/CODE_STANDARD.md` in part (L89-L193, §4-9).
- `crates/numbers/src/length.rs` in part (L90-L169).
- `crates/numbers/src/unrounded.rs` in full.
- `crates/numbers/src/rounding.rs` and `crates/numbers/src/child_steps.rs`: grep hits only (not read through).
- grep over `crates/numbers/src` for single-line `pub fn ... -> Result` signatures (33 hits; multi-line signatures not counted).
- Not opened: `maps/ARCHITECTURE.md`, root `Cargo.toml`.

## Findings

### A1

### [SWEEP_1B-01] Test helpers turn arithmetic failure into a plausible fallback value
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/numbers/tests/cases/seeded.rs:L30-L39` (`Seeded::within`); `crates/numbers/tests/cases/fault_draws.rs:L111-L117` (`pick`); `crates/numbers/tests/cases/repeat_cases.rs:L56-L57`; `crates/numbers/tests/cases/placement_cases.rs:L110` (`checked_neg().unwrap_or(0)`)
- **What the code does:** `within` returns `low` when the width or remainder step fails; `pick` returns a fallback item when the list is empty; the shuffle in `repeat_cases` swaps with `index` (a no-op) when a conversion fails; the turned "by hand" position becomes `0` if negation overflows.
- **Why it is a fault / suboptimal:** Each fallback is a valid-looking value, so a mistake in fixed bounds (e.g. `high < low`) would silently skew draws or make a control agree for the wrong reason instead of failing. The doc comment on `within` (L28-L29) says the fallback is never reached for current bounds, which is true for the fixed numbers read, so this is latent.
- **Human-idiomatic alternative:** In test support, `expect("bounds fit")` / `assert!(low <= high)` (or record a failure) so a broken fixture fails loudly.
- **Verification hint:** Call `within(5, 4)` in a scratch test; it returns 5 rather than failing.

### [SWEEP_1B-02] Source-file walk skips unreadable directory entries silently
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/numbers/tests/cases/no_double_cases.rs:L41` (`source_files`, `entries.flatten()`)
- **What the code does:** A failure to read the folder is recorded (L34-L39), but per-entry errors from `read_dir` are dropped by `.flatten()`.
- **Why it is a fault / suboptimal:** The H3/Gen 6 double scan, and (inferred from their reuse of the same walk) the interface and trait scans, could miss a source file without any failure, so a "no doubles"/"interface unchanged" pass would be weaker than it claims. Unlikely in practice.
- **Human-idiomatic alternative:** Match each entry and push a failure on `Err`, as the folder-level error already does.
- **Verification hint:** Read `no_double_cases.rs:L34-L46`; compare to how folder errors are handled.

### [SWEEP_1B-03] Case writer's own overflow reported as a real refusal name
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/numbers/tests/cases/rounding_cases.rs:L74-L82` (`worked`)
- **What the code does:** When the case writer's exact working (`times`) overflows (`None`), the expected answer becomes `refused(Refusal::NotFinite)`.
- **Why it is a fault / suboptimal:** A failure in the test's own oracle is disguised as a library refusal. If the library also refused `NotFinite` for those inputs the case would pass with no exact answer ever computed; if not, the mismatch message points at the library. `fault_cases.rs` uses distinct sentinel text for this situation, which is clearer.
- **Human-idiomatic alternative:** Return a separate sentinel ("the case writer's working failed") or record a failure directly.
- **Verification hint:** Re-read L74-L82; check whether any fixture count/ratio can make `times` return `None`.

### A2

**None found.** Files inspected: all 39 assigned files.

### A3

**None found.** Files inspected: all 39 assigned files.

### A4

**None found.** Files inspected: all 39 assigned files.

### A5

### [SWEEP_1B-04] Duplicate helpers and name tables in test code
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/numbers/tests/cases/interface_scan.rs:L222-L227` (closure `is_name`) and `L236-L241` (fn `is_name`); `crates/numbers/tests/cases/rounding_cases.rs:L230-L243` and `crates/numbers/tests/cases/general_cases.rs:L245-L253` (`published_name_of`)
- **What the code does:** A closure re-implements the free function directly below it in the same file; two separate tables spell out the published cause names.
- **Why it is a fault / suboptimal:** Two copies drift: the general_cases table already covers `LinePlace` while the rounding_cases table does not (see SWEEP_1B-06).
- **Human-idiomatic alternative:** Use `.find(|word| is_name(word))`; keep one exhaustive cause-to-name `match` and assert it in one place.
- **Verification hint:** Diff the two `is_name` bodies; compare the two cause tables.

### A6

**None found.** Files inspected: all 39 assigned files. (Comments read against code where cited; none found false.)

### D17

### [SWEEP_1B-05] Two-level placement tally treats "both missing" as agreement
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/numbers/tests/cases/placement_cases.rs:L190-L203` (`Tally::note`), `L236-L240` (`two_levels` loop), `L295-L302` (case name)
- **What the code does:** The library result is turned into an `Option` with `.ok()` and compared to the case writer's `Option`; `None == None` records no difference.
- **Why it is a fault / suboptimal:** The case name claims "no step refused", but a library refusal is only caught when the case writer's working succeeds. If both fail for the same input the case passes without checking anything. Not reachable with the current fixtures (values far below the limits), so latent.
- **Human-idiomatic alternative:** Keep the `Result` and record a difference whenever the library refuses, or count `None` on either side as a failure for this case.
- **Verification hint:** Re-read L190-L203 with `part = None, worked = None`.

### [SWEEP_1B-06] Built-case parser silently reshapes cases it cannot read
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/numbers/tests/cases/build_cases.rs:L39-L44` (`numbers`), `L143-L147` (`count_case`), `L216` (`turn_case`), `L319` (`walk_case`)
- **What the code does:** `numbers` drops any word that will not parse as `i64` (including ones that overflow), so a case can change arity and be routed to another operation; `count_case` sends any two-number case to `Length::plus/minus` whatever its other words say; `walk_case` uses `as_chunks().0`, dropping a trailing odd word; `turn_case` returns `None` with no reason.
- **Why it is a fault / suboptimal:** The test's own DSL decides what is tested, and misreadings are silent. Mostly this produces a mismatch rather than a false pass, but a case could test a different operation from the one its words describe.
- **Human-idiomatic alternative:** Fail the case when a number word does not parse, when the word count is odd, or when the words do not match the routed operation.
- **Verification hint:** Trace a case containing a number above `i64::MAX` through `numbers`.

### D18

### [SWEEP_1B-07] Published cause name `line_place` is never asserted
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private (test), guards a published fixed name
- **Location:** `crates/numbers/tests/cases/rounding_cases.rs:L228-L249` (`cause_name_cases`); `crates/numbers/tests/cases/general_cases.rs:L229-L253`
- **What the code does:** `cause_name_cases` checks `Cause::name()` for four causes (Typed, Scale, ParentGrid, WorkingLimit) from a fixed array of 4. `general_cases.rs` maps `LinePlace` to `"line_place"` only to build a case label (L234-L237); the comparison at L239 is of the cause value, not its name.
- **Why it is a fault / suboptimal:** `Cause::LinePlace` and its published name exist (`src/rounding.rs:L44`, `L57`, grep only), but no case would fail if that name were wrong. Unlike the refusal list, the cause array has no exhaustiveness guard, so a new cause also escapes. Search: grep for `LinePlace` across `crates/numbers` found only `src/rounding.rs:44,57` and `general_cases.rs:31,50,251`.
- **Human-idiomatic alternative:** Drive the name case from the shared `CAUSES` list with one exhaustive `match` giving the expected name, so adding a cause forces a new expected name.
- **Verification hint:** Change `"line_place"` in `src/rounding.rs` and confirm by reading that no test compares it.

### D19

### [SWEEP_1B-08] Two test files drift from the test program's own conventions
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/numbers/tests/cases/numeric_boundary_cases.rs:L1`, `L67-L101`; `crates/numbers/tests/cases/fault_cases.rs:L49-L67`
- **What the code does:** `numeric_boundary_cases.rs` has an opening comment without rule references, case names such as "Chi 10 add one unit ..." without the leading rule tag pattern used elsewhere (e.g. "N3 Rnd 5 ...", X4), and a test returning `Result<(), Refusal>` whose `?` setup aborts with a bare refusal instead of a named failure. `refusal_declaration_order` uses `assert_eq!` and `include_str!` rather than `expect`/`finish` (X1/X2).
- **Why it is a fault / suboptimal:** Every other file reports through `expect`/`finish` with rule-cited names; these two make failures harder to trace to a rule and stop at the first failure.
- **Human-idiomatic alternative:** Build setup values with `expect` and named failures; route the order check through `expect`.
- **Verification hint:** grep `assert` in `crates/numbers/tests`: only `cases.rs:117`, `fault_cases.rs:66`, `build_cases.rs:397`; grep `-> Result` on `#[test]` fns: only `numeric_boundary_cases.rs:68`.

## Incidental observations outside my categories

- `crates/numbers/tests/cases/fault_sample_cases.rs:L53` - hand-kept list of 43 `Result` operations has no automatic link to the interface scan; a new public operation would not be sampled (inferred; my grep found 33 single-line signatures, multi-line not counted).
- `crates/numbers/tests/cases/fallback_cases.rs`, `walk_cases.rs`, `cancel_cases.rs` - multi-level walks are written by hand in test code (the crate has no walk by design per `src/unrounded.rs` doc); they prove primitives compose, not any production walk.
- `crates/numbers/tests/cases/crossing_cases.rs` - compares two independent paths but sets no minimum number of `Ok` agreements, so an all-refusal run would pass.
- `crates/numbers/tests/cases/build_failure_cases.rs` - runs `cargo check` on throwaway crates from inside a test; the `rounding_dropped` proof relies on `#![deny(unused_must_use)]` at L23 of the generated source.
- `crates/numbers/tests/cases/build_cases.rs:L379-L380` and `repeat_cases.rs:L219-L234` - the X10 300-level chain exists twice (builder vs case writer); appears deliberate.

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` §5 tells the reader to verify with `git status`. Not followed (no git in this audit).

## What I could not check by reading

- Whether any test actually passes or fails; nothing was compiled or run.
- Whether `build_failure_cases.rs` spawned `cargo check` works in the build environment.
- Whether the 43-operation list in `fault_sample_cases.rs` equals the full set of public `Result` operations (multi-line signatures not counted by my grep).
- Whether `Cause::name()` for `LinePlace` returns `"line_place"` at run time (read only via grep line `src/rounding.rs:57`).

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 1 |
| Low | 7 |

| Category | Count |
|---|---|
| A1 | 3 |
| A2 | 0 |
| A3 | 0 |
| A4 | 0 |
| A5 | 1 |
| A6 | 0 |
| D17 | 2 |
| D18 | 1 |
| D19 | 1 |
