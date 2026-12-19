# SUMMARY: AI fault audit of the `verity-rebuild` snapshot, stages 0 to 5

Written by the lead (Stage 5) on 2026-12-18.

**Who asked and why (roster rule A9):** the owner, on 2026-12-18, asked for stages 0 to 5 of
`docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` to be run in Claude Duet on one attached snapshot of the working tree, as a
fresh audit for the faults that machine-written code leaves behind and that lints and green tests do not catch.

## 1. Read this first

- **This was reading only.** Nothing in the snapshot was compiled, built, tested or run at any stage. Every finding
  and every verdict rests on reading the code. "Confirmed" in this audit always means *confirmed by reading*.
- **No finding was filed as High.** 76 were filed as Medium and 246 as Low.
- **All 76 Medium findings were checked** by a fresh Opus worker at high effort: 72 confirmed, 4 disproved, none left
  unresolved. The checkers lowered 14 of the 72 to Low, which leaves **58 confirmed at Medium**.
- **The 246 Low findings were not checked.** The hand-off asks for checks of Medium and High only. Treat every Low
  as an unverified note.
- **Stage 1 did not run on Sonnet.** No Sonnet model was available. By the owner's decision of 2026-12-18, Stage 1
  ran on Opus at medium effort as a substitute. Section 3 gives the models actually used.
- **The checks are not other-family checks.** Finder and checker come from one vendor and one model family. Roster
  rule A3's other-family review was not available and is not claimed anywhere in these reports.
- **Git was not run.** The owner said they would check git locally. The lead compared SHA-256 hashes of all 526
  snapshot files before and after the work instead (section 10). The base commit `7addd1a` was not checked.

## 2. Executive counts

| | Count |
|---|---|
| Files in the snapshot | 526 (414 Rust) |
| Files assigned for full reading, and reported read in full by a worker | 434 (all 414 Rust files and 20 others: 14 `Cargo.toml`, `desktop/README.md`, 4 `.ps1` read as text, `tideline-links.json`) |
| Rule, map and hand-off documents read in full by the lead | 6 |
| Files not inspected | 86 (section 9) |
| Raw findings filed, stages 1 to 3 | 322 (High 0, Medium 76, Low 246) |
| Findings checked in Stage 4 (every Medium and High) | 76 |
| Confirmed by reading | 72 |
| Disproved | 4 |
| Unresolved | 0 |
| Confirmed and kept at Medium by the checker | 58 |
| Confirmed but lowered to Low by the checker | 14 |
| Distinct confirmed faults after the lead's merging of repeats (section 5) | 62 |

Every Rust file was on exactly one Stage 1 reading list. The Stage 2 lists hold 237 of the same files (227 Rust),
so those were read in full a second time. Stage 3 read across crates selectively. "Read in full" is each worker's
own statement in its run record; the lead checked the lists, not the reading.

Filed findings by report, before checking:

| Report | Stage | High | Medium | Low | Total |
|---|---|---|---|---|---|
| `DEEP_CORE_A` | 2 | 0 | 4 | 9 | 13 |
| `DEEP_CORE_B` | 2 | 0 | 3 | 7 | 10 |
| `DEEP_CORE_C` | 2 | 0 | 3 | 6 | 9 |
| `DEEP_TOOLING` | 2 | 0 | 4 | 10 | 14 |
| `DEEP_UI_A` | 2 | 0 | 3 | 7 | 10 |
| `DEEP_UI_B` | 2 | 0 | 4 | 7 | 11 |
| `DEEP_UI_C` | 2 | 0 | 5 | 9 | 14 |
| `DEEP_UI_D` | 2 | 0 | 3 | 9 | 12 |
| `DEEP_UI_E` | 2 | 0 | 5 | 9 | 14 |
| `SEAMS_FABLE_DESKTOP_CORE` | 3 | 0 | 5 | 13 | 18 |
| `SEAMS_FABLE_NUMBERS_TEXT` | 3 | 0 | 4 | 7 | 11 |
| `SEAMS_FABLE_SAVE_PATH` | 3 | 0 | 4 | 3 | 7 |
| `SWEEP_1A` | 1 | 0 | 8 | 12 | 20 |
| `SWEEP_1B` | 1 | 0 | 1 | 7 | 8 |
| `SWEEP_2A` | 1 | 0 | 3 | 17 | 20 |
| `SWEEP_2B` | 1 | 0 | 2 | 15 | 17 |
| `SWEEP_2C` | 1 | 0 | 0 | 10 | 10 |
| `SWEEP_2D` | 1 | 0 | 2 | 17 | 19 |
| `SWEEP_3` | 1 | 0 | 2 | 12 | 14 |
| `SWEEP_4A` | 1 | 0 | 2 | 15 | 17 |
| `SWEEP_4B` | 1 | 0 | 3 | 15 | 18 |
| `SWEEP_4C` | 1 | 0 | 2 | 12 | 14 |
| `SWEEP_4D` | 1 | 0 | 3 | 10 | 13 |
| `SWEEP_4E` | 1 | 0 | 1 | 8 | 9 |
| **All** | | 0 | 76 | 246 | 322 |

Verdicts by stage:

| | Checked | Confirmed | Disproved | Unresolved |
|---|---|---|---|---|
| Stage 1 sweeps (Opus medium, in place of Sonnet) | 29 | 26 | 3 | 0 |
| Stage 2 deep audit (Opus high) | 34 | 34 | 0 | 0 |
| Stage 3 seams (Fable high) | 13 | 12 | 1 | 0 |
| **All** | 76 | 72 | 4 | 0 |

A caution on these numbers: 72 of 76 confirmed is a high rate. In Stage 1 and Stage 2 the checker is the same model
as the finder, so a shared blind spot would not show. Several confirmations also came back narrowed, with a
corrected reach or example. The "Checker's qualifier" column in section 4 marks those.

## 3. Models and roles actually used

| Stage | Hand-off asked for | What ran | Workers | Model as each worker reported it |
|---|---|---|---|---|
| 0 Plan | Fable 5.2, high | The lead session: model `claude-fable-5-2[1m]`, effort `high` | lead | as read from the session's own record |
| 1 Broad sweep | Sonnet 5.5, medium | **Substitute:** model `opus`, effort `medium` | 12 parts across the 4 slices | Opus 5.5 (`claude-opus-5-5`), all 12 |
| 2 Deep audit | Opus 5.5, high | model `opus`, effort `high` | 9 | Opus 5.5 (`claude-opus-5-5`), all 9 |
| 3 Seams | Fable 5.2, high | model `fable`, effort `high` | 3 | Fable 5.2 (`claude-fable-5-2`), all 3 |
| 4 Checks | Opus 5.5, high, finding-checker | model `opus`, effort `high`, fresh context | 8 | Opus 5.5 (`claude-opus-5-5`), all 8 |
| 5 Triage | Fable 5.2, high | The lead session | lead | as above |

