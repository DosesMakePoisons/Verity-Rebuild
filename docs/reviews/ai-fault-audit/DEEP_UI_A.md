# DEEP_UI_A: Stage 2 deep system and correctness audit, text-seam + shapes + placement + stand-in

## Run record

| Item | Value |
|---|---|
| Stage | 2, deep system and correctness audit (B7 to B12, C13 to C16) |
| Slice | `crates/text-seam/src`, `crates/shapes/src`, `crates/placement/src`, `crates/stand-in/src` (24 files, list `/tmp/audit_work/slices/DEEP_UI_A.txt`) |
| Model requested by the lead | opus |
| Effort requested | high |
| Model self-reported | Opus 5.5, model ID `claude-opus-5-5` (as stated in this worker's system prompt) |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 2 was specified for Opus 5.5 at high effort. This worker was started with model `opus`, effort `high`; the selector shows no version number. |

## Files inspected

### Read in full (all 24 assigned files)

- `crates/placement/src/columns.rs`
- `crates/placement/src/lib.rs`
- `crates/placement/src/placed.rs`
- `crates/placement/src/placed/view.rs`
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
- `crates/stand-in/src/lib.rs`
- `crates/text-seam/src/breaks.rs`
- `crates/text-seam/src/cache.rs`
- `crates/text-seam/src/cursor.rs`
- `crates/text-seam/src/flow.rs`
- `crates/text-seam/src/lib.rs`
- `crates/text-seam/src/spacing.rs`

### Read in part

None (every assigned file was read in full).

### Assigned but not read

None.

### Other files opened for reference

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` lines 26-105 (sections 2, 3, 4).
- `docs/CODE_STANDARD.md` lines 89-193 (sections 4 to 9).
- `maps/ARCHITECTURE.md` (whole, 40 lines).
- `docs/BUILD_GUIDE.md` lines 217-347 (sections 4, 5, 6), 427-459 (section 9), 506-540 (section 11).
- `crates/document/src/story.rs` lines 40-329 (Overrides, Ink, Paragraph, Draft).
- `crates/document/src/story/actions.rs` lines 1-129 (Action, `resolved`, `step`).
- `crates/document/src/story/source.rs` lines 18-22 and `crates/document/src/story/session.rs` lines 114-124 (via grep).
- `crates/document/src/values.rs` lines 145-184 (`style_problems`).
- `crates/document/src/model.rs` lines 60-104 (Formats fields).
- `crates/document/tests/cases/input_limits.rs` lines 130-153.
- `crates/door/src/story.rs` lines 255-284 and grep hits at lines 16-17, 67, 133.
- `crates/window/src/lib.rs` lines 40-90.
- `desktop/src/font/composition.rs` lines 1-30 and 150-200.
- `crates/numbers/src/child_steps.rs` lines 25-59 and 161-164; `crates/numbers/src/length.rs` grep hits at lines 42-44 and 141-149.
- `crates/text-seam/tests/flow/check.rs` lines 285-340 (to see existing coverage of the skip budget and right-to-left alignment).
- grep only (no full read): `crates/stand-in/tests/cases.rs`, `crates/text-seam/tests/cases.rs`, `crates/placement/tests/cases.rs`, `crates/shapes/tests/cases/placement.rs`, `crates/shapes/tests/cases/reverse.rs`, `crates/window/src/input/edit.rs`, `crates/window/examples/page.rs`.

## Findings

### B7 Pass-through layer soup

**None found.** Inspected: all 24 slice files. (`placement/src/lib.rs:178` re-exports `verity_text_seam::Cache`, and `Placed::frame`/`page_lines` delegate to `bounds`, but each owns a check or a projection; nothing found that only forwards.)

### B8 Shadow state instead of derived state

### [DEEP_UI_A-01] Composition cache is hidden `Mutex` state in a core crate, mutated by read-shaped `&self` calls, with a hand-assembled validity key
- **Category:** B8
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/text-seam/src/cache.rs:L28-L30` (`Cache`), with the writes at `cache.rs:L64-L69` and `L109-L112` (`Cache::compose`) and the key at `cache.rs:L118-L141` (`Snapshot::same_text`, `Snapshot::compatible`)
- **What the code does:** `pub struct Cache<'doc>(Mutex<Option<Arc<Snapshot<'doc>>>>)` holds one snapshot (a cloned `Draft`, rooms, flags, two `Arc<()>` tokens and the last answer). `Cache::compose(&self, ...)` locks it to read the previous snapshot and locks it again to overwrite it. Door calls it from `pub fn place<'a>(&'a self, ...)` and `trial_place(&'a self, ...)` (`crates/door/src/story.rs:L258-L281`) through `Plan::place_cached` (`crates/placement/src/placed.rs:L267-L295`). Whether a stored answer may be reused is decided by eight conjuncts in `compatible` (geometry/fonts pointer identity, engine identity, direction, dedicated flag, room count, `same_styles`) plus `same_text` (paragraph `Arc` identity) plus `p.rooms == rooms`.
- **Why it is a fault / suboptimal:** `docs/CODE_STANDARD.md:L99-L103` says "No interior mutability (`Cell`, `RefCell`, `Mutex`) in the core without a ruling", and the only ruled exception is Door's `OnceLock`; text-seam is in the core (build guide section 9, "The core is the rows from Numbers to the door"). The cache is a second copy of a derivable answer whose validity is kept true only by a manually maintained key: any new layout input (for example the inline-object sizes that BUILD_GUIDE S1 puts in the seam's question, or a setting held outside the paragraph and base style) must also be added to `Snapshot::compatible`, or `cache.rs:L73-L78` returns the stale answer without composing or checking. I traced the current key against what `Flow`, `slot` and `Question::new`/`Draft::resolved` read and found no stale path today (read); the fault is the shape and the rule contradiction, not a demonstrated wrong answer. It also makes `Door::place(&self)` mutate shared state, and current and trial placement share one slot, so each overwrites the other's snapshot.
- **Human-idiomatic alternative:** Either obtain a ruling for this cache, or make it explicit owned state: the caller owns the previous `Checked` answer (or a cache value) and passes it `&mut`, or `compose` returns the new snapshot alongside the answer; derive the reuse key from one struct of layout inputs compared as a whole rather than eight separate conjuncts.
- **Verification hint:** Read `crates/text-seam/src/cache.rs:L3` (`use std::sync::{Arc, Mutex}`), `L30`, `L65-L69`, `L109-L112`; read `docs/CODE_STANDARD.md:L99-L103`; confirm text-seam is a core row in `docs/BUILD_GUIDE.md:L438` and `L449`; confirm `crates/door/src/story.rs:L258-L265` is `&'a self` and reaches the write at `cache.rs:L109-L112` via `placed.rs:L273-L284`.

