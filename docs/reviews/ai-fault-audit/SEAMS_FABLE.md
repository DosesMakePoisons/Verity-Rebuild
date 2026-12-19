# SEAMS_FABLE: Stage 3 critical-seam and architecture pass

**Index written by the lead. Everything below the index is the three part reports, joined unchanged.**

Stage 3 was specified for Fable 5.2 at high effort. Each part was one fresh worker (agent type `general-purpose`, model `fable`, effort `high`); each reported itself as Fable 5.2 (`claude-fable-5-2`). The three seams are three subjects (roster rule A5), so each had its own worker. The workers did not open the Stage 1 or Stage 2 reports. This stage reads selectively: each part lists what it read in full, in part, and not at all. The verdicts on the Medium findings are in `VERIFIED_FINDINGS.md`. Low findings were not checked.

| Part | Seam | High | Medium | Low |
|---|---|---|---|---|
| `SEAMS_FABLE_SAVE_PATH` | `record` to `door` to `document` | 0 | 4 | 3 |
| `SEAMS_FABLE_NUMBERS_TEXT` | `numbers` and `text-seam` as seen by their users | 0 | 4 | 7 |
| `SEAMS_FABLE_DESKTOP_CORE` | `desktop` against `record`, `door`, `document`, `studio`, `window` | 0 | 5 | 13 |
| **Total** | | 0 | 13 | 23 |

---

<!-- part SEAMS_FABLE_SAVE_PATH begins, unchanged -->

# SEAMS_FABLE_SAVE_PATH: Stage 3 seams, save path (`record` <-> `door` <-> `document`)

## Run record

| Item | Value |
|---|---|
| Stage | Stage 3, seams |
| Slice | Save path: `crates/record` <-> `crates/door` <-> `crates/document` (changes, replay, admission, refusals, what reaches the file) |
| Model requested by lead | `fable` |
| Effort requested | `high` |
| Model self-reported | Fable 5.2 (`claude-fable-5-2`), as stated in this worker's own system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |

Stage 3 was specified for Fable 5.2 at high effort. This worker was started with model `fable`, effort `high`.

Every statement below is marked by how it was reached. "Read" means the cited lines were opened. "Inferred" means a conclusion drawn from read lines without running anything.

## Files inspected

**Read in full**

- `crates/document/src/`: `lib.rs`, `replay.rs`, `document.rs`, `change.rs`, `identity.rs`, `values.rs`, `model.rs`, `validation.rs`, `validation/local.rs`, `publication.rs`, `attachment.rs`, `rows.rs`, `formats.rs`
- `crates/record/src/`: `lib.rs`, `session.rs`, `append_types.rs`, `append.rs`, `append/grouped.rs`, `append/grouped/normal.rs`, `append/grouped/encoding.rs`, `append/grouped/recovery.rs`, `append/trial.rs`, `changes.rs`, `changes/saved.rs`, `journal.rs`, `inspect.rs`, `inspect/state.rs`, `inspect/parts.rs`, `publication_session.rs`, `publication.rs`, `export.rs`, `project.rs`, `project/kind.rs`, `project/values.rs`, `wire.rs`, `types.rs`, `append_io.rs`, `append_wire.rs`, `write.rs`
- `crates/door/src/`: `lib.rs`, `trial.rs`, `confirmation.rs`, `group.rs`, `draft.rs`, `evidence.rs`, `decision.rs`
- `Cargo.toml` of the three crates; `docs/CODE_STANDARD.md`; `maps/ARCHITECTURE.md`; `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md`

**Read in part**

- `crates/document/src/pagination.rs`: L225-L352 only
- `crates/record/src/snapshot.rs`: L60-L171 only
- `crates/record/src/inspect/recovery.rs`: L196-L223 only (`recovery_warning`)
- `crates/record/src/refusal.rs`: search hits only (refusal names, sentences, `LimitMet` names at L119-L225); not read line by line
- `docs/BUILD_GUIDE.md`: L1-L216, L348-L507, L625-L668, L746-L817, L903-L934, plus a search of the whole file for seam terms

**In the seam's crates but not opened (selective reading; this stage does not sweep)**

- `crates/document/src/`: `order.rs`, `links.rs`, `story.rs`, `story/*`, `counts.rs`, `findings.rs`, `refusal.rs`, `spreads.rs`, `fixtures.rs`, all tests
- `crates/record/src/`: `grammar.rs`, `fields.rs`, `disk.rs`, `digest.rs`, `asset_stream.rs`, `write/staging.rs`, `inspect/chain.rs`, `inspect/assets.rs`, `inspect/versions.rs`, `append/tests.rs`, all `tests/`
- `crates/door/src/`: `proposal.rs`, `query.rs`, `scope.rs`, `lines.rs`, `written.rs`, `discovery.rs`, `story.rs`, `story/*`, all tests (search hits for `verity_record`, `verity_document`, `check_read` only)
- No binary fixture was opened.

**Other files opened for reference (parts only)**

- `desktop/src/main.rs` L68-L96; `desktop/src/book.rs` L150-L189, L290-L344, L590-L614; `desktop/src/book/native.rs` L100-L329; `desktop/src/book/native/history.rs` L120-L194; `desktop/src/editor/binding.rs` L20-L32
- Searches across `desktop/src` and `crates/cli/src` for callers of Record's and Door's entry points

## Findings

Context that applies to several findings (read). `record` holds two save paths. The native journal (`append.rs`, `append/grouped*.rs`, `append_io.rs`, `inspect*.rs`) is the one Door reaches through `Preview::trial_group` and `ReviewedGroup::confirm`. The publication journal ("magazine", `publication_session.rs`, magic `Verity-C11-3`) is written by `desktop` directly from a whole `Document`; Door's only part in it is `Capture::publication_base`. The build guide text read for this audit has no rule about the magazine; the plan file it cites (`docs/plans/FOUNDATION_AND_FIRST_PUBLICATION_2026-12-17.md`) is not in the snapshot.

### 1. Does every change that `door` admits reach `record` in a form `record` can always replay to the same `document`?

Native journal path: **None found.** Read: Door's draft and Record's admission both call `Document::apply` (`crates/door/src/draft.rs` `Draft::advance`; `crates/record/src/append/grouped.rs:L22-L61`), Door compares raw member writes with Record's (`crates/door/src/trial.rs:L177-L209`), and Record runs its own reader over the encoded body before publication and requires equal writes, equal next `Document`, a backward replay and a second forward replay (`crates/record/src/append/grouped/encoding.rs:L81-L124`). The writer's normal form (`append/grouped/normal.rs`) and the reader's `is_normal_form` (`changes/saved.rs`) were compared by reading and agree. Files inspected for this question: those three plus `changes.rs`, `journal.rs`, `inspect/state.rs`, `document/src/replay.rs`, `document/src/validation/local.rs`.

Publication journal path: one finding.

### [SEAMS_FABLE_SAVE_PATH-01] `save_magazine` appends a block that no reader has replayed
- **Category:** C13
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/record/src/publication_session.rs:L209-L231` (`RecordSession<Tip>::save_magazine`); against `crates/document/src/publication.rs:L148-L160` (`valid_paragraph`, provenance loop) and `crates/record/src/publication.rs:L30-L35` (`count`, `index`)
- **What the code does:** `save_magazine` builds a row diff with `patch` and appends it; `patch`'s only self-check is that the wire tree decodes back to the same tree (L86-L88). It assumes any `Document` that `document` accepts will be accepted again by `read` (L98-L146), which re-projects rows through `open_document`. The first-generation writer `base` (L150-L158) does not assume this and replays its own bytes, and the native journal replays before publication (`append/grouped/encoding.rs:L81-L124`).
- **Why it is a fault / suboptimal:** The two crates do not accept the same values. Read: `valid_paragraph` accepts any `ProvenanceSpan.offset` whose sum with the span length does not overflow `usize`; Record writes it with `count` -> `wire::whole` (bit reinterpretation, `wire.rs:L94-L96`) and reads it with `index`, which refuses a negative whole. Inferred for a 64-bit target: an offset of 2^63 or more is valid to `document`, is appended by `save_magazine`, and makes every later `read` of the file fail at L140-L144. The next save in the same session then copies that block into the `.bak` file (`mirror`, L219 and L243-L246). I did not trace whether `desktop` can produce such an offset; the finding is the unverified append, and the offset is the witness that a mismatch exists.
- **Human-idiomatic alternative:** Replay the candidate tail (prior rows plus the new block) through the same reader before the append, as `base` and the journal writer already do, and refuse with the mismatch instead of writing.
- **Verification hint:** Build a `Document` with one paragraph whose provenance span has `offset = 1 << 63`. Check `Paragraph::valid()` is true, that `magazine::base` refuses it, and that `save_magazine` on an open session returns `Ok` after which `magazine::read` of the file fails.

### 2. Do the three crates agree on what is validated where, with no check that each side assumes the other makes?

### [SEAMS_FABLE_SAVE_PATH-02] `Capture::publication_base` hands out the checked `Document` without the revision and coverage check
- **Category:** C16
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/door/src/lib.rs:L140-L143` (`Capture::publication_base`); against `crates/record/src/inspect.rs:L101-L105` (`finish`, `Coverage::Prefix`)
- **What the code does:** Record returns a usable `Inspection` when replay stopped early and marks it `Coverage::Prefix` with a `Report`; it assumes the caller reads that mark. Every other Door read goes through `check_read` (`lib.rs:L217-L225`; `draft.rs:L133-L136`; `decision.rs:L70`), which refuses `IncompleteReplay`. `publication_base` clones `self.pages.document()` with no check and is documented as "A detached, validated base".
- **Why it is a fault / suboptimal:** The coverage check is left to the host, and the host does not make it. Read: `desktop/src/main.rs:L77-L90` opens the capture and a search of `desktop/src` found no use of `coverage()`, `replay_complete()`, `report()` or `unsupported()`; `publication_base` is called at `desktop/src/book/native.rs:L117` and `desktop/src/editor/binding.rs:L27`. Inferred: a `shared.bin` that Record opens only as a prefix becomes the base of every publication with no word to the author, against R9 (ruled: tell the author). The item also has no `Used by:` line (H11, ruled).
- **Human-idiomatic alternative:** Take a `Revision` and go through `check_read(base, Replay::Complete)` like `Capture::draft`, returning `ReadError`.
- **Verification hint:** Open a native file whose third record does not apply (so `coverage() == Coverage::Prefix`) and confirm `publication_base()` still returns a document while `draft(revision)` returns `ReadError::IncompleteReplay`.

