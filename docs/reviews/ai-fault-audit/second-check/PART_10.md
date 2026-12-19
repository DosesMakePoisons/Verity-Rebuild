# Second check, part 10: SWEEP_4D-01..13 and DEEP_UI_E-01..14

**Who asked and why (roster A9):** on 2026-12-18 the owner asked for a check that every criticism in the AI-written fault audit is sound, with a recommended fix for each sound one. The code is not to be changed.
**Model:** Opus 5.5 (`claude-opus-5-5`), as my system prompt names it.
**Method:** I only read files and ran read-only git commands (`status`, `show HEAD:`, `diff HEAD`, `grep`). Nothing was compiled, run or tested. I also read one file from the local cargo registry, `rust_decimal-1.43.0/src/decimal.rs`, to settle a rounding question.

**Files read:**
- `docs/CODE_STANDARD.md` in full.
- `docs/BUILD_GUIDE.md`: lines 1-21 and sections 3-6, 12, 19 and 20.
- These slice files in full: `desktop/src/book/{transform.rs, transform/ui.rs, transform/rotate.rs, transform/context.rs, transform/marquee.rs, transform/render.rs, scroll.rs, art.rs, insert.rs, insert/formula.rs, insert/typeset.rs, insert/dialog.rs, insert/tests.rs, form.rs, object.rs, docks/rows.rs, docks/input.rs}`.
- These files in part:
  - `desktop/src/book/{docks/paint.rs, docks/sheets.rs, docks.rs, fields.rs, art/growth.rs, art/movement.rs, insert/trial.rs, insert/editor.ps1, library.rs, navigation.rs, overflow.rs, pages.rs, workspace.rs, studio.rs, assets.rs, native.rs, native/gestures.rs, regression.rs, regression/keyboard.rs}`
  - `desktop/src/{book.rs, main.rs, view.rs, editor/resize.rs}`
  - `desktop/{Cargo.toml, README.md}`
  - `crates/document/src/spreads.rs`
- Line numbers below are live as of today.

**Scope note:** `desktop/` is its own Cargo workspace with no `[lints]` table. The xtask gate does not run its tests (in-source `#[test]`, `book/regression*.rs`). `Recheck.ps1` runs them through `cargo test`. CODE_STANDARD scopes its rules to "every crate in the workspace", and the build guide never names `desktop/`. So wherever a finding below applies a guide or standard rule to desktop code, whether that rule binds is the owner's call. I say so in each such finding.

## Summary table

| ID | filed severity | verdict | my severity | ruling first? |
|---|---|---|---|---|
| SWEEP_4D-01 | Medium | sound | Medium | no |
| SWEEP_4D-02 | Low | sound | Low | only if parsed into an enum at load |
| SWEEP_4D-03 | Low | sound (latent) | Low | no |
| SWEEP_4D-04 | Low | partly sound | Low | no |
| SWEEP_4D-05 | Low | sound | Low | no |
| SWEEP_4D-06 | Low | sound | Low | yes (saved `Step` shape) |
| SWEEP_4D-07 | Low | sound | Low | no |
| SWEEP_4D-08 | Low | sound | Low | no |
| SWEEP_4D-09 | Low | sound | Low | no |
| SWEEP_4D-10 | Low | sound | Low | no |
| SWEEP_4D-11 | Medium | sound | Low (test gap) | no |
| SWEEP_4D-12 | Medium | sound | Low (test gap; one open question) | yes (intended AVG over blanks) |
| SWEEP_4D-13 | Low | sound | Low | owner writes the comments |
| DEEP_UI_E-01 | Medium | sound | Medium (shape) | no |
| DEEP_UI_E-02 | Medium | sound | Medium | no |
| DEEP_UI_E-03 | Low | sound | Low | no |
| DEEP_UI_E-04 | Low | sound | Low | no |
| DEEP_UI_E-05 | Low | sound | Low | no |
| DEEP_UI_E-06 | Medium | sound (latent) | Medium | no |
| DEEP_UI_E-07 | Medium | sound | Medium | no |
| DEEP_UI_E-08 | Medium | sound | Medium | yes (do N5/N6/T1 bind desktop?) |
| DEEP_UI_E-09 | Low | sound | Low | no |
| DEEP_UI_E-10 | Low | sound | Low | no (restores the committed text) |
| DEEP_UI_E-11 | Low | sound | Low | yes (do N3/N8 bind desktop formulas; places shown) |
| DEEP_UI_E-12 | Low | sound (shape) | Low | no |
| DEEP_UI_E-13 | Low | partly sound | Low | no |
| DEEP_UI_E-14 | Low | sound | Low | yes (new load refusal) |