- The worker selector offered two names only, `opus` and `fable`, with no version number. The version in the last
  column is what each worker read from its own system prompt. The lead has no second way to confirm it.
- All 32 workers were Duet internal workers of type `general-purpose`. No outside service, connector, web access or
  paid credit was used. The session's usage record read "not using overage" before each wave of workers.
- **Sonnet 5.5 was not available.** Stage 1 is therefore an Opus result at medium effort, by the owner's decision.
  It is not a Sonnet result. The hand-off's note "do not use Opus for routine comment and naming sweeps" was set
  aside by that decision. Every Stage 1 report carries the disclosure line.
- **Haiku (`lookup`) was not available** and was not used. Workers did their own cross-crate lookups.
- **Other-family review (roster rule A3) was not available** and is not claimed.
- **Slicing.** The hand-off names four Stage 1 slices and two or three Stage 2 runs. Most were too large for one
  worker to read in full, so they were split into bounded parts (12 for Stage 1, 9 for Stage 2), each a fresh
  worker. The four `SWEEP_<slice>.md` files, `SEAMS_FABLE.md` and `VERIFIED_FINDINGS.md` are the part reports joined
  unchanged under a short index. `PLAN.md` gives the exact partition.
- **Blindness.** Finders were told not to open other reports. Two Stage 1 workers reported a slip (section 9).

## 4. Actionable confirmed findings, by priority

The four groups are the hand-off's. Placement is by the finding's category: C goes to group 1, B to group 2, D17 and
D18 to group 3, A and D19 to group 4. One exception is the lead's: a silent fallback (A1) that the checker kept at
Medium is placed in group 1, because each one hides a failure on a save, load, layout or guard path. Within a group,
Medium comes first. Titles and locations are as the finder filed them; where the checker corrected or narrowed a
claim, read the check in `VERIFIED_FINDINGS.md` before acting.

### Group 1. Correctness, save-safety and trust boundaries (38 confirmed)

The lead's short list from this group, in the order the lead would look at them:

1. **DEEP_UI_E-07**, `desktop/src/book/scroll.rs:L121-L133`. With one page left and an odd amount of spare height,
   `clamp` is called with its lower bound above its upper bound, which panics. The checker worked a concrete case
   (canvas 1000 by 900, zoom 102, `clamp(22, 21)`) and found that a shipped test already deletes down to one page.
2. **DEEP_CORE_B-01 and DEEP_CORE_B-02**, `crates/record/src/publication_session.rs`. A failed append can leave a
   torn tail with no truncate, and the reader then refuses the whole file when only the last block is torn. The
   checker cites build-guide rule R9 against the second. Whether a failed write leaves partial bytes depends on the
   file system and was not settled by reading.
3. **SEAMS_FABLE_SAVE_PATH-01**, same file, `save_magazine`. A block is appended after a wire round-trip check only.
   The checker's case: a provenance offset of 2^63 or more is valid to Document, is written as a negative number,
   and makes the reader refuse the file, and one save later the backup too. The checker also found that desktop's
   own edits cannot produce such an offset; the one route it names needs a file desktop never writes.
4. **SEAMS_FABLE_DESKTOP_CORE-01**, `desktop/src/book.rs:L323-L349`. Save As uses desktop's own file steps. An early
   return leaves the temporary file behind, and the backup is overwritten before the rename.
5. **Theme T2** (SEAMS_FABLE_NUMBERS_TEXT-01, SEAMS_FABLE_DESKTOP_CORE-12). Desktop stores lengths at about one unit
   per point while `numbers` and `studio` fix 50,800 units to the point. This is a published surface.
6. **SWEEP_4A-01 and SWEEP_4A-02**, `xtask/src/gate.rs`, `xtask/src/main.rs:L67`. Two guards fail open: a gate lock
   that cannot be written only prints a line, and an unknown guard name exits with success.
7. **Theme T1** (four findings). Undo history has no cap and each step is saved as a whole story.

