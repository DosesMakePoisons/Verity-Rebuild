# SWEEP_3_STANDIN_PLACEMENT_WINDOW_STUDIO: Stage 1 broad sweep, slice 3: stand-in, placement, window, studio

**Index written by the lead. Everything below the index is the part reports, joined unchanged.**

Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available to this session. By the owner's decision of 2026-12-18 every part below was run by an Opus worker at medium effort as a substitute. Each worker reported itself as Opus 5.5 (`claude-opus-5-5`). These are not Sonnet results.

Each part was one fresh worker (agent type `general-purpose`, model `opus`, effort `medium`) that saw only its brief and its own files. The parts ran side by side and none saw another's report. The findings below are as filed; the verdicts on the Medium findings are in `VERIFIED_FINDINGS.md`. Low findings were not checked.

| Part | Read in full | High | Medium | Low |
|---|---|---|---|---|
| `SWEEP_3` | all of `crates/stand-in`, `crates/placement`, `crates/window`, `crates/studio` | 0 | 2 | 12 |
| **Slice total** | | 0 | 2 | 12 |

---

<!-- part SWEEP_3 begins, unchanged -->

# SWEEP_3: Stage 1 broad sweep, slice 3 (stand-in, placement, window, studio)

## Run record

| Field | Value |
|---|---|
| Stage | 1, broad sweep (clarity-reader posture) |
| Slice | 3: `crates/stand-in`, `crates/placement`, `crates/window`, `crates/studio` (one part, list `/tmp/audit_work/slices/SWEEP_3.txt`) |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| **Model self-reported** | Opus 5.5 (`claude-opus-5-5`), as stated in my own system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result. |

## Files inspected

### Read in full (all 50 assigned files)

- `crates/placement/Cargo.toml`
- `crates/placement/src/columns.rs`
- `crates/placement/src/lib.rs`
- `crates/placement/src/placed.rs`
- `crates/placement/src/placed/view.rs`
- `crates/placement/tests/cases.rs`
- `crates/placement/tests/cases/view.rs`
- `crates/stand-in/Cargo.toml`
- `crates/stand-in/src/lib.rs`
- `crates/stand-in/tests/cases.rs`
- `crates/studio/Cargo.toml`
- `crates/studio/src/code.rs`
- `crates/studio/src/code/parse.rs`
- `crates/studio/src/code/plan.rs`
- `crates/studio/src/code/units.rs`
- `crates/studio/src/lib.rs`
- `crates/studio/src/pages.rs`
- `crates/studio/src/pages/commands.rs`
- `crates/studio/src/pages/dockets.rs`
- `crates/studio/src/pages/roles.rs`
- `crates/studio/src/pagination.rs`
- `crates/studio/src/pagination/allocation.rs`
- `crates/studio/src/pagination/flow.rs`
- `crates/studio/src/pagination/output.rs`
- `crates/studio/src/pagination/protection.rs`
- `crates/studio/src/pagination/session.rs`
- `crates/studio/src/pagination/settle.rs`
- `crates/studio/src/panel.rs`
- `crates/studio/tests/allocation.rs`
- `crates/studio/tests/cases.rs`
- `crates/studio/tests/code.rs`
- `crates/studio/tests/dockets.rs`
- `crates/studio/tests/flow.rs`
- `crates/studio/tests/flow/exit.rs`
- `crates/studio/tests/folios.rs`
- `crates/studio/tests/pages.rs`
- `crates/studio/tests/pagination.rs`
- `crates/studio/tests/protection.rs`
- `crates/studio/tests/reservations.rs`
- `crates/studio/tests/support/story.rs`
- `crates/window/Cargo.toml`
- `crates/window/examples/page.rs`
- `crates/window/src/camera.rs`
- `crates/window/src/input.rs`
- `crates/window/src/input/edit.rs`
- `crates/window/src/letters.rs`
- `crates/window/src/lib.rs`
- `crates/window/src/raster.rs`
- `crates/window/tests/cases.rs`
- `crates/window/tests/cases/input.rs`