## Per-finding sections

### SWEEP_4D-01 Off-page drag snaps back and the release is silently discarded
- **Verdict:** sound.
- **Evidence:**
  - `transform/ui.rs:248-249` and `:460-464` replace any `candidate` error with `d.origin.clone()`.
  - On release, `:256-257` commits `d.trial`. `commit_transform` (`transform.rs:296-301`) then returns `Ok(())` with no change.
  - The error text from `valid` (`transform.rs:132`) never reaches the user.
- **Reach:** live today. Drag any object past the page edge: the selection jumps back to its start, not to its last valid position.
- **Severity:** Medium. A user error is swallowed, and the visible result looks wrong. It is recoverable.
- **Fix:**
  1. In `App::transform_event` (CursorMoved arm) and `App::drag_key`, match on `candidate(..)`. On `Ok`, set `d.trial`. On `Err`, keep the last good trial and store the message in a new `Drag.refusal: Option<String>`.
  2. Have `Session::hint` show `refusal` while it is set.
  3. On release, if `refusal` is set, commit the last good trial and report the refusal in `bar.message`.
- **Test:** add a regression test that drags art at x=500, w=100 by +50 units. It fails today because the rect returns to its origin. After the fix it passes: the rect stays at the last valid x (≤540) and the message is set.

### SWEEP_4D-02 Unknown chart style is drawn as points, with no refusal
- **Verdict:** sound.
- **Evidence:**
  - `typeset.rs:227` and `:231` test only for `"Line"` and `"Bar"`. Every other value falls through to circles (`:239-244`).
  - `Model::check` (`insert.rs:89-121`) never looks at `chart`.
  - The dialog offers only `Bar`, `Line` and `Points` (`editor.ps1:182`).
- **Reach:** latent. A value outside those three can only come from a hand-edited or foreign file.
- **Severity:** Low.
- **Fix:** in `Model::check`, refuse a `chart` that is not one of the three names ("Unknown chart style"). The saved bytes do not change. If you would rather parse `chart` into a serde enum at load, that is a reader-limit change, so it needs a ruling first.
- **Test:** in `insert/tests.rs`, give `Model::new("Graph")` `chart = "Pie"` and assert that `typeset::compose` returns `Err`. Today it returns `Ok`.

### SWEEP_4D-03 Paragraph field with no paragraph silently removes the field
- **Verdict:** sound (latent).
- **Evidence:**
  - `fields.rs:202-205`: `binding` evaluates `t.paragraphs[d.1?]`, so a `None` paragraph returns `None`.
  - `assign` (`fields.rs:271-282`) treats `None` as "Restore template defaults" and removes the field.
  - The only constructors (`fields.rs:158-167`) filter on `d.1.is_some()`. `search.rs:316` only matches existing actions.
- **Reach:** latent. A new caller that builds `Action::Paragraph` from a heading `Dest` would delete the user's field.
- **Severity:** Low.
- **Fix:**
  - `binding` returns `R<Option<Role>>`. For `Paragraph`, use `d.1.ok_or("Choose a paragraph")?` together with `t.paragraphs.get(..)` in place of the index.
  - `Default` stays the only path to `Ok(None)`.
- **Test:** add a desktop unit test that calls `assign(Action::Paragraph(Dest(j, None), false))` on a frame that has a field. Today that returns `Ok` and the field is gone. After the fix it returns `Err` and the field is unchanged.

### SWEEP_4D-04 Checks repeated where an earlier line settles them
- **Verdict:** partly sound. The `rotation_key` half is sound. The `angle` half fails: the empty-map test is not purely redundant.
- **Evidence:**
  - `rotate.rs:59` returns early when Enter is pressed and `angle_value(s)` fails. `s` is not changed before `:65` calls `angle_value(s)?` again, so that `?` can never fire.
  - In `transform.rs:59-63`, `angle` returns early on an empty map. That early return skips `key()`, which allocates a `String` through `format!`. `angle` runs for every item in `items()` and on every hit-test and paint, so the early return is a cheap fast path, though nothing says so.
- **Reach:** comment only / clarity.
- **Severity:** Low.
- **Fix:**
  - In `rotation_key`, match `angle_value(s)` once inside the Enter arm, with `Err(_) => return Ok(())`.
  - In `angle`, keep the fast path and add a one-line comment saying why: it avoids building the key when no item is rotated. Alternatively, use `p.angles.get(..)` with a borrowed key.