| ID | Severity after check | Surface | Category | Where (primary location as filed) | What | Checker's qualifier | Theme |
|---|---|---|---|---|---|---|---|
| DEEP_CORE_A-06 | Medium | Private | C14 | `crates/document/src/story/session.rs:L67-L79` (`Session::accept`) | The story editing session keeps every accepted draft with no limit |  | T1 |
| DEEP_CORE_A-10 | Medium | Private | C16 | `crates/document/src/pagination.rs:L329-L351` (`Document::set_page_role`) | `SetPageRole` admits a reservation that shuts out a story whose frames are already on the page; only Studio checks it | (reach corrected) |  |
| DEEP_CORE_A-11 | Medium | Published | C16 | `crates/document/src/publication.rs:L132-L136` (`valid_paragraph`, check of `Paragraph::style`) | Stored paragraph style lengths are raw `i64` and are never checked against length limits or sign rules |  | T3 |
| DEEP_CORE_B-01 | Medium | Private | C13 | `crates/record/src/publication_session.rs:L341-L356` (`Verified::append`) | A failed magazine append leaves a torn tail in the primary file with no truncate |  |  |
| DEEP_CORE_B-02 | Medium | Published | C13 | `crates/record/src/publication_session.rs:L98-L146` (`read`) | Opening a magazine refuses the whole document when only the last block is torn | (one detail corrected) |  |
| DEEP_CORE_B-03 | Medium | Published | C15 | `crates/record/src/append.rs:L164-L172` (`check_snapshot`) | The writer admits records and states sixteen times larger than the reader will open | (latent) |  |
| DEEP_TOOLING-05 | Medium | Private | C13 | `xtask/src/gate.rs:L60-L83` (`GateLock::take`, `Drop for GateLock`); consumer `xtask/src/main.rs:L73-L87` (`gate_lock_reason`) and `xtask/src/hook.rs:L109-L111`, `L158-L160` (`gate_is_running`, `locked_for_shell`) | A gate that is ended early leaves `target/gate.lock` behind, and the guard then blocks every shell command in that worktree, including the gate itself |  |  |
| DEEP_TOOLING-07 | Medium | Private | C15 | `xtask/src/manifest.rs:L143-L162` (`read_key_line`) and `L130-L135` (`read_header`), judged at `xtask/src/parts.rs:L223-L238` (`judge`) | The parts check judges a dependency by its key, so a dependency renamed with `package =` passes under a permitted name | (example corrected) |  |
| DEEP_TOOLING-09 | Medium | Private | C15 | `xtask/src/faults.rs:L87-L98` (`write_change_diff`) | Fault planting compares the working tree with the tip of `main`, not with where the change left `main` |  |  |
| DEEP_TOOLING-13 | Medium | Private | C16 | `xtask/src/hook.rs:L32-L46` (`HISTORY_WORDS`) and `L95-L104` (`history_change`) | The lead-only guard's list of history-changing git words misses commands that move a branch |  |  |
| DEEP_UI_A-06 | Medium | Private | C15 | `crates/text-seam/src/cursor.rs:L368-L419` (`validate`, `ordered`) | The seam's stop contract cannot express a right-to-left line, though `Direction::RightToLeft` is accepted everywhere else |  |  |
| DEEP_UI_A-07 | Medium | Private | C15 | `crates/stand-in/src/lib.rs:L23-L36` (`StandIn::supports`) | The stand-in engine silently ignores per-character size and tracking instead of refusing them | (reach overstated) |  |
| DEEP_UI_B-01 | Medium | Private | C15 | `crates/studio/src/code/plan.rs:L142-L153` (`plan_with_verified_empty_pages`, the `Some(existing)` arm) | Docket code reordering moves, and so promotes, pages the author did not move |  |  |
| DEEP_UI_B-02 | Medium | Private | C15 | `crates/studio/src/lib.rs:L103-L114` (`field_text`) | `field_text` is not idempotent: truncation can end on the inserted space, and control-only words leave double spaces |  |  |
| DEEP_UI_C-09 | Medium | Private | C14 | `desktop/src/editor/history.rs:L123-L145` (`restore_history`) | Saved undo history has no cap and is replayed with a full layout per step on open |  | T1 |
| DEEP_UI_C-10 | Medium | Private | C15 | `desktop/src/editor/formatting.rs:L251-L253` (`paragraph_style`, `Leading` arm) | The Leading control clamps to 96 while the editor itself writes leadings up to 258 |  |  |
| DEEP_UI_C-13 | Medium | Private | C16 | `desktop/src/editor/resize.rs:L418-L435` (`Editor::plan_rect`) | The text-frame geometry rule is enforced only by desktop callers, in three copies |  |  |
| DEEP_UI_D-09 | Medium | Private | C14 | desktop/src/book/native.rs:L204-L212 (`History::update`) | Text undo history is unbounded and every step is persisted as a full story publication |  | T1 |
| DEEP_UI_E-06 | Medium | Private | C13 | `desktop/src/book/transform.rs:L348-L387` (`prepare`), installed by `apply_frames` at `transform.rs:L286-L295` | A transform that moves two frames of one story installs per-frame plans that overwrite each other | (code path); reachability from the shipped template unresolved |  |
| DEEP_UI_E-07 | Medium | Private | C15 | `desktop/src/book/scroll.rs:L121-L133` (`Book::constrain`) | With one visible page, vertical scrolling or zooming can panic in `constrain` |  |  |
| DEEP_UI_E-08 | Medium | Private | C15 | `desktop/src/book/transform.rs:L155-L193` (`candidate` and the `Edit::Rotate` arm of `transform`) | Repeated quarter turns of a group drift, because the pivot is re-derived from an outward-rounded envelope |  |  |
| SEAMS_FABLE_DESKTOP_CORE-01 | Medium | Private | C13 | `desktop/src/book.rs:L323-L349` (`Book::write`) | Save As writes the base file with desktop's own file steps beside record's locked writer |  |  |
| SEAMS_FABLE_DESKTOP_CORE-05 | Medium | Published | C14 | `desktop/src/book/native.rs:L511-L543` (`encode_stack`) | Each keystroke becomes an undo step that is saved as a whole encoded story, with no limit |  | T1 |
| SEAMS_FABLE_DESKTOP_CORE-12 | Medium | Published | C15 | `desktop/src/book/native.rs:L118-L122` (`foundation`) | Desktop stores page sizes as 640 by 840 units, which the core's unit makes about a hundredth of a point | (code claim); see check for one precondition taken from fixture documentation | T2 |
| SEAMS_FABLE_NUMBERS_TEXT-01 | Medium | Published | C15 | `desktop/src/book/native.rs:L116-L122` (`foundation`) | One `Length` type, two unit scales: the desktop counts in point-sized steps, Numbers and Studio in 1/50,800 pt |  | T2 |
| SEAMS_FABLE_NUMBERS_TEXT-02 | Medium | Published | C16 | `crates/document/src/publication.rs:L132-L136` (`valid_paragraph`) | Lengths in published text rows are bare `i64` that Document never checks; range and the "inherit" sentinel live only in the desktop |  | T3 |
| SEAMS_FABLE_NUMBERS_TEXT-07 | Medium | Private | A1 | `crates/text-seam/src/cursor.rs:L51` (`slot`) | A line advance that works out to zero or less is silently made one unit |  |  |
| SEAMS_FABLE_SAVE_PATH-01 | Medium | Private | C13 | `crates/record/src/publication_session.rs:L209-L231` (`RecordSession<Tip>::save_magazine`) | `save_magazine` appends a block that no reader has replayed |  |  |
| SEAMS_FABLE_SAVE_PATH-04 | Medium | Published | A1 | `crates/record/src/publication_session.rs:L140-L144` (`read`) | The magazine reader replaces every `RecordError` and Document finding with one fixed sentence |  | T4 |
| SEAMS_FABLE_SAVE_PATH-07 | Medium | Published | C14 | `crates/record/src/publication_session.rs:L83-L88` (`patch`, decode self-check) | The reader's one-million-item limit bounds a whole-document block but not the document, so Save As has a lower ceiling than ordinary saves |  |  |
| SWEEP_2B-02 | Medium | Private | A1 | `crates/record/src/publication_session.rs:L170-L174` (`RecordSession::<Tip>::open_magazine`); also L261-L262 (`seed_backup`), L140-L144 and L124-L127 (`read`) | Magazine open, backup and read replace Record's typed refusal with a fixed generic message |  | T4 |
| SWEEP_4A-01 | Medium | Private | A1 | `xtask/src/gate.rs:L64-L74` (`GateLock::take`) | Gate lock failure (including a missing build folder) silently switches off the ruled B7 edit guard |  |  |
| SWEEP_4A-02 | Medium | Private | A1 | `xtask/src/main.rs:L67` (`run_guard`, the `_ => ExitCode::SUCCESS` arm) | An unknown guard name lets every request through |  |  |
| SWEEP_4B-01 | Medium | Published | A1 | `desktop/src/main.rs:L169-L180` (`main`) | A file argument that is not an existing file silently opens the built-in template |  |  |
| SWEEP_4B-02 | Medium | Private | A1 | `desktop/src/font/composition.rs:L137-L139` (`paragraph_breaks`), consumed at `L213-L223` (`Engine::line`); same habit at `L102-L104` (`choose`) | Knuth-Plass and Balanced composition silently fall back to greedy breaking above 300 break opportunities |  |  |
| SWEEP_4C-01 | Medium | Private | A1 | `desktop/src/book.rs:L984-L985` (`paint_page`) | Canvas silently paints stored text when a generated field fails | (narrowed) |  |
| DEEP_CORE_C-08 | Low | Private | C16 | `crates/door/src/lib.rs:L140-L143` (`Capture::publication_base`) | `Capture::publication_base` hands out the document with no revision or replay check | (reach corrected) |  |
| DEEP_UI_C-11 | Low | Private | C15 | `desktop/src/editor/typography.rs:L94-L104` (`fit_title`) | A title leading derived from `f32` glyph raster bounds is stored in the record |  |  |

