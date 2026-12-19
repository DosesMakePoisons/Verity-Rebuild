# DEEP_UI_C: Stage 2 deep system and correctness audit, desktop shell and editor

## Run record

| Item | Value |
|---|---|
| Stage | 2 (deep system and correctness audit), categories B7–B12 and C13–C16 |
| Slice | DEEP_UI_C: desktop shell and editor (`desktop/Cargo.toml`, `desktop/README.md`, `desktop/Recheck.ps1`, `desktop/src/{main,bar,display,editor,font,keyboard,view}.rs`, `desktop/src/editor/*.rs` non-test modules, `desktop/src/font/composition.rs`) |
| Model requested | opus |
| Effort requested | high |
| Model self-reported | claude-opus-5-5 (Opus 5.5) |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |

Stage 2 was specified for Opus 5.5 at high effort. This worker was started with model `opus`, effort `high`; the selector shows no version number.

## Files inspected

**Read in full (all 19 slice files)**
- `desktop/Cargo.toml` (31 lines)
- `desktop/README.md` (184)
- `desktop/Recheck.ps1` (35)
- `desktop/src/bar.rs` (697)
- `desktop/src/display.rs` (97)
- `desktop/src/editor.rs` (797)
- `desktop/src/editor/binding.rs` (65)
- `desktop/src/editor/editing.rs` (161)
- `desktop/src/editor/formatting.rs` (287)
- `desktop/src/editor/history.rs` (145)
- `desktop/src/editor/publication.rs` (390)
- `desktop/src/editor/resize.rs` (442)
- `desktop/src/editor/tools.rs` (601)
- `desktop/src/editor/typography.rs` (132)
- `desktop/src/font.rs` (509)
- `desktop/src/font/composition.rs` (440)
- `desktop/src/keyboard.rs` (259)
- `desktop/src/main.rs` (1216)
- `desktop/src/view.rs` (208)

**Read in part**
- None (no slice file).

**Assigned but not read**
- None.

**Other files opened for reference (to follow calls; read in part unless noted)**
- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE2_DEEP.md`, `/tmp/audit_work/slices/DEEP_UI_C.txt`, `/tmp/audit_work/slices/DESKTOP_TEST_MODULES.txt` (full)
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` L26–101; `docs/CODE_STANDARD.md` L89–192; `maps/ARCHITECTURE.md` (full); `docs/BUILD_GUIDE.md` L196–217, 284–308, 427–459, 506–540, 701–712
- `crates/document/src/story.rs` L68–81, 80–140, 370–376; `crates/document/src/publication.rs` L1–60, 100–200; `crates/document/src/story/actions.rs` L55–144; `crates/document/src/values.rs` L147–175; `crates/document/src/story/session.rs` L60–119; `crates/document/src/change.rs` L77–84 and `apply_group`
- `crates/door/src/story/editing.rs` L1–152; `crates/window/src/input.rs` (grep only)
- `desktop/src/book.rs` L76–101, 250–300, 448–455, 464–504, 790–830, 864 (grep); `desktop/src/book/native.rs` L1–45, 160–229, 290–360, 395–400, 495–566; `desktop/src/book/art.rs` L52–80; `desktop/src/book/pages.rs` L180–225; `desktop/src/book/workspace.rs` L338–397; `desktop/src/book/workspace/search.rs` L100–200; `desktop/src/book/transform.rs` L95–130, 348–387, 478–490; `desktop/src/book/scroll.rs` L178–223
- grep across `desktop/src` for page-size constants (`640`, `PageSize`, `paper_size`), `COLORS[`, `FAMILIES[`

## Findings

### B7 pass-through layer soup