### B9 Boolean soup instead of state machines or enums

**None found.** Inspected: all 24 slice files. (`Snapshot` in `cache.rs:L17-L26` has two flags, `dedicated` and `plain`, but they are independent inputs, not exclusive modes; `Pen` in `stand-in/src/lib.rs:L109-L117` uses `Option` tuples rather than flags.)

### B10 Inverted hourglass splitting

### [DEEP_UI_A-02] `cursor.rs` is 601 lines and holds four jobs: the placement cursor, full composition, incremental/resize reuse, and answer verification
- **Category:** B10
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L1-L601` (module `cursor`)
- **What the code does:** One file holds the cursor and strip search (`Cursor`, `slot`, `skip`, `available`: L7-L84, L428-L467), full composition (`compose`, `fill`, `compose_row`: L86-L107, L320-L366), incremental and resize reuse (`compose_incremental`, `resume`, `resize`, `rejoin`, `recompose`, `refill`: L109-L216, L519-L601), verification (`check`, `check_delta`, `check_slice`, `validate`, `ordered`, `verify_slot`, `verify_alignment`: L218-L311, L368-L426, L512-L517) and alignment (L476-L510). `impl Cursor` is split into three blocks (L16, L79, L428) and `use` items sit mid-file at L469-L474.
- **Why it is a fault / suboptimal:** `docs/CODE_STANDARD.md` section 7 sets one subject per file and at most 400 lines. The reuse paths (`rejoin`, `refill`) are only correct while they agree exactly with `slot`/`fill`; scattering those and the checker through one long file makes that agreement hard to review, which is where a reuse fault would hide (see DEEP_UI_A-07).
- **Human-idiomatic alternative:** Split into a cursor/strip module (`Cursor`, `slot`, `available`, `alignment`), a composition module (full plus reuse paths) and a verification module (`check`, `check_delta`, `validate`), each under 400 lines, with imports at the top.
- **Verification hint:** `wc -l crates/text-seam/src/cursor.rs` gives 601; check the line ranges above and `CODE_STANDARD.md` line 147.

### B11 Suboptimal primitives and hot-path waste

### [DEEP_UI_A-03] With obstacles present, every cached placement still re-sweeps every obstacle for every line of the story
- **Category:** B11
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cache.rs:L86-L92` (`Cache::compose`, the `else` branch at L90-L91)
- **What the code does:** When the clearance is not `unobstructed()`, `compose` always runs the full `flow.check(&layout.rows, layout.remainder)`, even after `compose_incremental` reused most rows. `check_slice` calls `slot` for every row (`cursor.rs:L286-L289`), `slot` calls `available`, which calls `provider.clear(request)` (`cursor.rs:L449-L452`); for a `Plan` that is `Strip::around` (`placement/src/lib.rs:L140-L154`), which for each obstacle overlapping the strip sweeps every piece of every ring and sorts the events (`shapes/src/obstacle.rs:L115-L122`, `shapes/src/strip.rs:L182-L193`). The only cull is the whole obstacle's vertical span (`obstacle.rs:L115`).
- **Why it is a fault / suboptimal:** The incremental path saves engine `line` calls but not clearance work, which is the expensive part with a detailed wrap outline (a path may hold up to 65,535 pieces, `shapes/src/path.rs:L44-L56`). Cost per edit is (rows in the story whose strip overlaps an obstacle) x (edges of that obstacle) x log, independent of how small the edit was. With a traced outline of a few thousand edges beside a few dozen lines this is a few hundred thousand edge projections per keystroke: bounded, so Low.
- **Human-idiomatic alternative:** Verify only the changed span plus both joins when the geometry token is unchanged (as `check_delta` already does for the unobstructed case), and give `Obstacle` a y-sorted edge index (or per-ring vertical spans) so a strip visits only edges that reach it.
- **Verification hint:** Walk `Plan::place_cached` with an obstructed plan and one changed paragraph: `cache.rs:L79-L80` takes `compose_incremental`, `L86` filter fails (`plain` false), `L91` runs the full check, and `cursor.rs:L286-L289` reaches `clear` once per row.