- **Test:** none needed; behaviour is unchanged.

### SWEEP_4D-05 Unreachable wildcard in `Workspace::change` returns success
- **Verdict:** sound, with one correction: there are two callers, not one.
- **Evidence:**
  - `docks/input.rs:78` has `_ => return Ok(())`.
  - The callers are `workspace.rs:429-430` (the five layout variants) and `library.rs:394` (`Do::Show`). Both pass only handled variants.
  - `desktop/Cargo.toml` has no lints, so `wildcard_enum_match_arm` (CODE_STANDARD §2) is not enforced there.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** add a private `enum LayoutCommand { Preset(usize), Lock, SaveLayout, Reset, Show(Panel) }`, built at the two call sites. That makes a missing arm a compile error. The smaller alternative is a fallback arm that returns `Err("Not a layout command")`. Whether §2's lint list binds `desktop/` is the owner's call.
- **Test:** none needed for the enum. For the fallback form, a unit test asserts that `change(Do::Preview)` is `Err`.

### SWEEP_4D-06 Artwork undo dispatches on several optional step fields
- **Verdict:** sound.
- **Evidence:**
  - `art.rs:153-162` is an `if let` chain over `insert`, then `movement`, then `growth`.
  - `art.rs:171` reads `step.growth.is_none() && step.movement.is_none() && step.insert.is_none()`.
  - `git diff HEAD -- desktop/src/book/art.rs` shows that the current uncommitted change added `insert` in exactly this way: one more `Option`, plus one more `&& step.insert.is_none()`.
  - Exclusivity is checked in three places: `growth.rs:11-18`, `art.rs:109` (`check_sequence`, which `Movement::check` calls at `movement.rs:60`), and `movement.rs:79`.
- **Reach:** latent upkeep risk.
- **Severity:** Low.
- **Fix:** ruling first, because `Step` is saved (`art.rs:38-43`). Replace the parallel `Option`s with one `enum StepKind { Artwork, Frames(..), Growth(..), Insert(..), Movement(..) }` and match on it once. A serde representation that keeps today's JSON keys is possible.
  - Small first step without a ruling: add `fn kind(&self) -> StepKind<'_>` (a borrowed view), built and checked in one place, and match on that in `object_history` and `validate_stack`.
- **Test:** a `validate_stack` case that has both `insert` and `movement` set is refused.

### SWEEP_4D-07 Counter flags and index counters
- **Verdict:** sound.
- **Evidence:**
  - `docks/rows.rs:85-112` builds a `Vec<bool>`, filters it, and keeps `count` only to test `count == 0`.
  - `docks/sheets.rs:20-37` mutates `i` inside `Action::BUTTONS.map` to index a parallel geometry array.
- **Reach:** clarity only.
- **Severity:** Low.
- **Fix:**
  - In `output_rows`, use one loop that pushes an overset row per story. Compare `rows.len()` before and after the loop to decide whether to add "No overset stories".
  - In `buttons`, use `std::array::from_fn(|i| (Action::BUTTONS[i], GEOMETRY[i]))` with a named `GEOMETRY` const.
- **Test:** none needed; behaviour is unchanged.

### SWEEP_4D-08 Window-to-canvas pointer conversion copied into every handler
- **Verdict:** sound.
- **Evidence:** `grep` for `position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT)` finds eight sites:
  - `docks/input.rs:163`
  - `docks/sheets.rs:109`
  - `transform/context.rs:211`
  - `transform/marquee.rs:162`
  - `transform/rotate.rs:117`
  - `transform/ui.rs:245`
  - `workspace/search.rs:239`
  - `book.rs:737`, inside a longer expression

  A ninth variant in `main.rs:594` and `:989` uses `.floor()` and `header_height(..)`.
- **Reach:** latent upkeep risk.
- **Severity:** Low.
- **Fix:** add one `pub(crate) fn canvas_point(p: PhysicalPosition<f64>) -> (i64, i64)` beside `header_height` in `bar.rs`, using the same floor that `main.rs` uses, and call it at all nine sites.
- **Test:** none needed. The existing regression tests that drive the pointer (`move_pointer`) cover it.
- **Related:** DEEP_UI_E-05 (screen-to-page rounding). Not a duplicate.

