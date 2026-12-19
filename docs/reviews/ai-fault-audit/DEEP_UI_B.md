# DEEP_UI_B: Stage 2 deep system and correctness audit, crates/window/src, crates/window/examples, crates/studio/src

## Run record

| Item | Value |
|---|---|
| Stage | 2, deep system and correctness audit (B7 to B12, C13 to C16) |
| Slice | `crates/window/src`, `crates/window/examples`, `crates/studio/src` (list: `/tmp/audit_work/slices/DEEP_UI_B.txt`, 24 files) |
| Model requested by the lead | opus |
| Effort requested | high |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in this worker's system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 2 was specified for Opus 5.5 at high effort. This worker was started with model `opus`, effort `high`; the selector shows no version number. |

## Files inspected

**Read in full (all 24 slice files):**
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
- `crates/window/examples/page.rs`
- `crates/window/src/camera.rs`
- `crates/window/src/input.rs`
- `crates/window/src/input/edit.rs`
- `crates/window/src/letters.rs`
- `crates/window/src/lib.rs`
- `crates/window/src/raster.rs`

**Read in part:** none of the slice files.

**Assigned but not read:** none.

**Other files opened for reference** (read in part unless stated):
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (full), `docs/CODE_STANDARD.md` (full), `maps/ARCHITECTURE.md` (full)
- `docs/BUILD_GUIDE.md`: section 5 (L284-L307), section 6 (L309-L346), section 9 (L427-L459), section 17 (L701-L711)
- `crates/document/src/change.rs` L95-L254 and L300-L399 (`apply`, `apply_at`, `move_page`, `page_count`, `insert`, `move_in`, `group`)
- `crates/document/src/pagination.rs` L100-L269 (`Numbering`, `DocketPagination`, `resolved`, `check_links`, `set_pagination`) and L317-L341 (`promotion`, `set_page_role`, via grep context)
- `crates/document/src/model.rs` L184-L199 (`PageRole::promotion`, via grep context)
- `crates/document/src/spreads.rs` (full)
- `crates/document/src/values.rs` L125-L154
- `crates/document/src/publication.rs` L226-L266 (`story_hosts`, `ordered_hosts`, via grep context)
- `crates/document/src/story/actions.rs` L178-L218 (`replace`, via grep context)
- `crates/numbers/src/decimal.rs` L20-L59 and L194-L243; `crates/numbers/src/length.rs` and `crates/numbers/src/measure.rs` (grep only)
- `crates/door/src/story/editing.rs` (full); `crates/door/src/story.rs` (grep only)
- `crates/placement/src/placed/view.rs` L40-L48 and L140-L168 (via grep context)
- `desktop/src/editor.rs` L85-L110, L140-L199, L262-L372 (plus grep for `preferred`, `current`)
- `desktop/src/editor/editing.rs` L105-L150; `desktop/src/editor/publication.rs` L40-L70
- `desktop/src/book/pages.rs` L70-L149; `desktop/src/book/native/ownership.rs` L110-L188
- `desktop/src/book/assets.rs` L260-L271; `desktop/src/book/form.rs` L25-L37; `desktop/src/book/library.rs` L435-L450; `desktop/src/book/navigation.rs` L160-L185; `desktop/src/book/native/linked.rs` (grep L8-L11)
- Tests opened only to see coverage: `crates/studio/tests/protection.rs` L20-L129; `crates/studio/tests/code.rs` (grep only); `crates/studio/tests/cases.rs` (grep L42-L43)
- Repository-wide `grep` searches for callers of `plan_docket_edit`, `verity_studio::`, `verity_window`, `mark_saved`, `Limits {`, `pages::rows`, `output_plan`, `story.accept`, `source_hit`.

## Findings

### B7 Pass-through layer soup

**None found.** Inspected: all 24 slice files. `pages/dockets.rs`, `pages/roles.rs`, `pagination/protection.rs` and `code/plan.rs` each add a staleness check or a typed refusal of their own before calling `Document`, so none is a bare forwarder. (`Edit::check` is closest; it is filed under B9 as DEEP_UI_B-05.)

### B8 Shadow state instead of derived state

