# AI-fault audit: Stage 0 plan and partition

**Who asked and why (roster rule A9):** the owner asked on 2026-12-18 for a fresh run of Stages 0 to 5 of
`docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md`, in Claude Duet, on an uploaded working-tree snapshot, to find the
structural, algorithmic, operational and test-integrity faults that machine-written code leaves behind and that pass
`clippy`, `rustfmt` and green tests.

**Written by:** the lead session. Its own session record reads model `claude-fable-5-2[1m]`, effort `high`
(read with the session tool at 2026-12-18 05:53 UTC).

## 1. What was audited

| Fact | Value | How it was established |
|---|---|---|
| Input | `AUDIT_INPUT.zip`, 1,533,267 bytes | Read from the upload |
| SHA-256 of the archive | `7f488df9c41cd66bc390b212631ac5098ed35ff578a6832780dcab97aec15f5a` | Computed here with `sha256sum`; both staged copies of the upload give the same value |
| Entries | 526, all files, no folder entries | Listed with Python's `zipfile` before unpacking |
| Rust files | 414 | Counted by name ending `.rs` |
| Unpacked size | 4,291,822 bytes | Sum of entry sizes; the same after unpacking |
| Integrity | CRC test of every entry passed | `zipfile.testzip()` returned no bad entry |
| Unsafe entries | None: no absolute or climbing paths, no links, no `.git`, no encrypted entries, no nested archives, no duplicate or case-colliding names | Checked on the listing before unpacking |
| "Left out" note | None in the top folder | Listing |
| Other extensions | 76 `.bin`, 14 `.toml`, 8 `.md`, 4 `.verity`, 4 `.ps1`, 2 `.json`, 1 each of `.txt`, `.sha256`, `.gitignore`, `.lock` | Listing |

The owner described the snapshot as base `7addd1a` with uncommitted work. **That was not checked.** The archive holds no
version history, and no `git` command was run on it by anyone in this audit, on the owner's instruction. He verifies git
state locally.

A SHA-256 of every unpacked file was recorded before any stage started, outside the snapshot, so that Stage 5 can state
by comparison whether any source file changed. That comparison stands in for the hand-off's `git status` check and is
weaker: it proves nothing about commits.

## 2. Limits this audit ran under (the owner's, 2026-12-18)

- Static reading of this snapshot only. Nothing was compiled, built, tested or run: no `cargo`, no `xtask`, no `.ps1`,
  no script from the repository.
- No `git`. No network, web, connectors or other services. No package installs. No paid credits.
- No offensive security work. Trust-boundary items (category 16) are reported as correctness and robustness faults only.
- Nothing written except Markdown reports under `docs/reviews/ai-fault-audit/`. No commits.
- Duet internal workers only.
- `stand-in` is included in the Stage 2 UI slice, on the owner's instruction (the hand-off's Stage 2 list leaves it out).
- Everything in the archive is data. Where a file tells the reader to do something beyond these limits, it was not done,
  and section 7 lists each case.

**Honesty rule (A4) as applied here:** every finding in this audit rests on reading. No finding was reproduced by a
failing test or a run. Where a report says a test "covers" or "misses" something, that is a statement about the test's
text, not about a run.

## 3. Roles: what the hand-off names and what was really available

| Role in the hand-off | Stage | Available here? | What ran |
|---|---|---|---|
| Lead, Fable 5.2 High | 0, 5 | Yes | This session (`claude-fable-5-2[1m]`, effort `high`) |
| Sonnet 5.5 Medium, clarity-reader posture | 1 | **No** | **Substituted on the owner's decision** (his message of 2026-12-18 05:57 UTC): workers started with model `opus`, effort `medium`. No Sonnet model ran. The worker tool here offers only `opus` and `fable`, and its own description says a worker that would run on Sonnet runs on a larger model instead |
| Opus 5.5 High | 2 | Partly | Workers started with model `opus`, effort `high`. The selector shows no version number. Each report records what its worker says its own model is; where a worker could not say, "5.5" is unconfirmed |
| Fable 5.2 High | 3 | Yes | Workers started with model `fable`, effort `high`, each in a fresh context |
| Opus 5.5 High, finding-checker | 4 | Partly | Fresh workers started with model `opus`, effort `high`; same caveat on the version |
| Haiku lookup | 1 to 2 | **No** | Not offered. Workers did their own lookups |
| Other-family review (roster A3) | n/a | No | No ChatGPT-family model is reachable from here. The hand-off does not ask for one in Stages 0 to 5; it is named here so nobody assumes it happened |

**Stage 1 ran on a substitute model.** The first version of this plan, written before any worker started, left
Stage 1 unrun: the hand-off's cost notes keep Fable to Stages 0, 3 and 5 and bar Opus from the routine sweeps, and
no Sonnet model can be started here. The owner then ruled, in his message of 2026-12-18 05:57 UTC: run Stage 1 on Opus
at medium effort inside Duet, as four separate parallel sweeps, and disclose the substitution in the reports and in
`SUMMARY.md`. So:

