# DEEP_CORE_A: Stage 2 deep system and correctness audit, crates/numbers/src and crates/document/src

## Run record

| Item | Value |
|---|---|
| Stage | 2, deep system and correctness audit (B7 to B12, C13 to C16) |
| Slice | `crates/numbers/src` and `crates/document/src` (42 files, list `/tmp/audit_work/slices/DEEP_CORE_A.txt`) |
| Model requested by the lead | opus |
| Effort requested | high |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in this worker's system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 2 was specified for Opus 5.5 at high effort. This worker was started with model `opus`, effort `high`; the selector shows no version number. |

## Files inspected

### Read in full (every file of the slice list)

- `crates/document/src/attachment.rs`
- `crates/document/src/change.rs`
- `crates/document/src/counts.rs`
- `crates/document/src/document.rs`
- `crates/document/src/findings.rs`
- `crates/document/src/fixtures.rs`
- `crates/document/src/formats.rs`
- `crates/document/src/identity.rs`
- `crates/document/src/lib.rs`
- `crates/document/src/links.rs`
- `crates/document/src/model.rs`
- `crates/document/src/order.rs`
- `crates/document/src/pagination.rs`
- `crates/document/src/publication.rs`
- `crates/document/src/refusal.rs`
- `crates/document/src/replay.rs`
- `crates/document/src/rows.rs`
- `crates/document/src/spreads.rs`
- `crates/document/src/story.rs`
- `crates/document/src/story/actions.rs`
- `crates/document/src/story/session.rs`
- `crates/document/src/story/source.rs`
- `crates/document/src/validation.rs`
- `crates/document/src/validation/local.rs`
- `crates/document/src/values.rs`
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

### Read in part

None (no slice file was read only in part).

### Assigned but not read

None.

### Other files opened for reference

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (whole file, 116 lines; sections 2 and 4 used).
- `docs/CODE_STANDARD.md` lines 89-193 (sections 4 to 9).
- `maps/ARCHITECTURE.md` (whole file).
- `docs/BUILD_GUIDE.md` lines 196-283 (sections 3 and 4: G1-G7, N1-N8), 348-397 (section 7: D1-D15), 541-579 (section 12: C1-C9), 746-773 (section 19: H1-H14).
- `crates/door/src/proposal.rs` lines 225-275 and 295-325 (rebinding of `Change::SetPageRole`).
- `crates/door/src/draft.rs` lines 261-275 (`advance` calls `Document::apply`).
- `crates/door/src/group.rs` lines 169-184 (`record`).
- `crates/door/src/story.rs` lines 80-135, plus `grep` of `session` uses in `crates/door/src/story.rs` and `crates/door/src/story/editing.rs`.
- `crates/studio/src/pages/roles.rs` lines 90-115 (Studio calls `check_page_frames`).
- `crates/studio/src/pagination/allocation.rs` lines 100-131 (per-page `apply` and `apply_group`).
- `crates/record/src/publication.rs` lines 16-28 and 195-235 (`numbers`, paragraph decoding).
- `desktop/src/editor.rs` lines 24-30 (`len`).
- `desktop/src/editor/editing.rs` lines 120-150 (`commit_text` accepts per text commit).
- `desktop/src/editor/publication.rs` lines 200-275 (`restore_plan`, `restore_paragraph`).
- `desktop/src/book/native/linked.rs` lines 235-268 (test applying `SetPageRole`).
- `grep` only (hit lines seen, files not opened): `crates/studio/tests/*.rs` and `crates/document/tests/cases/*.rs` for `PageOccupied`, `SetPageRole`, undo; `crates/record/src/project/values.rs` line 113 (`Numbering::parse`); `crates/text-seam/src/cursor.rs` lines 48-50 (`guide_height`); `desktop/src` for history limits.

## Findings

### B7 Pass-through layer soup

**None found.** Inspected: all 42 slice files. `UnroundedLength`/`UnroundedChildSteps` forward to `Fraction` but own the grid distinction (N7); `PageLinks` forwards `apply`/`replay` but owns derived lookup tables; `story::Source` is a two-case borrow/share holder.

### B8 Shadow state instead of derived state