### SWEEP_4D-09 Angle text parsing duplicated with different messages
- **Verdict:** sound.
- **Evidence:**
  - `rotate.rs:48-54` (`angle_value`) and `ui.rs:290-297` (`finish_transform_field`, `i == 4`) do the same thing: parse `f64`, check it is finite and at most 3600, multiply by 10 and round.
  - Their messages differ: "Enter an angle" / "Angle outside range" against "Enter a number" / "Value outside transform range".
- **Reach:** latent drift.
- **Severity:** Low.
- **Fix:** in `finish_transform_field`, call `angle_value(&s)` for `i == 4`, and keep the current parse for fields 0-3.
- **Test:** none needed; behaviour is unchanged apart from the message.

### SWEEP_4D-10 Rotate dialog hit areas repeat the drawing coordinates
- **Verdict:** sound.
- **Evidence:**
  - Drawing uses `BUTTONS` (`rotate.rs:3`, drawn at `:42-45`, y range `166..201`) and the field pad `[22,78,190,118]` (`:33`).
  - `rotation_click` (`:88`, `:91`, `:103`) writes the same numbers again as literals.
- **Reach:** latent: moving a button changes what is drawn but not what is clicked.
- **Severity:** Low.
- **Fix:**
  - Add `const FIELD: [i64; 4] = [22, 78, 190, 118]` and `const BUTTON_ROW: (i64, i64) = (166, 201)`.
  - In `rotation_click`, find the button with `BUTTONS.iter().find(|(_, l, r)| (*l..*r).contains(&x))` and dispatch on its label.
- **Test:** none needed. The existing `studio_fix_rotation_actions` (`regression.rs:1490`) clicks Apply.

### SWEEP_4D-11 Rotated-alignment test uses the code under test as its oracle
- **Verdict:** sound.
- **Evidence:**
  - In `transform.rs:444-465`, both sides of `:460` and `:462` go through `envelope` and `extent`.
  - Planting `fn extent(rect, _) -> Rect { rect }` leaves every assertion true, because `visual` and the aligned item change together.
  - I recomputed the audit's expected values: for `[75,180,130,90]` at 900, `extent` gives `[95,160,90,130]`, and Align left to the page gives `rect[0] == -20`.
  - `studio_fix_rotation_actions` (`regression.rs:1490-1520`) checks only angles, not rects.
- **Reach:** test gap. The test is in-source in desktop, so `cargo test` runs it but the gate does not.
- **Severity:** Low. I differ from the filed Medium: no wrong behaviour is shown. X6 says a test that cannot fail is removed, but whether X6 binds desktop is the owner's call.
- **Fix:** keep the loop and add fixed expected values:
  - `assert_eq!(envelope(&pair[0]), [95,160,90,130])`
  - `assert_eq!(candidate(&pair[..1], Edit::Align(0))?[0].rect[0], -20)`
  - one group case computed by hand

  Planting the fault above then fails the test.

### SWEEP_4D-12 Formula functions beyond SUM and arithmetic have no value test
- **Verdict:** sound.
- **Evidence:**
  - `insert/tests.rs:22-32` checks only `sum`, `*`, `^2` and four errors.
  - `grep` finds no test of `AVG`/`AVERAGE`, `MIN`, `MAX`, `ABS`, `SQRT`, `SIN`/`COS`, a negative exponent or an inverted range.
  - A blank cell resolves to `ZERO` (`formula.rs:54-55`) and counts toward `values.len()` (`:115`), so `AVG` over `4, 6, blank` gives `3.33…`. `MIN` over a blank gives 0.
- **Reach:** test gap, plus one behaviour whose intent is unknown.
- **Severity:** Low as filed. It becomes Medium if you rule that blanks should be skipped, because the current result would then be wrong.
- **Fix:** ruling first on whether blanks are skipped (spreadsheet practice) or counted as zero. Then add one table-driven `insert_formula_functions` test in `insert/tests.rs` (X1) with named cases:
  - `MIN`, `MAX`, `AVG` and `ABS`, each with one value
  - `2^-2 → 0.25`, and `2^0.5` refused
  - an inverted range (`B3:B2`) refused
  - an unknown name (`=FOO(B2:B3)`) refused
  - `AVG` with a blank cell, set to the value you rule
- **Test:** planting `"MIN" => …max()` fails the new test.

### SWEEP_4D-13 Five files have no opening comment
- **Verdict:** sound.
- **Evidence:**
  - Line 1 of `docks/input.rs`, `docks/paint.rs`, `docks/sheets.rs`, `transform/render.rs` and `transform/ui.rs` is `use super::*;`.
  - The other non-test files in the slice open with `//!`.