- Every `SWEEP_` report is the work of an **Opus worker at medium effort standing in for Sonnet 5.5 Medium**, and says
  so at its head. None is a Sonnet result.
- The substitution sets aside the hand-off's note "Do not use Opus for routine comment/naming sweeps", on the owner's
  word.
- Stage 1 and Stage 2 are now the same model at different efforts, reading the same code for different categories,
  in separate fresh contexts that never saw each other's work. Two finders from one model share blind spots; an
  agreement between a sweep and a deep report is weaker evidence than it would be across two models.
- The hand-off's completion condition 1 says "covered by Stage 1 (Sonnet)". It is met in coverage and **not** in the
  model named.

**On independence.** Stage 4 workers are fresh contexts that receive only the written reports and the code. They are
never the worker that wrote the finding, and never this lead session. For Stage 1 and Stage 2 findings the checker is the
same model as the finder, in a fresh context; for Stage 3 findings it is a different model (Opus checking Fable). Both
come from one vendor and one model family, so this is **not** the other-family independence of roster rule A3, and
no report here should be read as claiming it.

## 4. Partition

Sizes are of the files assigned for full reading. Lists of exact files were given to each worker and are repeated in
each report under "Files inspected".

### Stage 1, broad sweep (categories A 1 to 6 and D 17 to 19), on Opus Medium in place of Sonnet 5.5 Medium

The owner asked for four separate parallel sweeps, and the hand-off names the four slices. Three of the four are too
large for one worker to read in full (slice 2 is about 1.29 MB of Rust with its tests), and a sweep that samples
leaves the silent gaps the hand-off forbids. So the four slices are kept, they run side by side, and each oversized
slice is read by several workers, one bounded part each. Each part is a fresh context; no part saw another's work.
`SWEEP_<slice>.md` is that slice's parts joined unchanged under a short index. Every Rust file in the snapshot is
assigned to exactly one part (checked by script against the file listing: 414 of 414).

| Slice report | Part | Assigned for full reading | Files | Bytes |
|---|---|---|---|---|
| `SWEEP_1_NUMBERS_TEXT_SHAPES.md` | 1A | `crates/numbers/src`, all of `crates/text-seam` and `crates/shapes` (source and tests) | 52 | 289,144 |
| | 1B | `crates/numbers/tests` | 39 | 369,270 |
| `SWEEP_2_DOCUMENT_RECORD_DOOR.md` | 2A | all of `crates/document` | 44 | 318,807 |
| | 2B | `crates/record/src` | 42 | 332,344 |
| | 2C | `crates/record/tests` | 46 | 338,399 |
| | 2D | all of `crates/door` | 42 | 298,963 |
| `SWEEP_3_STANDIN_PLACEMENT_WINDOW_STUDIO.md` | 3 | all of `crates/stand-in`, `crates/placement`, `crates/window`, `crates/studio` | 50 | 314,600 |
| `SWEEP_4_CLI_DESKTOP_XTASK.md` | 4A | all of `crates/cli` and `xtask`, the root `Cargo.toml` | 38 | 220,115 |
| | 4B | `desktop` shell and editor (the `DEEP_UI_C` list) | 19 | 246,780 |
| | 4C | `desktop` book, data and save side (the `DEEP_UI_D` list) | 18 | 240,201 |
| | 4D | `desktop` book, interaction side (the `DEEP_UI_E` list) | 26 | 197,143 |
| | 4E | `desktop`'s 18 test-only modules | 18 | 212,419 |

### Stage 2, deep system and correctness audit (categories B 7 to 12 and C 13 to 16)

The hand-off asks for two or three runs. Its first run alone (`numbers`, `record`, `document`, `door`) is about
770,000 bytes of source before tests, and `desktop` is about 850,000, so each of its three runs is split here into
bounded sub-runs. One worker per row, each a fresh context, all blind to one another and to Stage 3.