### [DEEP_UI_C-01] Six one-line wrappers that only forward their arguments
- **Category:** B7
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/bar.rs:L71-L73` (`Bar::items` → `toolbar`); also `desktop/src/editor.rs:L239-L246` (`Editor::paint_page` → `paint_text`), `desktop/src/editor/tools.rs:L164-L166` (`line_guides` → `line_gaps`), `desktop/src/font.rs:L232-L234` (`Fonts::title_metrics` → `measure_title`), `desktop/src/editor/formatting.rs:L68-L70` (`mixed` → `selection_mix`), `desktop/src/editor/history.rs:L53-L59` (`export_steps` → `export_history`)
- **What the code does:** (read) Each method has a body that is a single call to a free function with the same arguments, in the same order.
- **Why it is a fault / suboptimal:** Code standard §9 says "No wrapper that only passes its arguments on". Each pair doubles the names a reader must follow for one operation. No wrong behaviour.
- **Human-idiomatic alternative:** Make the free function the method (move its body into the `impl`), or call the free function directly at the call sites.
- **Verification hint:** Read each listed span. Every body is one forwarding call.

### B8 shadow state instead of derived state

**None found.** Files inspected for B8: `editor.rs`, `editor/history.rs`, `editor/publication.rs`, `main.rs`, `bar.rs`, and for reference `book/native.rs` L160–229 and 290–360. Checked and found consistent (read): `Editor.revision` is bumped by every mutator I traced (`record`, `history`, `install_rect`), and `Live::sync` (native.rs L300–310) keys on it. `Editor.cached` is set consistently by `record` (history.rs L9–14) and `History::mark_cached`/`update` (native.rs L200–212).

### B9 boolean soup instead of state machines or enums

### [DEEP_UI_C-02] Text-input acceptance is decided by separate hand-written flag conjunctions that disagree on `drag`
- **Category:** B9
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/keyboard.rs:L36-L47` (IME `committed_text` gate)
- **What the code does:** (read) The IME commit path returns early, dropping the text, when any of eight conditions holds, including `self.drag`. The key path `press` → `dispatch_key` (keyboard.rs L93–) → `insert_key` (L183–190) inserts `text` through `self.editor.edit(Command::Text(s))` and never tests `self.drag`. A third list decides caret visibility (main.rs L265–276), and a fourth decides `Book::accepts_text` (book/transform.rs L478–486).
- **Why it is a fault / suboptimal:** "Can the user type now?" is one fact, but it is recomputed from about 15 independent fields (`App.drag`, `bar.field`, `bar.menu`, `tools.mode`, `tools.edge`, `active_frame()`, `tools.adjusting()`, the book transform state and others), and the copies already differ. Inferred consequence: while the mouse button is held during a text-selection drag, a typed key replaces the selection, but an IME-committed string is silently dropped.
- **Human-idiomatic alternative:** Replace the parallel flags with an interaction-state enum (Idle, Selecting, Dragging tool, Editing field, Menu open, and so on), or at least one `fn text_input_allowed(&self) -> bool` used by the key path, the IME path and the caret.
- **Verification hint:** Compare keyboard.rs L36–45 with the key path at L93–190 and main.rs L265–276. Grep for `self.drag` in keyboard.rs: it appears at L38 and L196 only.