### B12 Boundary re-conversion and ambiguous returns

### [DEEP_UI_A-04] A byte offset is passed where `Question::band` takes a line index
- **Category:** B12
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L446-L448` (`available`) calling `crates/text-seam/src/lib.rs:L87-L92` (`Question::band`)
- **What the code does:** `band(&self, width, direction, line: usize)` applies the first-line indent when `line == 0`; `available` calls it as `source.band(request.width, request.direction, byte)`, passing the line's starting byte offset.
- **Why it is a fault / suboptimal:** It is correct today only because the first line of a paragraph is exactly the line that starts at byte 0. Two `usize` parameters of different meaning are the swap the code standard warns against (section 5). Any later use of `line` beyond `== 0` (per-line indents, a drop cap spanning several lines) would silently receive byte offsets.
- **Human-idiomatic alternative:** Pass a `bool`-free typed value (for example an enum `First`/`Continuation`, or a `LineIndex` newtype) computed by the cursor.
- **Verification hint:** Compare the parameter name at `lib.rs:L87` with the argument at `cursor.rs:L447`; confirm `band` only tests `line == 0` (`lib.rs:L90`).

### [DEEP_UI_A-05] The general branch of `place_across` carries child-step counts as `Length`
- **Category:** B12
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/shapes/src/grids.rs:L180-L208` (`place_across`), with the conversion at `grids.rs:L25-L30` (`Coordinates::counts`)
- **What the code does:** For any non-upright chain, child-grid offsets and the start point are turned into `Length` via `Length::new(x.count())`, walked through `Chain::place`, and turned back with `ChildSteps::new(walk.point.x.count())`.
- **Why it is a fault / suboptimal:** BUILD_GUIDE N7 (`docs/BUILD_GUIDE.md:L251-L252`): "A count of child steps is its own type and is never mixed with a length." The upright branch keeps the types apart (`GridVal`), the general branch does not, so the two branches of one function follow different rules. The ranges currently coincide, so no wrong value results; the visible symptom is that an out-of-range child-step count is refused as `length_range` (from `Length::new`) rather than `child_step_range`.
- **Human-idiomatic alternative:** Give the interval/matrix path a typed entry for child steps, or convert explicitly through the Numbers grid functions so the refusal names the right grid.
- **Verification hint:** Read `grids.rs:L28` and `L199-L207`; compare with `crates/numbers/src/child_steps.rs:L161-L164` (refusal `ChildStepRange`) and `crates/numbers/src/length.rs:L42-L44`.