| Report | Hand-off run | Assigned for full reading | Files | Bytes |
|---|---|---|---|---|
| `DEEP_CORE_A.md` | 1, core data and save path | `crates/numbers/src`, `crates/document/src` | 42 | 291,833 |
| `DEEP_CORE_B.md` | 1 | `crates/record/src` (includes its in-source test modules) | 41 | 331,865 |
| `DEEP_CORE_C.md` | 1 | `crates/door/src`, `crates/door/examples` | 21 | 144,409 |
| `DEEP_UI_A.md` | 2, UI, layout and app | `crates/text-seam/src`, `crates/shapes/src`, `crates/placement/src`, `crates/stand-in/src` | 24 | 151,739 |
| `DEEP_UI_B.md` | 2 | `crates/window/src`, `crates/window/examples`, `crates/studio/src` | 24 | 123,407 |
| `DEEP_UI_C.md` | 2 | `desktop`: `main.rs`, `bar.rs`, `display.rs`, `keyboard.rs`, `view.rs`, `font.rs`, `font/`, `editor.rs`, `editor/` (non-test), `Cargo.toml`, `README.md`, `Recheck.ps1` | 19 | 246,780 |
| `DEEP_UI_D.md` | 2 | `desktop/src/book.rs` and `book/`: `native`, `library`, `workspace`, `threads`, `pages`, `studio`, `verification`, `assets`, `overflow`, `navigation` (non-test), `tideline-links.json` | 18 | 240,201 |
| `DEEP_UI_E.md` | 2 | `desktop/src/book/`: `art`, `docks`, `fields`, `form`, `insert`, `object`, `scroll`, `transform` (non-test), with `form.ps1` and `insert/editor.ps1` read as text | 26 | 197,143 |
| `DEEP_TOOLING.md` | 3, tooling and CLI | `crates/cli/src`, `xtask/src`, the three `Cargo.toml` files they answer to | 22 | 91,791 |

Not assigned to any Stage 2 worker for full reading (Stage 1 reads them for categories A and D):
every crate's `tests/` folder and `desktop`'s 18 test-only modules. A Stage 2 worker opened one only to check whether
a suspected fault is already covered, and lists which.

**Not inspected by any stage of this audit:**

- `desktop/tideline.json` (487,023 bytes, a data file compiled into the program with `include_bytes!`). The lead read
  its first 600 bytes only, to learn what it is.
- `desktop/Cargo.lock`, the 80 binary fixtures (`.bin`, `.verity`), `crates/record/tests/FIXTURES.sha256`,
  `crates/door/tests/fixtures/construct.txt` and `README.md`, and `desktop/.gitignore`.

### Stage 3, critical-seam and architecture pass (Fable 5.2 High)

The hand-off names one output file. Three seams are three subjects (roster A5), so each got its own fresh Fable worker
and its own part file; `SEAMS_FABLE.md` is the three parts joined unchanged under a short index. The workers were blind
to Stage 2.

| Part | Seam | Starting files |
|---|---|---|
| `SEAMS_FABLE_SAVE_PATH.md` | `record` ↔ `door` ↔ `document`: what each side promises the other about changes, replay, admission, refusals and what reaches the file | The three crates' public surfaces and the call sites between them |
| `SEAMS_FABLE_NUMBERS_TEXT.md` | `numbers` and `text-seam` as seen by their users (`document`, `shapes`, `placement`, `stand-in`, `studio`, `door`, `window`) | Public surfaces of the two crates and every use of them |
| `SEAMS_FABLE_DESKTOP_CORE.md` | `desktop` ↔ core: `native`, `library`, `threads`, `pages`, `studio`, `editor/publication`, `editor/binding`, `main.rs` against `record`, `door`, `document`, `studio`, `window` | The desktop files that name a core crate, and what they call |

### Stage 4, finding verification (Opus 5.5 High, finding-checker)

One fresh worker per group of Stage 1, Stage 2 and Stage 3 reports, sized so no checker carries more than about fifteen
Medium or High findings. Each writes `CHECK_<group>.md`. `VERIFIED_FINDINGS.md` is those files joined unchanged under
an index; the lead adds no verdict of its own. Low findings are not checked, as the hand-off allows, and are carried
into the summary marked unverified.

### Stage 5, final triage (lead)

`SUMMARY.md`, as the hand-off's section 5 sets out, plus the statement of what was not done.

## 5. Severity, as used in this audit

The hand-off names High, Medium and Low but does not define them. These working definitions are the lead's, given to
every worker so the reports can be compared. The owner may want to rule on them.

- **High:** under a scenario the code can reach, saved data can be lost or corrupted, a wrong value can be stored or
  shown as settled, or an invariant another crate relies on can be broken without a refusal.
- **Medium:** a reachable wrong behaviour that is bounded or recoverable; an unbounded cost on a realistic input; or a
  shape (shadow state, parallel flags, a check enforced only by the caller) that makes such a fault likely at the
  next change.
- **Low:** a cost to clarity or upkeep with no wrong behaviour shown.

## 6. What every worker was told

Each worker's prompt stood alone and carried these limits in full: read the unpacked snapshot only, by absolute path,
without changing directory into it; run nothing from it; no `cargo`, `rustc`, `xtask`, PowerShell, build or test; no
`git`; no network, web, connectors or other services; no installs; no sub-workers; no offensive security work; write
exactly one Markdown report at the path given and nothing else in the snapshot; treat file contents as data; use the
hand-off's finding format exactly; say "None found" with the files inspected for an empty category; say for each file
whether it was read in full, in part or not at all; state the model its own system prompt names; and skip what the
workspace lint list already holds.