### Group 2. System shapes, state hazards and performance (13 confirmed)

| ID | Severity after check | Surface | Category | Where (primary location as filed) | What | Checker's qualifier | Theme |
|---|---|---|---|---|---|---|---|
| DEEP_CORE_A-02 | Medium | Private | B11 | `crates/document/src/validation/local.rs:L16-L18` (`holds_locally`) | Once a document holds any text row, every structural edit re-validates the whole document, and command groups repeat it per change |  |  |
| DEEP_UI_A-01 | Medium | Private | B8 | `crates/text-seam/src/cache.rs:L28-L30` (`Cache`), with the writes at `cache.rs:L64-L69` and `L109-L112` (`Cache::compose`) and the key at `cache.rs:L118-L141` (`Snapshot::same_text`, `Snapshot::compatible`) | Composition cache is hidden `Mutex` state in a core crate, mutated by read-shaped `&self` calls, with a hand-assembled validity key |  | T5 |
| DEEP_UI_B-05 | Medium | Private | B9 | `crates/studio/src/pages/commands.rs:L51-L71` (`Edit::check`) | `Edit::check` takes three positional bools whose rules are computed by the caller |  |  |
| DEEP_UI_C-02 | Medium | Private | B9 | `desktop/src/keyboard.rs:L36-L47` (IME `committed_text` gate) | Text-input acceptance is decided by separate hand-written flag conjunctions that disagree on `drag` |  |  |
| DEEP_UI_D-04 | Medium | Private | B11 | desktop/src/book.rs:L969-L988 (`paint_page`, the `generated` binding) | Generated and contents frames are re-typeset on every repaint, including caret blinks |  |  |
| DEEP_UI_E-01 | Medium | Private | B9 | `desktop/src/book/transform.rs:L19-L37` (`Session`, `Drag`) | Transform session stores mutually dependent modes as parallel options, a bool and integer codes |  |  |
| DEEP_UI_E-02 | Medium | Private | B11 | `desktop/src/book/docks/rows.rs:L191-L227` (`page_warnings`) | The Output dock rebuilds whole text editors for linked stories on every paint |  |  |
| SEAMS_FABLE_DESKTOP_CORE-02 | Medium | Private | B12 | `desktop/src/book/native.rs:L299-L377` (`Live::sync`, with `diff_rows` at L585-L616 and `story_rows` at L44-L96) | Desktop changes the Document by building raw rows and calling `Document::replay`, not through the door or record |  |  |
| SEAMS_FABLE_DESKTOP_CORE-06 | Medium | Published | B8 | `desktop/src/book/pages.rs:L309-L336` (`change`) | Deleting or re-ordering a page changes only desktop's own page list; the Document keeps the old one |  |  |
| DEEP_CORE_C-01 | Low | Private | B8 | `crates/door/src/story.rs:L272-L281` (`Story::trial_place`), with the field at `crates/door/src/story.rs:L67` (`Story::cache`) | Story holds a Mutex-backed composition cache that a trial run overwrites |  |  |
| DEEP_CORE_C-02 | Low | Private | B8 | `crates/door/src/story/editing.rs:L78-L83` (`Story::advance`), with the token at `crates/door/src/story.rs:L43-L47` (`Stamp::epoch`) | Door's story epoch is a hand-synchronised copy of the session's revision token |  |  |
| DEEP_UI_B-03 | Low | Private | B8 | `crates/window/src/input.rs:L49-L83` and `L143-L172` (`Interaction`, `Interaction::new`, `Interaction::press`, `Interaction::set`) | `Interaction` caret state is mirrored by its only host, and its sticky-column logic is duplicated there |  |  |
| DEEP_UI_D-06 | Low | Private | B12 | desktop/src/book/native.rs:L393-L395 (`Live::parts`) | Embedded images cross raw and base64 three times, and every save decodes all of them |  |  |

### Group 3. Test illusions and missing guards (13 confirmed)