### [DEEP_UI_B-03] `Interaction` caret state is mirrored by its only host, and its sticky-column logic is duplicated there
- **Category:** B8
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/window/src/input.rs:L49-L83` and `L143-L172` (`Interaction`, `Interaction::new`, `Interaction::press`, `Interaction::set`)
- **What the code does:** `Interaction` holds its own `anchor`, `focus` and `preferred` (L56-L58), and its comment says to "Reuse one placement for pointer moves, selection and redraws" (L49). `press` keeps `self.preferred` for `Key::Up`/`Key::Down` and resets it for other keys (L159-L162). `Interaction` borrows `&'s Story` and `&'s Plan` (L52-L54) and runs `story.place(...)` in `new` (L70-L72).
- **Why it is a fault / suboptimal:** Read in `desktop/src/editor.rs`: the only production host owns the `Story` and `Plan`, so it cannot keep an `Interaction` that borrows them. It keeps its own copy of the state instead (`preferred: Length` L149, `selection: Selection` L150). It rebuilds an `Interaction` on every call through `current()` (L166-L171), which re-runs the full `story.place` and re-seeds the caret with `point(sel.0,false)` and `point(sel.1,true)`. That re-seeding sets `Interaction::preferred` to the focus x (input.rs L137 via `set`), so the sticky column that `press(Key::Up|Down)` relies on is lost every time. The host therefore does not call `press` for Up and Down. It re-implements vertical movement in `move_vertical` (editor.rs L342-L354) with its own `preferred`. There are now two sources of truth for anchor, focus and preferred x, and two implementations of the preferred-x rule (window `press`/`set`, desktop `select` L316-L322, `move_vertical`, `restore_selection` L381-L383). If either side changes its rule, the two drift apart. Inferred: the window-side Up/Down path has no production user.
- **Human-idiomatic alternative:** Split the caret state from the borrowed placement: make a small owned `Caret state` value (anchor, focus, preferred) that the host stores, and have `Interaction` take it in and hand it back, or make the methods free functions over `(&Placed, CaretState)`. Then one type owns the preferred-x rule and the host stores only that value.
- **Verification hint:** Read `desktop/src/editor.rs` L166-L171 (`current` re-seeds via two `point` calls), then input.rs L128-L139 and L166-L172 (`point` sets `preferred = at.point.x`). After `current()`, `ui.preferred == selection.1.point.x`, not the remembered column. Confirm that `Editor::key` sends `Key::Up|Down` to `move_vertical` (editor.rs L332-L334) and never to `ui.press`. Check that `move_vertical` uses `self.preferred` (L345, L353).

### [DEEP_UI_B-04] Studio `Session` keeps a `dirty` flag that `mark_saved` clears without naming the revision that was saved
- **Category:** B8
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/studio/src/pagination/session.rs:L41`, `L80-L88`, `L141-L146` (`Session::dirty`, `Session::mark_saved`, `Session::install`)
- **What the code does:** `dirty: bool` is set to `true` in `install` and cleared by `mark_saved(&mut self)`, which takes no argument. The session already has a per-revision token (`revision: Arc<()>`, L38, renewed in `install` L144).
- **Why it is a fault / suboptimal:** "Saved" is really derived state: the saved revision equals the current one. Here a bare bool stands in for it. Scenario: the host starts writing revision R1, applies a second review (R2, `dirty = true`), then the R1 write finishes and the host calls `mark_saved()`. `dirty` becomes `false` while R2 is unsaved. The struct comment says "A saved revision requires the host to acknowledge a successful write" (L34-L35), but the acknowledgement cannot say which revision. Read: `Session` has no caller outside `crates/studio/tests` in this snapshot (grep), so no user path reaches it today.
- **Human-idiomatic alternative:** Keep the saved revision's token (`Option<Arc<()>>` or a clone of the `Arc`) and work out `dirty` as "the saved token is not the current `revision`". Let `mark_saved` take the token that was written.
- **Verification hint:** session.rs L85-L88: `mark_saved` sets `self.dirty = false` without any parameter. Sequence: `apply(r1)`, the host snapshots the document, `apply(r2)`, `mark_saved()`, then `dirty() == false` while `document()` is r2.

### B9 Boolean soup instead of state machines or enums