### [DEEP_CORE_A-01] Draft paragraphs keep four per-byte parallel vectors synced by hand with the text
- **Category:** B8
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/story.rs:L111-L122` (`story::Paragraph` fields `origins`, `ink`, `heights`, `advances`)
- **What the code does:** Each draft paragraph holds `origins: Vec<(u64, usize)>`, `ink: Vec<Ink>`, `heights: Vec<u8>` and `advances: Vec<u8>`, one entry per UTF-8 byte of `text` (built at `story.rs:L290-L295`), with 100 and 0 as "no value" sentinels. Every text edit re-slices all four by hand: `split` (`story.rs:L396-L399`), `join` (`story.rs:L435-L439`), `replace` (`story/actions.rs:L211-L232`), `copy_at` (`story/actions.rs:L155`).
- **Why it is a fault / suboptimal:** Four mirrors of `text.len()` must be kept equal at every edit site; a fifth edit site that forgets one leaves `height_at`/`advance_at`/`ink()` reading the wrong byte silently (`get(byte)` falls back to 100/None). It also costs about 23 bytes of side data per text byte (16 for each origin pair), copied whole whenever `Arc::make_mut` or `replace` rebuilds a paragraph, while the stored form (`publication::Paragraph`) is already sparse/run-based.
- **Human-idiomatic alternative:** Keep runs (as the stored `FormatSpan`/`ProvenanceSpan` and sparse `(offset, value)` pairs do) in one private structure that owns its own split/join/splice, so text length and attributes cannot diverge.
- **Verification hint:** Check that each of the four vectors is resized at every site that changes `text` (`story.rs` split/join, `actions.rs` replace/copy_at) and that no type ties their lengths to `text.len()`.

### B9 Boolean soup instead of state machines or enums

**None found.** Inspected: all 42 slice files. `PageRole` is an enum; the bitmask kinds in `validation.rs:L111-L134` are a deliberate candidate set for duplicate rows; `bits::Measured::is_below_zero` with a non-negative `top` is documented and normalised (`bits.rs:L100`, `L131`).

### B10 Inverted hourglass splitting

**None found.** Inspected: all 42 slice files.

### B11 Suboptimal primitives and hot-path waste

### [DEEP_CORE_A-02] Once a document holds any text row, every structural edit re-validates the whole document, and command groups repeat it per change
- **Category:** B11
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/document/src/validation/local.rs:L16-L18` (`holds_locally`)
- **What the code does:** If `before.index.content != 0 || trial.index.content != 0` (any story, paragraph or frame row exists), `holds_locally` returns `writes.iter().all(|w| local_content(before, trial, w))`, and `local_content` (`local.rs:L86-L100`) is true only for a `Write::Own` replacing a paragraph with a paragraph or a frame with a frame. Any other write returns `false`, so `Document::replay` (`replay.rs:L102-L110`) falls back to `trial.findings()`, which collects every row (`document.rs:L127-L131`) and runs `check` over all of them, including `publication::invalid` (`validation.rs:L57-L61`), which builds a `BTreeMap` of all rows and scans every paragraph's text (`publication.rs:L132-L171`).
- **Why it is a fault / suboptimal:** In any document with text, `SetTitle`, `AddPage`, `MovePage`, `LinkFormat`, `SetPageRole`, `AttachFrame` and the rest each cost O(rows log rows + total text bytes), although the non-text branch of the same function already proves those writes locally. `apply_group` multiplies it: `group` calls `trial.apply(change)` per change (`change.rs:L387-L394`), and Studio's allocation applies `AddPage`, then an `apply_group` of `LinkFormat` + `SetPageRole`, for every continuation page (`crates/studio/src/pagination/allocation.rs:L104-L126`, read). Flowing a story into k new pages therefore re-validates the whole book at least 3k times: quadratic in book length on the main pagination path. Continuation pages exist only when stories exist, so this path always takes the slow branch.
- **Human-idiomatic alternative:** Make the content case additive rather than exclusive: run the existing page/docket conservation and link proof for structural writes, and add the paragraph/frame check only for content writes (frame-to-page links could join `StructuralIndex::incoming_links` so page removal stays local).
- **Verification hint:** Start from a document with one story (so `index.content != 0`), apply `Change::SetTitle("x".into())`; walk `replay.rs:L102` → `local.rs:L16-L17` → `local_content` hits `_ => false` at `local.rs:L98` → `replay.rs:L105` `trial.findings()` → `validation.rs:L58` `publication::invalid(rows)` over all rows. Then confirm `change.rs:L388` repeats this per change in a group.