### C13 Atomicity, durability and partial failure

**None found.** Inspected: all 24 slice files. These crates hold no files or records; every composition builds a new `Layout`/`Placed` and returns it whole or refuses (`placement/src/lib.rs:L103-L116`, `placed.rs:L267-L295`). The only shared mutable state is the cache (DEEP_UI_A-01), which is written once, after a full answer has been checked (`cache.rs:L98-L113`), so an error leaves the previous snapshot intact.

### C14 Unbounded work and missing limits

**None found.** Inspected: all 24 slice files. Rooms are capped at 65,536 (`flow.rs:L162`, `placement/src/lib.rs:L72`, `columns.rs:L16`), strip skips at 65,536 per composition (`cursor.rs:L428-L438`; see DEEP_UI_A-08 for its scope), path points at 65,536 (`path.rs:L44-L62`), curve subdivision at depth 23 (`bend.rs:L73`) and bounds subdivision at budget 96 and depth 16 (`bounds.rs:L158-L167`). I checked `bend.rs` for blow-up on a curve straddling a strip edge: only leaves whose hull straddles the edge recurse, so leaves grow with depth, not with extent (inferred from `bend.rs:L81-L100`).

### C15 Semantic and edge-case drift

### [DEEP_UI_A-06] The seam's stop contract cannot express a right-to-left line, though `Direction::RightToLeft` is accepted everywhere else
- **Category:** C15
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L368-L419` (`validate`, `ordered`)
- **What the code does:** `validate` requires the first stop to have advance zero (`L374`) and `ordered` requires each later stop to have a larger byte and an advance not smaller than the previous one (`L414`). `Stop.advance` is documented as "Relative to the band's left edge" and the physical position is band left + row offset + advance (`flow.rs:L70-L77`); placement projects carets exactly that way (`placement/src/placed.rs:L122-L134`, `Placed::project`; `nearest` at `L103-L120`). Meanwhile `Flow::new`, `Question::band` (`lib.rs:L99-L102`), `alignment` (`cursor.rs:L494-L502`), `Plan` and `Frame::columns` (`columns.rs:L67-L80`) all accept and handle `RightToLeft`.
- **Why it is a fault / suboptimal:** In a right-to-left line the first logical boundary is at the physical right and later boundaries move left. An engine that reports physical advances (as `flow.rs:L76` asks) is refused at `L374` ("origin") or `L414` ("stop"). An engine that reports logical advances instead passes `validate`, and then `Placed::project` puts byte 0 at the physical left, mirroring every caret and highlight. Either way no correct RTL answer can pass through the seam, so the RTL handling in `band`, `alignment` and columns has no way to be used correctly. Latent today: both engines refuse RTL (`crates/stand-in/src/lib.rs:L24`, `desktop/src/font/composition.rs:L181`), and the existing RTL tests use a single character (`crates/text-seam/tests/flow/check.rs:L315-L338`), where one stop pair cannot show the direction. It becomes a wrong answer at the next change that adds an RTL-capable engine, which BUILD_GUIDE S8/S10 anticipate.
- **Human-idiomatic alternative:** Decide the contract once: either stops carry logical advance from the logical start and `Placed::project`/`nearest` mirror by `Plan.direction`, or stops carry physical x and `validate`/`ordered` check monotonicity in the line's direction. Add a multi-character RTL seam case.
- **Verification hint:** Hand-walk an engine answer for text "ab" in an RTL flow with physical advances: stops `(0, 20), (1, 10), (2, 0)` fail at `cursor.rs:L374`; with logical advances `(0, 0), (1, 10), (2, 20)` they pass `validate`, and `placed.rs:L124-L130` places byte 0 at `band.left + offset`, the physical left.

### [DEEP_UI_A-07] The stand-in engine silently ignores per-character size and tracking instead of refusing them
- **Category:** C15
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/stand-in/src/lib.rs:L23-L36` (`StandIn::supports`)
- **What the code does:** `supports` refuses right-to-left, justified alignment, attachments and characters outside printable ASCII plus U+0300-U+036F. It never reads `paragraph().ink()`. `break_line` measures every group as `f.size` x units / 2 from the paragraph format (`L49-L50`, `place` at `L99-L107`).
- **Why it is a fault / suboptimal:** Character formatting with its own size (`Ink.size`, "Local size, with zero inheriting the paragraph") and `Ink.tracking` ("Additional advance in tenths") is part of the question (`crates/document/src/story.rs:L96-L107`) and can be set through the public `Action::Ink` (`crates/document/src/story/actions.rs:L25-L26`, applied at `L118-L122`; re-exported by Door at `crates/door/src/story.rs:L16-L17`). The engine contract says `supports` must "Validate the entire paragraph" and identify unsupported source (`crates/text-seam/src/flow.rs:L129-L132`), and `Failure::Unsupported` is "Unsupported feature, before returning any partial work" (`flow.rs:L44-L45`). The stand-in instead returns line breaks and caret advances computed for the paragraph size, which pass `check` because the seam "cannot certify the engine's font metrics" (`cursor.rs:L218-L219`). The window crate draws only stand-in answers (`crates/window/src/lib.rs:L61`), so these are the lines shown. This is the S8 question in the prompt: the stand-in answers a simpler question than the seam's types ask, without saying so.
- **Human-idiomatic alternative:** Have `supports` refuse a paragraph whose ink has a non-zero local `size` or `tracking` (`Failure::Unsupported("character size")`), or make `break_line` measure each group with its own ink.
- **Verification hint:** Build (by reading) a draft with `Action::Ink(0, 0, 3, Ink { size: 48, tracking: 50, ..Default::default() })` on paragraph "abc def"; `StandIn::supports` returns `Ok(())` (no branch reads ink, `lib.rs:L23-L36`) and `break_line` uses only `f.size` (`L50`, `L167`), giving the same stops as without the ink.

