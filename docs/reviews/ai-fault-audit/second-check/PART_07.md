# Second check, part 07: SWEEP_4B (desktop shell, 18) and DEEP_UI_C (desktop shell and editor, 14)

**Who asked and why.** The owner asked on 2026-12-18 that every criticism in the AI-written fault audit be checked for soundness and that a fix be recommended for each sound one, without changing the code (roster A9).

**Model.** Opus 5.5 (claude-opus-5-5), as my system prompt names it.

**Method.** I read the code only. Nothing was built, run or tested. git was used for read-only status. Line numbers refer to the live working tree. The tree has uncommitted changes in `desktop/src/{main,keyboard,editor,...}.rs`, so some lines have moved since the audit's snapshot. I did not open VERIFIED_FINDINGS.md or SUMMARY.md.

**Files read.**
- Brief and rules: BRIEF.md; `docs/CODE_STANDARD.md` (all of it); `docs/BUILD_GUIDE.md` §3 (G1), §4, §5 (F1–F8), §9, §19 (H1–H14), §20 (X1–X15), §21; root `Cargo.toml` (the lint list).
- Audit reports: `SWEEP_4_CLI_DESKTOP_XTASK.md` (sections for SWEEP_4B); `DEEP_UI_C.md` (all of it).
- Desktop code read in full: `desktop/Cargo.toml`, `desktop/Recheck.ps1`, `src/main.rs` L1–720 and L880–1225, `keyboard.rs`, `display.rs` L55–97, `font.rs`, `font/composition.rs`, `editor.rs` L225–804, `editor/formatting.rs`, `editor/typography.rs`, `editor/history.rs`, `editor/publication.rs`, `editor/editing.rs` L95–226, `view.rs` L1–70.
- Desktop code read in part: `bar.rs` L1–120, L225–697; `editor/tools.rs` L150–300; `editor/resize.rs` L120–460.
- Read to follow callers: `book.rs` (`load`, `publish`, `close`, `ParagraphData`); `book/native.rs` L10–30, L190–243, L500–559; `book/transform.rs` (`valid`, `plan_rect` call, `accepts_text`); `book/pages.rs` (`copy_story`); `book/studio.rs` (`apply_swatch`); `book/workspace/search.rs` (`search_text`); `book/regression/keyboard.rs` L53–66.
- Outside `desktop/`: `crates/door/src/story/editing.rs` (`accept`); `crates/document/src/story/session.rs` (`accept`, `undo`); `crates/door/src/story.rs` (`measure`); `ab_glyph-0.2.32/src/outlined.rs` in the local cargo registry (`px_bounds`).
- Searches (grep across `desktop/src` and its test files) for refusal strings, `style[`, `COLORS[`, `FAMILIES[`, `parse_field`, `edit_number`, `swatch`, `std::env::args`, `self.drag`, `isolate`, `plan_rect` and callers.

**Which rules bind `desktop/`.** `desktop/` is a separate Cargo workspace (`desktop/Cargo.toml` L31 `[workspace]`). It is not in the root `members` list. The build guide never names it. The code standard's lint scope says "Every crate in the workspace". Wherever a finding applies H2, H9, H12, G1, F4, §7 or §9 to desktop code, the owner must rule whether that rule binds desktop. I say so in each such finding. The gate does not run desktop tests. `desktop/Recheck.ps1` L9 runs `cargo test` for them.

## Table