- **Reach:** comment only.
- **Severity:** Low.
- **Fix:** you write each opening comment (CODE_STANDARD §8): what the file is for, where it fits, and what uses it. Whether §8 binds `desktop/` is your call. The sibling files suggest it does in practice.
- **Test:** none needed.

### DEEP_UI_E-01 Transform session keeps coupled modes in parallel fields
- **Verdict:** sound. I also found no reachable panic today.
- **Evidence:**
  - `transform.rs:20-37` has `dialog: bool` beside `field: Option<..>`, and `Drag.kind: usize` and `axis: u8` as codes.
  - `rotate.rs:32` and `:58` unwrap `field` whenever `dialog` is set.
  - `perform_transform` (`context.rs:326-330`) sets `dialog = true` after `choose_field(4)`. When `picked()` is empty (`ui.rs:276`), `choose_field(4)` leaves `field` as `None`.
  - `ui.rs:232-234` and `clear_object_selection` (`transform.rs:259-262`, called at `object.rs:48`) clear `field` but not `dialog`.
  - Today it is safe only because callers check the selection first (`context.rs:309`, `:317-321`) and because `route_input` runs `rotation_event` first (`main.rs:539-542`).
- **Reach:** latent. A panic in paint is one caller change away.
- **Severity:** Medium (shape).
- **Fix:**
  1. Smallest step: replace `dialog: bool` with `dialog: Option<(String, bool)>` so the dialog owns its own text. `draw_rotation` and `rotation_key` read from it, which removes both unwraps.
  2. Next: `Drag.kind` becomes `enum Gesture { Move, Size, Rotate }` and `axis` becomes `enum Axis { Free, X, Y }`. `Session::hint` and `drag_op` then match on names.
- **Test:** a regression test opens Rotate… and then calls `clear_object_selection` followed by a paint. Today it panics; after the fix it paints.

### DEEP_UI_E-02 Output dock rebuilds editors for linked and field stories on every paint
- **Verdict:** sound.
- **Evidence:**
  - Each paint runs `Book::panel` → `body` (`docks/paint.rs:21`) → `output_rows` (`rows.rs:50`) → `page_warnings` (`:84`).
  - `page_warnings` calls `projection(i)` (`:202`) and `field(i)` (`:213`). Both build a fresh `Editor` through `live.editor` (`library.rs:168`, `navigation.rs:145`; `native/ownership.rs:116-118` → `Editor::restore_bound`).
  - `story_overflow` runs for every story (`:93`).
  - `dock_click` (`input.rs:117`) and `dock_wheel` (`:211`) rebuild the same body.
  - The Output tab is the open tab in presets 3 and 4 (`docks.rs:84-99`). It is not open in General, the default (`active: 0`).
- **Reach:** live today with the Output tab open. The cost scales with the number of field and linked stories and is paid on each `request_redraw` (`main.rs:241`), which includes drag moves. The size of the cost is unresolved: it needs a timing run.
- **Severity:** Medium (a cost that grows with a realistic input).
- **Fix:**
  - Cache the Output rows in `Book` as `output: RefCell<Option<Vec<Row>>>`, following the `previews` pattern.
  - Clear the cache in `publish`, `invalidate_fields` and `invalidate_shared_text`.
  - Have `body`, `dock_click` and `dock_wheel` read the cached rows.
- **Test:** a desktop test with a counter behind `#[cfg(test)]` paints twice and asserts that `live.editor` was called once.

### DEEP_UI_E-03 Insert preview cache thrashes with seven or more inserts
- **Verdict:** sound.
- **Evidence:**
  - In `insert.rs:218-229`, a miss does `truncate(5)` then `push_front`, so at most 6 entries remain, one id each. A hit does not move its entry to the front.
  - `foreground` (`:244-251`) asks for every insert on the page, in the same order, on every paint.
  - With 7 or more inserts every lookup misses, and each paint re-runs `thumbnail` on the full 3× rendering.
- **Reach:** live today with 7 or more inserts on one page. Equations in a lab handout are a realistic case.
- **Severity:** Low.
- **Fix:** key a `BTreeMap<(String, u32, u32), RgbaImage>` and stamp each entry with a paint generation. After each paint, evict entries the paint did not touch. That bounds the cache by what is visible instead of by a fixed 6.
- **Test:** call `Preview::scaled` for 7 ids twice and assert that all 7 are cached after the first pass. A miss counter behind `#[cfg(test)]` stays at 7.