### [DEEP_UI_A-08] The strip-skip budget is counted over the whole story, not per search
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L428-L438` (`Cursor::skip`), counter field at `cursor.rs:L13`
- **What the code does:** `skipped` starts at 0 in `Cursor::default()` and only ever increases; it is not reset on a new room (`slot`, `L52-L56`), a new paragraph, or a successful strip. At 65,536 the whole composition fails with `Failure::SearchLimit`. `resume` (`L171-L183`) builds cursors with the counter at 0, so reuse paths count differently from a full compose.
- **Why it is a fault / suboptimal:** `Failure::SearchLimit` is documented as "The bounded search for a clear strip was exhausted" (`flow.rs:L36-L37`), i.e. one search. A long story with many wrap obstacles (or many strips too narrow for the indents, which `available` also reports as skips at `L460-L462`) fails as a whole once the cumulative count passes 65,536, even though no single search is long. The existing test covers only one search in one room (`crates/text-seam/tests/flow/check.rs:L298-L312`).
- **Human-idiomatic alternative:** Reset the counter when a strip is placed (bounding each search), or document and name it as a per-composition budget.
- **Verification hint:** Confirm no assignment to `skipped` other than `L433`, and that `Cursor::default()` at `L91` is the only start in `compose`.

### [DEEP_UI_A-09] Release builds verify only the changed span of a reused answer; debug and test builds also run the full check
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cache.rs:L86-L92` (`Cache::compose`)
- **What the code does:** For an unobstructed plan with a compatible snapshot, `check_delta` (`cursor.rs:L228-L258`) checks only rows that differ from the previous answer plus both joins; rows that are `same` (same `Arc<Run>`, start, slot and offset) are trusted. `#[cfg(any(test, debug_assertions))] flow.check(...)` adds the full check only in test and debug builds.
- **Why it is a fault / suboptimal:** `check_delta` does not confirm that a trusted row's paragraph is unchanged; it relies on `compose_incremental`/`resize` having reused only safe rows. The crate's tests are built with debug assertions, so they always run the stronger check and cannot observe a gap in `check_delta`; release builds ship a weaker verifier than the one tested. I found no row that the reuse paths reuse wrongly (read through `compose_incremental`, `rejoin`, `resize`, `refill`), so this is a shape, not a shown wrong answer.
- **Human-idiomatic alternative:** Run the same check in every build, or test `check_delta` directly against a deliberately wrong reused row so its strength is proven on its own.
- **Verification hint:** Read `cache.rs:L88-L89`; then construct (by reading) a prior answer and a new draft where a tail row is `same` but its paragraph text differs: `check_delta` computes `tail` from row identity only (`cursor.rs:L245-L254`) and does not re-validate those rows.