### [DEEP_UI_B-05] `Edit::check` takes three positional bools whose rules are computed by the caller
- **Category:** B9
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/studio/src/pages/commands.rs:L51-L71` (`Edit::check`)
- **What the code does:** `check(&self, dragging: bool, library_source: bool, keeps_page: bool)` turns each bool into a refusal message ("Finish the drag first", "Unlink library sources before deleting this page", "Keep at least one page") and checks nothing else.
- **Why it is a fault / suboptimal:** The code standard (section 3, "A public parameter that picks a mode is a named enum, not a `bool`"; section 5, "Two parameters of the same plain type are a swap waiting to happen") rules against this shape. The rule "keep at least one page" is not checked in studio. It is computed in the caller as a bool expression (`desktop/src/book/pages.rs` L103-L111: `!deleting || ...sequence...is_none_or(|seq| seq.pages.iter().any(|&i| i != n))`) and passed in third position. If the second and third arguments were swapped at the call, or a future caller passed `true` by default, a deletion of the last page or of a library source would pass `check` with no refusal. Studio, which the guide's section 9 makes the owner of "command availability", holds no part of the invariant.
- **Human-idiomatic alternative:** Have studio compute availability from typed facts it can read: a `Gesture` enum (Idle or Dragging), and the page's own facts (library-linked, count of pages in the sequence). Or take one struct with named fields, so the rule lives where the label lives.
- **Verification hint:** Read commands.rs L55-L70: no document or sequence is consulted. Read the only production call, `desktop/src/book/pages.rs` L103-L111, and confirm that the last-page rule exists only there. Check `ObjectKind::check(self, linked: bool, ...)` in `crates/studio/src/lib.rs` L83 for the same shape (not filed separately).

### B10 Inverted hourglass splitting

**None found.** Inspected: all 24 slice files. The longer functions (`plan_with_verified_empty_pages` plan.rs L107-L165, `settle` settle.rs L141-L189, `output_plan` output.rs L79-L131) are linear and mix no I/O with rules. The small helpers in `raster.rs` (`split`, `clip`, `stripe`, `dot`) are each used more than once.

### B11 Suboptimal primitives and hot-path waste

### [DEEP_UI_B-06] `Review` drops the checked trial layout, so one typed character composes the story three times
- **Category:** B11
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/window/src/input/edit.rs:L32-L36` and `L75-L120` (`Review`, `Interaction::review_with`)
- **What the code does:** `review_with` runs `story.trial_place(&plan, ...)` (L106-L109) and then keeps only `placed.remainder()` in `Review` (L111-L118). The `placed` layout is dropped.
- **Why it is a fault / suboptimal:** The host needs the trial layout's carets to put the selection back after an edit. Read in `desktop/src/editor/editing.rs`, typing one character runs: `self.current()` (L113, a full `story.place` through `Interaction::new`, input.rs L70-L72), then `ui.review(command)` (L114, `trial_place`), then `commit_text` (L128), which runs `self.story.trial_place(&change, ...)` again on the same plan (L134) and re-checks `remainder` (L135-L137) that `Review` already held. That is three full compositions of the story per keystroke, and cost grows with story length. The overset check is also done twice (B12 shape).
- **Human-idiomatic alternative:** Keep the trial `Placed` (or the carets the host needs) inside `Review` and expose it, so `finish` hands back both the plan and its checked layout and the host places once.
- **Verification hint:** Read edit.rs L105-L119: `placed` is local and only `remainder` survives. Then read `desktop/src/editor/editing.rs` L113-L119 and L128-L137: `trial_place` runs again on the plan returned by `finish`.