### [DEEP_CORE_A-03] Asset registration scans every row although the structural index already counts fingerprints
- **Category:** B11
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/formats.rs:L68-L75` (`Document::add_asset`)
- **What the code does:** Collects all rows with `self.rows.ordered(&mut rows)` and `find`s an asset with the same fingerprint, while `StructuralIndex::keys` already holds `OwnedKey::Bytes` counts for every asset (`validation.rs:L136-L159`).
- **Why it is a fault / suboptimal:** O(rows) allocation and scan per asset import, plus two sources of truth for "bytes already held". The scan is needed only to name the holder in the refusal, which happens only when the count is non-zero.
- **Human-idiomatic alternative:** Ask the index for the count first and scan only on a hit, or have the index map the key to its holder.
- **Verification hint:** Compare `formats.rs:L68-L75` with `StructuralIndex::adjust` (`validation.rs:L151-L159`), which already records `Key::Bytes` for every `Own::Asset`.

### [DEEP_CORE_A-04] `check_page_frames` scans every row of the document for each page checked
- **Category:** B11
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/pagination.rs:L296-L306` (`Document::check_page_frames`)
- **What the code does:** When any text exists, it collects all rows and tests each for a frame on the page; `frames.contains(&row.id)` is itself a linear search of the story's frame list.
- **Why it is a fault / suboptimal:** Each `DeletePage` (via `check_page_deletion`, `pagination.rs:L272-L279`) and each Studio reservation edit costs O(rows × frames-of-story); contraction of many continuation pages repeats it per page.
- **Human-idiomatic alternative:** Walk only the frames of stories (or keep a page-to-frames count in `StructuralIndex`) and test membership with a sorted slice or `BTreeSet`.
- **Verification hint:** Read `pagination.rs:L299-L303`: `rows.ordered` over all rows, then `frames.contains` per frame row.

### B12 Boundary re-conversion and ambiguous returns

### [DEEP_CORE_A-05] Story text and stored paragraph text are checked by two different character rules
- **Category:** B12
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/story.rs:L236-L244` (`plain`) versus `crates/document/src/publication.rs:L170` (`valid_paragraph`)
- **What the code does:** `plain` refuses U+FFFC, U+2028, U+2029 and every control character except tab. `valid_paragraph`, used by whole-document validation, refuses only control characters other than tab.
- **Why it is a fault / suboptimal:** A stored paragraph holding U+2028 or U+FFFC passes `Document::open` but is refused as `CharacterNotAllowed` the moment the editor rebuilds it through `Draft::new`/`Action::Replace` (both call `plain`), so a document that opens cannot be edited; the rule lives in two places that already disagree.
- **Human-idiomatic alternative:** One named predicate for paragraph text, used by both the draft and stored-row validation.
- **Verification hint:** Evaluate both predicates on `"a\u{2028}b"`: `valid_paragraph` accepts at `publication.rs:L170`, `plain` refuses at `story.rs:L239`.

### C13 Atomicity, durability and partial failure

**None found.** Inspected: all 42 slice files. Neither crate does I/O. `Document::replay` works on a private clone and returns it only after the fit and validation checks (`replay.rs:L92-L111`); `apply_group` discards its trial on the first refusal (`change.rs:L383-L399`); `Session::preview` and `Draft::edit` work on clones (`session.rs:L50-L62`, `story.rs:L317-L322`).

### C14 Unbounded work and missing limits

### [DEEP_CORE_A-06] The story editing session keeps every accepted draft with no limit
- **Category:** C14
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/document/src/story/session.rs:L67-L79` (`Session::accept`)
- **What the code does:** Each accepted review pushes the whole previous `Draft` onto `past` (`self.past.push(std::mem::replace(...))`); nothing ever trims `past`. A `Draft` is a `Vec<Arc<Paragraph>>` over all paragraphs plus a `BTreeMap`, and the edited paragraphs are fresh copies carrying the per-byte vectors of DEEP_CORE_A-01.
- **Why it is a fault / suboptimal:** Door forwards every text commit to `accept` (`crates/door/src/story/editing.rs:L59`, read by grep line) and the desktop editor commits per text edit (`desktop/src/editor/editing.rs:L145`, read). Memory therefore grows with every keystroke for the life of the session: at least one pointer per paragraph per accept, plus about 24 bytes per text byte of each edited paragraph. A long editing session on a long story grows without bound; a `grep` of `desktop/src`, `crates/door/src` and `crates/window/src` found no history cap.
- **Human-idiomatic alternative:** Bound the history (count or bytes) in `Session`, dropping the oldest entries, or store edits as reversible deltas rather than whole drafts.
- **Verification hint:** Read `session.rs:L74-L76`: `past` only grows on `accept` and shrinks only on `undo`; confirm no other method truncates it (`install_history` replaces it wholesale, `L146-L159`).