| ID | Filed | Verdict | Mine | Ruling first? |
|---|---|---|---|---|
| SWEEP_4B-01 | Medium | sound | Medium | Only if the fix refuses to start; not for a status message |
| SWEEP_4B-02 | Medium | sound | Medium | no |
| SWEEP_4B-03 | Low | partly sound | Low | no |
| SWEEP_4B-04 | Low | sound | Low | no |
| SWEEP_4B-05 | Low | sound | Low | no |
| SWEEP_4B-06 | Low | partly sound | Low | no |
| SWEEP_4B-07 | Low | sound | Low | no |
| SWEEP_4B-08 | Low | sound | Low | no |
| SWEEP_4B-09 | Low | sound | Low | no |
| SWEEP_4B-10 | Low | sound | Low | no |
| SWEEP_4B-11 | Low | sound | Low | Named constants: no. A struct: yes (saved field) |
| SWEEP_4B-12 | Low | sound | Low | no |
| SWEEP_4B-13 | Low | partly sound | Low | Owner: does §9 bind desktop? |
| SWEEP_4B-14 | Low | sound | Low | no |
| SWEEP_4B-15 | Medium | sound | Low | no |
| SWEEP_4B-16 | Low | partly sound | Low | no |
| SWEEP_4B-17 | Low | sound | Low | yes (does H2 bind desktop?) |
| SWEEP_4B-18 | Low | sound | Low | yes (do §7, H9, H12 bind desktop?) |
| DEEP_UI_C-01 | Low | sound | Low | Owner: does §9 bind desktop? |
| DEEP_UI_C-02 | Medium | sound | Medium | no |
| DEEP_UI_C-03 | Low | sound | Low | no |
| DEEP_UI_C-04 | Low | sound | Low | yes (do H9 and the §9 "program" row bind desktop?) |
| DEEP_UI_C-05 | Low | sound (size of the cost unresolved) | Low | no |
| DEEP_UI_C-06 | Low | sound (size of the cost unresolved) | Low | no |
| DEEP_UI_C-07 | Low | sound | Low | Owner: does G1 bind desktop? |
| DEEP_UI_C-08 | Low | sound | Low | no |
| DEEP_UI_C-09 | Medium | sound | Medium | yes (how many undo steps a saved file keeps) |
| DEEP_UI_C-10 | Medium | sound | Medium | no |
| DEEP_UI_C-11 | Medium | partly sound | Low | yes (does G1 bind desktop records?) |
| DEEP_UI_C-12 | Low | sound (reachability unresolved) | Low | no |
| DEEP_UI_C-13 | Medium | sound (latent) | Low | no |
| DEEP_UI_C-14 | Low | sound (latent) | Low | no |

## Per-finding sections

### SWEEP_4B-01 Non-file argument silently opens the template
- **Verdict:** sound.
- **Evidence:** `desktop/src/main.rs:169-172` `.filter(|p| p.is_file())` turns a missing path, a mistyped path or a directory into `None`. `Book::load(&cap, None)` (`book.rs:155-163`) then loads the embedded `tideline.json`. Only the `Err(msg)` arm (`main.rs:176-178`) sets `bar.message`.
- **Reach:** live today. `Verity.exe wrong.v11` opens the eight-page template with no word.
- **Severity:** Medium (agree). It is reachable and wrong, and it is recoverable.
- **Fix:** The filter also skips flags. `Recheck.ps1` L23 passes `"--check=…"` as the first argument, so the fix must keep that. Add `fn file_argument(arg: Option<OsString>) -> Result<Option<PathBuf>, String>` in main.rs:
  - no argument, or one starting with `--` → `Ok(None)`;
  - an existing file → `Ok(Some(path))`;
  - anything else → `Err("File not found: …")`.

  In `main`, send that `Err` down the same route as the `Err(msg)` arm: the message goes in the bar and the template opens, and under `--check=` the program returns the error. Test in `main.rs` `mod tests`: a case table (none, `--check=x`, a unique temp file under X5, a missing path, a directory) that expects the `Err` for the last two. It fails today because the function does not exist and the behaviour is silent. Refusing to start instead would change what the command-line argument does, so that version needs a ruling.
- **Duplicate of:** none.

### SWEEP_4B-02 Knuth-Plass and Balanced silently become greedy above 300 breaks
- **Verdict:** sound.
- **Evidence:**
  - `font/composition.rs:137-139`: `paragraph_breaks` returns `None` when `cuts.len() > 300`. `line` (L213-223) then calls `choose(…, mode == Balanced)`, which is `false` for Knuth-Plass, and `choose` returns at the first overflow (L92-94).
  - Balanced returns `last` at L102-104.
  - The toolbar still shows `mode_name(p.composition)` (`bar.rs:358-367`).
  - `supports` admits up to 4096 bytes (L183), so a paragraph of about 300 words reaches the bound.
  - A second silent route: when no feasible path exists, the `?` at L158 or L163 also returns `None`, for example when a word is wider than the column.
- **Reach:** live today on a long paragraph.
- **Severity:** Medium (agree). The requested composer is not applied, and nothing says so.
- **Fix:** Name the bound once in composition.rs (`const MOST_BREAKS: usize = 300`, used by `choose` and `paragraph_breaks`). Add `Fonts::optimizes(&self, p, size) -> Result<bool, Failure>` that counts the break opportunities. In `App::compose` (`main.rs:360-377`), add "N paragraphs too long for Knuth-Plass: greedy used" to `bar.report`. Test: a 301-word paragraph set to Knuth-Plass; assert the report names it. Today the report is silent.