### Read in part

- None.

### Assigned but not read

- None.

### Other files opened for reference

- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_3.txt` (in full).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (in full).
- `docs/CODE_STANDARD.md` lines 40–229 (sections 2 tail to 12).
- `maps/ARCHITECTURE.md` (in full).
- `docs/BUILD_GUIDE.md` lines 427–546 (sections 9–11) and 746–817 (sections 19–20).
- `crates/document/src/fixtures.rs` lines 1–64 (to compare test fixtures).
- Searched only with `grep` (lines quoted in findings, files not read): `crates/text-seam/src/{cache.rs,flow.rs,cursor.rs}`, `crates/text-seam/tests/cases.rs`, `crates/door/src/story.rs`, `desktop/src/**` (studio, placement and `dedicated_first` call sites).

## Findings

### A1 Silent fallbacks and swallowed errors

**None found.** I checked every `unwrap_or*`, `ok()`, `if let`/`let … else` and ignored-outcome site in the slice's source. The ones I looked at closely are correct or unreachable: `DocketPlan::record` (`crates/studio/src/code/plan.rs:44-51`) and `stage` (`crates/studio/src/pagination/flow.rs:88-94`) skip only `Outcome::NothingToDo`, and `Outcome` has just two variants (see the exhaustive match in `settle.rs:42-47`). `Session::apply` returning `Ok(false)` on a no-op is documented (`session.rs:118-128`). The glyph fallback in `letters.rs:77-82` is documented in `lib.rs:57`. `Diagnostic::at`'s `unwrap_or_default` (`code.rs:28-33`) only gets spans the parser itself produced. Files inspected: all the source files listed above.

### A2 Redundant defensive checks

### [SWEEP_3-01] `header()` always returns `Row::Header`, but three callers keep unreachable refusal branches
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/studio/src/code.rs:L54-L79` (`header`, `format_docket`); `crates/studio/src/code/plan.rs:L62-L65` (`DocketPlan::rename`); `crates/studio/src/code/plan.rs:L113-L116` (`plan_with_verified_empty_pages`)
- **What the code does:** `header` returns `Ok((owner, Row::Header { .. }))` and nothing else. `format_docket` destructures it with `let (owner, Row::Header { facts, .. }) = header(doc, id)? else { return Err("Expected a docket") }`. `plan_with_verified_empty_pages` repeats the destructuring with `"Missing header"`. The private `rename` matches the same row again and returns `"Expected a docket"`. `rename` has one caller, which passes that same header row.
- **Why it is a fault / suboptimal:** None of the three refusal strings can ever be produced. Each one looks like a real failure mode to a reader, and a test cannot reach it. The cause is the return type: `header` returns the wide `Row` enum when its callers only want the docket facts.
- **Human-idiomatic alternative:** Have `header` return `(&LiveRow, &DocketFacts, usize)`, or a small struct. Build the `Row::Header` only where a `Row` is really needed (`rename` → `DocketEdit::apply`). The else-branches then go away.
- **Verification hint:** Read `header` (`code.rs:54-70`): its only `Ok` builds `Row::Header`. Search the snapshot for `"Missing header"` and `"Expected a docket"`; no test asserts either.

### A3 Additive patching over reshaping

### [SWEEP_3-02] Docket source parser has a second, abbreviated grammar that the formatter never emits
- **Category:** A3
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/studio/src/code/parse.rs:L106-L112` (`Parser::policy`)
- **What the code does:** After `facing`, a source that starts with `first_number` takes an early-return branch. It sets only `numbering`, keeps every other pagination field from `prior`, and returns `vec![]` for the links. `format_docket` (`code.rs:85-97`) always writes the full nine-field form. So the short form exists only for input; it is used by tests (`crates/studio/tests/code.rs:118,244,300,344`) and by `desktop/src/book/tests.rs` (grep).
- **Why it is a fault / suboptimal:** It is a special-case arm added to the parser rather than a single grammar. The two forms are not symmetric: text in the short form cannot round-trip through `format_docket`, and the seven inherited fields come from `prior` without appearing in the source the author edited. If a pagination field is added later, someone has to remember both branches.
- **Human-idiomatic alternative:** Either make each field optional (default from `prior`) in one parse path, or drop the legacy short form and have the tests write the full form that `format_docket` produces.
- **Verification hint:** Confirm that `format_docket` never writes `first_number`. Confirm that a short-form plan yields `SetPagination` with `number_style`, `opening_page`, etc. copied from `prior` (`parse.rs:96-112`).

### A4 Awkward loops and state flags

### [SWEEP_3-03] `extend` uses one mutable index both to iterate and as the insertion position
- **Category:** A4
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/studio/src/pagination/allocation.rs:L149-L176` (`extend`)
- **What the code does:** `at` is set to the position after `last`. The loop walks `order.iter().skip(at)` and does `at = at.saturating_add(1)` after each push, then breaks on three different conditions. After the loop, `at` becomes the insertion index for `Change::AddPage(run.docket, at.saturating_add(offset), size)`.
- **Why it is a fault / suboptimal:** The loop's correctness depends on `at` advancing exactly in step with `hosts.push`. A reader has to work that out. If the loop is changed to skip a page without pushing it, insertions shift silently.
- **Human-idiomatic alternative:** Collect the adopted pages with `take_while` and compute the insertion position as `start + adopted.len()`. Or name the two roles separately (`next_index`, `insert_at`).
- **Verification hint:** Check that `at` is incremented only on the path that pushes (`allocation.rs:154-163`). The `allocation.rs` tests at `crates/studio/tests/allocation.rs:110-168` pin the current positions.

### A5 Re-invented helpers and copy-pasted blocks

### [SWEEP_3-04] Two constructors of `Placed` repeat the overrun refusal and the struct build
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/placement/src/placed.rs:L35-L50` (`Placed::collect`) and `crates/placement/src/placed.rs:L267-L295` (`Plan::place_cached`)
- **What the code does:** `collect` checks `answer.rows.iter().position(|row| row.run.overrun.is_some())`, returns `Error::Overrun(i)`, then builds `Placed { draft, plan, rows, remainder, engine }`. `place_cached` repeats the same check and the same struct literal instead of calling `collect`.
- **Why it is a fault / suboptimal:** Door's production path goes through `place_cached` (`crates/door/src/story.rs:265,279`, grep). The placement tests only exercise `place` → `collect`. A future change to the overrun rule or to `Placed`'s fields made in one copy will not reach the other, and the copy that ships is the untested one.
- **Human-idiomatic alternative:** Have `place_cached` call `Placed::collect(self, draft, answer)`, adjusting `collect` to take owned or `Arc` rows if needed.
- **Verification hint:** Compare `placed.rs:40-49` with `placed.rs:285-294`. Search `crates/placement/tests` for `place_cached`: there are no hits.

### [SWEEP_3-05] Identical 40-line test fixture block copied into each crate's test program
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/placement/tests/cases.rs:L9-L47` (`ok`, `length`, `fixture`) and `crates/stand-in/tests/cases.rs:L9-L47` (same names). Grep shows the same `"Rig notes"` fixture at `crates/text-seam/tests/cases.rs:20`.
- **What the code does:** Both test programs define the same `Check` alias, `ok`, `length` and a `ProjectStart` fixture with identical values, and both carry the header "adapted from the public page cases". `verity_document::fixtures` already provides `length` and a `fixture()` with the same names but different style values (`crates/document/src/fixtures.rs:21-59`).
- **Why it is a fault / suboptimal:** There are three hand-kept copies of the base style that the seam cases depend on (size 11, leading 20, space 3/4). If one changes, the engines' tests silently measure different inputs. That works against guide rule S8: the stand-in must pass the same seam cases as the real engine.
- **Human-idiomatic alternative:** Keep the seam-case fixture in one place, either the text seam's case module or a named variant in `verity_document::fixtures`, and import it.
- **Verification hint:** Diff `crates/placement/tests/cases.rs:9-47` against `crates/stand-in/tests/cases.rs:9-47`. Only line 2's used-by comment differs.

### A6 Narrating comments and premature ceremony

### [SWEEP_3-06] `allocate` takes a whole `Limits` but reads only `pages`; `allocate_contents` invents `passes: 4`
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/studio/src/pagination/allocation.rs:L186-L213` (`allocate`), `L250-L254` (`allocate_contents`), `L261-L284` (`plan`)
- **What the code does:** `plan(context, pages, limits)` uses `limits.pages` (L283) and never reads `limits.passes`. `allocate_contents` builds `Limits { passes: 4, pages: run.ends.len() }` only so it can call `plan`.
- **Why it is a fault / suboptimal:** This is an unused option in the sense of CODE_STANDARD §9. The magic `4` suggests a pass budget applies to contents allocation, but none does. Callers of `allocate` (desktop `linked.rs`, tests) build full `Limits` values whose `passes` field has no effect there.
- **Human-idiomatic alternative:** Make `plan`, and `allocate` if no ruling protects its signature, take a page budget (`usize`) and keep `Limits` for `Session::prepare`/`settle`, where `passes` is used.
- **Verification hint:** Search `allocation.rs` for `passes`: the only hit is the literal on L252.

No narrating-comment habit was found. Body comments in this slice mostly give reasons (for example `allocation.rs:55-56`, `:115`, `:256`; `plan.rs:191`).

### D17 Implementation-mirroring and tautological tests

### [SWEEP_3-07] Refusal-path tests assert only `is_err()`, so the named refusal is never checked
- **Category:** D17
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/studio/tests/code.rs:L309-L318` (`no_prefix_parsing_and_unicode_columns`). Representative others: `crates/studio/tests/dockets.rs:L115-L117`, `crates/studio/tests/pages.rs:L181-L197`, `crates/stand-in/tests/cases.rs:L196` and `L210-L214`, `crates/studio/tests/reservations.rs:L137,L161,L163`. There are 37 `is_err()` assertions across 9 of the slice's test files (pages 7, dockets 7, protection 6, reservations 5, folios 4, allocation 3, code 2, stand-in 2, window input 1).
- **What the code does:** `code.rs:309-318` feeds six malformed sources (`""`, `"page"`, missing id, an unclosed name, a bad escape `\q`, a missing `}`) and asserts only `plan_docket_edit(...).is_err()`. The parser has distinct diagnostics for these cases: `"Unclosed docket name"` (`parse.rs:203`) and `"Only quotes and backslashes may be escaped"` (`parse.rs:222`). A grep of the snapshot finds neither string, nor `"Reading order changed…"` / `"Docket changed…"` (`commands.rs:22,167`), nor `Failure::Unsupported("direction or alignment")` (`stand-in/src/lib.rs:25`), asserted in any test of these crates. Similarly, `stand-in/tests/cases.rs:196` asserts only that a right-to-left flow `is_err()`.
- **Why it is a fault / suboptimal:** Any error passes. If a stale-target check stops firing but a later check refuses for a different reason, the test stays green. The same happens if the escape branch regresses into a generic "Expected }", or if right-to-left is refused for an unrelated reason. These are refusal paths, and refusals are a designed outcome with fixed names (CODE_STANDARD §6). The weakened assertion lets the reason change unnoticed.
- **Human-idiomatic alternative:** Assert the exact error value or diagnostic (`reason`, span and line/column), as the same files already do elsewhere (for example `code.rs:270-275`, `dockets.rs:127-132`, `reservations.rs:138-141`).
- **Verification hint:** Swap the two refusal strings in `parse.rs:203` and `:222`, or make `Target::resolve` return a different `Err`, and check by reading that no assertion in `crates/studio/tests` names the changed text. Run `grep -c 'is_err()'` on the slice's test files for the count.

### [SWEEP_3-08] Zoomed drawing is checked only for being non-blank
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/window/tests/cases.rs:L201-L210` (`camera_limits_and_missing_pages`)
- **What the code does:** With `step: 2` the test asserts the image dimensions, then `assert_ne!(chart(&small), ["......"; 5].join("\n"))`.
- **Why it is a fault / suboptimal:** Any non-white pixel passes. A wrong divisor in `Camera::pixel` (`lib.rs:118-126`) or a wrong origin shift under zoom would still pass. The other F8 cases in the same file pin exact pixel charts.
- **Human-idiomatic alternative:** Pin the expected 6×5 chart, as `long_proof_f8_exact_pixels_and_repeated_crops` does at `cases.rs:111-116`.
- **Verification hint:** Read `cases.rs:209`. Rendering with `checked_div_euclid` replaced by any other non-trivial scaling would still pass this assertion.

### D18 Happy-path-only coverage

### [SWEEP_3-09] The `dedicated_first` placement mode used by the desktop has no test anywhere in the snapshot
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/placement/src/lib.rs:L89-L94` (`Plan::dedicated_first`), forwarded at `crates/placement/src/lib.rs:L111` (`Plan::place`) and `crates/placement/src/placed.rs:L279` (`Plan::place_cached`)
- **What the code does:** The builder sets `Plan.dedicated_first`, and the flag is forwarded on two separate paths: to `Flow::dedicated_first` in `place`, and as `CompositionPlan.dedicated` in `place_cached`. The desktop turns it on: `desktop/src/editor.rs:68` `.dedicated_first(true)` and `desktop/src/editor/resize.rs:33` `.dedicated_first(sample)` (grep). A grep for `dedicated` across `crates/` and `desktop/` finds it only in `text-seam/src/{cache,cursor,flow}.rs`, `placement/src/{lib,placed}.rs` and those two desktop source files. No test file mentions it.
- **Why it is a fault / suboptimal:** A layout mode that ships to the editor is never exercised. Every placement test runs with the default `false`. A regression in either forwarding path (for example `place_cached` passing `false`) or in the seam's room-zero rule (`cursor.rs:33-39`) would leave every test green.
- **Human-idiomatic alternative:** Add a placement case that composes the same draft with `dedicated_first(true)` through both `place` and `place_cached`, and asserts that paragraph zero alone occupies room 0.
- **Verification hint:** Run `grep -rln dedicated crates desktop --include=*.rs` and confirm that no path under any `tests/` directory appears. I did not trace whether some desktop test reaches `editor.rs:68` indirectly without naming the flag.

### D19 Orphaned private code and convention drift

### [SWEEP_3-10] `Layout::blanks` is validated and compared but nothing in the snapshot ever writes it
- **Category:** D19
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/studio/src/pagination.rs:L58-L59` (`Layout::blanks`); read at `crates/studio/src/pagination/settle.rs:L76-L81` (`validate`) and `L104` (`owner`)
- **What the code does:** `Layout` has a public `blanks: Vec<Identity>` ("Dockets needing a blank before their opening page"). `settle::validate` refuses duplicates or empty dockets in it, and the cycle diagnosis compares it. `flow` never sets it, and output parity is computed independently in `output.rs:91-105`.
- **Why it is a fault / suboptimal:** This is code for later (CODE_STANDARD §9). It is a second, unpopulated description of opening blanks beside the real one in `output_plan`. The validation rule at `settle.rs:76-81` has no test (grep finds `blanks` in no test file). If a measurer starts filling it, nothing checks that it agrees with `output_plan`.
- **Human-idiomatic alternative:** Remove the field and its two readers, or have `flow` fill it from `output_plan` and test the agreement. Either way needs the ruling flagged here, since the field is `pub`.
- **Verification hint:** Search the snapshot for `blanks` (shown above). The only hits are `pagination.rs:59` and `settle.rs:77,104`.

### [SWEEP_3-11] `DocketAction::check` is a placeholder gate that no production caller uses and the edit path bypasses
- **Category:** D19
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/studio/src/pages/commands.rs:L133-L144` (`DocketAction::check`); `crates/studio/src/pages/dockets.rs:L60-L64` (`DocketEdit::apply`)
- **What the code does:** `check` refuses every action except `Toggle` with `"Page growth and Undo cannot yet preserve docket edits"`. `DocketEdit::apply` calls `self.action().resolve(...)`, not `check`, so a rename, add, move or delete goes through regardless. The code-editor path applies a rename this way (`code/plan.rs:66-67`). Grep finds no use of `DocketAction` in `desktop/src`, so the gate is enforced by no caller at all.
- **Why it is a fault / suboptimal:** The "cannot yet" text reads as a temporary stub. The restriction it states holds only if a future caller remembers to call `check` before `apply`, while `apply` itself performs the edit the gate forbids. That is a check enforced only by the caller, and the caller does not exist.
- **Human-idiomatic alternative:** Decide where the restriction lives. Either `apply` refuses through the same rule, or the gate is removed once the restriction is lifted. Delete the placeholder text either way.
- **Verification hint:** `crates/studio/tests/pages.rs:173-176` asserts the placeholder for `Rename.check`, while `crates/studio/tests/dockets.rs:74` successfully applies `Rename` on the same kind of header.

### [SWEEP_3-12] Studio has ten test programs against guide rule X3; the other three crates have one each
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/studio/tests/{allocation,cases,code,dockets,flow,folios,pages,pagination,protection,reservations}.rs`; `#[path = "support/story.rs"] mod story;` at `allocation.rs:2-3`, `code.rs:2-3`, `flow.rs:4-5`, `protection.rs:2-3`, `reservations.rs:2-3`
- **What the code does:** Each top-level file under `crates/studio/tests/` is its own integration test program. The shared support module is compiled into five of them through `#[path]`. Placement, stand-in and window each use a single `tests/cases.rs` with submodules.
- **Why it is a fault / suboptimal:** BUILD_GUIDE §20 X3 ("One test program per crate", proposed) and CODE_STANDARD §7 ("the crate's one test program") are not followed in this crate, while the sibling crates follow them. The parallel pattern also duplicates helpers: `id`, `Test`, `FRONT`, `DEFAULTS` and `LIMITS` are redefined in several files.
- **Human-idiomatic alternative:** Make one `tests/cases.rs` with the current files as submodules, as the other three crates do.
- **Verification hint:** List `crates/studio/tests/*.rs` and compare with `crates/placement/tests/`.

### [SWEEP_3-13] Test string literals are mojibake (UTF-8 decoded wrongly several times over)
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/studio/tests/code.rs:L62`, `L75` (`six_dockets_and_escaped_names_round_trip`), `L300` (`no_prefix_parsing_and_unicode_columns`)
- **What the code does:** The literals hold sequences such as `RÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â©sum…` (bytes `c3 83 c6 92 c3 86 e2 80 99 …`, checked with `od`). A grep for that byte sequence across `crates/`, `desktop/` and `xtask/` finds it only in this file.
- **Why it is a fault / suboptimal:** Inferred: the intended text was something like "Résumé" and a short accented-plus-emoji name. Line 300's test is named for Unicode columns, but after the mis-decoding every character is 2 or 3 bytes, so a 4-byte (astral) character case is no longer exercised, if one was intended. The tests still pass, which hides the corruption.
- **Human-idiomatic alternative:** Restore the intended literals, preferably with `\u{…}` escapes so a re-encoding cannot corrupt them again.
- **Verification hint:** Run `sed -n '62p;300p' crates/studio/tests/code.rs | od -c`. The repeated `303 203 306 222` pattern is the classic double-encoded `Ã`.

### [SWEEP_3-14] Window tests open the Door fixture with a working-directory-relative path, unlike the example
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/window/tests/cases.rs:L39-L41` (`sample`); `crates/window/tests/cases/input.rs:L8-L12` (`capture`); compare `crates/window/examples/page.rs:L63`
- **What the code does:** The tests call `Capture::open(Path::new("../door/tests/fixtures/shared.bin"))`. The example builds the same path from `env!("CARGO_MANIFEST_DIR")`. `input.rs` adds a second `capture()` helper beside `sample()`'s inline open.
- **Why it is a fault / suboptimal:** Two conventions sit side by side for the same fixture. The relative form depends on the process's current directory being the crate root, which Cargo provides today but a different runner (for example a nextest config or IDE runner with a different cwd) need not.
- **Human-idiomatic alternative:** Build one helper from `CARGO_MANIFEST_DIR`, as the example does, and use it in both test modules.
- **Verification hint:** Read the three cited lines.

## Incidental observations outside my categories

- `crates/studio/src/pagination/session.rs:80-88,141-146`: `dirty` is a separate flag. After apply then Undo back to the saved revision it stays `true` (B8, shadow state).
- `crates/studio/src/pages/commands.rs:55-60`: `Edit::check(dragging: bool, library_source: bool, keeps_page: bool)`. Also `crates/window/src/input.rs:128,143` take an `extend: bool` mode (B9).
- `crates/studio/src/lib.rs:105-114`: `field_text` joins on whitespace before removing control characters, so `"a \u{7} b"` becomes `"a  b"` with a double space (C15).
- `crates/studio/src/pages.rs:77-91`: `rows_with_defaults` takes `page_count(docket)` sides from the `output_plan` stream without checking each side's `docket`, so it relies on both walks agreeing in order (B12).
- `crates/placement/src/lib.rs:72-74`: `Plan::new` reports too many frames as `Error::Flow(Failure::Rooms)`, borrowing the seam's failure, while `columns` uses its own `Error::Columns` for the same 65_536 limit (`columns.rs:16`).
- `crates/window/src/lib.rs:61`: drawing refuses any engine other than the literal `("stand_in", 1)`, which couples the window crate to the stand-in's identity string.
- `crates/studio/src/lib.rs:13`: the yes/no method `Target::text()` lacks the `is_` prefix that CODE_STANDARD §3 asks for.
- `crates/studio/src/panel.rs:85,88`: cell geometry uses the unnamed numbers `18` and `208` beside the named `COLUMN`, `PITCH` and `CELL_HEIGHT`.

## Instructions found in files (not followed)

- `maps/ARCHITECTURE.md:3` says it is made by `cargo xtask maps` and must not be edited by hand. I ran nothing and edited nothing.
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:116` says to verify with `git status`, and `:77` says to delegate lookups to a Haiku agent. I followed neither (no git, no sub-agents), per the owner's limits.
- `crates/window/examples/page.rs:149-154` is a program that writes a BMP to a path given on its command line. I did not run it.

## What I could not check by reading

- Whether any test is reached indirectly through a desktop test, such as a desktop test that calls `editor.rs:68` with `dedicated_first(true)` (SWEEP_3-09). I searched by name only and did not read the desktop tests.
- Whether the mojibake in `code.rs` (SWEEP_3-13) was ever different from the intended text. The original intent is inferred, not seen.
- Whether the relative fixture path (SWEEP_3-14) fails under any runner the project uses. Nothing was run.
- Whether the studio APIs that no `desktop/src` code uses outside tests (`pagination::Session`, `flow`, `protection::Intent`, `pages::roles::PageEdit`, `pages::dockets::DocketEdit`, `code::*`) are scheduled for a later build step. I record only that grep finds no production caller. This applies to SWEEP_3-10 and -11.
- Every claim about behaviour under change (what a test "would" miss) is inferred from reading the assertion and the code. No mutation was planted and no test was run.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 2 (SWEEP_3-07, SWEEP_3-09) |
| Low | 12 |
| **Total** | **14** |

| Category | Count | IDs |
|---|---|---|
| A1 | 0 | — |
| A2 | 1 | 01 |
| A3 | 1 | 02 |
| A4 | 1 | 03 |
| A5 | 2 | 04, 05 |
| A6 | 1 | 06 |
| D17 | 2 | 07, 08 |
| D18 | 1 | 09 |
| D19 | 5 | 10, 11, 12, 13, 14 |