### [DEEP_UI_A-10] Justified right-to-left lines that do not fill the band are placed flush with the physical left
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L494-L502` (`alignment`)
- **What the code does:** `(Alignment::Start, RightToLeft)` gets ratio 1/1 (flush right), but `(Alignment::Justified, _)` gets 0/1 in both directions.
- **Why it is a fault / suboptimal:** A justified paragraph's last (unstretched) line aligns to the logical start, which in RTL is the physical right; here it goes left. `verify_alignment` (`L512-L517`) enforces the same table, so an engine cannot correct it. Latent: both engines refuse RTL and the stand-in refuses justification (`stand-in/src/lib.rs:L24`). It would survive a fix of DEEP_UI_A-06.
- **Human-idiomatic alternative:** Treat `Justified` like `Start` for the offset (the stretch, if any, already fills the band).
- **Verification hint:** Read the match arms at `cursor.rs:L494-L502`; no test covers `Justified` with `RightToLeft` (`crates/text-seam/tests/flow/check.rs:L318-L324`).

### C16 Boundary and trust checks

**None found.** Inspected: all 24 slice files. The seam re-checks every engine answer itself (`validate`, `verify_slot`, `verify_alignment`, remainder) rather than trusting the engine, and checks clearance bands against the room (`cursor.rs:L455-L457`); `Flow::new` and `Plan::new` refuse bad rooms and duplicate keys themselves. Negative end indents are refused by Document (`crates/document/src/values.rs:L159-L172`, applied to local overrides at `story.rs:L79`), so `Question::band`'s one-sided `start < 0` check (`lib.rs:L93-L95`) is sufficient. `Plan::new` does not check page membership; its doc says Door does (`placement/src/lib.rs:L68`), which is a stated division, not a gap I could show.

## Incidental observations outside my categories

- `crates/shapes/src/grids.rs:164` says upright placement uses "the same exact ... walks as ordinary placement", but `grids.rs:116-162` is a second implementation of the walk in `shapes/src/exact.rs:80-109` (A5).
- Tests inside source files via `#[cfg(test)] #[path = ...]`: `shapes/src/strip.rs:270-272`, `obstacle.rs:168-170`, `bend.rs:104-106`, `bounds.rs:213-215`, `interval.rs:303-309`; CODE_STANDARD section 7 puts tests in the crate's one test program (D19).
- `crates/placement/src/placed.rs:40-42` and `placed.rs:285-287` repeat the same overrun refusal (A5).
- `crates/text-seam/src/spacing.rs:34-59` re-states paragraph spacing separately from `cursor.rs:17-24`, and `Boundary::KeepBefore` has no counterpart in the cursor (A5/D19).
- `crates/text-seam/src/cursor.rs:51` `.max(1)` silently clamps a computed leading to one unit (A1).
- `crates/document/src/story.rs:159-163` `guide_height` rounds by integer division without a named rounding (N3); used by `cursor.rs:48-50`.
- `crates/shapes/src/obstacle.rs:72-75` keeps five parameters with `#[expect(clippy::too_many_arguments)]`; CODE_STANDARD section 5 asks for a struct past four (A3/A6).
- `desktop/src/font/composition.rs:179-200` implements the core seam `Engine` with free `f64` scoring (`Spacing::ratio` returns `Option<f64>`, line 30), while F2 assigns line breaking to strict doubles in the text engine part.