### SWEEP_4B-03 Typed values are clamped or coerced without refusal
- **Verdict:** partly sound.
- **What holds:**
  - Track "9" → `Track(90)` (`main.rs:904`) → clamped to 50 (`formatting.rs:183`), stored as 5.0 with no refusal.
  - Leading is clamped to 8..96 (L252), indents to 120, spacing to 96 (L269-277).
  - Outside magazine mode, size is clamped (L180), while magazine mode refuses it (L105-110).
  - Unknown ids fall into `_ => Size` (`main.rs:920`).
- **What fails:** "nan" and "inf" cannot reach `parse_field` from the window. `edit_number` (`keyboard.rs:245-251`) admits only digits, `-` and `.`, five at most.
- **Reach:** live today (the clamps).
- **Severity:** Low (agree).
- **Fix:** In `parse_field`, check the range per field and return the existing "Enter …" style error. Keep the clamps only as guards. Take the leading range from DEEP_UI_C-10's shared constant. Test in main.rs tests: `parse_field(&6, "9")` is `Err`. Today it is `Ok(Track(90))`.
- **Duplicate of:** overlaps DEEP_UI_C-07 (the same Track line) and DEEP_UI_C-03 (the `_ => Size` arm).

### SWEEP_4B-04 Errors turned into empty values in UI helpers
- **Verdict:** sound.
- **Evidence:** every cited site is live and drops its `Err`:
  - `font.rs:163-164` (`width`) and `173-174` (`label`);
  - `bar.rs:493` `is_title().unwrap_or(false)`, beside `at_continuation()?` at L496;
  - `editor.rs:268-269` (`mark_slot`) and `279-280` (`source_hit`);
  - `main.rs:501` (`let Ok(proxy)`);
  - `tools.rs:237` (`let Ok(gaps)`);
  - `editor.rs:702` and `706` (`.ok()` on the gap preview).
- **Reach:** live today. The effects are confined to hints, labels, text fitting (`book/assets.rs:178` treats width 0 as "fits") and navigation (`book/threads.rs:433-434`, `book/navigation.rs:177`).
- **Severity:** Low (agree).
- **Fix:**
  - Make `mark_slot` and `source_hit` return `Result<Option<usize>, String>`. The three callers add `?`.
  - Use `?` in `tool_hint` for `is_title`.
  - Put the proxy error from `preview_tool` into `bar.message`.
  - Leave `width` and `label` alone or make them `Result`s, which is the owner's call.

  Test: no seam forces a layout failure today. Prove the change under X6 by planting an `Err` in `Editor::current` and checking that the threads and navigation tests now fail loudly.

### SWEEP_4B-05 Recheck.ps1 sets the build folder twice
- **Verdict:** sound.
- **Evidence:** `desktop/Recheck.ps1:3` sets `CARGO_TARGET_DIR` to `$root/target` when it is unset. L8 can never run and names `$root/build`. L4 has already placed the proof folder under the L3 value.
- **Reach:** dead line, comment-like.
- **Severity:** Low (agree).
- **Fix:** Delete L8. No test applies; it is a script.

### SWEEP_4B-06 Repeated guards in key and pointer dispatch
- **Verdict:** partly sound.
- **What fails:** the Alt/Super pair is not a duplicate. `keyboard.rs:84-86` stops Alt or Super with a character before `transform_key` (L87), `field_key` (L95) and the G-grab (L115). Without it, Alt+G in geometry mode would start a grab. L124-126 catches named keys later on.
- **What holds:**
  - Book-mode Escape calls `set_mode(Text)` (L103), which already calls `editor.mode(Text)`, then falls through to L110-111, which calls it again.
  - `main.rs:1077` `self.pointer.ok_or("missing pointer")` cannot fail after the `let … else` at L1074. Its spelling also differs from "Missing pointer" at L1056.
  - `publication.rs:376` and `382` both compute `self.slot_index() < slot`.
- **Reach:** comment only (no behaviour).
- **Severity:** Low.
- **Fix:**
  - Have the book Escape arm return after `set_mode`.
  - Bind `pos` once in `press_pointer`.
  - Compute `let forward = self.slot_index() < slot;` once in `edge_caret`.
  - Keep L84.

  The existing `routed_events` test (`main.rs:709`) covers the behaviour; no new test is needed.

### SWEEP_4B-07 Special cases on indent stepping, scaled history and zoom
- **Verdict:** sound.
- **Evidence:**
  - `formatting.rs:257-258` special-cases `old == 120`. A first indent typed as 100 still steps back to 52, off the 48 grid.
  - `resize.rs:367-376` `record_scale` pops whatever `title_size` pushed. That relies on `commit_text` recording at most once (`editing.rs:191-193`).
  - `view.rs:55` infers the view kind from `paper_size.0 == 640`. Today only `portrait` sets 640 (L21-38); book pages are all 640×840.