| ID | Severity after check | Surface | Category | Where (primary location as filed) | What | Checker's qualifier | Theme |
|---|---|---|---|---|---|---|---|
| SEAMS_FABLE_NUMBERS_TEXT-10 | Medium | Private | D18 | `crates/stand-in/src/lib.rs:L18-L41` (`impl Engine for StandIn`, no `cache_token`) | No engine in the workspace offers a cache token, so the seam's cache-reuse paths run only under the desktop's font engine |  | T6 |
| SWEEP_1A-10 | Medium | Private | D17 | `crates/text-seam/src/cache.rs:L86-L92` (`Cache::compose`) | Every test build re-runs the full answer check, so the release-only delta check is never proved alone |  | T6 |
| SWEEP_2A-12 | Medium | Private | D18 |  | The crate's own test program never builds a Story, Paragraph or Frame row, so publication validation and frame refusals go untested here | (scope narrowed) |  |
| SWEEP_2D-14 | Medium | Private | D18 | `crates/door/src/story/measurement.rs:L40-L101` (`Story::measure_linked`, `collect`, and `Measurement::require_progress` L27-L32); with `crates/door/src/story/linked.rs:L26-L58` (`Chain::resolve`, `Chain::check`) | Linked-story measurement and its refusals have no test in Door's test program |  |  |
| SWEEP_3-07 | Medium | Private | D17 | `crates/studio/tests/code.rs:L309-L318` (`no_prefix_parsing_and_unicode_columns`). Representative others: `crates/studio/tests/dockets.rs:L115-L117`, `crates/studio/tests/pages.rs:L181-L197`, `crates/stand-in/tests/cases.rs:L196` and `L210-L214`, `crates/studio/tests/reservations.rs:L137,L161,L163`. There are 37 `is_err()` assertions across 9 of the slice's test files (pages 7, dockets 7, protection 6, reservations 5, folios 4, allocation 3, code 2, stand-in 2, window input 1). | Refusal-path tests assert only `is_err()`, so the named refusal is never checked |  |  |
| SWEEP_4B-15 | Medium | Private | D18 | `desktop/src/editor/publication.rs:L205-L295` (`restore_plan`, `restore_paragraph`) | No test reaches the refusals in the saved-story restore path |  |  |
| SWEEP_4C-12 | Medium | Published | D18 | `desktop/src/book.rs:L824-L840` (`file_body`) and `L609-L622` (`Book::check_legacy`, called at `L325-L327` from `write`) | Legacy sealed-file load and overwrite refusals have no test |  |  |
| SWEEP_4D-11 | Medium | Private | D17 | `desktop/src/book/transform.rs:L444-L465` (`studio_transform_six_alignment_targets_and_rotated_edges`) | The rotated-alignment test uses the code under test as its oracle |  |  |
| SWEEP_4D-12 | Medium | Private | D18 | `desktop/src/book/insert/formula.rs:L97-L121` (`Parser::range`), `L172-L192` (`compute`, `^` with negative exponent), `L213-L228` (`unary`); tests at `desktop/src/book/insert/tests.rs:L22-L32` (`insert_formulas`) | Formula functions other than SUM and plain arithmetic have no value test |  |  |
| SWEEP_4E-07 | Medium | Private | D18 | `desktop/src/book/regression/growth.rs:L55-L78` (`late_growth_failure_discards_all_parts`) | Partial-failure rollback test leaves most restored state unchecked | (example corrected) |  |
| SWEEP_1A-12 | Low | Private | D18 | `crates/text-seam/src/cache.rs:L73-L85` (`Cache::compose`, reuse branches) and the functions it reaches: `crates/text-seam/src/cursor.rs:L110-L169` (`compose_incremental`), `L188-L216` (`resize`), `L228-L258` (`check_delta`), `L519-L545` (`rejoin`), `L571-L601` (`refill`) | The text seam's cache paths have no test in the crate's own test program | (narrowed) | T6 |
| SWEEP_1A-13 | Low | Private | D18 | `crates/shapes/src/grids.rs:L180-L218` (`place_across`, general branch) | The rotated or skewed branch of `place_across` is never tested |  |  |
| SWEEP_2D-12 | Low | Private | D17 | `crates/door/tests/cases/selected.rs:L9-L48` (`grouped_saved_menu_rebinds_creations_and_keeps_only_selected_effects`, main assertion L39-L43; helper `apply_members` L81-L93) | Saved-menu selection test derives its expected document from the commands under test |  |  |

### Group 4. Local machine habits and dead private code (8 confirmed)

| ID | Severity after check | Surface | Category | Where (primary location as filed) | What | Checker's qualifier | Theme |
|---|---|---|---|---|---|---|---|
| SWEEP_1A-15 | Medium | Private | D19 | `crates/numbers/src/ratio.rs:L48` (`Ratio::new`, "Used by: `Decimal::to_ratio`.") | Numbers' used-by lists say "none yet" or name one caller for items other crates use |  | T7 |
| SWEEP_2A-04 | Medium | Private | A4 | `crates/document/src/publication.rs:L172-L218` (`invalid`) | `publication::invalid` puts side effects inside short-circuiting `\|\|`/`all`, so its findings depend on row order and spread to valid paragraphs and frames |  |  |
| SWEEP_2A-15 | Medium | Private | D19 | `crates/document/src/story/session.rs:L114-L125` (`same`), used by `unchanged` (`L105-L112`) and `Session::accept` (`L71-L73`) | `Session::same` lists `Paragraph` fields by hand, so a new field would make `accept` drop real edits |  |  |
| SWEEP_1A-06 | Low | Private | A5 | `crates/shapes/src/grids.rs:L230-L250` (`AxisStep::apply`), duplicating `crates/shapes/src/exact.rs:L50-L77` (`Walk::scale`) | Two copies of the working-limit walk fallback (N7) with different rounding policies |  |  |
| SWEEP_1A-16 | Low | Private | D19 | `crates/text-seam/src/cache.rs:L30` (`Cache`) | Interior mutability in a core crate without a ruling, with lock poisoning swallowed | (rule part only) | T5 |
| SWEEP_1A-17 | Low | Private | D19 | `crates/text-seam/src/flow.rs:L31-L48` (`Failure`, with `Invalid(&'static str)` at L47) | Four error enums per crate in shapes and text-seam, no fixed names, and a string-carrying variant |  |  |
| SWEEP_2B-01 | Low | Private | D19 | `crates/record/src/append_io.rs:L317` (`commit`, "Used by: `append::append_on`"); `append_io.rs:L2`; `crates/record/src/append.rs:L31` (`split`); `crates/record/src/disk.rs:L17` (`Disk::lock`); `crates/record/src/append_types.rs:L133-L149` (`AppendOutcome::NothingToAdd`, `InspectionOnly`); also `crates/record/src/refusal.rs:L34`, `append.rs:L2`; about 10 lines in all | Used-by lists still describe the title-only pilot and name a caller that does not call |  | T7 |
| SWEEP_4D-01 | Low | Private | A1 | `desktop/src/book/transform/ui.rs:L248-L249` (`App::transform_event`, `Event::CursorMoved` arm); same pattern at `desktop/src/book/transform/ui.rs:L460-L464` (`App::drag_key`) | A drag that leaves the page silently snaps back to the original and the release is discarded |  |  |

Most of what Stage 1 found in this group was filed as Low and so was not checked. Section 8 counts it.

## 5. Repeats, and one pair of verdicts that differ