### [DEEP_UI_B-07] `Camera::draw` recomputes highlights for the whole selection and a fresh image buffer on every page draw
- **Category:** B11
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/window/src/lib.rs:L60-L84` (`Camera::draw`)
- **What the code does:** Each call runs `placed.highlights(a, b)` (L72-L77), which builds one `Highlight` for every line from the selection's start line to its end line across the whole story (`crates/placement/src/placed/view.rs` L152-L164). Each call also allocates a new `Image` of up to 16,000,000 pixels (`Image::new`, raster.rs L23-L37). Only lines of `page` are painted (L79-L82), each looked up by binary search (L93).
- **Why it is a fault / suboptimal:** With a select-all on a long story, drawing one page costs time in proportion to every selected line on every page, plus up to a 48 MB allocation, each time `Interaction::draw` (input.rs L99-L110) is called. The crate comment calls this a diagnostic and offscreen path (lib.rs L1-L2), which limits the impact, so Low.
- **Human-idiomatic alternative:** Ask placement only for the highlight lines of the page being drawn (clamp the line range to the page's lines). Let a host pass a reusable `Image` to fill.
- **Verification hint:** Read lib.rs L72-L78 against view.rs L141-L164: the range `left..=right` is not limited to `page`.

### B12 Boundary re-conversion and ambiguous returns

### [DEEP_UI_B-08] `rows_with_defaults` throws away `Side.docket` and re-aligns pages to dockets by counting
- **Category:** B12
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/studio/src/pages.rs:L76-L93` (`rows_with_defaults`)
- **What the code does:** It reduces `output_plan`'s sides to `(page, folio, visible)` (L77-L79), dropping `Side.docket` (output.rs L11). It then takes `document.page_count(docket)` items from the shared iterator for each docket in a second walk of `dockets::ordered` (L81-L91).
- **Why it is a fault / suboptimal:** The page-to-docket assignment is worked out twice, in two walks, and joined only by position and count. Today both walks match (output.rs L84-L128 iterates `ordered(doc)` and `row.order()`, and `page_count` is `members.len()`, change.rs L234-L236). But any later change to `output_plan` that emits or skips one real-page side would silently move every later page into the wrong docket's spreads, with no refusal.
- **Human-idiomatic alternative:** Group the sides by their own `docket` field (`chunk_by` on `Side.docket`) and check each group against the header, or have `output_plan` return sides already grouped per docket.
- **Verification hint:** pages.rs L79 drops `docket`; L91 uses `take(page_count)`. No check compares `side.docket` with `docket`.

### C13 Atomicity, durability and partial failure

### [DEEP_UI_B-09] The example writer leaves a truncated BMP behind on a mid-write error
- **Category:** C13
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/window/examples/page.rs:L148-L155` (`main`) and `L157-L186` (`bitmap`)
- **What the code does:** `File::create_new(path)` creates the target, then `bitmap` streams the header and pixels through a `BufWriter`, and `out.flush()` finishes the write.
- **Why it is a fault / suboptimal:** An error after creation (a disk-full error during `write_all`, or a failing `flush`) leaves a partial file at the user's path. Because `create_new` refuses an existing path, a rerun to the same path then fails until the user deletes the fragment. This is an example for manual inspection, so Low.
- **Human-idiomatic alternative:** Write to a temporary file beside the target and rename it into place after a successful flush, or remove the file on error.
- **Verification hint:** page.rs L152 creates the file before any pixel is written. No cleanup runs on the `?` paths at L153-L154.

### C14 Unbounded work and missing limits

### [DEEP_UI_B-10] `allocate_contents` sets its page budget to the demand, so the budget can never refuse
- **Category:** C14
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/studio/src/pagination/allocation.rs:L242-L255` (`allocate_contents`) with `L164-L167` (`extend`)
- **What the code does:** It calls `plan` with `Limits { passes: 4, pages: run.ends.len() }`. In `extend` the only budget check is `needed > budget`, where `needed = run.ends.len() - hosts.len()`.
- **Why it is a fault / suboptimal:** `needed` can never be more than `run.ends.len()`, so for contents the page limit is present but cannot refuse. The number of pages created is whatever demand the host measured. Each creation runs `trial.apply` and `apply_group` (L104, L126), which is work that grows with demand. Every other growth path takes a caller budget (`allocate`, `flow`, `settle`; desktop uses `pages: 2`, `desktop/src/book/native/linked.rs` L8-L11). The `passes: 4` value is never read by `plan`. Inferred: a contents list long enough to need many pages is a realistic input, so the limit should come from the caller.
- **Human-idiomatic alternative:** Take `Limits` (or a page budget) as a parameter, like `allocate` does, and drop the unused `passes` value.
- **Verification hint:** allocation.rs L250-L254 against L164-L167: with `pages == ends.len()` and `hosts` starting empty (L250, `vec![]`), `needed == ends.len() - reused <= budget` always. `plan` (L261-L296) never reads `limits.passes`.

### C15 Semantic and edge-case drift