- **Reach:** latent. A new cap, a second `record` inside `apply`, or a landscape page would break these.
- **Severity:** Low (agree).
- **Fix:**
  - Step through a stop list `[0, 48, 96, 120]` (nearest stop below or above).
  - Have `title_size` take the step to record.
  - Store `minimum` on `View`, set by `fit` (100) and `portrait` (35).

  Test: `IndentStep(true)` from 100 gives 96 (today 52). The owner should confirm that 96 is the intended stop.

### SWEEP_4B-08 Smoke step machine and bool-to-index arithmetic
- **Verdict:** sound.
- **Evidence:**
  - In `main.rs:329-354`, the `2 if …` error arm must precede `2 =>`, and the `3 if self.book.is_some()` arm must precede `3 =>`.
  - `bar.rs:666` `for y in [147]` is a one-element loop.
  - Bool indexing appears at `bar.rs:370`, `388`, `523`, `526`, `editor.rs:336`, `tools.rs:206`, `main.rs:969-970` and `1148`.
- **Reach:** comment only.
- **Severity:** Low (agree).
- **Fix:**
  - Add `enum Smoke { Shown, Hidden, Restored, Changed, Undone }`, one arm per phase.
  - Use `if`/`else` for the two-way choices.
  - Replace the loop with one `v.rect`.

  These changes keep behaviour, so no new test. The `--smoke` run in `Recheck.ps1` still covers the machine.

### SWEEP_4B-09 Blocks re-implemented in several places
- **Verdict:** sound.
- **Evidence:**
  - The size rule appears at `bar.rs:244-248`, `bar.rs:429-433`, `formatting.rs:144-150`, and as `effective_size` at `editor.rs:769-775`.
  - The copies already take the paragraph size from different places. The toolbar and the mix use the local override `p.size`, while painting uses the resolved `source.measure(i).formats().size` (`editor.rs:717`). See NEW-07-1.
  - "Format every paragraph" appears at `formatting.rs:71-89` and `typography.rs:3-21`.
  - The advance reset appears at `formatting.rs:213-220` and `tools.rs:214-220`.
- **Reach:** upkeep, with one latent divergence.
- **Severity:** Low (agree).
- **Fix:**
  - Use `effective_size(ink, resolved_size)` everywhere, with the size from `formats()`.
  - Write `fn map_paragraphs(&self, f: impl Fn(Overrides) -> Overrides)` for the two whole-story formatters.
  - Write `fn advance_resets(p, i) -> impl Iterator<Item = Action>`.

  Test: see NEW-07-1.

### SWEEP_4B-10 Parallel fixed tables kept in step by hand
- **Verdict:** sound.
- **Evidence:**
  - `bar.rs:454-458` indexes a 16-name literal with `i` taken from `0..COLORS.len()` (L385). `COLORS` is `font.rs:114-117`.
  - `static DATA: [OnceLock; 64]` (`font.rs:25-27`) is indexed by `family*4 + style`. `FAMILIES` has 13 families (52 faces).
  - A 17th colour panics when the colour menu opens. A 17th family panics at `font.rs:27`.
- **Reach:** latent.
- **Severity:** Low (agree).
- **Fix:**
  - Use one table `SWATCHES: [(&str, u32); 16]` and derive `COLORS` from it, or index the names from it.
  - Make `FAMILIES` an array and size `DATA` as `[…; FAMILIES.len() * 4]`, or move the byte cache into `Fonts`.

  A compile-time `const _: () = assert!(…)` replaces a test.
- **Duplicate of:** related to DEEP_UI_C-14 (the same arrays indexed unchecked).

### SWEEP_4B-11 Paragraph style as a positional `[i64; 9]`
- **Verdict:** sound.
- **Evidence:**
  - `publication.rs:128-144` writes the order and L236 destructures `[m, a, s, l, x, y, z, b, d]`.
  - `clip_paragraph` writes `p.style[6] = 0; p.style[7] = 0` (L332-333).
  - Tests read `style[6]` at `book/regression.rs:104, 107, 117, 434` and `editor/long.rs:185, 349`.
  - `ParagraphData.style` is a saved field (`book.rs:45`).
- **Reach:** latent. A reorder in one place shifts every saved style.
- **Severity:** Low (agree).
- **Fix:**
  - First step, no ruling: `pub(crate) const FIRST: usize = 6; const BEFORE: usize = 7;` and the rest, beside `snapshot_version`, used by `clip_paragraph` and the tests.
  - Ruling first for a named struct, which changes the saved form.

  Test: an existing round trip already covers it; add `snapshot` then `restore`, asserting `first` and `before` are equal.