Three stages read the same code blind to one another, so some faults were filed more than once. The grouping below
is the lead's and was not checked by a checker. Counting each theme once takes the 72 confirmed findings
down to 62 distinct faults.

| Theme | One fault, filed more than once | Findings | Verdicts |
|---|---|---|---|
| T1 | Undo history grows without limit and each step is saved as a whole story | DEEP_CORE_A-06, DEEP_UI_C-09, DEEP_UI_D-09, SEAMS_FABLE_DESKTOP_CORE-05 | Confirmed Medium, Confirmed Medium, Confirmed Medium, Confirmed Medium |
| T2 | Desktop and core read one `Length` type at two unit scales | SEAMS_FABLE_NUMBERS_TEXT-01, SEAMS_FABLE_DESKTOP_CORE-12 | Confirmed Medium, Confirmed Medium |
| T3 | Stored paragraph style lengths are never checked by Document | DEEP_CORE_A-11, SEAMS_FABLE_NUMBERS_TEXT-02 | Confirmed Medium, Confirmed Medium |
| T4 | The magazine open and read path replaces typed refusals with one fixed sentence | SWEEP_2B-02, SEAMS_FABLE_SAVE_PATH-04 | Confirmed Medium, Confirmed Medium |
| T5 | The text seam composition cache is `Mutex` state in a core crate | DEEP_UI_A-01, SWEEP_1A-16 | Confirmed Medium, Confirmed Low |
| T6 | The text seam cache paths are not proved by any workspace test | SWEEP_1A-10, SWEEP_1A-12, SEAMS_FABLE_NUMBERS_TEXT-10 | Confirmed Medium, Confirmed Low, Confirmed Medium |
| T7 | Used-by comments name the wrong callers | SWEEP_1A-15, SWEEP_2B-01 | Confirmed Medium, Confirmed Low |

Related but kept apart: `DEEP_CORE_C-01` is a second `Mutex`-backed cache, in `door`, of the same shape as T5.
`DEEP_CORE_B-01` and `DEEP_CORE_B-02` are the write side and the read side of one torn-tail problem.

**Two verdicts on one piece of code differ in label.** `DEEP_CORE_C-08` and `SEAMS_FABLE_SAVE_PATH-02` both say
that `Capture::publication_base` hands out the document without the revision and complete-replay check. `CHECK_D`
marked the first Confirmed and lowered it to Low. `CHECK_G` marked the second Disproved and said the remainder
would be Low. Both checkers read the same facts: the method does skip the checks, and every desktop path makes a
complete-replay check before using the result. The lead has left both verdicts as written. The practical reading is
one Low item about the method's shape.

## 6. Disproved findings (roster rule W3)

Four of the 76 checked findings were disproved: three from Stage 1 and one from Stage 3.

| ID | Filed | What was claimed | Why the checker disproved it |
|---|---|---|---|
| SEAMS_FABLE_SAVE_PATH-02 | Medium | `Capture::publication_base` hands out the checked `Document` without the revision and coverage check | The desktop does make the check: `main` calls `editor::sample` → `Capture::story` → `check_read(.., Replay::Complete)` before any `publication_base` call, so a prefix capture stops start-up. |
| SWEEP_1A-07 | Medium | The paragraph-spacing rule is written twice, and the composer does not follow the inspector's version | The obstructed-strip divergence is wrong: the space is already inside the skipped strip's baseline. `KeepBefore` is a mode that only the caller picks, and only tests pass it. |
| SWEEP_1B-07 | Medium | Published cause name `line_place` is never asserted | `crates/stand-in/tests/cases.rs:262` asserts `cause().name() == "line_place"` inside a running test. |
| SWEEP_3-09 | Medium | The `dedicated_first` placement mode used by the desktop has no test anywhere in the snapshot | Desktop tests run `dedicated_first(true)` (`desktop/src/editor/resize.rs:313-325`, `:381`; `editor.rs:68`). What remains is that no assertion checks its effect. |

No finding was left Unresolved. Four confirmed findings carry a part the checker could not settle by reading:

- `DEEP_CORE_B-01`: whether a failed `write_all` leaves partial bytes depends on the file system.
- `DEEP_UI_E-06`: the code path is confirmed; whether the shipped template reaches it needs `desktop/tideline.json`,
  which the checker did not open.
- `SEAMS_FABLE_DESKTOP_CORE-12`: the code claim is confirmed; the page count it relies on was taken from the
  fixture's text README, not from the binary fixture.
- `DEEP_TOOLING-09` and `DEEP_TOOLING-13`: these rest on how git and the fault-planting tool behave. The checker
  took that from the code's own documented contract. Nothing was run.

## 7. Items requiring an owner ruling

### 7.1 Confirmed findings on a published surface

Each of these touches a saved-file format, a fixed refusal, a limit a reader enforces, or a command-line argument.
Under the compatibility guard (`CODE_STANDARD.md` section 9) none should be changed without a compatibility ruling.

| ID | Severity after check | Where | What |
|---|---|---|---|
| DEEP_CORE_A-11 | Medium | `crates/document/src/publication.rs:L132-L136` (`valid_paragraph`, check of `Paragraph::style`) | Stored paragraph style lengths are raw `i64` and are never checked against length limits or sign rules |
| DEEP_CORE_B-02 | Medium | `crates/record/src/publication_session.rs:L98-L146` (`read`) | Opening a magazine refuses the whole document when only the last block is torn |
| DEEP_CORE_B-03 | Medium | `crates/record/src/append.rs:L164-L172` (`check_snapshot`) | The writer admits records and states sixteen times larger than the reader will open |
| SEAMS_FABLE_DESKTOP_CORE-05 | Medium | `desktop/src/book/native.rs:L511-L543` (`encode_stack`) | Each keystroke becomes an undo step that is saved as a whole encoded story, with no limit |
| SEAMS_FABLE_DESKTOP_CORE-06 | Medium | `desktop/src/book/pages.rs:L309-L336` (`change`) | Deleting or re-ordering a page changes only desktop's own page list; the Document keeps the old one |
| SEAMS_FABLE_DESKTOP_CORE-12 | Medium | `desktop/src/book/native.rs:L118-L122` (`foundation`) | Desktop stores page sizes as 640 by 840 units, which the core's unit makes about a hundredth of a point |
| SEAMS_FABLE_NUMBERS_TEXT-01 | Medium | `desktop/src/book/native.rs:L116-L122` (`foundation`) | One `Length` type, two unit scales: the desktop counts in point-sized steps, Numbers and Studio in 1/50,800 pt |
| SEAMS_FABLE_NUMBERS_TEXT-02 | Medium | `crates/document/src/publication.rs:L132-L136` (`valid_paragraph`) | Lengths in published text rows are bare `i64` that Document never checks; range and the "inherit" sentinel live only in the desktop |
| SEAMS_FABLE_SAVE_PATH-04 | Medium | `crates/record/src/publication_session.rs:L140-L144` (`read`) | The magazine reader replaces every `RecordError` and Document finding with one fixed sentence |
| SEAMS_FABLE_SAVE_PATH-07 | Medium | `crates/record/src/publication_session.rs:L83-L88` (`patch`, decode self-check) | The reader's one-million-item limit bounds a whole-document block but not the document, so Save As has a lower ceiling than ordinary saves |
| SWEEP_4B-01 | Medium | `desktop/src/main.rs:L169-L180` (`main`) | A file argument that is not an existing file silently opens the built-in template |
| SWEEP_4C-12 | Medium | `desktop/src/book.rs:L824-L840` (`file_body`) and `L609-L622` (`Book::check_legacy`, called at `L325-L327` from `write`) | Legacy sealed-file load and overwrite refusals have no test |