### DEEP_UI_E-04 Rotated text is rendered twice into full-frame buffers whatever the viewport
- **Verdict:** sound.
- **Evidence:**
  - In `transform/render.rs:35-44`, the buffers are `(r-l+32)*(b-t+32)` and `draw` runs twice. Only the viewport is composited (`:49-55`).
  - At scale 600, the page `[0,0,640,840]` gives buffers of 3872×5072 pixels. Two `u32` buffers come to about 157 MB on every paint, caret blinks included.
  - The callers are `book.rs:1029`, `workspace.rs:683` and `assets.rs:155`.
- **Reach:** live today at high zoom on a rotated frame.
- **Severity:** Low.
- **Fix:**
  - Clip the source to the rotated preimage of the visible viewport rectangle, plus a margin of 16, before allocating. That means four corners through `turn(.., -a)`, then a bounding box, intersected with the frame.
  - Set `source.size` and `source.offset` to that box.
- **Test:** add a unit test of a clipping helper (`fn visible_source(v, rect, a) -> Rect`): at scale 600 with an 800×600 viewport, the area is at most about 1.5× the viewport's diagonal box.

### DEEP_UI_E-05 Different screen-to-page conversions for the same gestures
- **Verdict:** sound.
- **Evidence:**
  - `ui.rs:171` rounds.
  - `book.rs:736-738` truncates toward zero with `*100/scale`.
  - `View::pixel` floors (`view.rs:39-52`).
  - `View::screen` takes the ceiling (`view.rs:137-140`).
  - `marquee::overlaps` uses a plain `f64` projection (`marquee.rs:80-84`).
  - A 3 px drag at 200% gives 2 units in Select and 1 in Type.
- **Reach:** live today: off-by-one positions between modes.
- **Severity:** Low.
- **Fix:** add `View::page_delta(self, n: i64) -> i64` with one documented rounding (nearest, half away from zero) and use it in `drag_op` and `object_input`. Leave `pixel` and `screen` as they are; they are a deliberate floor/ceiling pair.
- **Test:** a unit test asserts `page_delta(3)` at scale 200 is 2, plus a regression test that a 3 px art drag in Type mode moves 2 units.
- **Related:** SWEEP_4D-08.

### DEEP_UI_E-06 Two changed frames of one story install plans that overwrite each other
- **Verdict:** sound in mechanism. The reach is latent.
- **Evidence:**
  - `prepare` (`transform.rs:348-387`) builds one plan per change.
  - `plan_rect` (`editor/resize.rs:436-453`) copies all the editor's frames and changes one.
  - `install_rect` (`:454-459`) replaces the whole plan.
  - So for two frames of the same story, the second plan, built from the old frames, undoes the first. `commit_transform` still records both changes (`transform.rs:303-304`).
  - I found no UI path that puts two frames of one story on one page. The loader does not refuse such a file (`native.rs:510-520`).
- **Reach:** latent. Two-column stories, or a file that already has them, would reach it.
- **Severity:** Medium (latent wrong state, and undo would then break).
- **Fix:**
  1. Add `Editor::plan_rects(&self, &[(usize, Rect)]) -> Result<Prepared, String>`, which applies every change to one frame copy.
  2. In `prepare`, group changes by story index and build one plan per story.
- **Test:** a desktop test makes a story with two frames on one page, runs Ctrl+A and then ArrowRight, and asserts that both editor frames moved by 1. Today the first frame is unmoved.

### DEEP_UI_E-07 One-page publication: scroll or zoom panics in `constrain`
- **Verdict:** sound.
- **Evidence:**
  - In `scroll.rs:121-126`, with `count()==1`, `row==0` and odd `room`: `upper = room/2` and `lower = room - room/2 = upper + 1`. `i64::clamp` asserts `min <= max` in release builds too, so it panics.
  - `count()` is `spread_count(total)`, and only a total of 1 gives 1 under `Single`/`FirstRight` (`spreads.rs:18-22`, `scroll.rs:8-14`).
  - A one-page publication is reachable: `pages_delete_to_one_and_restore` (`regression.rs:2845-2868`) reaches `order == [7]`. That test never scrolls afterwards.
  - Every wheel event goes through this path (`main.rs:974` → `canvas_pan` → `constrain`), as does Ctrl+wheel (`:983`).