### SWEEP_4B-12 Stale "equal-width columns" comments
- **Verdict:** sound.
- **Evidence:**
  - `font/composition.rs:82` and `L122` describe "equal-width columns".
  - `planned_break` replans when "a new column may have a different width" (L354-356).
  - The solver itself assumes only first-line width against body width (`choose` L110; `paragraph_breaks` L147).
- **Reach:** comment only.
- **Severity:** Low (agree).
- **Fix:** The owner rewords both comments to state the solver's assumption: every line after the first has the body width, and `planned_break` replans on a column of another width. No test.

### SWEEP_4B-13 One-line forwarding wrappers
- **Verdict:** partly sound.
- **What holds:** six of the seven are pure forwards:
  - `editor.rs:246-253` (`paint_page`);
  - `bar.rs:71-73`;
  - `font.rs:231-235` (`title_metrics`);
  - `tools.rs:164-166`;
  - `formatting.rs:68-70`;
  - `history.rs:66-72`.
- **What fails:** `font.rs:191-198` `units` fixes `uniform = false` for `units_at`. That is a real narrowing of the call, not a bare pass-on.
- **Reach:** comment only.
- **Severity:** Low (agree).
- **Fix:** Move each free function's body into its method. Keep `units`. This changes no behaviour, so no test. Code standard §9 bans these wrappers, but whether §9 binds desktop is the owner's ruling.
- **Duplicate of:** DEEP_UI_C-01.

### SWEEP_4B-14 `sample_reflow_counts` asserts none of its counts
- **Verdict:** sound.
- **Evidence:** `editor.rs:439-460` asserts six paragraphs and `next[0] == [0]`, and only `println!`s `changed` (L456).
- **Reach:** test gap. Recheck runs it; the gate does not.
- **Severity:** Low (agree).
- **Fix:** Assert `changed > 0` for each switch, or pin the counts once the owner has looked at them (X7). Unresolved: the actual counts need a run.

### SWEEP_4B-15 No test reaches the restore refusals
- **Verdict:** sound.
- **Evidence:**
  - "Invalid text frame" (`publication.rs:210`), "Invalid formatting" (L267), "Incomplete character data" (L284), and "composer" and "alignment" (L245, L249) occur only in `publication.rs`.
  - No test file corrupts `runs`, `style` or `rect` and expects `Err`. The only `rect` edits are valid ones (`book/regression.rs:3108`, `regression/growth.rs:91`).
  - `ownership.rs:336` shows the pattern for another refusal.
- **Reach:** test gap.
- **Severity:** Low (filed Medium). It is a test gap with no wrong behaviour shown, but it should be the first gap closed, because it guards file input.
- **Fix:** One table-driven test (X1, X2) in `editor/tests.rs`:
  - snapshot the sample into a `Text`;
  - per case, corrupt one field: width 47; `x + w > 640`; `style[0] = 9`; `style[1] = 7`; colour 16; family 13; a run end beyond the text; a run end inside "é"; runs short of the text;
  - call `Editor::restore` and expect each message.

  Plant the removal of each check (X6).

### SWEEP_4B-16 No malformed-input cases for the colour codec or the number fields
- **Verdict:** partly sound.
- **What holds:** no test calls `swatch::deserialize` (`display.rs:87-96`) or `parse_field` with bad input. The only `parse_field` route in tests types "23" (`main.rs:809-812`).
- **What fails:**
  - `edit_number` is not untouched: `book/regression/keyboard.rs:53-66` tests selection replacement (though not character rejection).
  - "nan" cannot reach `parse_field` from the window (see 4B-03).
- **Reach:** test gap.
- **Severity:** Low (agree).
- **Fix:**
  - In a `display.rs` test, a case table through `serde_json`: legacy `0xffffff` ok and `0x1000000` refused; tagged `[257,0,0]` ok and `[1,0,0]` refused.
  - In main.rs tests, `parse_field` with "", "-", ".", "1.2.3".
  - An `edit_number` case that rejects "a".

### SWEEP_4B-17 desktop has no lint table
- **Verdict:** sound.
- **Evidence:** `desktop/Cargo.toml` has no `[lints]` and declares its own `[workspace]` (L31), so the root list (`Cargo.toml` `[workspace.lints]`) does not reach it.
- **Reach:** upkeep. The unchecked indexing in 4B-10 and DEEP_UI_C-14 is what that list would catch.
- **Severity:** Low (agree).
- **Fix:** Ruling first: does H2 bind desktop? If it does, copy the root list into a `[lints]` table in `desktop/Cargo.toml` with written `allow`s, as its own change. Unresolved: the number of hits needs a clippy run, and it is likely in the hundreds.