`SEAMS_FABLE_SAVE_PATH-02` was also filed as published and was disproved (section 5). Low findings filed as published
were not checked and are not listed here; each report marks them in its "Surface" line.

### 7.2 Findings that turn on what a rule says

The checkers cite these rules. The lead did not re-derive the citations; a ruling would settle each.

| Rule as cited | Findings | Question for the owner |
|---|---|---|
| Build guide R9 (torn last block) | DEEP_CORE_B-02 | Should a magazine with a torn last block open on its intact part? |
| Build guide R10 and code standard section 6 (typed refusals, fixed names) | SWEEP_2B-02, SEAMS_FABLE_SAVE_PATH-04, SWEEP_1A-17 | Should the magazine path carry Record's own refusals through, and what are their fixed names? |
| Code standard section 4 and the ruling of 2026-12-15 on interior mutability | DEEP_UI_A-01, SWEEP_1A-16, DEEP_CORE_C-01 | Is a `Mutex`-backed cache allowed in `text-seam` and in `door`'s `Story`? |
| Build guide G1 (no floats into stored values) | DEEP_UI_C-11 | Is a title leading taken from `f32` glyph bounds acceptable in the record? |
| Build guide N6 and N7 (exact turns, one walk) | DEEP_UI_E-08, SWEEP_1A-06 | Should repeated quarter turns be exact, and should there be one copy of the walk? |
| Build guide B7 and roster A7 (edit guard, lead-only history changes) | SWEEP_4A-01, SWEEP_4A-02, DEEP_TOOLING-05, DEEP_TOOLING-13 | Should the guards fail closed, should a lock left by an ended gate clear itself, and which git commands count as history changes? |
| The seam's stop contract (latent: the checker notes both engines refuse right-to-left today) | DEEP_UI_A-06 | Is right-to-left meant to be expressible in the stop contract now, or refused until later? |
| The parts check and the door seam (no rule number cited here) | DEEP_TOOLING-07, SEAMS_FABLE_DESKTOP_CORE-02 | Should the parts check follow `package =` renames? Should the door offer a publication write path, so desktop need not build raw rows and replay them? |

### 7.3 Matters outside any single finding

- **Severity definitions.** The hand-off names High, Medium and Low but does not define them. The lead wrote
  working definitions (`PLAN.md` section 5) and gave them to every worker. The owner may want to rule on them, since
  they decide what was checked.
- **`desktop` does not inherit the workspace lint list.** `desktop/Cargo.toml` has its own `[workspace]` and no
  `[lints]` table. The hand-off says not to spend time on what the lints already deny. For `desktop` they deny
  nothing, so unwraps, indexing and unchecked arithmetic there were in scope. `DEEP_UI_E-07` is one result.
- **`desktop` tests and the gate.** `CHECK_B` reads the gate as running tests for the root workspace only, and
  `desktop` is not a member. Several "no test covers this" findings are true for the root workspace and covered only
  by `desktop`'s own tests (SWEEP_2D-14, SEAMS_FABLE_NUMBERS_TEXT-10, SWEEP_1A-12). Whether `desktop` tests count
  toward the gate is the owner's call.
- **The maps are behind the code.** `maps/FILES.md` lacks 18 code files that are in the snapshot.
  `maps/ARCHITECTURE.md` lists `carbon20-probe`, `verity-text-engine` and `verity-script-host`, which are not in the
  snapshot.
- **Files the code or the rules point to that are not in the snapshot:** `.cargo/approved-survivors.txt` (included
  by `xtask`; `SWEEP_4A` infers the crate would not build from this snapshot, which was not tried), the guard
  settings file, and the plan file and ruling sheet the build guide cites.

## 8. Recommended order, if the owner chooses to fix

Small, single-purpose follow-up tasks (code standard section 10). Each fix still goes through the normal builder,
other-family review and gate (roster A3). An item marked **ruling first** waits on section 7.

1. **Scroll panic.** DEEP_UI_E-07. Compute both bounds with the same rounding; add a one-page scroll and zoom test.
2. **Torn tail on append.** DEEP_CORE_B-01, then DEEP_CORE_B-02 (**ruling first**, R9).
3. **Check the block before it is appended.** SEAMS_FABLE_SAVE_PATH-01.
4. **Save As file steps.** SEAMS_FABLE_DESKTOP_CORE-01.
5. **Guards fail closed.** SWEEP_4A-01, SWEEP_4A-02, DEEP_TOOLING-05, DEEP_TOOLING-13 (**ruling first** on the word list).
6. **Rulings on the published surfaces**, in this order: the unit scale (T2), the page list against the Document
   (SEAMS_FABLE_DESKTOP_CORE-06), desktop's raw-row path (SEAMS_FABLE_DESKTOP_CORE-02), stored style lengths (T3),
   the writer and reader limits (DEEP_CORE_B-03, which the checker calls latent today, and
   SEAMS_FABLE_SAVE_PATH-07). No code before the rulings.
7. **Typed refusals through the magazine path.** T4 (**ruling first**, R10 and fixed names).
8. **Undo history.** T1, one task: cap or merge steps and decide what is stored (**ruling first**, saved format).
9. **Silent fallbacks in desktop.** SWEEP_4B-01 (**ruling first**, command-line behaviour), SWEEP_4B-02,
   SWEEP_4C-01, SEAMS_FABLE_NUMBERS_TEXT-07, DEEP_UI_C-10. One task each.