- **Reach:** live today.
- **Severity:** Medium. The process aborts and unsaved work is lost. The saved file is untouched.
- **Fix:**
  - In `Book::constrain`, give both bounds the same half: `let lower = (room - margin - …).min(upper);`.
  - Alternatively, compute `margin_low = room - room/2` once and use `upper = margin_low + …`.
- **Test:** extend `pages_delete_to_one_and_restore`, or add a new test, to call `a.canvas_resize` to a height that makes `room` odd and then `scroll_by(&mut a, 36.)`. It panics today and passes after the fix.

### DEEP_UI_E-08 Repeated quarter turns of a group drift
- **Verdict:** sound. I recomputed every value.
- **Evidence:**
  - Take A `[100,100,10,10]` and B `[120,100,11,10]`.
  - One `Turn(900)` gives A `[111,90]` and B `[110,110]`.
  - For the second turn, `extent(B)` at 900 gives `ey = ceil(0.5-1e-9) = 1`, so the pivot is (115.5, 105.5). The result is A `[121,101]` and B `[101,101]`.
  - One `Turn(1800)` from the start gives A `[121,100]` and B `[100,100]`.
  - The relevant code is `transform.rs:84-93` (`extent` rounds outward) and `:187-192` (`f64` `sin_cos`, then a bare `.round() as i64`).
- **Reach:** live today: "Rotate 90 clockwise" on a group. Undo repairs it.
- **Severity:** Medium.
- **Fix:** ruling first. The guide never names `desktop/`, and desktop already stores tenths of a degree, not N5 nanodegrees, so whether N6/T1/T4 bind it is your call. With or without that ruling, the drift fix is:
  - For multiples of 900, work in half-units: the pivot is `(l+r, t+b)` from the exact unrotated union (doubled), and item centres rotate as `(u,v)→(-v,u)`.
  - Then round each top-left once, half away from zero.
- **Test:** an X10-style repetition test asserts that two `Turn(900)` equal one `Turn(1800)` for the pair above.

### DEEP_UI_E-09 Marquee drawn in canvas coordinates into a strip buffer
- **Verdict:** sound.
- **Evidence:**
  - `paint_stack` passes `out[start*width..]` with `slice.offset.1 -= start` (`scroll.rs:150-155`) through `sheet` → `overlay` → `BoxDrag::paint` (`marquee.rs:41-61`).
  - `BoxDrag::paint` writes raw canvas rows `y..b`, and `View::rect` applies no offset (`view.rs:124-135`).
  - When the editing row is not the top row, the box is drawn `start` px low and clipped to the strip.
  - Selection hit-testing uses the full view (`marquee.rs:136-143`), so only the drawing is wrong.
- **Reach:** live today, visual only.
- **Severity:** Low.
- **Fix:** move `marquee.paint` out of `overlay` into `paint_stack`, after the row loop, using the full canvas view and buffer.
- **Test:** a regression test, using `workspace_pixels`, scrolls so the previous page shows, box-drags, and asserts that the box's edge colour `0x00786d` is at the pointer row.

### DEEP_UI_E-10 Mis-encoded dashes in insert grid refusals
- **Verdict:** sound, with one addition: the fault is new.
- **Evidence:**
  - `od -c` of `insert.rs:100` and `:109` shows `303 242 342 202 254 342 200 234` ("â€œ").
  - `git show HEAD:desktop/src/book/insert.rs` has the correct en dash (`342 200 223`). The mojibake came in with the current uncommitted edit.
  - `grep` finds no other mojibake in `desktop/`.
- **Reach:** live in the working tree. Users see the text in the dialog hint (`insert.rs:292-295`).
- **Severity:** Low.
- **Fix:** restore the two committed literals before committing: `git diff HEAD -- desktop/src/book/insert.rs` shows exactly these two lines. Check the editor's save encoding for the rest of that edit.
- **Test:** add to `insert_width_limits` (`insert/tests.rs:95`) an assertion that the error contains `"20–2000"`. It fails today.

### DEEP_UI_E-11 Formula division and trigonometry round implicitly
- **Verdict:** sound.
- **Evidence:**
  - `formula.rs:177` and `:115` use `checked_div`, which returns 28 significant digits, so `=1/3` prints 28 threes (`:32-33`).
  - `unary` (`:225-227`) uses `round_dp(10)`. The local registry source `rust_decimal-1.43.0/src/decimal.rs:1653-1655` shows that `round_dp` is `MidpointNearestEven`, whereas N3 says an exact half goes away from zero.
  - SIN, SQRT and the like are `f64`, and C3 defers roots and sine for the core.