### SWEEP_4B-18 Tests interleaved with production code, debug prints, long files
- **Verdict:** sound.
- **Evidence:**
  - Interleaved tests: `editor.rs:439-542` (four `#[test]` functions between items) and L543-623 (test-only `impl`s); `resize.rs:329-341` (a test outside `mod tests`) and `check_resize_mode` at L377-424.
  - Prints: `editor.rs:456`, `552-566`, `typography.rs:68`.
  - File lengths today: main 1225, editor 804, bar 697, tools 601, font 509, resize 460.
- **Reach:** upkeep.
- **Severity:** Low (agree).
- **Fix:** Ruling first: do §7, H9 and H12 bind desktop? If they do, move the tests into the existing `mod tests` and test-only files, and turn the prints into assertions. Splitting files follows DEEP_UI_C-04.

### DEEP_UI_C-01 Six one-line forwarding wrappers
- **Verdict:** sound. All six named spans are pure forwards (live lines as in 4B-13).
- **Reach:** comment only.
- **Severity:** Low (agree).
- **Fix:** As 4B-13.
- **Duplicate of:** SWEEP_4B-13.

### DEEP_UI_C-02 "May the user type now?" is decided in several disagreeing copies
- **Verdict:** sound, with one more disagreement than the audit found.
- **Evidence:**
  - `keyboard.rs:36-46` drops IME commits when `self.drag` or `bar.menu` holds.
  - The key path (`dispatch_key` L93-170 → `insert_key` L184-191) never tests `drag`. It also clears `bar.menu` (L97) and then inserts.
  - Other copies: the caret check (`main.rs:269-274`) and `accepts_text` (`book/transform.rs:478-486`).
- **Reach:** live today. A typed key while the mouse is held, or while a menu is open, inserts text; an IME commit in the same state is dropped silently.
- **Severity:** Medium (agree), as a shape that makes such faults likely.
- **Fix:** Add `fn accepts_typing(&self) -> bool` in keyboard.rs, used by `committed_text` and before `insert_key`. The owner decides whether `drag` and `menu` should block typing. Test in main.rs tests: with `a.drag = true` and with `a.bar.menu = Some(Menu::Font)`, `press('x')` and `Ime::Commit("x")` must give the same text. Today they differ.

### DEEP_UI_C-03 Toolbar fields identified by bare `u8`
- **Verdict:** sound.
- **Evidence:** The meaning of the numbers is spread over:
  - `bar.rs:346` (`Input(i as u8)`);
  - `bar.rs:92` (7 = Size);
  - `bar.rs:412` (`id == 7`);
  - `main.rs:897-921` (6 = Track, 0..=5, `_ => Size`).
- **Reach:** latent.
- **Severity:** Low (agree).
- **Fix:** `enum Field { Leading, First, Left, Right, Before, After, Track, Size }` carried by `Action::Input` and `Bar.field`, with an exhaustive match in `parse_field`. This keeps behaviour; `routed_events` covers it.

### DEEP_UI_C-04 main.rs holds many subjects
- **Verdict:** sound.
- **Evidence:** `main.rs` is 1225 lines. It holds:
  - 13 separate scans of `std::env::args` (two more in `book/verification.rs`);
  - a BMP writer (L141-163);
  - the smoke machine, whose fields are in the release `App` (L74-75) and steer the caret (L265-268);
  - `parse_field` (L897-924).
- **Reach:** upkeep.
- **Severity:** Low (agree).
- **Fix:** Ruling first: do H9 and the §9 "program" row (proposed) bind desktop?
  - Then parse the arguments once into `struct Options` (behaviour kept).
  - Move the preview and BMP writer to `preview.rs` and the smoke machine to `smoke.rs`.
  - Move `parse_field` to bar.rs.

### DEEP_UI_C-05 Shape cache cleared wholesale at 128 entries
- **Verdict:** sound. The size of the cost is unresolved.
- **Evidence:**
  - `font.rs:54-57` clears the map at 128 entries.
  - The pieces are single words (`shape_piece` L328-337).
  - `paint_text` calls `font.draw` → `units` → `shape` for every visible line on every redraw (`editor.rs:715-757`), and the caret blinks every 530 ms (`main.rs:26`). A page holds more than 128 distinct words, so the cache churns.
- **Reach:** live; cost unmeasured.
- **Severity:** Low (agree).
- **Fix:** Unresolved until timed (needs a profile run). If the cost is confirmed, keep two generations (current and previous maps; when the current one is full, move it to previous). Test: a test-only shape counter; paint the sample twice; the second paint shapes nothing.