### [DEEP_UI_C-03] Toolbar input fields are identified by bare `u8` codes whose meaning is spread across files
- **Category:** B9
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/main.rs:L888-L912` (`parse_field`)
- **What the code does:** (read) `parse_field` maps id `6` to Track (parsed as f32), ids `0..=5` to Leading/First/Left/Right/Before/After, and every other id (`_`) to `Format::Size`. `bar.rs:L346` creates `Input(i as u8)` from a loop index. `mark_input` (bar.rs L404–418) special-cases `id == 7` to highlight the Size menu.
- **Why it is a fault / suboptimal:** The mapping from number to field lives in three places, and the `_ => Size` arm turns any unexpected id into a size change. Adding a field means editing all three by hand. No wrong behaviour shown today.
- **Human-idiomatic alternative:** A `Field` enum (`Leading, First, Left, Right, Before, After, Track, Size`) carried by `Action::Input`, with `parse_field` matching on it exhaustively.
- **Verification hint:** Grep `Input(` and `id == 7` in `desktop/src`.

### B10 inverted hourglass splitting

### [DEEP_UI_C-04] `main.rs` holds CLI parsing, a BMP writer, a smoke-test state machine and field rules
- **Category:** B10
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/main.rs:L1-L1216` (whole file)
- **What the code does:** (read) The 1216-line file holds the event loop plus: `std::env::args()` scanned 13 times; a BMP writer (`b"BM"` at L141); a `--smoke` test state machine with test-only fields `App.smoke` and `App.original` (L74–75, L105–106) that also steer the shipped caret logic (L265–268); the field-to-`Format` rules (`parse_field`, L888–912).
- **Why it is a fault / suboptimal:** It conflicts with the proposed parts-table row "The program: Starting everything; no logic of its own" and with code standard §7 (at most 400 lines per file). Test-only state also lives in the release `App`.
- **Human-idiomatic alternative:** Parse arguments once into a struct, move the BMP writer and smoke runner into their own modules (smoke under `cfg` or a separate binary), and move `parse_field` next to the bar.
- **Verification hint:** `wc -l desktop/src/main.rs`; grep `std::env::args` and `smoke` in main.rs.

### B11 suboptimal primitives and hot-path waste

### [DEEP_UI_C-05] The per-face shape cache is cleared wholesale at 128 entries and is hit on every repaint
- **Category:** B11
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/font.rs:L44-L60` (`Face::shape`)
- **What the code does:** (read) It looks up a `RefCell` map keyed by the text piece. On a miss it shapes with rustybuzz, and when the map holds 128 entries it calls `cache.clear()` before inserting.
- **Why it is a fault / suboptimal:** Inferred: painting draws every visible line on each redraw, and the caret blink (`BLINK` = 530 ms, main.rs L26) triggers redraws while idle. With more than 128 distinct pieces on screen, each clear evicts the working set, so most words are reshaped on every frame. The magnitude was not measured.
- **Human-idiomatic alternative:** An LRU (or a larger bound sized to a page) instead of clear-all, or cache shaped lines per layout revision so a blink repaint does not reshape anything.
- **Verification hint:** Read L54–57. Follow `paint_text` → `font.draw` → `shape` to confirm it runs per line per redraw.

### [DEEP_UI_C-06] `Book::publish` runs after every routed input event, including pointer moves
- **Category:** B11
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/main.rs:L517-L526` (`App::input`)
- **What the code does:** (read) After `route_input(event)`, `input` calls `b.publish(&self.editor)` unconditionally. `publish` (book.rs L257–293) runs `live.sync`, then `art.capture`, which does a full `pages == self.observed` comparison (art.rs L54–56), then `self.saved_pages != self.doc.pages`.
- **Why it is a fault / suboptimal:** Two whole-vector `Page` comparisons happen per mouse-move event even when nothing changed. The cost scales with the page count. Pages hold metadata, not pixels, so this is bounded.
- **Human-idiomatic alternative:** Publish only when the routed event reports a change (a revision or page-generation counter), or keep a dirty generation number instead of comparing vectors.
- **Verification hint:** Read main.rs L517–526, book.rs L284–291 and art.rs L54–56.

### B12 boundary re-conversion

### [DEEP_UI_C-07] Typed tracking value goes through `f32` and `as i64`
- **Category:** B12
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/main.rs:L889-L895` (`parse_field`, id 6)
- **What the code does:** (read) `value.parse::<f32>()`, then `Format::Track((n * 10.).round() as i64)`.
- **Why it is a fault / suboptimal:** A user-typed decimal reaches a stored value through a binary float and an `as` cast. That conflicts with G1 (ruled: "A double reaches a record only through one named rounding… That rounding lives in Numbers"). It is bounded in practice: `edit_number` (keyboard.rs L226–259) limits input to five characters of digits, `-` and `.`, and `set_ink` clamps Track to (-10, 50) (formatting.rs L183). No wrong value shown.
- **Human-idiomatic alternative:** Parse the tenths as integers (split on `.`), or route through the Numbers crate's named rounding.
- **Verification hint:** Read main.rs L889–895. The same f64-then-`as` pattern appears in `resize.rs:L142` and `tools.rs:L169` (pointer deltas, which are interaction values under F4).

### C13 atomicity, durability and partial failure

### [DEEP_UI_C-08] Any paint error exits the program without the close and save check
- **Category:** C13
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/main.rs:L931-L936` (`redraw_event`)
- **What the code does:** (read) On `Err` from `self.paint(el)` it stores the error and calls `el.exit()`. By contrast, `CloseRequested` (L680–688) goes through `book.close(&self.editor)`, which can refuse or prompt, and input errors are shown as "Change declined" (L937–945).
- **Why it is a fault / suboptimal:** State at each step: edits since the last save exist only in memory. A paint error leaves the file on disk untouched and discards those edits, with no prompt. I did not trace a concrete reachable paint `Err` (see "What I could not check"), so this stays Low.
- **Human-idiomatic alternative:** Show the paint error in the bar and keep running, or route the exit through the same `book.close` path as `CloseRequested`.
- **Verification hint:** Compare main.rs L931–936 with L680–688.

### C14 unbounded work and missing limits

### [DEEP_UI_C-09] Saved undo history has no cap and is replayed with a full layout per step on open
- **Category:** C14
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/editor/history.rs:L123-L145` (`restore_history`)
- **What the code does:** (read) For every saved step it calls `Editor::restore_bound(cap, &t, binding)` (publication.rs L34–), which rebuilds fonts, the story and an `Interaction`, then `editor.current()` (a layout) to find two carets. `record` (history.rs L9–14) pushes one step per accepted change with no limit. `History::update` (book/native.rs L204–212) truncates to the cached length and then `extend`s, so persisted steps only grow. Each persisted step is an encoded copy of the whole story (native.rs `encode_stack`, L511–543).
- **Why it is a fault / suboptimal:** Inferred from the read code: typing records about one step per committed text edit, so file size and reopen time grow linearly with every edit ever made to the story, each step costing a full story copy on disk and a full layout on open. There is no bound or compaction.
- **Human-idiomatic alternative:** Cap the persisted stack (for example the last N steps), or persist deltas and lay out lazily when a step is actually undone.
- **Verification hint:** Read history.rs L9–14 and L123–145, and native.rs L204–212 and L511–543. Count how many `record` calls one typed word produces.

### C15 semantic and edge-case drift

### [DEEP_UI_C-10] The Leading control clamps to 96 while the editor itself writes leadings up to 258
- **Category:** C15
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/editor/formatting.rs:L251-L253` (`paragraph_style`, `Leading` arm)
- **What the code does:** (read) `f.leading = Some(len(v.clamp(8, 96))?)`. Elsewhere, `character_actions` (formatting.rs L232–236) sets leading to `n.clamp(8, 255) + 3` whenever a size change exceeds the current leading, and `fit_title` (typography.rs L99–104) stores a leading up to the frame height. The toolbar "+" sends `Set(make(n + delta))` from the current value (bar.rs L338–348).
- **Why it is a fault / suboptimal:** Scenario (traced by reading): select text, type 120 in the size field (`parse_field` → `Format::Size(120)`). The leading becomes 123. Pressing Leading "+" sends `Leading(124)`, which is clamped to 96, so "+" lowers the leading below the type size. The two ends of the range disagree. The same 8..96 clamp is in the gap drag, `tools.rs:L282-L284` (`dragged`).
- **Human-idiomatic alternative:** One leading range constant shared by every writer (for example 8..=258, or a range derived from the size), used by the Leading arm, the size-follow rule and the drag.
- **Verification hint:** Read formatting.rs L232–236 and L251–253 and bar.rs L338–348.

### [DEEP_UI_C-11] A title leading derived from `f32` glyph raster bounds is stored in the record
- **Category:** C15
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/editor/typography.rs:L94-L104` (`fit_title`)
- **What the code does:** (read) `ed.font.title_metrics(p, n)` returns `top` and `bottom` from `measure_title` (font.rs L236–262), which takes ab_glyph `px_bounds()` (f32) and stores `rect.min.y as i64` and `rect.max.y as i64` (L254–256, truncation toward zero). `fit_title` then stores `baseline = ((height - top - bottom) / 2).clamp(1, height)` as the paragraph's `leading` override in an `Action::Format`.
- **Why it is a fault / suboptimal:** A value computed by the rasterizer in floating point reaches the document record through `as` rather than through Numbers' one named rounding. That contradicts G1 (ruled), and also F4 (proposed: "Nothing drawn is ever read back into the document"). Inferred: the stored leading depends on rasterizer float details and truncates asymmetrically (toward zero for negative `top`).
- **Human-idiomatic alternative:** Compute title metrics from the font's integer units (units-per-em scaled with integer arithmetic), or pass the f32 bounds through the Numbers rounding before they reach `Overrides`.
- **Verification hint:** Read font.rs L245–256 and typography.rs L94–104.

### [DEEP_UI_C-12] `clip_paragraph` can slice with `lo > hi` when the frame's visible text is only whitespace
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/editor/publication.rs:L332-L337` (`clip_paragraph`), with `match_end` at L360-L366 and `isolate` at L307-L330
- **What the code does:** (read) `isolate` sets `lo = start` for the first paragraph and `hi = match_end(...)`. When first and last paragraph are the same (`i == j`), that is `p.text[..end].trim_end().len()`. `clip_paragraph` then does `p.text[lo..hi]`.
- **Why it is a fault / suboptimal:** Inferred: if every character from `start` to `end` is whitespace, and the character before `start` is the wrap space, `trim_end` makes `hi < lo`, and the slice panics (begin > end). `isolate` is reached from book/pages.rs `copy_story` (Duplicate page on a linked story), so the panic would lose unsaved work. Whether layout ever places a whitespace-only line at the head of a frame was not established, so this stays Low.
- **Human-idiomatic alternative:** `let hi = hi.max(lo);` in `match_end`'s caller, or return an error for an empty clip.
- **Verification hint:** Read publication.rs L320–337 and L360–366. Construct the case `start == end` on whitespace.

### C16 boundary and trust checks

### [DEEP_UI_C-13] The text-frame geometry rule is enforced only by desktop callers, in three copies
- **Category:** C16
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/editor/resize.rs:L418-L435` (`Editor::plan_rect`)
- **What the code does:** (read) `plan_rect` accepts any `[x, y, w, h]` that `Size::new` accepts and builds a plan. The rule that a frame is 48..=640 wide, 28..=840 high and inside the 640×840 page is checked separately: by `restore_plan` on reopen (publication.rs L211–218, which refuses "Invalid text frame"), by `book/transform.rs` `valid` (L125–129) before calling `plan_rect`, and by the drag clamps in `preview_resize` (resize.rs L147–165). The core `Frame::valid` (crates/document/src/publication.rs L108–115) checks only positive size and no overflow.
- **Why it is a fault / suboptimal:** The reopen check is stricter than what the save path enforces itself, so a new caller of `plan_rect` that skips the check can save a frame that the same program then refuses to open. This is a check enforced only by the caller.
- **Human-idiomatic alternative:** Put one `frame_in_page(rect, page_size)` check inside `plan_rect`, or better inside the document crate's plan construction, and have restore and transform call the same function.
- **Verification hint:** Compare resize.rs L418–435 with publication.rs L211–218 and transform.rs L125–129.

### [DEEP_UI_C-14] Ink colour and family indices are bounds-checked only at load, then indexed directly
- **Category:** C16
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/display.rs:L63` (`COLORS[ink.color as usize]`); also `font.rs:L185`, `font.rs:L375`, `bar.rs:L519` (`COLORS[...]`) and `bar.rs:L257` (`FAMILIES[s.family as usize]`)
- **What the code does:** (read) It indexes fixed arrays with `u8` fields from `Ink`. The core `Action::Ink` (crates/document/src/story/actions.rs L118–122) accepts any `u8`. Bounds are applied on load (`book/native.rs` palette mapping; publication.rs `restore_paragraph` L264–270).
- **Why it is a fault / suboptimal:** It is a latent panic that depends on every writer having clamped. I found no reachable path today, so it stays Low.
- **Human-idiomatic alternative:** `COLORS.get(i).copied().unwrap_or(DEFAULT)`, or newtype indices validated at construction.
- **Verification hint:** Grep `COLORS\[` and `FAMILIES\[` in `desktop/src`.

## Incidental observations outside my categories

- `desktop/Recheck.ps1:8`: the second `CARGO_TARGET_DIR` default is dead, because L3 has already set it.
- `desktop/src/main.rs:77`: `capture()` in the shipped binary falls back to a fixture path under `crates/door/tests/fixtures/shared.bin`.
- `desktop/src/main.rs:2`: `windows_subsystem` plus `main -> Result` means a startup error (a missing font or shared.bin) is invisible to a GUI user.
- `desktop/src/font/composition.rs:102`: Knuth-Plass and Balanced silently fall back to greedy above 300 cuts (also L137).
- `desktop/src/view.rs:55`: `paper_size.0 == 640` is used as a mode sentinel.
- `desktop/Cargo.toml:8`: direct typst crate dependencies (S3 is proposed, not ruled).
- `desktop/src/display.rs:87`: `swatch::deserialize` rejects any channel that is not a multiple of 257, so one such value fails the whole load. The doc comment at L67 says this is intended.
- `desktop/src/font.rs:25`: a process-wide `OnceLock` keeps a font read error, and fonts load only from `%WINDIR%\Fonts`.

## Instructions found in files (not followed)

- `desktop/README.md:7-10`: run `./Recheck.ps1` and `cargo test --locked --offline --release -- --ignored --test-threads=1 --nocapture`.
- `desktop/README.md:12`: open `bin/Verity.exe` under the proof folder.
- `desktop/Recheck.ps1:1-35`: a script that runs cargo test and build, file copies and `Start-Process`.
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:77`: delegate symbol lookups to Haiku (`lookup`). I started no sub-agents.

## What I could not check by reading

- Runtime magnitudes for DEEP_UI_C-05, -06 and -09: shaping cost, comparison cost, and file growth per edit.
- Whether any `paint` path returns `Err` in practice (DEEP_UI_C-08).
- Whether layout can put a whitespace-only line at the head of a frame (DEEP_UI_C-12).
- How winit delivers IME commit events on Windows during a held mouse button (DEEP_UI_C-02).
- Caching internals in `verity_door` beyond the `cache_token` behaviour that the desktop tests assert.
- Rasterizer float behaviour for `px_bounds` across ab_glyph versions (DEEP_UI_C-11).
- The full `Book::load` → `History::restore` call chain. It is inferred from book.rs L864 and native.rs L213–229, and was not traced line by line.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 5 (02, 09, 10, 11, 13) |
| Low | 9 (01, 03, 04, 05, 06, 07, 08, 12, 14) |
| Total | 14 |

| Category | Count |
|---|---|
| B7 | 1 |
| B8 | 0 |
| B9 | 2 |
| B10 | 1 |
| B11 | 2 |
| B12 | 1 |
| C13 | 1 |
| C14 | 1 |
| C15 | 3 |
| C16 | 2 |