- **Reach:** live today: long cells in rendered tables.
- **Severity:** Low.
- **Fix:** ruling first: do N3, N8 and C3 bind desktop formulas, and how many places should a cell show? After that ruling:
  - Divide and average to a stated place count with `round_dp_with_strategy(p, MidpointAwayFromZero)`.
  - Use the same strategy in `unary`.
- **Test:** add to the formula table test: `=1/3 → "0.3333…"` at the ruled places, and `=SQRT(…)` on a midpoint case.

### DEEP_UI_E-12 Artwork undo mutates live state before fallible steps
- **Verdict:** sound (shape). I found no reachable error at the risky points.
- **Evidence:**
  - In `art.rs:153-162`, `insert.replay` and `movement.trial` replace `live`.
  - Fallible steps follow: `go` (`:167`), `apply_frames` (`:170`), `move_anchors` (`:172`, translated per story with no rollback, `book.rs:821-837`), `refresh_positions` (`:190`), `reset_order` (`:193`) and `go` (`:198`).
  - `doc.pages` and `observed` are written at `:179-187`, but the stacks move only at `:212-213`.
  - The one reachable refusal I found (`prepare`'s "Undo the newer…") occurs only on frames steps, which have not touched `live` by then.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:**
  - Move the snapshot in `install_trial` (`insert/trial.rs:11-44`) into a small `Checkpoint { live, pages, stories, order, art, positions, browse, dirty }` with `take` and `restore` methods.
  - In `object_history`, take a checkpoint after the checks and restore it on any later `Err`.
  - Editors are not covered by that snapshot, so also re-run `apply_frames` with `!redo` for a frames step that fails part-way, or record which editors were installed.
- **Test:** a test with a plant behind `#[cfg(test)]` makes `go` fail after replay, and asserts that pages and live are unchanged and the step is still on the stack.

### DEEP_UI_E-13 PowerShell dialogs block the UI thread with no bound
- **Verdict:** partly sound.
- **Evidence:**
  - `dialog.rs:24` (`wait_with_output`) and `form.rs:18-25` (`.output()`) block on the event-loop thread, with no timeout or cancel.
  - The blocking while a dialog is open is the designed modal behaviour, so it is not a fault. The audit says as much.
  - What remains is a PowerShell process that stalls before it shows the dialog. That would hang the app with no way out but killing it.
- **Reach:** live only on a PowerShell failure. Rare.
- **Severity:** Low.
- **Fix:** the minimal fix is to wait for a "shown" handshake (the script writes one line to stderr once the form is visible) with a timeout of about 10 s. If the handshake does not arrive, kill the child and return "Dialog did not start". Moving the dialog to a worker thread is larger than the fault justifies.
- **Test:** a test script replaces `ShowDialog` with `Start-Sleep 60`, and the call returns `Err` within the timeout.

### DEEP_UI_E-14 Stored insert model is checked only on the way out
- **Verdict:** sound.
- **Evidence:**
  - The only non-test caller of `check()` is `typeset.rs:167`.
  - `validate_objects` (`book.rs:918-926`) does not check `insert`.
  - `run_dialog` passes the model to `editor.ps1`, where `NumericUpDown` Maximum 500 (`editor.ps1:184`), `FromHtml` (`:47`) or `Mark-Merges` (`:125-131`) throw. That raw stderr is returned as the message (`dialog.rs:25-27`), and `form.rs:26-28` does the same.
- **Reach:** latent. It needs a hand-edited or foreign file.
- **Severity:** Low.
- **Fix:**
  - Without a ruling: call `p.model.check()?` before the dialog in `App::technical` (`insert.rs:278-283`), so the user sees "Use 1–26 columns…" instead of PowerShell text.
  - Ruling first: also check every `Part` in `validate_objects`, which adds a new load refusal (a reader limit). Map a non-zero exit to a fixed message, and keep stderr for diagnostics. Fixed refusal names (§6) in desktop are your call.
- **Test:** give a `Model` 501 rows and assert that `technical` returns the check message. A pure unit test of a new `fn editable(&Model) -> R<()>` also works.

## New faults noticed in passing

None filed beyond what is above. Two notes for the owner:
- DEEP_UI_E-10 is new in the uncommitted working tree. The committed text is correct.
- The `git diff` for `art.rs` (cited under SWEEP_4D-06) shows the uncommitted change repeating the very pattern that finding describes.