### DEEP_UI_C-06 `publish` runs after every routed event
- **Verdict:** sound.
- **Evidence:** `main.rs:531-533` calls `b.publish` after every `route_input`, including `CursorMoved`. `publish` (`book.rs:265-302`) runs `publish_flow`, `live.sync` and `art.capture` (`pages == observed`, `art.rs:55`). The `saved_pages` comparison is skipped once the book is dirty (L300).
- **Reach:** live; cost bounded and unmeasured.
- **Severity:** Low (agree).
- **Fix:** Measure first. If the cost matters, record `editor.revision` and a page generation at each publish, and skip `publish` when neither has changed. Test: a call counter shows that a pointer move with no change does not publish.

### DEEP_UI_C-07 Typed tracking passes through `f32` and `as`
- **Verdict:** sound.
- **Evidence:** `main.rs:902-904`: `parse::<f32>()`, then `(n * 10.).round() as i64`.
- **Bounds:** five characters at most (`keyboard.rs:217`), and the clamp in `set_ink`. No wrong value shown.
- **Reach:** latent.
- **Severity:** Low (agree).
- **Fix:** Owner: does G1 bind desktop? The fix is cheap either way:
  - Parse tenths as integers: split once on `.`, allow at most one fraction digit, and use checked arithmetic.
  - Refuse "Enter a tracking value" on anything else.

  This also closes the coercion in 4B-03. Test: `parse_field(&6, "2.3")` gives `Track(23)`, and "2.35" is `Err`. Today "2.35" is accepted.
- **Duplicate of:** overlaps SWEEP_4B-03.

### DEEP_UI_C-08 A paint error exits without the close check
- **Verdict:** sound.
- **Evidence:** `main.rs:940-945` stores the error and exits. `CloseRequested` (L689-697) goes through `book.close`, which publishes, asks, and can save (`book.rs:657-667`). `paint` has many `?` routes: softbuffer, `workspace`, `editor.state`, and "Invalid line command" (`font.rs:439`).
- **Reach:** live if any of those `Err`s occurs. Unresolved: no concrete failing input was traced.
- **Severity:** Low (agree).
- **Fix:** In `redraw_event`, on `Err`, stop painting, run the same `book.close` branch as `CloseRequested`, and exit only on `Ok(true)`. The dialog is a separate process (`dialog("close")`), so it does not need painting. Test: needs a fault seam; prove it under X6 by planting an `Err` in `paint`.

### DEEP_UI_C-09 Saved undo history has no cap and is replayed on open
- **Verdict:** sound.
- **Evidence:**
  - `record` (`history.rs:21-26`) pushes one step per accepted change; `Story::accept` makes one step per keystroke and does not merge them (`document/src/story/session.rs:67-79`).
  - `History::update` (`book/native.rs:217-225`) truncates to the cached length and extends.
  - Each `Entry` is a base64 copy of the whole story (L525-559).
  - `restore_history` (`history.rs:141-172`) calls `restore_bound` (a new `Fonts::load` and a full `Interaction`) and `locate` per step.
- **Reach:** live. File size and open time grow with every edit.
- **Severity:** Medium (agree). It is an unbounded cost on realistic input.
- **Fix:** Ruling first: how many steps a saved file keeps; old files must still open. Then keep the last N in `History::update`, dropping the oldest and the matching story versions. Test: N+10 edits, save, reopen, then assert `past.len() == N` and that undo still works.

### DEEP_UI_C-10 The Leading control clamps to 96; the editor writes up to 258
- **Verdict:** sound.
- **Evidence:**
  - `formatting.rs:252` clamps to `8..96`.
  - The size-follow rule writes `n.clamp(8,255)+3` (L232-237).
  - The leading "+" sends `make(n+1)` (`bar.rs:349`).
  - Same `8..96` in `tools.rs:285`.
  - Size 120 is allowed in both modes (L105-110, L180). That makes the leading 123, and "+" then sets 96.
- **Reach:** live today.
- **Severity:** Medium (agree).
- **Fix:** One constant `LEADING: RangeInclusive<i64> = 8..=258` in formatting.rs, used by the Leading arm, the size-follow rule and `Gap::dragged`. Test in `formatting_tests.rs`: size 120, then `Leading(124)` gives 124. Today it gives 96.