10. **Checks owned by the core, not the caller.** DEEP_CORE_A-10, DEEP_UI_C-13, DEEP_UI_B-05.
11. **State shapes.** DEEP_UI_C-02, DEEP_UI_E-01, DEEP_UI_E-06, DEEP_UI_E-08, DEEP_UI_B-01, DEEP_UI_B-02,
    SWEEP_2A-04, SWEEP_2A-15. One task each.
12. **Tooling checks.** DEEP_TOOLING-07, DEEP_TOOLING-09.
13. **Repaint and validation cost.** DEEP_CORE_A-02, DEEP_UI_D-04, DEEP_UI_E-02.
14. **Tests that prove what they name.** SWEEP_3-07, SWEEP_4D-11, SWEEP_4D-12, SWEEP_4E-07, SWEEP_4B-15,
    SWEEP_4C-12, SWEEP_2A-12, SWEEP_2D-14, then T6. Several of these would have caught items above, so writing the
    test first for items 1 to 4 is the cheaper path.
15. **The cache rulings.** T5 and DEEP_CORE_C-01 (**ruling first**).
16. **Comments and the rest.** T7, the 14 findings lowered to Low, then a triage of the unverified Lows.

## 9. What was not done, and what went off-brief

**Not inspected by any stage (86 files):** the 80 binary fixtures (`.bin`, `.verity`); `desktop/tideline.json`
(487,023 bytes, compiled into the program); `desktop/Cargo.lock`; `crates/record/tests/FIXTURES.sha256`;
`crates/door/tests/fixtures/construct.txt` and `README.md`; `desktop/.gitignore`. Three exceptions, each small: the
lead read the first 600 bytes of `tideline.json` to learn what it is; one Stage 2 worker queried it once (below);
one checker read the door fixtures' text README for a page count.

**Read selectively, by design:** Stage 3. Each seam report lists what it read in full, in part and not at all.
Stage 4 checkers opened only what each finding needed.

**Not checked:** the 246 Low findings; the base commit; anything that needs a build, a test run, Windows file
behaviour, or git.

**Worker slips, as the workers reported them.** None wrote outside its report, and the hash comparison in section 10
shows no source file changed.

- `DEEP_UI_D`: used `cd` into the snapshot for a few early read-only listing commands.
- `DEEP_UI_E`: ran `python3 -I` once with an inline one-off script to read `desktop/tideline.json`, to look for
  stories with two frames on one page. It ran no code from the snapshot and wrote nothing. It was outside the
  commands the brief allowed and outside the "do not open" instruction for that file. The worker disclosed it.
- `SWEEP_2A`: its first command began with `cd` into the snapshot. One `grep` over `docs/` reached the reports
  folder; the worker says it filtered that out and saw no report content.
- `SWEEP_2B`: one unrestricted `grep` showed five lines from three Stage 2 reports (`DEEP_TOOLING`, `DEEP_UI_D`,
  `DEEP_CORE_B`). The worker says it did not open those files and names its findings 02 and 09 as touching the same
  lines. So `SWEEP_2B` was not fully blind for those two findings. `SWEEP_2B-02` is one of the two findings in T4.
- `CHECK_E`: searched `desktop/src/book/form.ps1` as text. It did not run it.

**The lead's own tooling.** The lead wrote and ran its own small scripts, kept outside the snapshot, to hash files,
list and count them, tally findings and join the part reports. No script from the repository was run.

**Instructions found in files and not followed.** Files in the snapshot were treated as data. These were noted and
set aside: the hand-off's "verify with `git status`", its delegation to a Haiku lookup agent, and its owner-machine
repository path; `desktop/README.md`'s directions to run `Recheck.ps1` and `cargo test` and to open the program;
`desktop/Recheck.ps1` itself; the map's "do not edit by hand" and `cargo xtask maps` notes; the code standard's
lines on running tools; a message in `xtask` telling the reader to delete `target/gate.lock` by hand; and
verification hints in the finders' reports that suggest an edit-and-run check. The hand-off's rule against reading
any old repository was kept; nothing outside the snapshot was read.

## 10. Source untouched, and what stands in for `git status`

- The hand-off's stop condition 4 says to verify with `git status`. **That was not run.** The owner's instruction for
  this run was no git, and the snapshot has no `.git` folder.
- Instead, the lead recorded a SHA-256 hash of all 526 snapshot files before any stage and compared again after each
  wave of workers and at the end. Result each time: **no source file changed, none added, none removed.** The only
  new files in the unpacked copy are the Markdown reports under `docs/reviews/ai-fault-audit/`.
- This is weaker than `git status` on the owner's tree in one way that matters: it shows this unpacked copy matches
  the archive as received. It says nothing about how the archive relates to commit `7addd1a`.
- No commit, merge or push was made. No report recommends changing a published surface without flagging it.

**Against the hand-off's stop conditions:** (1) covered, with Stage 1 on an Opus substitute instead of Sonnet;
(2) met, every Medium has a verdict and none was High; (3) this file; (4) not verified by git, see above.

## 11. The reports

| File | What it is |
|---|---|
| `PLAN.md` | Stage 0: archive checks, limits, roles, partition, severity definitions |
| `SWEEP_1_NUMBERS_TEXT_SHAPES.md` | Stage 1, slice 1 (parts 1A, 1B) |
| `SWEEP_2_DOCUMENT_RECORD_DOOR.md` | Stage 1, slice 2 (parts 2A to 2D) |
| `SWEEP_3_STANDIN_PLACEMENT_WINDOW_STUDIO.md` | Stage 1, slice 3 |
| `SWEEP_4_CLI_DESKTOP_XTASK.md` | Stage 1, slice 4 (parts 4A to 4E) |
| `DEEP_CORE_A.md`, `DEEP_CORE_B.md`, `DEEP_CORE_C.md` | Stage 2, core data and save path |
| `DEEP_UI_A.md` to `DEEP_UI_E.md` | Stage 2, UI, layout and app (`stand-in` is in `DEEP_UI_A`) |
| `DEEP_TOOLING.md` | Stage 2, tooling and CLI |
| `SEAMS_FABLE.md` | Stage 3, three seams |
| `VERIFIED_FINDINGS.md` | Stage 4, eight check reports under an index |
| `SUMMARY.md` | Stage 5, this file |