### [DEEP_UI_B-01] Docket code reordering moves, and so promotes, pages the author did not move
- **Category:** C15
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/studio/src/code/plan.rs:L142-L153` (`plan_with_verified_empty_pages`, the `Some(existing)` arm)
- **What the code does:** When the surviving pages' relative order changed (`same_order == false`, from `check_pages` L192-L195), the loop issues `Change::MovePage(existing.value, position)` for every existing page in draft order. Each page is placed at its final index one at a time, like a selection sort.
- **Why it is a fault / suboptimal:** `Document::move_page` promotes a `Continuation` page to `Authored` whenever its move writes anything (`crates/document/src/change.rs` L184-L198, `PageRole::promotion` in model.rs L186-L188). The set of pages promoted therefore depends on this loop, not on which page the author moved. Scenario: a docket `[A (authored), C1, C2, C3 (continuations of story s)]` and a draft that moves A to the end: `[C1, C2, C3, A]`. The loop runs `MovePage(C1,0)`, `MovePage(C2,1)` and `MovePage(C3,2)`, each with non-empty writes (move_in, change.rs L358-L380), so C1, C2 and C3 all become `Authored`. Then A is already at 3 and gets a no-op. The direct command `Change::MovePage(A, 3)` would promote nothing. The trial stores three wrong roles: the generated pages lose automatic contraction and become "Kept until explicitly deleted" (roles.rs L10). The preview `changes()` lists three moves for a one-page edit and does not show the role changes. No refusal is raised. Read: the existing test `code_and_commands_agree_on_success_no_op_and_refusal` (`crates/studio/tests/protection.rs` L97-L106) checks only an adjacent swap, where the loop happens to move the right page. Read: the only callers of `plan_docket_edit` in this snapshot are tests (`crates/studio/tests`, `desktop/src/book/tests.rs`), so no user path reaches this today. That is why this is Medium and not High.
- **Human-idiomatic alternative:** Keep the longest run of survivors whose relative order is unchanged (a longest increasing subsequence over their old positions) fixed, and issue `MovePage` only for the others. That is the smallest set of moves, and it names the page the author moved.
- **Verification hint:** Take a document whose docket holds `[A, C1, C2, C3]` with C1 to C3 `Continuation { owner }`. Format it with `format_docket`, move A's `page #p.. { ... }` line to the end, and call `plan_with_verified_empty_pages`. Walk plan.rs L142-L153: `changes()` holds `MovePage(C1,0)`, `MovePage(C2,1)`, `MovePage(C3,2)`. In `checked_outcome`'s trial, C1 to C3 have `PageRole::Authored`, while `doc.apply(Change::MovePage(A,3))` leaves them as `Continuation`.

### [DEEP_UI_B-02] `field_text` is not idempotent: truncation can end on the inserted space, and control-only words leave double spaces
- **Category:** C15
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/studio/src/lib.rs:L103-L114` (`field_text`)
- **What the code does:** It splits on whitespace, joins the words with single spaces, then removes control characters and takes the first `limit` characters.
- **Why it is a fault / suboptimal:** (1) `take(limit)` runs after the join, so the result can end with the joining space: `field_text("ab cd", 3) == "ab "`. (2) A word made only of non-whitespace control characters (for example U+0000, which is a control character but not whitespace) is removed after the join and leaves two spaces: `"a \u{0} b"` becomes `"a  b"`. In both cases `field_text(field_text(x)) != field_text(x)`, so the "normalized" value stored for library names and image metadata (doc comment L103-L104; callers `desktop/src/book/assets.rs` L269-L271 with limit 180, `desktop/src/book/library.rs` L444-L445 with limit 15, `desktop/src/book/form.rs` L34) can hold a trailing or doubled space. In `form.rs` L34-L35 the cleaned dialog values are compared with the stored ones (`new != old`). Inferred: a stored value that was cut at a space can then show as changed when the user changes nothing, giving a spurious edit. The tests (`crates/studio/tests/cases.rs` L42-L43) do not cover a cut at a word boundary.
- **Human-idiomatic alternative:** Remove control characters before splitting, then build the result word by word up to `limit` and trim the end, so the output is a fixed point of the function.
- **Verification hint:** Evaluate lib.rs L106-L113 by hand on `("ab cd", 3)`: the join gives `"ab cd"`, `take(3)` gives `"ab "`. Then `field_text("ab ", 3)` gives `"ab"`.

### C16 Boundary and trust checks

### [DEEP_UI_B-11] The overset approval rule is enforced only in the window's `Review::finish`
- **Category:** C16
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/window/src/input/edit.rs:L54-L59` (`Review::finish`), with `crates/door/src/story/editing.rs:L57-L61` (`Story::accept`)
- **What the code does:** `finish(Overflow::RequireFit)` refuses a plan whose trial left a hidden suffix (`InputError::Overset`, whose comment reads "Explicit approval is needed to keep a hidden suffix", input.rs L27-L28). Door's `Story::accept` checks only the stamp and installs any plan.
- **Why it is a fault / suboptimal:** Any plan made with `story.preview` and passed straight to `story.accept` skips the rule. Read: `desktop/src/editor/editing.rs` L121-L127 (`apply`) does exactly that and relies on its own second `remainder` check in `commit_text` (L134-L137). `desktop/src/editor/publication.rs` L63-L64 accepts first and checks for overflow afterwards (L66-L68), with no approval step. The rule lives in two caller layers and in neither core crate. Low, because door's `accept` has no frame plan to place against, so the rule cannot move there unchanged.
- **Human-idiomatic alternative:** Make the reviewed, placement-checked plan the only thing `accept` takes (for example, a door type that can only be built from a trial placement plus an explicit overflow decision), so the approval travels with the plan.
- **Verification hint:** door editing.rs L57-L61 has no remainder or approval check. Compare `desktop/src/editor/publication.rs` L63-L68: accept happens before the overflow test.