### C15 Semantic and edge-case drift

### [DEEP_CORE_A-07] Saved first page numbers accept leading zeros, so different saved text decodes to the same value
- **Category:** C15
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/document/src/pagination.rs:L135-L146` (`Numbering::parse`)
- **What the code does:** Any all-digit text is parsed with `str::parse`, so `"0007"` gives `Start(7)`, while `keyword` writes `"7"`. Record decodes the saved field with this parser (`crates/record/src/project/values.rs:L113`, seen by grep).
- **Why it is a fault / suboptimal:** The other keyword parsers in the file are strict (`choices!`, `L13-L16`), and the doc calls this "checked"; accepting non-canonical spellings means a read-then-write changes saved bytes and two files that differ compare equal after load (G1 says what is saved and sealed is compared).
- **Human-idiomatic alternative:** Accept only the canonical decimal spelling (no leading zero) when reading saved text; any change needs a compatibility ruling because older files may contain such spellings.
- **Verification hint:** `Numbering::parse("0007")` returns `Some(Start(7))` at `L139-L143`; `Start(7).keyword()` returns `"7"` at `L131`.

### [DEEP_CORE_A-08] The language tag check accepts an empty tag and tags of only hyphens
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/values.rs:L74-L79` (`is_tag`)
- **What the code does:** Returns `value.len() <= 35 && value.bytes().all(...)`; for `""` the `all` is vacuously true, and `"---"` passes.
- **Why it is a fault / suboptimal:** The empty case is admitted for the project language (`values.rs:L116`) and the base style language (`values.rs:L161`), and for stored rows on open, though no rule or comment says an empty tag means "none".
- **Human-idiomatic alternative:** Require at least one alphanumeric subtag (or make an absent language an explicit `Option`).
- **Verification hint:** `is_tag("")` is `true`; `Change::SetLanguage(String::new())` passes `edit_project`'s `value_refusal` (`change.rs:L176-L180`).