### DEEP_UI_C-11 Title leading derived from `f32` glyph bounds
- **Verdict:** partly sound.
- **What holds:** `measure_title` (`font.rs:236-261`) takes ab_glyph `px_bounds()` (f32), and `fit_title` stores `((height-top-bottom)/2)` as `leading` (`typography.rs:99-105`). So an f32 result reaches the record without the Numbers rounding.
- **What fails:** "truncates asymmetrically toward zero". `px_bounds` is already whole numbers (`ab_glyph-0.2.32/src/outlined.rs:28-35`, floor and ceil plus `trunc`), so the `as i64` cast is exact. ab_glyph is pinned at `=0.2.32`.
- **Reach:** latent (a rule conflict, no wrong value).
- **Severity:** Low (filed Medium).
- **Fix:** Ruling first: does G1 bind desktop records, given that F4 is proposed? If it does, take the glyph box in font units from `rustybuzz::Face::glyph_bounding_box` (i16) and scale it by `size/upem` with integer floor and ceil. Test: pin the sample headline's leading (X7) before and after.

### DEEP_UI_C-12 `clip_paragraph` can slice with `lo > hi`
- **Verdict:** sound as reasoning. Reachability is unresolved.
- **Evidence:** When `i == j`, `hi = text[..end].trim_end().len()` (`publication.rs:358-364`). If `text[start..end]` is all spaces and the character before `start` is a space, then `hi < lo` and `p.text[lo..hi]` panics (L335).
- **Reachability:** greedy `choose` can break inside a run of spaces longer than a line (each space adds `Q` net, L89), so a frame holding only spaces looks reachable by typing. The caller is `copy_story` (`book/pages.rs:198-203`).
- **Reach:** latent. Needs a run to confirm.
- **Severity:** Low (agree).
- **Fix:** In `isolate`, refuse "Cannot copy a frame holding only spaces" when `hi < lo`. Test: a linked story whose last frame holds only spaces; `isolate` returns `Err`. Today it panics.

### DEEP_UI_C-13 Text-frame geometry rule held by callers, in several copies
- **Verdict:** sound (latent).
- **Evidence:** `plan_rect` (`resize.rs:436-453`) checks only `Size::new`. The rule appears in:
  - `restore_plan` (`publication.rs:205-211`);
  - `transform::valid` (`book/transform.rs:125-133`), which the only caller runs first (L373);
  - the drag clamps (`resize.rs:147-165`).
- **Reach:** latent. No unchecked caller exists today.
- **Severity:** Low (filed Medium). No path is shown, but the risk is real: one would save a file that the program then refuses to open.
- **Fix:** One `fn text_frame_fits([x,y,w,h]) -> Result<(), String>` in resize.rs, called inside `plan_rect` and by `restore_plan` and `valid(…, true)`. Test: `plan_rect(1, [0,0,47,300])` is `Err`. Today it is `Ok` if the story fits.

### DEEP_UI_C-14 Ink colour and family indexed unchecked
- **Verdict:** sound (latent).
- **Evidence:** Unchecked indexing at:
  - `display.rs:63`;
  - `font.rs:185`, `375`;
  - `bar.rs:257`, `519`;
  - also `book/studio.rs:423` `COLORS[n]`.

  Every current writer is bounded: the menus, `restore_paragraph` L262-263, and `palette` in `native.rs:22-26`. `set_ink` itself accepts any `u8` (`formatting.rs:179`, `182`).
- **Reach:** latent.
- **Severity:** Low (agree).
- **Fix:** Refuse out-of-range `Family` and `Color` in `Editor::format`, so the one writer is checked. Optionally add a `swatch(i) -> Result<u32, String>` helper for the paint sites, but only once DEEP_UI_C-08 is fixed, since a paint error now exits the program. Test: `format(Format::Color(16))` is `Err`. Today it is `Ok`, and the next paint panics.
- **Duplicate of:** related to SWEEP_4B-10.

## New faults noticed in passing

### NEW-07-1 The toolbar and painting take the paragraph's size from different places
- **Verdict:** sound as reading. Reach unresolved.
- **Evidence:**
  - The toolbar (`bar.rs:244-248`, `429-433`) and `selection_mix` (`formatting.rs:144-150`) use the local override `p.size.unwrap_or(ZERO)`.
  - `paint_text` uses the resolved `source.measure(i)?.formats().size` (`editor.rs:717`); `measure` is documented as "one resolved paragraph" (`crates/door/src/story.rs:203-206`).
  - For a paragraph without a local size, the toolbar would show 0, and "+" would send `Size(1)`, which magazine mode refuses.
  - Every paragraph in `tideline.json` has a local size, so this has not been seen.
- **Reach:** latent. Needs a run with a paragraph whose `style[2]` is `i64::MIN`.
- **Severity:** Low.
- **Fix:** Use the 4B-09 single `effective_size` fed by `formats().size`. Test: restore a story with `style[2] = i64::MIN`; the toolbar's size label equals the painted size.