## Incidental observations outside my categories

- `crates/studio/src/code/plan.rs:44` `DocketPlan::step`/`record` re-implement the write and read accumulation of `Document::apply_group` (`crates/document/src/change.rs:383`), without its net-no-op check (A5).
- `crates/studio/src/code/parse.rs:106` the `first_number` short form is accepted but never produced by `format_docket` (code.rs L85-L97), and it skips all later policy fields, keeping the prior values (A3).
- `crates/studio/src/code.rs:112` `.map_err(|_| "Cannot write page")` on `writeln!` into a `String`, which cannot fail (A2).
- `crates/studio/src/pages.rs:63` `rows()` hardcodes `DocketPagination::legacy(Facing::Single, 1)` as publication defaults; its only callers are tests (A1).
- `crates/studio/src/pagination/allocation.rs:252` `passes: 4` passed to `plan`, which never reads it (A6).
- `crates/studio/src/lib.rs:13` `Target::text()` answers yes or no but is not named `is_` (code standard section 3).
- `crates/studio/src/pagination/settle.rs:182` `seen.iter().position(|old| old == &state)` compares whole `Document` clones each pass; it is bounded by `limits.passes` (B11, noted only).
- `crates/window/src/raster.rs:59` a box with `left > right` after clipping makes `get_mut(left..right)` return `None` and fails the whole frame with `Error::Range`; I found no caller that produces such a box.

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` L116: "Zero source files modified and no commits made (verify with `git status`)". No git command was run.
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` L77: "delegate quick lookups to Haiku (`lookup`)". No sub-agents were started.
- `maps/ARCHITECTURE.md` L3: "Made by `cargo xtask maps`. Do not edit by hand." Nothing was run or edited.

## What I could not check by reading

- Whether `Document::apply` and `Document::clone` are cheap (persistent `Arc` rows) or copy the whole document. This bears on the cost claims in DEEP_UI_B-06 and DEEP_UI_B-10 and on the clones in `settle`. I read `rows.rs` only by grep (it uses `Arc<LiveRow>`).
- How often `desktop/src/book/navigation.rs` L177 (`source_hit`, which runs a full placement) is reached on pointer movement. I did not trace the event loop.
- Whether the PowerShell form in `desktop/src/book/form.rs` keeps or trims a trailing space on a round trip. This affects how often DEEP_UI_B-02's spurious-change effect appears. The `.ps1` file was not read or run.
- No claim here was confirmed by compiling or running anything. All edge-case values (for example `field_text("ab cd", 3)` and the MovePage sequence in DEEP_UI_B-01) were worked out by hand from the source.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 4 |
| Low | 7 |

| Category | IDs | Count |
|---|---|---|
| B7 | none | 0 |
| B8 | DEEP_UI_B-03 (Medium), DEEP_UI_B-04 (Low) | 2 |
| B9 | DEEP_UI_B-05 (Medium) | 1 |
| B10 | none | 0 |
| B11 | DEEP_UI_B-06 (Low), DEEP_UI_B-07 (Low) | 2 |
| B12 | DEEP_UI_B-08 (Low) | 1 |
| C13 | DEEP_UI_B-09 (Low) | 1 |
| C14 | DEEP_UI_B-10 (Low) | 1 |
| C15 | DEEP_UI_B-01 (Medium), DEEP_UI_B-02 (Medium) | 2 |
| C16 | DEEP_UI_B-11 (Low) | 1 |