## Instructions found in files (not followed)

- `maps/ARCHITECTURE.md:3`: "Made by `cargo xtask maps`. Do not edit by hand." (nothing run or edited).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:77`: delegate symbol lookups to another model (`Haiku (lookup)`); not followed, no sub-agents started.

## What I could not check by reading

- Whether any of this compiles as read (for example `next_back` on the `Filter` at `cursor.rs:L194-L201`); nothing was built.
- The exact numeric behaviour of `trig`, `Band::mul` and the outward enclosures in `interval.rs`: I checked the formulas, quadrant mapping, TwoSum bounds and Taylor remainder claim by reasoning, not by evaluation; `strict_bits.rs` pins hashes I could not reproduce.
- Whether `UnroundedLength::round`, `Length::scale`, `double::length_from_bits` and `QuarterTurns::turn_lengths` (in `crates/numbers`, outside my slice) behave as `exact.rs`, `grids.rs` and `interval.rs` assume.
- How the window and desktop draw per-character ink (outside slice), so the visible effect of DEEP_UI_A-07 is inferred from the seam answer, not from a drawn page.
- Whether Door's `preview` path accepts `Action::Ink` end to end: I read that `Action` and `Ink` are re-exported by Door (`door/src/story.rs:16-17`) and that `preview` takes actions (`window/src/input/edit.rs:90`); the full Door path was not read.
- Thread-safety of `Cache` under concurrent use (whether `Draft` is `Send`/`Sync`) was not checked.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 3 (DEEP_UI_A-01, -06, -07) |
| Low | 7 (DEEP_UI_A-02, -03, -04, -05, -08, -09, -10) |

| Category | Count |
|---|---|
| B7 | 0 |
| B8 | 1 |
| B9 | 0 |
| B10 | 1 |
| B11 | 1 |
| B12 | 2 |
| C13 | 0 |
| C14 | 0 |
| C15 | 5 |
| C16 | 0 |