### [SEAMS_FABLE_SAVE_PATH-03] Reuse of a removed identity is checked on the journal path only
- **Category:** C16
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/publication_session.rs:L377-L405` (`apply`); against `crates/record/src/changes.rs:L140-L146` (`History::reserve`) and `crates/document/src/replay.rs:L185-L204` (`Document::make_row`)
- **What the code does:** The journal reader refuses a made row whose identity is at or below the spent ceiling (`History::reserve`). `Document::make_row` refuses an identity that is live now, and an original re-made with another asset within the same replay, so it relies on Record for the wider reuse check. The magazine reader's `apply` removes and inserts rows by key with no ceiling check and relies on the final `open_document`, which sees one state and no history.
- **Why it is a fault / suboptimal:** On the magazine path a later block can put a different thing, of another kind, at an identity an earlier block removed, and neither crate refuses it. The build guide's Project word says stored links use stable project-wide numbers and that Undo of deletion restores the original (`docs/BUILD_GUIDE.md:L82-L85`, ruled 2026-12-11); restoring the original is allowed, a different thing under an old number is not, and only the journal reader can tell. The writer side (`patch`, L46-L94) checks only that the counter does not fall.
- **Human-idiomatic alternative:** Keep each removed identity's kind while reading the chain and refuse an insert of another kind there, in one place both readers call.
- **Verification hint:** Hand-build a three-block magazine: add a page at N, remove it, add a format at N with an unchanged counter; check whether `magazine::read` accepts it.

Also read for this question, no finding: `holds_locally` (`document/src/validation/local.rs:L12-L66`) against the full `check` (inferred equivalent for the cases it accepts); `append.rs:L205-L220` (`admit`) against `door/src/trial.rs:L144-L166` (`group_request`).

### 3. Do refusals raised on one side survive the crossing with their meaning intact, with none swallowed, widened or renamed?

### [SEAMS_FABLE_SAVE_PATH-04] The magazine reader replaces every `RecordError` and Document finding with one fixed sentence
- **Category:** A1
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/record/src/publication_session.rs:L140-L144` (`read`); against `crates/record/src/project.rs:L380-L391` (`project`, `InTheWay::Findings`) and `crates/document/src/validation.rs:L31-L73` (`check`)
- **What the code does:** `Document::open` returns ordered findings and Record wraps them as `SnapshotUnreadable` with `InTheWay::Findings`, or `MalformedField` with the row index. `read` maps all of these with `.map_err(|_| invalid())` to an `io::Error` whose text is "Invalid publication journal. Try the backup." (`invalid`, L27-L32). The same sentence is used for a broken chain, a bad seal and a wire-limit refusal (L86-L88, L124-L127).
- **Why it is a fault / suboptimal:** The cause Document named does not reach the author, so a sound chain holding one bad row reads the same as a corrupt file, and the advice points at a backup that holds the same rows one save behind. R10 (ruled) says a refusal names its cause; `docs/CODE_STANDARD.md` section 6 gives every refusal a fixed name, and these errors have none.
- **Human-idiomatic alternative:** Return `RecordError` from the magazine functions (the crate's one error type) so chain damage, limits and Document findings stay distinct.
- **Verification hint:** Write a magazine whose single block is well sealed but whose rows fail `Document::open` (for example a story with no frames) and compare the error with the one for a flipped seal byte: both are the same `io::Error` text.

### [SEAMS_FABLE_SAVE_PATH-05] Three different locked judgments cross to Door as `DifferentEffects`
- **Category:** A1
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/record/src/append/trial.rs:L107-L119` (`EditBasis::append_matching_group`); against `crates/door/src/confirmation.rs:L71-L77` (`ReviewedGroup::confirm`)
- **What the code does:** Under the lock Record returns `Ok(None)` when the judgment is `Nothing`, `Inspect(NotYetBuilt)` or `Append` with other writes. Door turns `None` into `GroupTrialError::DifferentEffects`, whose comment says the judgment "no longer matches the effects presented".
- **Why it is a fault / suboptimal:** The `NotYetBuilt` reason and the nothing-to-add case are dropped at confirm time although the trial path carries both (`GroupReview`, `confirmation.rs:L11-L18`). Inferred: with an equal basis the judgment is deterministic, so this is hard to reach today; it is a renamed refusal waiting for the first non-deterministic input.
- **Human-idiomatic alternative:** Return the judgment kind from `append_matching_group` and map it in Door one to one.
- **Verification hint:** Read the two functions together; no input was found that reaches `None` with an unchanged file.

Read for this question, no finding: `journal::replay_issue` (`journal.rs:L164-L169`) keeps Document's refusal and findings; `grouped::plan` keeps the member index and refusal (`grouped.rs:L32-L40`); Door boxes the whole `RecordError` (`trial.rs:L108`, `L137`).

### 4. Is any state (revision, epoch, counts, limits, caches) held on two sides in a way that can drift?

### [SEAMS_FABLE_SAVE_PATH-06] `RecordSession` keeps a hand-updated copy of the report, the remaining interval and the `Document` tip
- **Category:** B8
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/session.rs:L132-L141` (`RecordSession::commit_group`); against `crates/record/src/append.rs:L394-L415` (`admit_group_for_session`, which rebuilds the tip with `Document::replay`)
- **What the code does:** Before each append the session re-inspects the file (L105) and compares the fresh `Report` with its own (L106-L108). After a successful write it throws the fresh inspection away and sets four report fields, `remaining` and the `Document` by hand, assuming they equal what the reader would rebuild.
- **Why it is a fault / suboptimal:** Read: the values agree today (`inspect/state.rs:L77-L87` subtracts the same part length; a session can only append to a file with no findings, so `warning` is `None`). Any later `Report` field that moves with an append, or an append allowed with a warning (the warning text embeds the record number and verified length, `inspect/recovery.rs:L203-L220`), makes the second append of every session fail as `ChangedElsewhere` with `closed` left true. It fails closed, hence Low.
- **Human-idiomatic alternative:** After the write, take the next state from one more `inspect_handle` (already paid for on the next append) instead of mirroring fields.
- **Verification hint:** Check that the in-source test at `session.rs:L146` onward appends more than once per session, and that no test appends through a session opened on a file with a non-empty report.

Read for this question, no finding: Door pins `Report` and `Revision` and Record compares both under the lock (`door/src/group.rs:L107-L115`; `record/src/append.rs:L211-L215`); the counter in `Document` and the ceiling in `History` move together (`document/src/replay.rs:L200`; `record/src/changes.rs:L195-L198`).

### 5. Do size and count limits agree between writer and reader?

### [SEAMS_FABLE_SAVE_PATH-07] The reader's one-million-item limit bounds a whole-document block but not the document, so Save As has a lower ceiling than ordinary saves
- **Category:** C14
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/record/src/publication_session.rs:L83-L88` (`patch`, decode self-check); against `crates/record/src/wire.rs:L236-L246` (`decode`, `MAX_ITEMS`) and `crates/document/src/publication.rs:L132-L171` (`valid_paragraph`, no count bound)
- **What the code does:** `document` puts no bound on rows, paragraphs or spans. Record's reader allows 1,000,000 decoded items per body. `patch` meets that limit only through its own decode check, per block, and reports it as `invalid()`. `read` also decodes per block (L124-L127), so a file may hold more live items than one block may.
- **Why it is a fault / suboptimal:** Walk: a publication grows over many saves, each block under the limit, until its rows total more than 1,000,000 items (about 41 items per non-empty plain paragraph by my count of `publication::paragraph` L112-L151 and `export::row_fields` L132-L141, so roughly 24,000 paragraphs; fewer with formatting or manual advances). It still opens. Save As calls `magazine::base` (`desktop/src/book.rs:L323`), which emits one block, fails the L86 check and returns "Invalid publication journal. Try the backup." although no journal is at fault. The same holds for `publication::encode` (`record/src/publication.rs:L248-L262`), which writes with no check a body that `publication::decode` (L284) returns `None` for.
- **Human-idiomatic alternative:** State the limit once as a writer refusal with its own name (`reader_limit` / `decoded_items` already exist in `refusal.rs`), and either bound the document or split a base into several blocks.
- **Verification hint:** Count items for a document of 25,000 one-span paragraphs; check `magazine::base` returns the `InvalidData` error and that appending the same rows over several `save_magazine` calls succeeds and reopens.

Read for this question, no finding: `MAX_GIVEN_ITEMS` / `MAX_GIVEN_BYTES` and `is_valid_name` are each defined once and used by writer and reader (`journal.rs`; `types.rs:L370-L377`); the snapshot interval is computed by one function for both sides (`append.rs:L24-L27`; `inspect/state.rs:L77-L81`).

## Incidental observations outside my categories

- `crates/record/src/append.rs:17` against `crates/record/src/inspect/parts.rs:28`: the writer's record limit is 1 GiB and the reader's metadata limit is 64 MiB. Inferred masked today by the 65,536-byte minimum interval on a three-row first save. One crate only, so not a seam finding.
- `crates/record/src/publication.rs:231`: `decode_rows` leaves membership and reference checks to its caller (`desktop/src/book/native/history.rs:147`).
- `crates/record/src/publication_session.rs:219`: the backup is mirrored before the primary append, so it is always one save behind.
- `crates/record/src/publication_session.rs:415`, `crates/record/src/session.rs:146`, `crates/record/src/changes.rs:204`, `crates/record/src/inspect/parts.rs:99`: tests inside source files (CODE_STANDARD section 7).
- `crates/record/src/publication_session.rs:1`: 446 lines, and `crates/document/src/story.rs` is 467 by `wc -l` (H9 limit 400).
- `crates/door/src/trial.rs:100`: `GroupTrialError` has no fixed `name()` / `part()` while `ReadError` (`crates/door/src/lib.rs:107`) has; Door has several error enums (H7).
- `crates/record/src/types.rs:367`: `MAX_NUMBER` repeats the 2^53 - 1 ceiling that `document` defines as `LAST_IDENTITY` in `crates/document/src/identity.rs` (line not re-opened).
- `crates/record/src/publication_session.rs:17`: most public magazine items carry no `Used by:` line (H11).

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md`, section 5: says to verify with `git status`; section 3 directs agent orchestration and delegation. Not followed; no git and no sub-agents were used.
- `maps/ARCHITECTURE.md`: states it is made by `cargo xtask maps`. Nothing was run.
- No file tried to direct this worker beyond those.

## What I could not check by reading

- Whether `desktop` can produce a provenance offset of 2^63 or more (finding 01's witness); `desktop/src/book/native.rs` `story_rows` and the Door and Document story modules were not read.
- Whether any real `shared.bin` opens as a prefix (finding 02); no binary fixture was opened.
- The exact item count at which finding 07 triggers; the per-paragraph figure is a hand count.
- Whether the magazine format is ruled in; the plan file and `briefs/RECORD_RULING_SHEET.md` named by the build guide are not in the snapshot. G2 (one door) and R2 (each record names actor, reads, writes) are marked proposed, so the magazine's bypass of Door and its blocks without actor or sources are not reported as findings.
- Behaviour on a 32-bit target, Windows locking, and anything that needs a build, a test or a file on disk.
- The Door story path (`door/src/story.rs`, `story/*`) and whether anything from it reaches Record.

## Counts

By severity: High 0, Medium 4, Low 3. Total 7.

By category: A1 2 (04, 05); B8 1 (06); C13 1 (01); C14 1 (07); C16 2 (02, 03).

---

<!-- part SEAMS_FABLE_NUMBERS_TEXT begins, unchanged -->

# SEAMS_FABLE_NUMBERS_TEXT: Stage 3 critical-seam pass, `numbers` and `text-seam` as seen by their users

## Run record

| Item | Value |
|---|---|
| Stage | 3 (critical-seam and architecture pass) |
| Slice | Seam: `numbers` and `text-seam` as used by `document`, `shapes`, `placement`, `stand-in`, `studio`, `door`, `window`, and `desktop` where it uses either directly |
| Model requested by lead | `fable` |
| Effort requested by lead | `high` |
| **Model self-reported** | Fable 5.2 (model ID `claude-fable-5-2`), as stated in this worker's own system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |

Stage 3 was specified for Fable 5.2 at high effort. This worker was started with model `fable`, effort `high`.

Shell use was limited to read-only `ls`, `wc`, `grep`, `sed -n` and file reads on absolute paths. Every line range cited in a finding was opened (or re-opened) before it was written down. Where a statement rests on a `grep` hit or on reasoning and not on a read of the surrounding code, the finding says "inferred" or "by grep".

## Files inspected

**Read in full**

- Briefs: `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE3_SEAMS.md`
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md`, `maps/ARCHITECTURE.md`, `docs/CODE_STANDARD.md`
- `crates/numbers/src/`: `lib.rs`, `length.rs`, `refusal.rs`, `rounding.rs`, `ratio.rs`, `grid.rs`, `measure.rs`
- `crates/text-seam/src/`: `lib.rs`, `flow.rs`, `cache.rs`, `cursor.rs`, `spacing.rs`, `breaks.rs`
- `crates/stand-in/src/lib.rs`
- `crates/document/src/`: `story.rs`, `story/actions.rs`, `story/session.rs`, `story/source.rs`, `values.rs`, `publication.rs`, `formats.rs`
- `crates/placement/src/`: `lib.rs`, `placed.rs`, `placed/view.rs`, `columns.rs`
- `crates/door/src/`: `story.rs`, `story/measurement.rs`, `story/linked.rs`, `story/observed.rs`, `story/selection.rs`, `story/editing.rs`
- `crates/studio/src/code/`: `units.rs`, `parse.rs`
- `crates/window/src/`: `lib.rs`, `camera.rs`, `input.rs`
- `crates/shapes/src/`: `strict_bits.rs`, `transform.rs`, `bounds.rs`, `exact.rs`, `grids.rs`
- `desktop/`: `Cargo.toml`, `src/font.rs`, `src/font/composition.rs`, `src/book/native.rs`, `src/editor/publication.rs`

**Read in part**

- `docs/BUILD_GUIDE.md`: lines 1–560 and 696–820 (sections 1–11, the start of 12, and 17–20)
- `Cargo.toml` (root): lines 1–43
- `crates/document/src/model.rs`: lines 1–200
- `crates/numbers/src/child_steps.rs`: lines 1–75. `double.rs` and `unrounded.rs`: only the four `grep` hits for `LengthRange`/`ChildStepRange` (double.rs L39, L63; unrounded.rs L107, L202) plus public signatures by `grep`. `decimal.rs`, `angle.rs`, `skew.rs`, `quarter_turn.rs`: public signatures by `grep` only
- `crates/shapes/src/interval.rs`: lines 1–180; `bend.rs`: lines 1–20 and 56–96; `obstacle.rs`: lines 100–135
- `crates/studio/src/code.rs`: lines 90–112
- `crates/stand-in/tests/cases.rs`: lines 1–40 and its function list by `grep`; `crates/text-seam/tests/cases.rs`: lines 1–30
- `desktop/src/editor.rs`: lines 1–330 and 566–570; `desktop/src/editor/formatting.rs`: lines 120–287; `desktop/src/editor/tools.rs`: lines 140–369; `desktop/src/book/tests.rs`: lines 215–260; `desktop/src/display.rs`: lines 26–32

**Assigned but not read** (the brief gave a seam, not a slice list; these are user-side files I searched with `grep` but did not read, or did not open, for lack of budget)

- `crates/numbers/src/`: `bits.rs`, `fraction.rs`, `working.rs`, and all of `crates/numbers/tests/` (not opened)
- `crates/shapes/src/`: `lib.rs`, `point.rs`, `strip.rs`, `path.rs`, `compact.rs` (`grep` only), the rest of `interval.rs`, `bend.rs`, `obstacle.rs`
- `crates/window/src/`: `letters.rs`, `raster.rs`, `input/edit.rs` (`grep` only)
- `crates/door/src/` files outside `story.rs` and `story/` (`grep` only; the hits show no direct use of `numbers` or `text-seam` there)
- `crates/studio/src/` outside `code/units.rs`, `code/parse.rs` and the part of `code.rs` named above
- All test files under `crates/*/tests/` except the parts named above (`crates/text-seam/tests/flow/check.rs`, `crates/window/tests/cases.rs`, placement and door tests were searched by `grep` only)
- `desktop/src/` outside the files named above (`bar.rs`, `book.rs`, `view.rs`, `editor/resize.rs`, `editor/typography.rs`, `editor/editing.rs`, `editor/history.rs`, `book/native/linked.rs`, `book/native/linked/measurement.rs`, `book/overflow/*` and the rest: `grep` only)
- Not opened by instruction: `desktop/tideline.json`, every `.ps1` file, binary fixtures, every other file under `docs/reviews/ai-fault-audit/`

**Other files opened for reference**

- `Cargo.toml` of `door`, `window`, `placement`, `studio`, `shapes`, `stand-in`, `text-seam`, `document` (dependency lines by `grep`)

## Findings

### Seam question 1: Do users of `numbers` keep its promises (range, units, rounding, refusal on overflow)?

### [SEAMS_FABLE_NUMBERS_TEXT-01] One `Length` type, two unit scales: the desktop counts in point-sized steps, Numbers and Studio in 1/50,800 pt
- **Category:** C15
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/native.rs:L116-L122` (`foundation`); against `crates/numbers/src/measure.rs:L15` (`UNITS_PER_POINT`) and `crates/studio/src/code/units.rs:L14-L35` (`points`)
- **What the code does:** `foundation` gives every page `Length::new(640)` by `Length::new(840)`; the desktop's starting text is `format(54, 56, …)` and `format(19, 25, …)` (`desktop/src/editor.rs:L27-L39`, `L88`) and its camera is one unit per pixel (`desktop/src/editor.rs:L98-L102`). The desktop side therefore assumes one unit is about one point or pixel (inferred from the magnitudes; no line says so). Numbers fixes 50,800 units to the point (`measure.rs:L15`; build guide glossary, `docs/BUILD_GUIDE.md:L38`), and Studio reads and writes page sizes with that constant (`units.rs:L14-L35`, `L37-L65`; `crates/studio/src/code.rs:L102-L103`).
- **Why it is a fault / suboptimal:** The same `Length` count means two things 50,800 times apart on the two sides of the `document` crate, and nothing in the type or in a check tells them apart. Rule N1 (ruled) and G1 (ruled) make the unit count the saved truth, so the counts the desktop saves (page size, frame rectangles, style lengths) carry the wrong meaning under the ruled unit. Walkable scenario, read in `desktop/src/book/tests.rs:L222-L250`: the test runs Studio's `format_docket` on the desktop's live document and plans an added `page { size: 1in x 2in, format: none }`. By `units.rs:L14-L35` the 640-unit page formats as 640/50,800 pt, about `0.012598pt` (my arithmetic, not run), and by `units.rs:L37-L65` the new `1in` page is 3,657,600 units wide beside 640-unit pages; `restore_plan` in `desktop/src/editor/publication.rs:L211-L218` accepts frames only inside 640 by 840. In non-test desktop code `verity_studio::code` is not used (by `grep`: the only hit is `desktop/src/book/tests.rs:L224`), so today the clash is reached only in that test, which plans the edit and does not apply it.
- **Human-idiomatic alternative:** Decide the scale once. Either the desktop authors and saves real units (a 640 pt page is 32,512,000 units) and converts to pixels only in its view, or the project rules that saved counts are on a coarser grid and Numbers' measure constants change. Convert at one named edge, not by convention.
- **Verification hint:** Confirm `Length::new(640)`/`Length::new(840)` at `desktop/src/book/native.rs:L120-L121`, the constant at `crates/numbers/src/measure.rs:L15`, and that `points` divides by `UNITS_PER_POINT.top()` (`units.rs:L16-L18`). Then compute `points(Length 640)` by hand and compare with what a 640-wide page is meant to be.

### [SEAMS_FABLE_NUMBERS_TEXT-02] Lengths in published text rows are bare `i64` that Document never checks; range and the "inherit" sentinel live only in the desktop
- **Category:** C16
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/document/src/publication.rs:L132-L136` (`valid_paragraph`); against `desktop/src/editor/publication.rs:L238-L260` (`restore_paragraph`)
- **What the code does:** `publication::Paragraph.style` is `[i64; 9]` holding "Composition, alignment, size, leading, three indents and two spaces" (`publication.rs:L84-L85`), and `Frame.rect` is `[i64; 4]` (`L102-L103`). Document's validity check reads only the first two style slots (`L133-L136`), and `Frame::valid` checks only positive width and height and `i64` overflow (`L107-L115`). The desktop writes the seven length slots as `Length::count()` with `i64::MIN` standing for "inherit" (`desktop/src/editor/publication.rs:L135-L152`; copied into rows at `desktop/src/book/native.rs:L73`, `L89`), and on load rebuilds each with `Length::new` unless it equals `i64::MIN` (`L238-L260`); the frame limits are in `restore_plan` (`L211-L218`). Document assumes the slots are opaque numbers; the desktop assumes they are in-range lengths or its own sentinel.
- **Why it is a fault / suboptimal:** `Document` depends on Numbers and uses `Length` in `Overrides`, yet on the published row it drops the type, so the N1 range (ruled), the sign rules in `crates/document/src/values.rs` and the meaning of `i64::MIN` are enforced only by one caller. Walkable scenario: a row whose style is `[0, 0, 1 << 60, …]` satisfies `Paragraph::valid()` (`publication.rs:L132-L171`), so `Document::open` reports no invalid row (`publication.rs:L172-L215`; called at `desktop/src/book/native.rs:L112-L113`); the refusal comes later and outside the core, as a `String` from `len(n)` in `restore_paragraph`. A size slot of `0` passes the same check and is refused only when the desktop replays `Action::Format`. Any second reader of these rows (Studio, the CLI) would be handed "valid" rows it cannot interpret, including the unlabelled sentinel. I did not trace what the desktop shows the user when `restore_bound` returns that error.
- **Human-idiomatic alternative:** Give the row typed fields (`Option<Length>` per slot, a `Length` rectangle) or have `valid_paragraph` and `Frame::valid` construct the lengths and apply the style rules, so the core refuses the row and the sentinel is named in the crate that owns the layout.
- **Verification hint:** Build a `publication::Paragraph` with `style = [0, 0, 1 << 60, 20, 0, 0, 0, 0, 0]` and otherwise valid coverage; `valid()` should return true by `L132-L171`. Check that no code in `crates/` mentions `i64::MIN` for these slots (`grep` found it only in `desktop/src/editor/publication.rs:L135`, `L240`).

### [SEAMS_FABLE_NUMBERS_TEXT-03] A length is rounded on raw `i64` with no named rounding on its way into settled baselines
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L47-L50` (`slot`); against `crates/document/src/story.rs:L158-L163` (`Paragraph::guide_height`) and `desktop/src/editor/tools.rs:L290-L298` (`Gap::percent`)
- **What the code does:** `slot` takes `formats().size.count()`, calls `guide_height(size, percent)`, which computes `(size * percent * 4 + 250) / 500` in saturating `i64` arithmetic, and subtracts the value at 100 percent. Text Seam assumes Document's helper is the agreed rounding; Document's helper takes and returns bare counts; the desktop inverts the same formula by hand in `Gap::percent`. No `Rounding`, cause or loss is involved.
- **Why it is a fault / suboptimal:** Rule N3 (ruled) says there is no default rounding and every rounding is named with direction, cause and loss. This is a round-half-up of a length that then sets `Slot.top` and `Slot.baseline`, and it lives in three places (the helper, its use, the desktop's inverse) that must stay in step by hand. Numbers' own header says a `saturating_` step never stands in for a refusal (`crates/numbers/src/lib.rs:L10-L16`); here it silently could.
- **Human-idiomatic alternative:** Express the guide height as `Length::scale` by a `Ratio` with a named `Rounding`, keep the result as a `Rounded<Length>`, and let the desktop ask for the value instead of re-deriving it.
- **Verification hint:** Confirm that `guide_height` has no caller that passes a `Rounding`, and that `Gap::percent` (`tools.rs:L297`) is the algebraic inverse of `story.rs:L160-L162`; look for a size where `guide_height(base, percent(n)) != n`.

### [SEAMS_FABLE_NUMBERS_TEXT-04] Per-line and per-character sizes are stored as `u8`/`i8` and promoted straight to unit counts
- **Category:** B12
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/text-seam/src/cursor.rs:L42-L43` (`slot`); against `crates/document/src/publication.rs:L125-L127` (`valid_advance`) and `crates/document/src/story.rs:L95-L107` (`Ink`)
- **What the code does:** Text Seam turns the stored manual line advance, a `u8` that Document allows from 8 to 96, into a length with `Length::new(i64::from(n))`. Document's `Ink` holds a local size as `u8` and tracking as `i8` "in tenths"; the desktop engine uses `i64::from(style.size)` on the same scale as `formats().size.count()` (`desktop/src/font.rs:L308-L312`). Document assumes a byte is wide enough for a size; Text Seam assumes the byte is already a count of units.
- **Why it is a fault / suboptimal:** Under the ruled unit (N1; 50,800 to the point) a byte can express at most 255 units, about 0.005 pt, so these fields only work at the desktop's scale of finding 01 and would have to change width, with the save rows, if that finding is ruled the other way. "Tenths" of a unit is also a third sub-unit grid beside the child grid of N7 (ruled). H5 (proposed, not ruled) asks that such conversions be named.
- **Human-idiomatic alternative:** Store these attributes as `Length` (or a named ratio of the paragraph size) and convert in one named function owned by Document.
- **Verification hint:** Follow one `LineAdvance` value from `valid_advance` to `cursor.rs:L43` and state its physical size under `UNITS_PER_POINT`.

### [SEAMS_FABLE_NUMBERS_TEXT-05] The desktop engine carries counts of 1/10,240 unit inside `Length`
- **Category:** B12
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/font/composition.rs:L395-L403` (`finish_line`, the `advance` closure); against `crates/numbers/src/child_steps.rs:L4-L6` and `crates/numbers/src/length.rs:L42-L44` (`Length::new`)
- **What the code does:** The closure builds `Length::new(x)` where `x` is a pen position in sub-units (`SUBUNITS = 10240`, `desktop/src/display.rs:L30`), then scales it by `Ratio::new(1, Q)` with a nearest `LinePlace` rounding. The desktop assumes `Length` is any checked integer; Numbers documents it as a count of units and keeps finer counts in their own type.
- **Why it is a fault / suboptimal:** N7 (ruled) says there is no finer grid but the child grid and that a finer count is never mixed with a length. The range check then applies to sub-units, and the rounding evidence is attached to a value that was never a length. The rounding itself is named, so the answer handed across the seam is honest; the cost is a type that no longer says what it holds.
- **Human-idiomatic alternative:** Keep the pen as a plain desktop integer type of its own and make one conversion function that returns `Rounded<Length>`, or use Numbers' unrounded type if the ruling allows a second grid.
- **Verification hint:** Check that `x` at `composition.rs:L406`, `L420`, `L431` is in units of `1/Q` and that `Q` equals `SUBUNITS`.

### [SEAMS_FABLE_NUMBERS_TEXT-06] Shapes' general-rotation walk relabels child steps as lengths, so the same overflow has two refusal names
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/shapes/src/grids.rs:L25-L30` (`Coordinates::counts`) and `L180-L204` (`place_across`); against `crates/numbers/src/child_steps.rs:L4-L6`
- **What the code does:** When every level is upright, `place_across` uses the typed walk (`UnroundedChildSteps`, `grids.rs:L116-L162`, `L252-L281`). Otherwise it turns child-step counts into `Length` by raw count (`L28`, `L195`, `L199`), runs the ordinary chain, and turns the result back with `ChildSteps::new(walk.point.x.count())` (`L203-L204`). Shapes assumes the two types are interchangeable because their limits match; Numbers says a child-step count "reaches a length only by a named move between the grids".
- **Why it is a fault / suboptimal:** N7 (ruled) forbids mixing the two. The visible effect, inferred and not run: on the general path an out-of-range child-grid result is rounded by `double::length_from_bits` (`crates/shapes/src/interval.rs:L159-L172`; `crates/numbers/src/double.rs:L39` by `grep`) and reported as `length_range`, while the upright path reports `child_step_range` (`crates/numbers/src/unrounded.rs:L202` by `grep`). Refusal names are fixed names, so one cause has two.
- **Human-idiomatic alternative:** Give `Level` a typed offset (or make the chain generic over the grid) and round through `double::child_steps_from_bits` when the destination is the child grid.
- **Verification hint:** Place a child-grid point through one level with a 1-nanodegree turn and through the same level upright, with an offset that pushes the result past 2^53 - 1, and compare the refusal names.

### Seam question 2: Does every user treat a `numbers` refusal as a refusal?

### [SEAMS_FABLE_NUMBERS_TEXT-07] A line advance that works out to zero or less is silently made one unit
- **Category:** A1
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/text-seam/src/cursor.rs:L51` (`slot`); against `crates/document/src/publication.rs:L125-L130` (`valid_advance`, `valid_height`)
- **What the code does:** `slot` adds the height correction to the line advance on raw counts and clamps: `Length::new(leading.count().saturating_add(extra).max(1))?`. Document validates the two inputs separately (advance 0 or 8 to 96; height 25 to 250 percent; applied one at a time in `crates/document/src/story/actions.rs:L95-L110`) and assumes any pair is usable; Text Seam assumes a non-positive sum can be repaired to 1.
- **Why it is a fault / suboptimal:** A value outside what `Length` arithmetic would accept as a line advance is replaced by a default instead of being refused, against Numbers' stated policy that saturation is never a clamp (`crates/numbers/src/lib.rs:L10-L16`). Walkable scenario with Document-valid inputs: paragraph size 19, `Action::LineAdvance(p, 8)` and `Action::LineHeight(p, 25)` on the same line start. Then `guide_height(19, 25) = 4`, `guide_height(19, 100) = 15`, `extra = -11`, `8 + (-11) = -3`, clamped to 1: the row is placed with a one-unit strip (`top = baseline - 1`, `cursor.rs:L58-L61`) and the next baseline one unit lower, so lines overprint, with no refusal and no evidence. The desktop's gap tool offers both drags with exactly these limits (`desktop/src/editor/tools.rs:L192-L207`, `L283-L289`, `L340-L348`; I did not read how the gesture is started).
- **Human-idiomatic alternative:** Compute the sum with `Length::plus`/`minus` and return a `Failure` when it is not positive, or have Document refuse the pair when the second attribute is set.
- **Verification hint:** Apply the two actions above to a size-19 paragraph, compose with the stand-in, and inspect `Row.slot.baseline - Row.slot.top` for that line; expect 1.

### Seam question 3: Do implementers and callers of the text seam agree on what its answers mean?

### [SEAMS_FABLE_NUMBERS_TEXT-08] The seam sizes a line from the paragraph size while the desktop engine draws glyphs at the per-character size
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/font.rs:L308-L312` (`shape_piece`); against `crates/text-seam/src/cursor.rs:L47-L50` (`slot`)
- **What the code does:** The desktop engine measures and draws each run at `Ink.size` when it is not zero (`font.rs:L308-L312`, `L372-L376`). The seam's vertical model uses only `formats().size` with the line's height percent. The desktop papers over the gap in its own formatting command by raising paragraph leading to `size + 3` when a larger character size is applied (`desktop/src/editor/formatting.rs:L232-L237`). The engine assumes character size matters; the seam assumes only paragraph size does.
- **Why it is a fault / suboptimal:** The height correction for a line whose glyphs are a local size is computed from a different size than the one drawn, and the compensating rule is in one UI command, so text restored from rows (`desktop/src/editor/publication.rs:L263-L283` accepts any `u8` size) does not get it. Because leading is authored, the outcome is tight or loose lines, not a broken invariant.
- **Human-idiomatic alternative:** Let the engine's answer carry the line's ascent (or the size that governs it) so the seam places the strip from the answer, and drop the caller-side leading patch.
- **Verification hint:** Give a size-19 paragraph one run with `Ink.size = 54` and `LineHeight` 50 on that line; compare the strip height from `slot` with the drawn glyph height.

Otherwise **None found**. I compared `Stop.advance` and `Row.offset` as documented (`crates/text-seam/src/flow.rs:L70-L78`, `L109-L118`) with their consumers `Placed::project` and `nearest` (`crates/placement/src/placed.rs:L103-L146`), `Camera::text` and `band` (`crates/window/src/lib.rs:L128-L188`) and the desktop's `line_commands` (`desktop/src/font.rs:L362-L394`): all add band left, row offset and advance in the same order and units. First-line indent is applied once, by `Question::band` (`crates/text-seam/src/lib.rs:L87-L108`), and both engines take the width as given. Right-to-left meaning is defined in the seam, but both engines refuse it (`crates/stand-in/src/lib.rs:L24`; `desktop/src/font/composition.rs:L181`), so no caller can disagree with it yet.

### Seam question 4: Is any text-seam answer cached or copied on the user side under a key that can go stale?

### [SEAMS_FABLE_NUMBERS_TEXT-09] The desktop editor keeps copies of placement carets and relies on a later refusal to notice they are stale
- **Category:** B8
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/editor.rs:L149-L150` (`Editor.preferred`, `Editor.selection`) and `L166-L171` (`Editor::current`); against `crates/window/src/input.rs:L128-L139` (`Interaction::point`)
- **What the code does:** `Editor` stores two `Caret` values and a preferred x taken from one placement. `current` builds a new `Interaction` (a new placement through Door's cache) and replays both carets through `point`, which refuses any caret not present in the new placement. The desktop assumes it has remapped the copies after every change (`remap_caret`, `editor.rs:L128-L140`); Window assumes a caret belongs to the placement it is checked against.
- **Why it is a fault / suboptimal:** The copies have no key at all. Staleness is caught, so nothing wrong is shown, but any change path that forgets to remap turns every later `current()` into an error. I read only lines 1–330 of `editor.rs` and cannot say whether such a path exists.
- **Human-idiomatic alternative:** Keep the selection as source positions with an affinity and derive carets from the current placement when needed.
- **Verification hint:** List every place that changes `story` or `plan` in `desktop/src/editor*` and check each updates `selection` before the next `current()`.

On the cache itself, **None found**. I walked `Cache::compose`, `Snapshot::compatible` and `same_text` (`crates/text-seam/src/cache.rs:L48-L141`) against the keys users supply: `Plan.epoch` (`crates/placement/src/lib.rs:L137-L139`), `Draft::same_styles` and the per-paragraph `Arc`s (`crates/document/src/story.rs`, `story/actions.rs:L88`, `L96`, `L104`, `L119`), Door's single `Story.cache` shared by `place` and `trial_place` (`crates/door/src/story.rs:L258-L281`), and the desktop's `Fonts.token` (`desktop/src/font/composition.rs:L169-L175`). The snapshot owns clones of the draft and of both tokens, so a pointer key cannot be reused while it is compared, and `Arc::make_mut` copies a paragraph that the snapshot still holds. This is reasoning from the code, not a test.

### Seam question 5: Do `stand-in` and the seam's contract agree?

### [SEAMS_FABLE_NUMBERS_TEXT-10] No engine in the workspace offers a cache token, so the seam's cache-reuse paths run only under the desktop's font engine
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/stand-in/src/lib.rs:L18-L41` (`impl Engine for StandIn`, no `cache_token`); against `crates/text-seam/src/cache.rs:L63-L98` (`Cache::compose`) and `desktop/src/font/composition.rs:L169-L175` (`Fonts::cache_token`)
- **What the code does:** `Engine::cache_token` defaults to `None` (`crates/text-seam/src/flow.rs:L124-L126`). With no token, `compatible` is never true (`cache.rs:L130-L132`) and no snapshot is stored (`L98`), so `Cache::compose` always takes the full `compose` and full `check`. By `grep` over `crates/` and `desktop/src`, the only override is the desktop's `Fonts`; the stand-in and the test engines (`One`, `Alternate`, `WithDash`, `Count`) have none, and `compose_incremental`, `resize` and `check_delta` have no caller but `cache.rs:L80-L87`. The stand-in assumes caching is not its concern; the seam assumes some engine will exercise it.
- **Why it is a fault / suboptimal:** The cached-answer return, incremental recomposition, resize reuse and the delta check cannot be reached by any test in a workspace member (the desktop is not a member, root `Cargo.toml:L3`). They are also the paths the product uses: desktop frames have no obstacles, and on that path a non-debug build runs only `check_delta`, with the full `check` compiled in only for tests and debug builds (`cache.rs:L86-L92`). Walkable scenario: change `resume` or `check_delta` in `cursor.rs` so a reused row is wrong; every test in `crates/` still passes because none reaches it, and in a release desktop build the only guard is the changed code itself. S8 (proposed, not ruled) says the stand-in must be swappable for the real engine. The desktop does have warm-against-cold comparisons (`cold` flag at `desktop/src/editor.rs:L569-L578`, `desktop/src/editor/resize.rs:L368-L385`, by `grep`; not read), and they need installed Windows font files (`desktop/src/font.rs:L24-L38`).
- **Human-idiomatic alternative:** Give the stand-in (or a seam test engine) a token and add seam tests that compose, edit and recompose through `Cache`, comparing each answer with a cold `Flow::compose`; keep the full check on in release until those exist.
- **Verification hint:** `grep -rn cache_token crates/` should show only the trait default and its one use. Then confirm no test in `crates/` can make `tokens` at `cache.rs:L63` be `Some`.

### [SEAMS_FABLE_NUMBERS_TEXT-11] The stand-in answers for paragraphs whose character sizes, tracking and composition mode it does not read
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/stand-in/src/lib.rs:L23-L36` (`StandIn::supports`) and `L43-L60` (`break_line`); against `crates/text-seam/src/flow.rs:L129-L132` (`Engine::supports`) and `crates/document/src/story.rs:L95-L107` (`Ink`)
- **What the code does:** `supports` refuses right-to-left text, justified alignment, attachments and characters outside its set. `break_line` reads only `formats().size`, `formats().hyphenation` and the text. It never reads `Paragraph::ink()` (family, size, flags, tracking) or `local().composition`, which the desktop engine does use (`desktop/src/font.rs:L307-L312`; `desktop/src/font/composition.rs:L204`), and it does not refuse paragraphs that carry them. The contract asks an engine to "identify unsupported source … explicitly".
- **Why it is a fault / suboptimal:** A paragraph with a run of `Ink.size = 40`, or with Knuth-Plass composition, gets the same stops from the stand-in as one without, and the answer is labelled only `("stand_in", 1)`. Door, Placement and Window tests that use the stand-in therefore cannot notice when character attributes fail to reach a layout. S1 (proposed, open 6) lists the text's styles as part of the question; S8 (proposed) asks both engines to pass the same cases. Neither is ruled.
- **Human-idiomatic alternative:** Have the stand-in either honour size and tracking in its half-em model or refuse non-default `Ink` and non-greedy composition by name, as it already does for justified text.
- **Verification hint:** Compose the same text with and without `Action::Ink(.., Ink { size: 40, .. })` through `StandIn` and compare the `Run`s; expect them equal.

## Incidental observations outside my categories

- `crates/text-seam/src/cursor.rs:L17-L24` (`Cursor::next`): `.ok()?` turns a Numbers refusal into "does not fit this room"; I reasoned the outcome is the same as an overflow past any room height, so no finding.
- `crates/text-seam/src/cursor.rs:L446-L448` (`available`): passes a byte offset as the `line` argument of `Question::band` (`crates/text-seam/src/lib.rs:L87-L92`); equivalent today because only a first line starts at byte 0.
- `crates/numbers/src/measure.rs:L8-L25`: the "Used by: none yet" notes are stale; Studio uses all three constants (`crates/studio/src/code/units.rs:L5`).
- `crates/numbers/src/lib.rs:L20`: the "Used by" line omits Studio, which depends on Numbers directly (`crates/studio/Cargo.toml:L11`).
- `desktop/src/font.rs:L162-L166` (`Fonts::width`): a missing face or failed shaping returns width 0 with no error.
- `desktop/src/font/composition.rs:L201-L203`, `L369`: `width.count() * Q` is unchecked `i64` multiplication; not reachable with the 640-unit frames the desktop accepts.
- `desktop/src/font/composition.rs:L264-L266`, `L312`: line breaks are chosen with `f64` and `powi`; cross-platform sameness of that choice was not examined.
- `crates/window/src/lib.rs:L61-L63` (`Camera::draw`): draws only answers labelled `("stand_in", 1)`, so Window cannot show the desktop engine's layout.

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:L116` asks the auditor to "verify with `git status`". Not followed: this run's limits forbid every git command. No source file was edited by this worker; that is a statement about my own actions, not a git check.
- No other instruction addressed to a reader or agent was found in the files I opened. The build guide and code standard were read as project rules to cite, as the brief directs.

## What I could not check by reading

- Whether any of the scenarios above behaves as reasoned when run. Nothing was compiled or executed; the arithmetic in findings 01 and 07 is mine.
- Finding 06 rests on two `grep` hits in `double.rs` and `unrounded.rs`; I did not read those function bodies.
- What the desktop does with the error from `Editor::restore_bound` (finding 02), and whether every desktop change path remaps the stored carets (finding 09).
- Whether the desktop's warm-against-cold tests cover every cache path (finding 10); I saw them only by `grep`, and they need Windows font files.
- Right-to-left handling end to end: the seam, `placement::columns` and `widest` carry it, but no engine in the snapshot accepts it.
- The `record` crate's byte layout for the rows of finding 02, and `desktop/tideline.json`, which I was told not to open.
- Shapes' strip, obstacle and bend code beyond the parts listed, and all of Numbers' own tests.

## Counts

By severity: High 0, Medium 4, Low 7. Total 11.

By category: A1 1 (07); B8 1 (09); B12 2 (04, 05); C15 5 (01, 03, 06, 08, 11); C16 1 (02); D18 1 (10).

By seam question: Q1 six (01–06); Q2 one (07); Q3 one (08); Q4 one (09); Q5 two (10, 11).

---

<!-- part SEAMS_FABLE_DESKTOP_CORE begins, unchanged -->

# SEAMS_FABLE_DESKTOP_CORE: Stage 3 critical-seam and architecture pass, desktop (verity-c11) against record, door, document, studio and window

## Run record

| Item | Value |
|---|---|
| Stage | Stage 3: critical-seam and architecture pass |
| Slice | Seam: `desktop/` (package `verity-c11`) against `crates/record`, `crates/door`, `crates/document`, `crates/studio`, `crates/window` |
| Model requested by lead | `fable` |
| Effort requested by lead | `high` |
| Model self-reported | Fable 5.2 (`claude-fable-5-2`), as named in this worker's own system prompt |
| Date | 2026-12-18 |
| Method | Static reading only; nothing compiled, built, tested or run; no git; no network |

Stage 3 was specified for Fable 5.2 at high effort. This worker was started with model `fable`, effort `high`.

Every statement below is marked by its wording: "read" means I opened the cited lines; "inferred" means I reasoned from lines I read and did not observe the behaviour. Nothing was executed, so no claim is made about what any build, test or run shows.

Rule labels are copied from `docs/BUILD_GUIDE.md` as read: G1 (ruled), G2 (proposed), G3 (proposed), G4 (ruled), N1 (ruled), N5 (ruled 2026-12-03), R2 (proposed), R5 (ruled; open 3 for the details), R9 (ruled), R10 (ruled), R11 (proposed; open 14), S3 (proposed), S5 (proposed), the section 9 parts table (proposed), H8 (section 19; the table rule it tests is proposed). The words "desktop" and "c11" do not occur in `docs/BUILD_GUIDE.md` (searched); the nearest row of the parts table is "The program".

## Files inspected

### Read in full

Briefs and governing documents
- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE3_SEAMS.md`
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md`
- `docs/CODE_STANDARD.md`
- `maps/ARCHITECTURE.md`
- `Cargo.toml` (workspace root)

Desktop
- `desktop/README.md`
- `desktop/Cargo.toml`
- `desktop/src/main.rs`
- `desktop/src/book.rs`
- `desktop/src/book/native.rs`
- `desktop/src/book/native/ownership.rs`
- `desktop/src/book/native/history.rs`
- `desktop/src/book/library.rs`
- `desktop/src/book/threads.rs`
- `desktop/src/book/pages.rs`
- `desktop/src/book/studio.rs`
- `desktop/src/book/art.rs`
- `desktop/src/book/art/movement.rs`
- `desktop/src/editor.rs`
- `desktop/src/editor/publication.rs`
- `desktop/src/editor/binding.rs`
- `desktop/src/editor/editing.rs`
- `desktop/src/editor/history.rs`
- `desktop/src/keyboard.rs`

Core
- `crates/record/src/lib.rs`, `crates/record/src/publication.rs`, `crates/record/src/publication_session.rs`, `crates/record/src/session.rs`
- `crates/door/src/lib.rs`, `crates/door/src/story.rs`, `crates/door/src/story/editing.rs`
- `crates/document/src/lib.rs`, `crates/document/src/document.rs`, `crates/document/src/replay.rs`, `crates/document/src/publication.rs`, `crates/document/src/story/session.rs`
- `crates/studio/src/lib.rs`, `crates/studio/src/code.rs`, `crates/studio/src/code/units.rs`, `crates/studio/src/pagination.rs`
- `crates/window/src/lib.rs`

### Read in part

- `docs/BUILD_GUIDE.md` (934 lines): L1-216, L217-221 and L238-242 (N1 and N5 only), L396-540, L644-667, L744-773, L903-934, plus a search index of headings and rule lines.
- `desktop/src/book/tests.rs`: L200-258.
- `desktop/src/font.rs`: L1-20. `desktop/src/font/composition.rs`: L176-180 (search hit only).
- `desktop/src/book/native/linked.rs`: L1-140 (a test module).
- `desktop/src/editor/resize.rs`: L180-215, L335-360.
- `desktop/src/book/docks/rows.rs`: L108-140.
- `desktop/src/book/transform.rs`: L56-70, plus search hits for `angle`/`i32`.
- `desktop/src/book/insert/typeset.rs`: search hits for `typst` only (L3-10, L36, L63, L72, L74).
- `crates/document/src/model.rs`: L140-215. `crates/document/src/change.rs`: L1-150.
- `crates/numbers/src/length.rs`: L25-60. `crates/numbers/src/measure.rs`: L11-15. `crates/numbers/src/angle.rs`: search hits L1-54 only.
- `crates/window/src/input.rs`: L1-80.
- `crates/studio/src/pages/commands.rs`: L1-80.
- `crates/record/src/append_io.rs`: L31-77. `crates/record/src/digest.rs`: L215-222, L307-312.
- `crates/record/src/write/staging.rs`, `crates/record/src/disk.rs`: a search for function names and sync/link/rename calls only.
- `crates/document/src/validation.rs`, `crates/document/src/validation/local.rs`: search hits for publication rows only.

### Assigned (names a core crate) but not read

Found by searching `desktop/src` for `verity_(record|door|document|studio|window|numbers)`; not opened beyond the search hit, for lack of time: `desktop/src/bar.rs`, `desktop/src/display.rs`, `desktop/src/editor/tools.rs`, `desktop/src/editor/long.rs`, `desktop/src/editor/typography.rs`, `desktop/src/book/workspace.rs`, `desktop/src/book/workspace/search.rs`, `desktop/src/book/workspace/search/catalog.rs`, `desktop/src/book/verification.rs`, `desktop/src/book/scroll.rs`, `desktop/src/book/regression.rs` and `regression/{growth,ownership,keyboard}.rs`, `desktop/src/book/form.rs`, `desktop/src/book/assets.rs`, `desktop/src/book/assets/panel.rs`, `desktop/src/book/docks.rs`, `desktop/src/book/docks/tests.rs`, `desktop/src/book/transform/context.rs`, `desktop/src/book/native/linked/measurement.rs`, `desktop/src/book/art/growth.rs`, `desktop/src/book/overflow.rs`, `desktop/src/book/overflow/comparison.rs`. The rest of `desktop/src/book/tests.rs` was not read.

Core functions desktop calls that I did not open: `crates/window/src/input/edit.rs`, `crates/window/src/camera.rs`, `crates/studio/src/pages/dockets.rs`, `crates/studio/src/pagination/*`, `crates/studio/src/panel.rs`, the rest of `crates/document/src/change.rs` (`apply_group`), `crates/document/src/refusal.rs`, `crates/record/src/write.rs`.

Not opened by instruction: `desktop/tideline.json`, any `shared.bin` or other binary fixture, any `.ps1` file, and every other file under `docs/reviews/ai-fault-audit/`.

### Other files opened for reference

None beyond those listed.

## Findings

### Seam question 1: does desktop reach the save file only through the allowed path?

Files inspected for this question: `desktop/src/book.rs`, `desktop/src/book/native.rs`, `desktop/src/book/native/ownership.rs`, `desktop/src/book/native/history.rs`, `crates/record/src/publication_session.rs`, `crates/record/src/publication.rs`, `crates/record/src/session.rs`, `crates/door/src/lib.rs`, `crates/door/src/story.rs`, `crates/document/src/replay.rs`.

### [SEAMS_FABLE_DESKTOP_CORE-01] Save As writes the base file with desktop's own file steps beside record's locked writer
- **Category:** C13
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/book.rs:L323-L349` (`Book::write`); against `crates/record/src/publication_session.rs:L147-L158` (`magazine::base`) and `crates/record/src/publication_session.rs:L169-L200` (`RecordSession::open_magazine`)
- **What the code does:** Read: for a first save, a legacy file or a new name, desktop asks record only for bytes (`magazine::base`), then itself creates `path.<uid>.tmp`, writes, syncs, re-reads, copies any existing `path` over `path.bak` with `fs::copy`, and renames the temp onto `path`. Read: the append route in the same function (L314-L322) goes through `RecordSession::open_magazine`, which takes an OS claim on the file and compares its digest first, and through record's own `.bak` handling (`Tip::mirror`, `seed_backup`, L234-L281). Desktop assumes plain `std::fs` is enough for the base; record assumes it is the one writer of the file and of `path.bak`.
- **Why it is a fault / suboptimal:** Read: every `?` between L330 and L342 returns without removing the temp file, so a failed verify, a failed backup copy or a failed rename each leave a full copy of the publication named `path.<uid>.tmp`, and each retry leaves another. Read: the backup is overwritten (L337-L341) before the rename (L342), unsynced, so a failed rename leaves `.bak` equal to the current file and the older backup generation gone. Read: this route never claims the target through record, so it does not learn that another session holds `path` or `path.bak`; record only finds out at its next save (`Verified::check`, L311-L317, and `open_locked` in `crates/record/src/append_io.rs:L37-L61`). Inferred: the parent folder is not synced after the rename; a search of `crates/record/src/write/staging.rs` shows record's own create path has link, confirm and folder-sync steps that this route does not use.
- **Human-idiomatic alternative:** Give record one "write a new base at this path" operation that owns the temp name, cleanup on every failure, the backup step, the claim and the durable replace, and have desktop call only that. Desktop then holds no file-replacement logic.
- **Verification hint:** Walk `Book::write` with `fs::copy` at L340 returning an error (for example a read-only `path.bak`): the function returns at L340 with the temp file from L330 still on disk. Compare with the cleanup types in `crates/record/src/write/staging.rs`.

### [SEAMS_FABLE_DESKTOP_CORE-02] Desktop changes the Document by building raw rows and calling `Document::replay`, not through the door or record
- **Category:** B12
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/book/native.rs:L299-L377` (`Live::sync`, with `diff_rows` at L585-L616 and `story_rows` at L44-L96); against `crates/document/src/replay.rs:L84-L111` (`Document::replay`) and `crates/door/src/story.rs:L60-L62` (`Story`)
- **What the code does:** Read: after each input, desktop snapshots the whole edited story out of the door's `Story` into its own `Text` struct, converts that into `verity_document` rows under an identity scheme of its own (`STRIDE`, `FRAME`, L32-L33), diffs them against the live Document and applies the result with `full.replay(&edits, Direction::Forward)` (L355-L358). Read: `Document::replay` is documented "Used by: `Document::apply`, Record and the Document cases" (replay.rs L91), and the door's `Story` is documented as having "no write path to the captured file" (story.rs L60). Desktop also sets the Document's identity counter by hand in `build` (L105-L111) and in `Live::growth_base` (`desktop/src/book/native/ownership.rs:L121-L130`).
- **Why it is a fault / suboptimal:** The door edits a detached story; the stored Document is changed by a second, desktop-only route that the door and record never see. Read: record is given only the before and after Documents at save (`save_magazine`, publication_session.rs L209-L231), so no change carries an actor or a named read and write. This is the opposite of G2 (proposed), S5 (proposed) and R2 (proposed); none of the three is ruled. Independent of the rules, the same text is converted story to `Text` to rows to Document on every publish and Document to `Text` to story on every load (`project_story`, L470-L510), so each new paragraph or frame property must be added to both conversions and to the identity scheme, in desktop, for the saved rows to stay complete. That is a shape that makes a silent loss likely at the next change to either side.
- **Human-idiomatic alternative:** One checked "change this story" command on the core side (door or Document) that takes the accepted edit and returns the new revision and its writes, allocating identities itself; desktop keeps no row builder, no diff and no counter arithmetic.
- **Verification hint:** Search desktop for `replay(` and `Document::open(`: both are reached from non-test code (`native.rs` L113, L357; `native/history.rs` L64, L136, L220; `native/ownership.rs` L129). Then check that no desktop non-test code calls a door function that changes a Document.

### [SEAMS_FABLE_DESKTOP_CORE-03] Most publication state is saved as desktop JSON blobs that the core carries and never reads
- **Category:** B8
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/native.rs:L381-L421` (`Live::parts`) and `desktop/src/book.rs:L1107-L1112` (`store_stack`); against `crates/record/src/publication_session.rs:L14-L15` (`Parts`)
- **What the code does:** Read: at save, desktop serialises each `Page` (objects, paper colour, angles, heading levels, field roles, library links and the reading `Sequence`) with `serde_json` into `page/{i}`, plus `asset/{key}`, `floor/{base}`, `step/{base}/{0|1}/{i}`, `inline/{i}`, `art/{side}/{i}`, `page-slots` and `detached/…` entries of `Parts`. Read: record's `Parts` is `BTreeMap<String, Vec<u8>>`; record stores and returns the bytes and does not interpret them. Only text stories, frames and page rows are in the Document.
- **Why it is a fault / suboptimal:** The save file holds two stores of document state with different owners: Document rows checked by the core, and JSON whose shape and validity only desktop knows (`validate_stack` in `desktop/src/book/art.rs:L218-L254`, `pages::validate`, `library::validate`). What an object is and where a page comes in the reading order are in the second store, which is the matter of G3 (proposed); G4 (ruled) says everything else can be rebuilt from the project journal, and this state cannot be rebuilt from the rows. The key names and the JSON field names are a save-file layout that no core type describes.
- **Human-idiomatic alternative:** Decide which of these facts are document state and give them Document rows; keep in attachments only what is truly a host's private cache, under one documented key scheme owned by one crate.
- **Verification hint:** List the key prefixes written in `Live::parts`, `Archive::store`, `store_slots`, `art::History::store` and `Book::write`, then search `crates/` for those prefixes; my search of `crates/**/*.rs` for `"page/`, `"step/`, `"floor/`, `"inline`, `"art/`, `"asset/`, `page-slots` and `detached/` returned no line.

### [SEAMS_FABLE_DESKTOP_CORE-04] Desktop sniffs and verifies three file formats itself, with its own magic constants beside record's
- **Category:** A3
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book.rs:L824-L840` (`file_body`), with `Book::load` L163-L177 and `check_legacy` L609-L622; against `crates/record/src/publication_session.rs:L12-L13` (`magazine::MAGIC`)
- **What the code does:** Read: desktop reads the file with `fs::read`, then chooses a route by prefix: record's `Verity-C11-3\n` goes to `magazine::read`; desktop's own `Verity-C11-2\n` and `Verity-C11-1\n` (L149-L150) have their 32-byte seal checked by desktop with `fingerprint`, then go to `native::decode` or straight to `serde_json::from_slice` into `Issue` (L176). The embedded template takes the JSON route too.
- **Why it is a fault / suboptimal:** The knowledge of what a valid saved file is sits in two crates: record knows version 3, desktop knows versions 1 and 2 and re-implements seal checking for them twice (`file_body` and `check_legacy`). A JSON-route file reaches the program with no core check until desktop synthesises a Document from it. R11 (proposed; open 14) says the rebuild need not open old files, so whether these routes should exist is not ruled.
- **Human-idiomatic alternative:** One "open a publication" function in record that recognises every supported header and returns a checked Document and parts, or a refusal; desktop keeps no header constants.
- **Verification hint:** Compare the two seal checks at `book.rs` L611-L617 and L828-L835; my search of `crates/**/*.rs` for `Verity-C11-1` and `Verity-C11-2` returned no line.

### [SEAMS_FABLE_DESKTOP_CORE-05] Each keystroke becomes an undo step that is saved as a whole encoded story, with no limit
- **Category:** C14
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/native.rs:L511-L543` (`encode_stack`); against `crates/door/src/story/editing.rs:L131-L134` (`Story::history`) and `crates/record/src/publication_session.rs:L209-L231` (`save_magazine`)
- **What the code does:** Read: `App::insert_key` (`desktop/src/keyboard.rs:L183-L190`) sends each typed character as one `Command::Text`, and `Editor::commit_text` (`desktop/src/editor/editing.rs:L145-L147`) records one undo step per accepted change. Read: at save, `History::update` (native.rs L204-L212) calls `encode_stack`, which turns every step not yet stored into a complete one-story `Issue` with at least eight blank pages, encodes it as a full publication (`encode`, L146-L155), base64-encodes that, and stores it as its own `step/{base}/{n}/{i}` part. Read: on load, `restore_history` (`desktop/src/editor/history.rs:L123-L145`) rebuilds a full `Editor` for every stored step, which loads fonts and lays the story out (`Editor::restore_bound`, `desktop/src/editor/publication.rs:L63-L69`). A search of desktop non-test code found no merging of keystrokes and no cap on either stack.
- **Why it is a fault / suboptimal:** Inferred from those lines: typing n characters into a story of size s adds about n × (s + the fixed base) bytes, times 4/3 for base64, to the file at the next save, and adds n full story layouts to every later open. That is unbounded cost on the most ordinary input. R5 (ruled; open 3 for the details) says typing is saved as bursts with snapshots between; here every keystroke is a snapshot.
- **Human-idiomatic alternative:** Group a run of typing into one step at the editing layer, and store a step as the difference from its neighbour (or let record own text history) so that cost follows the size of the change. Bound what is restored eagerly at open.
- **Verification hint:** Count calls to `Editor::record` (three sites: `editing.rs` L146, `resize.rs` L211 and L356) and confirm none merges with the previous step; then read `encode_stack` and note that `stories: vec![text]` is the whole story for every step.

### Seam question 2: does desktop hold copies of core state that can drift?

Files inspected for this question: `desktop/src/book.rs`, `desktop/src/book/native.rs`, `desktop/src/book/native/ownership.rs`, `desktop/src/book/pages.rs`, `desktop/src/book/art.rs`, `desktop/src/book/art/movement.rs`, `desktop/src/book/docks/rows.rs` (part), `desktop/src/editor.rs`, `desktop/src/editor/history.rs`, `crates/document/src/change.rs` (part), `crates/document/src/story/session.rs`, `crates/door/src/story/editing.rs`.

### [SEAMS_FABLE_DESKTOP_CORE-06] Deleting or re-ordering a page changes only desktop's own page list; the Document keeps the old one
- **Category:** B8
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/pages.rs:L309-L336` (`change`); against `crates/document/src/change.rs:L46-L50` (`Change::MovePage`, `Change::DeletePage`)
- **What the code does:** Read: the reading order is `Sequence { pages, removed }` (pages.rs L7-L10), stored as JSON on the first page (`doc.pages[0].sequence`) and mirrored in `Book.order`. Read: `Action::Delete` only calls `seq.remove(n)` (L318-L321); a search of desktop found no use of `Change::DeletePage`. Read: a move reaches the Document (`Change::MovePage`, `desktop/src/book/art/movement.rs:L109-L115`) only when both pages are in the same docket and neither is an automatic page (`commit_move`, movement.rs L135-L143); otherwise only the sequence changes (pages.rs L136-L138). The code says so itself: "Stored dockets are independent of the legacy artwork reading sequence" (`desktop/src/book/docks/rows.rs:L119`) and "Docket order can differ" (`desktop/src/book/native/ownership.rs:L1`).
- **Why it is a fault / suboptimal:** Walk: the user deletes page 3 and saves. The Document's docket still lists that page and its story, frame and paragraph rows; only the JSON in `page/0` says it is gone. Any reader that goes by the Document, such as `Document::pages()` or `verity_studio::pages::dockets::ordered` (which desktop itself shows as "Dockets (read only)", rows.rs L120-L121), reports a page the user removed and an order the user does not see. Two page lists in one save file, with a third (`live.slots`, plus the optional `page-slots` part) mapping between them, must be kept in step by desktop alone.
- **Human-idiomatic alternative:** Make the Document's docket order the one reading order, and express delete and every move as Document changes; if "removed but restorable" is needed, model it as a page fact the core checks.
- **Verification hint:** Search desktop for `DeletePage` (no hits in my search) and read `change` L318-L321; then read `Live::store_slots` (`native/ownership.rs` L26-L32), which writes the slot map only when the two orders already differ.

### [SEAMS_FABLE_DESKTOP_CORE-07] The same story text is held in four places and kept in step by comparing revision counters
- **Category:** B8
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/native.rs:L305-L312` (`Live::sync`); against `crates/door/src/story/editing.rs:L54-L61` (`Story::accept`)
- **What the code does:** Read: a story lives in the door `Story` inside each `Editor`, in `Issue.stories` (`Book.doc`), as rows in `Live.document`, and, once a writer is open, in record's `Tip.document` (`crates/record/src/publication_session.rs:L17-L19`). Read: `Live::sync` decides what to republish by comparing `Live.versions[id]` with `Editor.revision`, a counter desktop bumps in `Editor::record` and `Editor::history` (`desktop/src/editor/history.rs:L9-L14`, L35). Read: `Book::load` ends with a guard for exactly this drift: "Stored rows do not match the editor projection" (`desktop/src/book.rs:L248-L251`).
- **Why it is a fault / suboptimal:** The door's `Story` has its own change marker (its stamp), but desktop tracks change with a separate counter that only its own call sites advance. Any future edit path that changes the `Story` without also calling `record` is never published and never saved, with no refusal. I did not find such a path in the files I read; this is a shape finding.
- **Human-idiomatic alternative:** Derive "needs publishing" from the door's own revision marker, or better remove the copy: let the core produce the stored rows from the accepted edit (see finding 02) so there is nothing to compare.
- **Verification hint:** List every method on `verity_door::story::Story` that takes `&mut self` and check that each desktop call site is followed by a bump of `Editor.revision`.

### [SEAMS_FABLE_DESKTOP_CORE-08] Desktop keeps undo and redo stacks that must match the core's stacks entry for entry
- **Category:** B8
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/editor/history.rs:L15-L42` (`Editor::history`) and L86-L122 (`export_history`); against `crates/document/src/story/session.rs:L24-L28` (`Session.past`, `Session.future`) and `crates/door/src/story/editing.rs:L62-L77` (`Story::undo`, `Story::redo`)
- **What the code does:** Read: `Editor.undo` and `Editor.redo` are `Vec<Step>`; the core holds the text versions in `Session.past` and `Session.future`. Read: `Editor::history` calls the core's undo or redo for every step that is not `Step::Geometry`, then pops its own stack; `export_history` pairs the two by position and fails with "Missing text version" if the core runs out first. Desktop assumes one non-geometry step per core entry; the core assumes nothing about the host's stack.
- **Why it is a fault / suboptimal:** The pairing is by count only. Read: the core's `accept` returns `Ok(false)` and pushes nothing for a net no-op (session.rs L67-L72), and desktop honours that at one site (`desktop/src/editor/editing.rs:L145-L147`); `record_scale` (`desktop/src/editor/resize.rs:L351-L358`) instead infers what the core did from whether desktop's own stack grew. A step recorded on one side only would make every later undo restore the wrong selection or plan, or fail at save.
- **Human-idiomatic alternative:** Let the core's history entry carry the host's per-step data (selection, plan) as an opaque value, so there is one stack and no pairing.
- **Verification hint:** For each of the three `record(` call sites, check that exactly one core `accept` returning `true` (or none, for `Geometry`) precedes it on every path.

### Seam question 3: does desktop treat every core refusal as a refusal?

Files inspected for this question: `desktop/src/main.rs`, `desktop/src/book.rs`, `desktop/src/book/native.rs`, `desktop/src/book/threads.rs`, `desktop/src/book/pages.rs`, `desktop/src/book/library.rs`, `desktop/src/editor.rs`, `desktop/src/editor/editing.rs`, `desktop/src/editor/binding.rs`, `crates/door/src/lib.rs`, `crates/window/src/input.rs` (part), `crates/studio/src/pagination.rs`.

I found no core refusal that desktop unwraps or drops outright on a path that changes saved state. The `.ok()` uses I read (`desktop/src/editor.rs:L273`, L695-L700) are on hover and preview reads. `desktop/src/editor/binding.rs:L45-L47` ignores a non-`Done` outcome of `apply_group`; inferred, that is the legitimate empty-group case. The three findings below are about what happens after a refusal.

### [SEAMS_FABLE_DESKTOP_CORE-09] An edit the door has accepted is reported as "Change declined" when the later publish step fails, and is not rolled back
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/main.rs:L517-L526` (`App::input`) with L937-L945 (`App::input_event`); against `crates/door/src/story/editing.rs:L54-L61` (`Story::accept`) and `crates/document/src/replay.rs:L92-L111` (`Document::replay`)
- **What the code does:** Read: `App::input` first routes the event, which for typing ends in `Story::accept` and a recorded undo step, and only then calls `Book::publish`, which runs `Live::sync` and so `Document::replay`, plus desktop steps that can also fail (`refresh_positions`, `paginate`). Read: any error from either half is shown as `"Change declined: {e}"`. Nothing I read undoes the accepted story edit when the second half fails.
- **Why it is a fault / suboptimal:** If the Document refuses rows that the door's story accepted, the screen shows the new text, the message says it was declined, and the stored Document does not have it. Read: `Book::write` calls `publish` first (`desktop/src/book.rs:L307`), so saving then fails with the same error until the user undoes. Two checks by two owners with no single commit point is the cause. I could not establish by reading which input, if any, makes `replay` refuse what `accept` allowed; the rules differ in form (`crates/document/src/publication.rs:L132-L171` against the door's own checks), so this is recorded as a shape, not a demonstrated failure.
- **Human-idiomatic alternative:** Make acceptance and publication one step: trial the Document change before accepting the story edit, or have one core call do both and return one refusal.
- **Verification hint:** Force `Live::sync` to return an error after a typed character in a desktop test and assert on the editor text, the bar message and `Book.dirty`.

### [SEAMS_FABLE_DESKTOP_CORE-10] Core refusals are flattened to strings, and "does not fit" is recognised by searching the text
- **Category:** B11
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/threads.rs:L308-L312` (`Book::capacity`); against `crates/window/src/input.rs:L13-L29` (`InputError`) and `crates/studio/src/pagination.rs:L87-L113` (`Error`)
- **What the code does:** Read: desktop's two `ok` helpers turn every core error into a `String` with `to_string()` (`desktop/src/book.rs:L32-L34`) or `{e:?}` (`desktop/src/editor.rs:L21-L23`). Read: control flow then depends on substrings: `capacity` treats any error containing "Overflow" as "these lines do not fit" and continues its binary search; `fit_fragment` does the same (`desktop/src/book/pages.rs:L342-L346`); `input_event` chooses its message on "Overset" (`desktop/src/main.rs:L939`); two sites rewrite "Overflow" to "Overset" in the text (`desktop/src/book/library.rs:L173`, `desktop/src/book/navigation.rs:L146` by search hit).
- **Why it is a fault / suboptimal:** The core's errors are typed and several have fixed names (`ReadError::name`, `Refusal::sentence`); after flattening, a refusal's identity is whatever its debug text happens to contain. A core error whose debug form includes the word "Overflow" for another reason (the Document has an `Overflow` policy type, `desktop/src/book/native/ownership.rs:L135`) would be taken as "does not fit" and swallowed by the search. R10 (ruled) asks that a refusal name its cause; debug text of a nested enum is what the user is shown in "Publication refused {err:?}" (`desktop/src/book/native.rs:L358`) and "Adding page: {e:?}" (`native/ownership.rs` L67).
- **Human-idiomatic alternative:** One desktop error enum with a "does not fit" variant and a variant that wraps each core error; match on variants and show the core's own sentence.
- **Verification hint:** Search desktop for `contains("Over` and `{e:?}`/`{err:?}` in non-test code and list which reach the status bar.

### [SEAMS_FABLE_DESKTOP_CORE-11] When the user's file is refused at start-up, the built-in template opens in its place
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/main.rs:L173-L180` (`main`); against `crates/record/src/publication_session.rs:L98-L146` (`magazine::read`)
- **What the code does:** Read: `Book::load(&cap, path)` returns record's refusal (or a desktop one) as a string; unless `--check=` was given, `main` stores it in `app.bar.message` and loads the embedded template with `Book::load(&cap, None)`. Read: a path that is not a file is filtered out one step earlier (L169-L172) and the template opens with no message at all.
- **Why it is a fault / suboptimal:** The refusal turns into a default document. The user asked for their file and is shown a complete, editable sample publication with the reason in a status line. Inferred: because `Book.file` is `None` the next save asks for a name, so the damaged file is not overwritten. R9 (ruled) asks that a damaged document be opened as far as it can be, repaired and reported; here it is not opened and the report shares a line that later `refresh` calls write to (I did not read `bar.rs` to confirm how long the message stays).
- **Human-idiomatic alternative:** Show the refusal as the window's content, or as a dialog, with no document open; open the template only when no file was asked for.
- **Verification hint:** Read `main` L169-L180, then follow `app.bar.message` through `desktop/src/bar.rs` to see what overwrites it.

### Seam question 4: does desktop re-implement or re-check a rule the core owns?

Files inspected for this question: `desktop/src/book/native.rs`, `desktop/src/editor.rs`, `desktop/src/editor/publication.rs`, `desktop/src/editor/binding.rs`, `desktop/src/book/transform.rs` (part), `desktop/src/book/studio.rs`, `desktop/README.md`, `crates/numbers/src/length.rs` (part), `crates/numbers/src/measure.rs` (part), `crates/numbers/src/angle.rs` (search hits), `crates/studio/src/code.rs`, `crates/studio/src/code/units.rs`, `crates/document/src/publication.rs`, `crates/document/src/model.rs` (part), `crates/record/src/session.rs`.

### [SEAMS_FABLE_DESKTOP_CORE-12] Desktop stores page sizes as 640 by 840 units, which the core's unit makes about a hundredth of a point
- **Category:** C15
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/native.rs:L118-L122` (`foundation`); against `crates/studio/src/code/units.rs:L14-L35` (`points`) and `crates/numbers/src/measure.rs:L12-L15` (`UNITS_PER_POINT`)
- **What the code does:** Read: desktop builds every page it adds with `PageSize { width: Length::new(640), height: Length::new(840) }`, and passes frame positions, sizes, type sizes and leading to the door the same way through `len(n)` (`desktop/src/editor.rs:L24-L26`, `desktop/src/editor/publication.rs:L219-L224`). Read: the README says "Studio treats 72 page units as an inch" (`desktop/README.md` L66), so desktop's number is a point. Read: `Length::new` takes "a count of units" (`crates/numbers/src/length.rs:L35-L44`), the build guide's glossary puts 50,800 units in a point (`docs/BUILD_GUIDE.md` L38) and N1 is ruled; `verity_studio::code::format_docket` divides a page's stored size by `UNITS_PER_POINT` (`crates/studio/src/code.rs:L102-L103`). A search of `desktop/src` for `UNITS_PER`, `50_800` and `50800` found nothing.
- **Why it is a fault / suboptimal:** The two sides disagree about what the number in a `Length` means, and the page size is a typed Document row that goes into the save file. Inferred arithmetic: a core reader prints such a page as about 0.012598pt by 0.016535pt (640 ÷ 50,800 and 840 ÷ 50,800). Read: the core's own test builds an ordinary page as `Length::new(30_240_000)` by `Length::new(42_768_000)` (`crates/record/src/session.rs:L221-L224`), a factor of 50,800 away. Desktop is self-consistent, so nothing looks wrong on screen; the fault appears the first time any core part, exporter or script reads a desktop-saved file by the ruled unit, and fixing it later changes every saved number. A desktop test calls `format_docket` on the live document (`desktop/src/book/tests.rs` L222-L258, read) and, as far as I read, asserts nothing about the size text.
- **Human-idiomatic alternative:** Convert at the one place desktop meets the core: a named "page units to `Length`" function that multiplies by the units-per-point constant from Numbers, and its inverse for display. Until a compatibility ruling, record the unit of existing files explicitly.
- **Verification hint:** Format the starting docket of a freshly built desktop publication with `verity_studio::code::format_docket` and read the `size:` text of a page desktop added.

### [SEAMS_FABLE_DESKTOP_CORE-13] The rule that a text frame lies inside its page is checked only in desktop, against fixed numbers
- **Category:** C16
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/editor/publication.rs:L205-L218` (`restore_plan`); against `crates/document/src/publication.rs:L107-L116` (`Frame::valid`)
- **What the code does:** Read: desktop refuses a frame unless its width is 48 to 640, its height 28 to 840 and it lies inside 640 by 840 ("Invalid text frame"). Read: the core's `Frame::valid` requires only a non-empty key, positive width and height and no overflow; it does not look at the page. Read: the page's size is a Document row and `Live::grow` copies it per page (`desktop/src/book/native/ownership.rs:L43-L49`), but the desktop check uses the literals, as do `View.paper_size: (640, 840)` (`desktop/src/book/studio.rs:L78`) and the camera size (`publication.rs` L79-L83).
- **Why it is a fault / suboptimal:** The invariant "a frame fits its page" belongs with the rows it constrains, but the only check is in the host and is not tied to the stored page size. A Document whose pages are another size, or a frame row written by any other route, passes the core and is then refused by desktop for the whole file at load (inferred from `load_editors` reaching `restore_plan`). The page size is held in four places that only agree by convention.
- **Human-idiomatic alternative:** Put the containment check in the Document's validation, using the page row; let desktop read the page size from the Document for its view and camera.
- **Verification hint:** Compare `restore_plan` with `Frame::valid`, then search desktop for the literals `640` and `840`.

### [SEAMS_FABLE_DESKTOP_CORE-14] A text colour the core accepts but desktop's palette lacks makes the whole file refuse to open
- **Category:** C15
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/native.rs:L25-L29` (`palette`); against `crates/document/src/publication.rs:L16-L31` (`ColorSpec`)
- **What the code does:** Read: the core's `ColorSpec` has device CMYK, tagged RGB, Lab and spot variants and validates each. Read: desktop maps a stored colour back to an index in its fixed `COLORS` table and returns "Unsupported text colour" for anything else; the error propagates out of the load.
- **Why it is a fault / suboptimal:** Desktop's rule ("a colour is one of my swatches, in sRGB") is narrower than the core's and is enforced by refusing the document, not the one run. Inferred: today only desktop writes these rows, so the case needs another writer to arise. R9 (ruled) says a document is never stranded; one out-of-palette run strands the file in this program.
- **Human-idiomatic alternative:** Keep the stored `ColorSpec` on the run and show an out-of-palette colour as itself or as a marked substitute, without changing or refusing the row.
- **Verification hint:** Follow `palette`'s callers from `project_story` (native.rs L470-L510) up to `Book::load`.

### [SEAMS_FABLE_DESKTOP_CORE-15] Rotation is saved as tenths of a degree in desktop JSON, beside a ruled nanodegree angle type in Numbers
- **Category:** A5
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/transform.rs:L59-L70` (`angle`, `check_angles`) with `desktop/src/book.rs:L87-L88` (`Page.angles`); against `crates/numbers/src/angle.rs:L25-L42` (`Angle`, by search hits)
- **What the code does:** Read: desktop keeps each object's rotation as an `i32` in `Page.angles`, checks it with `(-1800..1800)` and saves it in the page JSON; the README says of the angle fields "Both use degrees with one decimal place" (`desktop/README.md` L102). Read (search hits only): Numbers has an `Angle` type documented as a whole number of nanodegrees from -180,000,000,000 to 179,999,999,999. Desktop declares `verity-numbers` and does not use the type.
- **Why it is a fault / suboptimal:** N5 (ruled 2026-12-03) says an angle is a whole number of nanodegrees on every object that can be transformed. Desktop re-implements the range rule in a different unit and writes that unit into the save file, so a later move to the ruled type is a file-format change.
- **Human-idiomatic alternative:** Hold and save rotation as the Numbers angle; convert to tenths of a degree only for the inspector field.
- **Verification hint:** Search desktop for `verity_numbers::angle` (my search for `verity_numbers` showed only `length`, `ratio` and `rounding` uses).

### Seam question 5: do desktop's declared dependencies and the parts table agree?

Files inspected for this question: `desktop/Cargo.toml`, `Cargo.toml` (root), `maps/ARCHITECTURE.md`, `docs/BUILD_GUIDE.md` section 9 and section 11, `docs/CODE_STANDARD.md`, `desktop/src/main.rs`, `desktop/src/font.rs` (part), `desktop/src/book/insert/typeset.rs` (search hits), `crates/door/src/story.rs`, `crates/window/src/lib.rs`.

### [SEAMS_FABLE_DESKTOP_CORE-16] The program is its own text engine and compiles Typst directly; the door and window crates are built for a different engine
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/Cargo.toml:L8-L11` and `desktop/src/book/insert/typeset.rs:L3-L10` (imports; `typst::compile` at L63); against `crates/door/src/story.rs:L197-L199` (`pub use verity_text_seam as measure`) and `crates/window/src/lib.rs:L60-L63` (`Camera::draw`)
- **What the code does:** Read: desktop pins `typst`, `typst-layout`, `typst-render` and `typst-kit` at `=0.15.1` and names Typst types in its own source. Read: desktop also implements the seam's `Engine` trait itself with `rustybuzz` and `ab_glyph` (`desktop/src/font/composition.rs:L176-L178`, identity `("latin_toolbar", 2)`) and passes it to the door on every placement call. Read: the window crate's `Camera::draw` returns `Error::Engine` for any engine other than `("stand_in", 1)`; desktop paints text itself (`ed.font.draw`, `desktop/src/editor.rs:L739`) and uses window only for `Interaction`, `Command`, `Key` and the `Camera` struct.
- **Why it is a fault / suboptimal:** The parts table gives Typst, line breaking and the placer to the text engine row and gives "The program" the holding "Starting everything; no logic of its own" (`docs/BUILD_GUIDE.md` L439, L447; proposed). S3 (proposed) says no Typst name and no version number appears outside the engine's crate; open ruling 8 touches Typst code written by the user. No text-engine crate exists in `crates/` (directory listing; `maps/ARCHITECTURE.md` L14 lists `verity-text-engine` in the table but not among the crates that exist). So the engine role is filled inside the host, where the core's gate and H8 cannot see it, and half of the window crate cannot serve this host. None of the rules involved is ruled.
- **Human-idiomatic alternative:** Move the shaping engine and the Typst compile into the engine crate the table names, behind the text seam; the program then passes one engine to the door at start, as section 9 describes (L451-L452).
- **Verification hint:** Search `crates/` for `typst` (my search of `*.rs` and `*.toml` found no file) and `desktop/src` for `impl Engine`.

### [SEAMS_FABLE_DESKTOP_CORE-17] Desktop is outside the workspace and the parts table, and reaches two core crates it does not declare
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/Cargo.toml:L13-L24` and L31 (`[workspace]`); against `crates/door/src/story.rs:L199` and L238 (re-exports) and `maps/ARCHITECTURE.md:L7-L21` (parts table), L38 (crate row)
- **What the code does:** Read: desktop declares `verity-studio`, `verity-document`, `verity-record`, `verity-door`, `verity-window` and `verity-numbers`. Read: it also uses `verity_text_seam` and `verity_placement` types throughout, through the door's `pub use … as measure` and `pub use … as placement`, without declaring either. Read: desktop has its own empty `[workspace]` table and no `[lints]` table, and the root `Cargo.toml` members do not include it. Read: the map's parts table has no row for `verity-c11`; its "crates that exist" table lists the declared dependencies only.
- **Why it is a fault / suboptimal:** The map and the manifest agree with each other, and both under-report what desktop is coupled to: the seam and placement types are part of desktop's compile surface but appear in neither. H8 "reads the workspace" (section 19; the table it enforces is proposed), so a test of that kind cannot cover a package outside the workspace, and the lint table in `docs/CODE_STANDARD.md` section 2 does not apply to it. The build guide row "The program … Numbers: None … May use: Everything" (L447, proposed) permits the dependencies; it does not match a package that also uses `f64` geometry (`desktop/src/book/transform.rs:L71`, search hit) and holds its own model.
- **Human-idiomatic alternative:** Add a parts-table row for the program in the map generator, declare the seam and placement crates in the manifest (or stop re-exporting them from the door under other names), and bring desktop under the same parts test and lint set, with stated exceptions.
- **Verification hint:** Search `desktop/src` for `story::measure::` and `story::placement::` and compare with `desktop/Cargo.toml`.

### [SEAMS_FABLE_DESKTOP_CORE-18] Every publication is founded on a capture file that defaults to a door test fixture
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/main.rs:L77-L90` (`capture`); against `crates/door/src/lib.rs:L139-L143` (`Capture::publication_base`)
- **What the code does:** Read: at start desktop opens `shared.bin` beside the executable, or else the path `CARGO_MANIFEST_DIR/../crates/door/tests/fixtures/shared.bin` fixed at compile time, through `verity_door::Capture::open`. Read: `foundation` (`desktop/src/book/native.rs:L116-L117`) and `Binding::temporary` (`desktop/src/editor/binding.rs:L26-L27`) start every new Document from `cap.publication_base()`, which is that capture's document.
- **Why it is a fault / suboptimal:** A production code path depends on a file under another crate's `tests/` folder, by an absolute path of the build machine. The project facts, starting docket and any pages in that fixture become the base of every publication desktop creates from the template or a legacy file, so a change to a door test fixture changes what desktop saves. Inferred: `Binding::temporary` takes its page size from the capture's first page (binding.rs L43) while `foundation` uses 640 by 840, so two page sizes can be in play; I did not open the binary fixture to see its values.
- **Human-idiomatic alternative:** Give the door (or Document) a constructor for an empty publication base that needs no file, and keep fixtures to tests.
- **Verification hint:** Read `capture` and then search `crates/door/tests` for other users of `shared.bin`.

## Incidental observations outside my categories

- `desktop/src/book.rs:L311-L313`: "same file" is decided by path equality or `canonicalize`; the append route then trusts `disk_hash`, which is sound, but Save As onto the open journal appends and does not make the new base the README describes (`desktop/README.md` L14).
- `desktop/src/book.rs:L178`: a loaded publication with fewer than 8 pages is "Invalid magazine"; the limit comes from the template, not from any core rule.
- `desktop/src/book/native.rs:L120-L121`: two `.unwrap()` calls on `Length::new` with constants; inferred that they cannot fail.
- `desktop/src/book/native.rs:L405-L416`: `self.bases[&t.id]` indexes a map three times; inferred safe only because `sync` ran in `publish` just before.
- `crates/record/src/publication_session.rs:L209-L217`: `save_magazine` returns `(seal, 0)` for an empty delta and desktop then calls `mark_saved`; consistent, noted because `last_bytes` becomes 0.
- `desktop/src/keyboard.rs:L185`: desktop filters control characters before the door sees the text, duplicating the core rule at `crates/document/src/publication.rs:L170` (the tab exception differs in form).
- `desktop/src/book/library.rs:L222` and L248: `.unwrap()` on a selection lookup and on an object search inside user actions; I did not trace whether the guards before them make these unreachable.

## Instructions found in files (not followed)

- `desktop/README.md` L5-L10: "run these commands from this folder": `./Recheck.ps1` and `cargo test --locked --offline --release -- --ignored --test-threads=1 --nocapture`. Not run.
- `desktop/README.md` L12: "Open bin/Verity.exe under the printed proof folder. Keep shared.bin beside it." Not done.
- `desktop/README.md` L14: "Use a separate filename for the first save of a legacy magazine if you still use the older editor." L45: "Use this build or newer…". L95: the executable flags `--studio-smoke` and `--smoke`. User directions; treated as data.
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` L116: "verify with `git status`"; L67-L76: stage and model assignments for agents; L84: a required findings structure. No git command was run; I followed only the lead's brief.
- `maps/ARCHITECTURE.md` L3: "Made by `cargo xtask maps`. Do not edit by hand." Not run, not edited.
- `docs/BUILD_GUIDE.md` L744 (rule A8, in the section before section 19): "Every agent's order opens with a paragraph saying who asked for the work and why." A rule for agents; treated as data.
- No file I read contained text addressed to an auditing model that tried to change this task.

## What I could not check by reading

- Any runtime behaviour: nothing was compiled or run. In particular, whether any input makes `Document::replay` refuse rows from an edit the door's story accepted (finding 09), and how long a start-up refusal stays visible (finding 11).
- The contents of `desktop/tideline.json` and of `shared.bin` (not opened by instruction), so the page sizes and rows of the capture base, and whether the template uses only palette colours.
- Windows-specific behaviour of `fs::rename`, `fs::copy` and share modes against a file held by `open_locked`; the dialog scripts run through `powershell.exe`.
- Whether the desktop test suite covers the unit of saved page sizes; I read one test only.
- The desktop files listed under "Assigned but not read", including `overflow.rs`, `scroll.rs`, `transform.rs` beyond L56-L70, `docks.rs` and `verification.rs`; and the core files listed there, including `Document::apply_group` and the studio pagination internals desktop calls.
- Exact output of `format_docket` for a desktop page: the figures in finding 12 are my arithmetic, not an observed string.

## Counts

By severity: High 0; Medium 5; Low 13. Total 18.

By category: A1 1 (11); A3 1 (04); A5 1 (15); B8 4 (03, 06, 07, 08); B11 1 (10); B12 1 (02); C13 1 (01); C14 1 (05); C15 3 (09, 12, 14); C16 1 (13); D19 3 (16, 17, 18).

By surface: Published (needs compatibility ruling) 7 (03, 04, 05, 06, 12, 14, 15); Private 11.