### [DEEP_CORE_A-09] `guide_height` rounds a length with an unnamed rounding and saturates
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/story.rs:L159-L163` (`story::Paragraph::guide_height`)
- **What the code does:** Returns `size.saturating_mul(percent * 4).saturating_add(250) / 500` as a raw `i64`: a half-up rounding with no loss reported, and clamping on overflow.
- **Why it is a fault / suboptimal:** Contradicts N3 ("There is no default rounding. Every rounding is a named rounding", ruled) and N7/H5 (no silent conversion, no clamping). Callers then subtract two separately rounded results (`crates/text-seam/src/cursor.rs:L50`, seen by grep), a double rounding off by up to one unit.
- **Human-idiomatic alternative:** Take and return `Length`, scale with `Length::scale` by the ratio `percent/125` and a named `Rounding`, and subtract before rounding.
- **Verification hint:** Read `story.rs:L160-L162`; compare N3 at `docs/BUILD_GUIDE.md:L224-L228`.

### C16 Boundary and trust checks

### [DEEP_CORE_A-10] `SetPageRole` admits a reservation that shuts out a story whose frames are already on the page; only Studio checks it
- **Category:** C16
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/document/src/pagination.rs:L329-L351` (`Document::set_page_role`)
- **What the code does:** It checks the page, that a named generator is a story, and the value rules, then writes the new role. It never calls `check_page_frames` (`pagination.rs:L281-L307`), whose own comment states the rule: "A reservation must still admit every story with a frame on this page. An unassigned reservation ... requires a frame-free page." Whole-document validation has no rule linking frames to page roles (`validation.rs:L31-L73`, `publication.rs:L172-L218`).
- **Why it is a fault / suboptimal:** The rule is enforced only by Studio, which calls `check_page_frames` before building the change (`crates/studio/src/pages/roles.rs:L107-L111`, read). Door rebinds `Change::SetPageRole` (`crates/door/src/proposal.rs:L306-L316`) and `Draft::advance` passes it straight to `Document::apply` (`crates/door/src/draft.rs:L265-L268`), so a script, plugin or AI client (G2, one door) can reserve an occupied page. Afterwards `story_hosts` for that story fails with `PageProtected` (`publication.rs:L261-L264`) and `AttachFrame` to the page is refused, until someone changes the role back.
- **Human-idiomatic alternative:** Have `set_page_role` call `check_page_frames(id, allowed_owner)` for `Reserved` roles (core enforcement), leaving Studio's call as a fast UI pre-check.
- **Verification hint:** Document with story S and a frame of S on authored page P (via `AttachFrame`). `apply(Change::SetPageRole(P, PageRole::Reserved { purpose: None, allowed_owner: None }))`: `set_page_role` skips the generator check (generator is `None`), `value_refusal` passes, replay's full `check` finds nothing → `Outcome::Done`. Then `story_hosts(S, docket)` returns `PageProtected(P)` at `publication.rs:L263`. The `PageOccupied` cases found by grep are all in `crates/studio/tests`, none through `Document::apply`.

### [DEEP_CORE_A-11] Stored paragraph style lengths are raw `i64` and are never checked against length limits or sign rules
- **Category:** C16
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/document/src/publication.rs:L132-L136` (`valid_paragraph`, check of `Paragraph::style`)
- **What the code does:** `Paragraph::style: [i64; 9]` (`publication.rs:L84-L85`) holds composer, alignment, size, leading, three indents and two spaces. Validation checks only `composer` in 0..=2 and `alignment` in -1..=3; the seven lengths are not checked. Record decodes them with any `i64` (`crates/record/src/publication.rs:L16-L26`, `L211`), and the desktop treats `i64::MIN` as "inherit" (`desktop/src/editor/publication.rs:L238-L244`).
- **Why it is a fault / suboptimal:** The same quantities are checked as `Length`s with sign rules elsewhere in the crate (`style_problems`, `values.rs:L155-L175`; `Overrides::resolve`), and N1 rules a length outside ±(2^53 - 1) a refusal. Here a saved file with size `-1` or `2^60` passes `Document::open` (G4: the journal decides) and fails only downstream: the desktop converts with `Length::new` (`desktop/src/editor.rs:L24-L25`), which refuses `2^60`, and `Action::Format` → `check_local` refuses a negative size, so a document the core accepted cannot be opened for editing. The check is left to each consumer.
- **Human-idiomatic alternative:** Store the seven values as `Option<Length>` (or check them in `valid_paragraph` with the base-style rules and the N1 range), so Document validates them once at the edge.
- **Verification hint:** Build a stored row `Own::Paragraph` with `style = [0, 0, -1, i64::MIN, ...]` and valid text/format/provenance coverage: `valid_paragraph` returns true at `publication.rs:L133-L136` onward; then `desktop/src/editor/publication.rs:L246-L255` maps `-1` to `Some(Length)` and `Action::Format` reaches `check_local` → `FormatOutOfRange`.

### [DEEP_CORE_A-12] Frame rectangles are raw `i64` and are not checked against the length range
- **Category:** C16
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/document/src/publication.rs:L108-L115` (`Frame::valid`)
- **What the code does:** Checks a non-empty key, positive width and height, and that `x + w` and `y + h` do not overflow `i64`; the four values are not `Length`s and need not lie within ±(2^53 - 1).
- **Why it is a fault / suboptimal:** N1 rules page lengths into that range; each consumer must re-check (the desktop does, with its own small window, `desktop/src/editor/publication.rs:L211-L217`).
- **Human-idiomatic alternative:** Store `Length` values, or check the N1 range in `Frame::valid`.
- **Verification hint:** `Frame { rect: [2_i64.pow(60), 0, 1, 1], .. }.valid()` is true by `L110-L114`.