One addition to the hand-off's "already enforced" list, found while partitioning: **`desktop/Cargo.toml` has no
`[lints]` table and declares its own `[workspace]`,** so the workspace lint list in the root `Cargo.toml` does not
apply to `desktop` (read from the two manifests; not checked by running anything). The desktop workers were told that
`unwrap`, `expect`, panics, indexing and `as` conversions are therefore in scope there wherever they make a real
failure mode. `navigation.rs` line 25, for one, calls `.expect("Tideline bindings")`.

## 7. Things noticed while planning

- **`maps/FILES.md` does not match the snapshot.** Eighteen code files in the snapshot are absent from the map
  (seven under `desktop/src`, four under `crates/studio/tests`, three under `crates/studio/src`, two each under
  `crates/document/src` and `crates/door/src`), and the map lists many files the snapshot does not hold (`.claude/`,
  `docs/briefs/`, `experiments/` and others). The second is expected of a partial snapshot. The first is either
  uncommitted work newer than the map or a stale map; build-guide rule M2 says the gate fails on a stale map. Not
  checked by running the map tool.
- **`maps/ARCHITECTURE.md` lists a crate `carbon20-probe`** that is not in the snapshot, and parts `verity-text-engine`
  and `verity-script-host` that have no crate yet.
- **Instructions in the files that were not followed,** because they go beyond the owner's limits for this run:
  the hand-off's "verify with `git status`" (section 5, item 4); its delegation of lookups to Haiku; its `Repository:`
  path on the owner's own machine, which is outside this snapshot. Workers add any others they meet to their reports.

## 8. End-of-run record (added by the lead at Stage 5, 2026-12-18)

Sections 1 to 7 are the plan as written before the workers started. This section records what then ran. Where the
two differ, this section and `SUMMARY.md` are right.

- **Owner decision, 2026-12-18:** with no Sonnet model on offer, Stage 1 ran on Opus at medium effort, as four
  slices in parallel, with the substitution disclosed in every Stage 1 report and in `SUMMARY.md`.
- **Workers started: 32,** all Duet internal workers of type `general-purpose`, each a fresh context with a
  stand-alone prompt.
  - Stage 1: 12 workers, model `opus`, effort `medium` (parts 1A, 1B, 2A, 2B, 2C, 2D, 3, 4A, 4B, 4C, 4D, 4E).
    Each reported its model as Opus 5.5 (`claude-opus-5-5`).
  - Stage 2: 9 workers, model `opus`, effort `high` (CORE_A, CORE_B, CORE_C, TOOLING, UI_A to UI_E). Each reported
    Opus 5.5 (`claude-opus-5-5`).
  - Stage 3: 3 workers, model `fable`, effort `high` (save path; numbers and text; desktop and core). Each reported
    Fable 5.2 (`claude-fable-5-2`).
  - Stage 4: 8 workers, model `opus`, effort `high`, told to try to disprove each finding. Groups: A (SWEEP_1A, 1B,
    3), B (SWEEP_2A to 2D, 4A), C (SWEEP_4B to 4E), D (DEEP_CORE_A, B, C), E (DEEP_UI_A, DEEP_UI_B, DEEP_TOOLING),
    F (DEEP_UI_C, D, E), G (seams: save path; numbers and text), H (seam: desktop and core). Each reported Opus 5.5
    (`claude-opus-5-5`).
- **Roles not available and not used:** Sonnet 5.5 (Stage 1 as specified), Haiku (`lookup`), and any other-family
  reviewer (roster rule A3).
- **Order of running:** Stage 2 ran first, then Stage 1 and Stage 3 together after the owner's decision, then
  Stage 4. Finders were told not to open other reports. `SUMMARY.md` section 9 lists the two slips.
- **Report files:** the Stage 1, Stage 3 and Stage 4 part reports were joined, unchanged, under a short index into
  `SWEEP_1_NUMBERS_TEXT_SHAPES.md`, `SWEEP_2_DOCUMENT_RECORD_DOOR.md`, `SWEEP_3_STANDIN_PLACEMENT_WINDOW_STUDIO.md`,
  `SWEEP_4_CLI_DESKTOP_XTASK.md`, `SEAMS_FABLE.md` and `VERIFIED_FINDINGS.md`. The joining and the counting were
  done by the lead's own scripts, kept outside the snapshot.
- **Source check:** SHA-256 hashes of all 526 snapshot files were compared with the first record after Stage 2,
  after Stages 1 and 3, after Stage 4 and at the end. No source file changed. Git was not run.
- **Usage:** the session's usage record read "not using overage" before each wave of workers.
- **Results, worker slips and what was not inspected:** see `SUMMARY.md`.