### [DEEP_CORE_A-13] Frame keys are unique within a story only when attached by command, not in stored state
- **Category:** C16
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/attachment.rs:L32-L36` (`Document::attach_frame`)
- **What the code does:** `AttachFrame` refuses a key already used by a frame of the same story (`NameTaken`). Whole-document validation (`publication::invalid`, `publication.rs:L172-L218`) checks that story frames exist and have non-empty keys but not that keys differ.
- **Why it is a fault / suboptimal:** A saved or replayed state with two frames of one story sharing a key is accepted on open and replay, so later code that looks frames up by key cannot rely on the rule the command enforces.
- **Human-idiomatic alternative:** Add the per-story key uniqueness to `publication::invalid` (or drop it from the command if it is not a rule).
- **Verification hint:** Compare `attachment.rs:L32-L36` with `publication.rs:L179-L195`: no key comparison in the validation.

## Incidental observations outside my categories

- `crates/document/src/change.rs:167` maps every `ReplayError`, including validation findings, to `Refusal::WorkingFault`, discarding the findings (A1).
- `crates/document/src/publication.rs:255-257` `ordered_hosts` silently skips frames whose page is not in the docket (A1).
- `crates/document/src/counts.rs:96-97` decrementing an absent key is silently a no-op, which would hide index drift (A1).
- `crates/numbers/src/length.rs:91-169` and `crates/numbers/src/child_steps.rs:94-180` are near-copies; `crates/numbers/src/double.rs:32-120` has four near-identical functions (A5).
- `crates/document/src/pagination.rs:5-18` defines a crate macro `choices!`; CODE_STANDARD §5 says "No macros of our own without a ruling" (D19).
- `crates/document/src/counts.rs:145-169` has a `#[cfg(test)]` module inside a source file; CODE_STANDARD §7 puts tests in the crate's test program (D19).
- `crates/document/src/rows.rs:174` `Arc::make_mut` copies a shared branch on `remove` even when the target is absent (minor waste).
- `crates/numbers/src/refusal.rs:55` and many items say "Used by: none yet" while being used across the crate (D19).

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:116` asks to verify that no source file changed "with `git status`". Not run (no git in this audit).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:77` tells workers to delegate symbol lookups to a Haiku `lookup` agent. Not followed (no sub-agents).
- `maps/ARCHITECTURE.md:3` says the file is made by `cargo xtask maps`. Informational; nothing was run.

## What I could not check by reading

- The real cost of DEEP_CORE_A-02 and DEEP_CORE_A-06 on real documents: nothing was run or timed. The quadratic and growth claims come from reading the code paths, not from measurement.
- Whether any caller outside the files listed trims the story session history: I checked by `grep` in `desktop/src`, `crates/door/src` and `crates/window/src` only.
- Whether Record seals or compares saved bytes in a way that makes DEEP_CORE_A-07's non-canonical spellings visible: Record was not in my slice.
- The canonical shape of the `Rows` radix tree (on which `Document`'s derived `PartialEq` depends) and the soundness of `holds_locally`'s non-text branch were checked by reasoning through insert/remove and the conservation argument; I found no fault, but this is reasoning, not a test.
- The 128-bit bounds in Numbers (`working.rs`, `fraction.rs`, `bits.rs`, `decimal.rs`) were checked by hand at the extremes named in N1, N4, N5 and N8 (for example `Ratio::new(i64::MIN, -1)`, `Ratio::new(i64::MIN, 2)`, 18-digit decimals at 18 places, subnormal and largest doubles); I found no overflow path or wrong refusal, but this is inferred, not executed.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 4 |
| Low | 9 |
| Total | 13 |

| Category | Findings |
|---|---|
| B7 | 0 |
| B8 | 1 (Low: 01) |
| B9 | 0 |
| B10 | 0 |
| B11 | 3 (Medium: 02; Low: 03, 04) |
| B12 | 1 (Low: 05) |
| C13 | 0 |
| C14 | 1 (Medium: 06) |
| C15 | 3 (Low: 07, 08, 09) |
| C16 | 4 (Medium: 10, 11; Low: 12, 13) |
