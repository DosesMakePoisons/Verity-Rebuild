# DEEP_CORE_B: Stage 2 deep system and correctness audit, crates/record/src

## Run record

| Field | Value |
|---|---|
| Stage | Stage 2: deep system and correctness audit (categories B7–B12, C13–C16) |
| Slice | `crates/record/src` (records, journal, undo, snapshots, save file); list in `/tmp/audit_work/slices/DEEP_CORE_B.txt` |
| Model requested by the lead | `opus` |
| Effort requested | `high` |
| Model self-reported | `claude-opus-5-5` (Opus 5.5, as stated in my system prompt) |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |

Stage 2 was specified for Opus 5.5 at high effort. This worker was started with model `opus`, effort `high`; the selector shows no version number.

## Files inspected

**Read in full** (all 41 files of the slice list):
`crates/record/src/append.rs`, `append/grouped.rs`, `append/grouped/encoding.rs`, `append/grouped/normal.rs`,
`append/grouped/normal/tests.rs`, `append/grouped/recovery.rs`, `append/grouped/tests.rs`, `append/tests.rs`,
`append/trial.rs`, `append_io.rs`, `append_types.rs`, `append_wire.rs`, `asset_stream.rs`, `changes.rs`,
`changes/saved.rs`, `digest.rs`, `disk.rs`, `export.rs`, `fields.rs`, `grammar.rs`, `inspect.rs`, `inspect/assets.rs`,
`inspect/chain.rs`, `inspect/parts.rs`, `inspect/recovery.rs`, `inspect/state.rs`, `inspect/versions.rs`, `journal.rs`,
`lib.rs`, `project.rs`, `project/kind.rs`, `project/values.rs`, `publication.rs`, `publication_session.rs`,
`refusal.rs`, `session.rs`, `snapshot.rs`, `types.rs`, `wire.rs`, `write.rs`, `write/staging.rs`
(all paths under `crates/record/src/`). The in-source test modules were read but not swept for test quality.

**Read in part:** none.

**Assigned but not read:** none.

**Other files opened for reference:**
- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE2_DEEP.md`, `/tmp/audit_work/slices/DEEP_CORE_B.txt` (full)
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (full); `docs/CODE_STANDARD.md` (full); `maps/ARCHITECTURE.md`
- `docs/BUILD_GUIDE.md` L196-217 (G1, G4), L398-427 (R1–R12), L625-646 (E1), L746-773 (H4, H7) and the heading list
- `crates/record/Cargo.toml`
- `crates/document/src/replay.rs` L80-129; `crates/document/src/document.rs` L1-80; `crates/document/src/model.rs` L140-148
- `desktop/src/book.rs` L160-168, L286-340, L553-556, L600-630; `desktop/src/book/native.rs` L120-179;
  `desktop/src/book/native/history.rs` L130-189
- `desktop/src/book/regression.rs` L594-618 (opened only to see whether the torn-tail case is covered)
- grep output over `desktop/src` for callers of `RecordSession`, `magazine::read`, `open_magazine`, `save_magazine`, `.bak`

## Findings

### B7 pass-through layer soup

**None found.** Inspected: `disk.rs`, `append_io.rs`, `session.rs`, `journal.rs`, `lib.rs`, `export.rs`. The `Disk`
trait wrappers in `disk.rs` are fault-injection seams used by the storage tests, not empty layers.

### B8 shadow state instead of derived state

### [DEEP_CORE_B-04] Session hand-mirrors the report and `remaining` after a commit it has just re-inspected
- **Category:** B8
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/session.rs:L93-L143` (`RecordSession::commit_group`)
- **What the code does:** Before writing, it re-inspects the whole file (`inspect_handle`, L105) and compares
  `project`, `report` and `starting_snapshot` with the cached state (L106-115). After an accepted commit it updates
  the cache by hand: `remaining` is reduced by the byte delta (L134-136) and `document`, `last_joined`, `state_at`,
  `verified_end`, `captured_len` are assigned field by field (L137-141). The freshly computed `checked.remaining` is
  never compared with or used in place of `self.remaining` (which `open` seeded via `remaining.or_else(initial_remaining)`,
  L26-40).
- **Why it is a fault / suboptimal:** The session's `CheckedState` is a second copy of what `inspect` derives. Any
  report field that a commit changes and is not in the five-line list (for example a new finding kind or a snapshot
  offset) drifts silently, and the next `commit_group` then refuses with `ChangedElsewhere` because `checked.report !=
  self.state.report` (L107). The pilot budget `remaining` is likewise tracked in two ways that are never reconciled.
- **Human-idiomatic alternative:** Have `commit` return the post-commit `CheckedState` (it already knows the new head
  and length) built by the same function `inspect` uses, and replace the cache wholesale; derive `remaining` from that
  state rather than keeping a separate counter.
- **Verification hint:** Compare the fields `inspect::finish` sets on `report` with the five assigned at
  `session.rs:L137-L141`; check whether `checked.remaining` (L105) is ever read.

### B9 boolean soup instead of state machines or enums

### [DEEP_CORE_B-05] One `closed` flag stands for three different session states and reports all as "changed elsewhere"
- **Category:** B9
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/session.rs:L14-L20` (`RecordSession` field `closed`), used at L67-73 and L101
- **What the code does:** `closed` is set to `true` before the re-inspection (L101) and reset only after an accepted
  commit (L132). Every early return in between (a re-inspection refusal, a `ChangedElsewhere`, a clean rolled-back
  `DiskRefused`, an uncertain append, or `commit` returning a non-`Accepted` outcome before L132) leaves it `true`,
  and every later `append_group` then returns `RecordRefusal::ChangedElsewhere` (L67-73). The same flag drives
  `save_magazine` (`publication_session.rs:L210-L212`, L220, L229), where `remaining` is meaningless (`None`, L198).
- **Why it is a fault / suboptimal:** A disk-full refusal that `append_io::commit` rolled back cleanly is afterwards
  reported as "another program changed this file", which names the wrong cause (R10, ruled: a refusal names its
  cause). The flag cannot say whether the file is known-good, known-changed or uncertain.
- **Human-idiomatic alternative:** An enum such as `Open | NeedsReopen { cause } ` holding the refusal that closed
  the session, returned unchanged by later calls; split the magazine session into its own type so `remaining` does
  not exist there.
- **Verification hint:** Walk `append_group` → `commit_group` with `commit` returning `Err` for `DiskRefused` after a
  successful `rollback` (`append_io.rs:L103-L132`); the next `append_group` returns `ChangedElsewhere` at
  `session.rs:L67-L73`.

### B10 inverted hourglass splitting

**None found.** Inspected: `append.rs`, `append/grouped.rs`, `append/grouped/normal.rs`, `append/grouped/encoding.rs`,
`append/trial.rs`, `append_types.rs`, `append_wire.rs`, `inspect/*.rs`.

### B11 suboptimal primitives and hot-path waste

### [DEEP_CORE_B-06] Each grouped admission builds and hashes a whole first-save file twice to measure one snapshot
- **Category:** B11
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/append/grouped.rs:L104-L119` (`judge`, closure `timed_size`)
- **What the code does:** `timed_size` calls `crate::write::initial_evidence` (`write.rs:L337-L350`), which runs
  `FirstRecords::file` (`write.rs:L70-L103`): it encodes a header, a roll and a full snapshot of the document into a
  fresh `Vec`, SHA-256-seals each part, then returns only the snapshot's length. `judge` does this for `next` (L112)
  and, when `initial` is `None`, again for `state.document` (L115). On top of this, `RecordSession::commit_group`
  re-reads and re-inspects the whole file on every append (`session.rs:L102-L105`).
- **Why it is a fault / suboptimal:** Per keystroke-sized group the cost is O(document) encoding plus hashing, twice,
  plus O(file) re-inspection. It is bounded today by the pilot cap (about 64 KiB of changes after the first save), but
  grows linearly with document size once that cap is lifted.
- **Human-idiomatic alternative:** Measure the snapshot with the existing size-only encoder (`wire` already computes
  encoded sizes without allocation) and carry the previous snapshot's size in the state; replace the per-append full
  re-inspection with the length-and-tail check `append_io::commit` already performs.
- **Verification hint:** Follow `grouped.rs:L108-L111` into `write.rs:L343-L344` and `L70-L103`; note `append_part`
  hashes each part.

### B12 boundary re-conversion and ambiguous returns

### [DEEP_CORE_B-09] The publication decoders fold the reader's item limit into "invalid"
- **Category:** B12
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/publication.rs:L265-L294` (`decode`)
- **What the code does:** `wire::decode` distinguishes `Err(reader_limit DecodedItems)` from `Ok(None)` (malformed)
  (`wire.rs:L236-L246`). `publication::decode` collapses both with `wire::decode(rows?).ok()??` (L284), returning
  `None`. The magazine path does the same: `patch` round-trips its own output with
  `wire::decode(&body).ok().flatten()` (`publication_session.rs:L86-L88`) and `read` uses `.ok().flatten()` (L124-127),
  both mapping to `invalid()` = "Invalid publication journal. Try the backup." (L27-32). `publication::encode`
  (L248-262) never checks the 1,000,000-item limit before writing.
- **Why it is a fault / suboptimal:** A document with more decoded items than the reader allows is written without
  complaint and later reported as corrupt rather than as a limit met (R10, ruled). In `save_magazine` the encoder's
  own round-trip check refuses the save with a message telling the user to restore a backup of a file that is fine. I
  could not establish realistic item counts, so this is Low.
- **Human-idiomatic alternative:** Return a `Result<Option<_>, RecordError>` (or an error enum) from both decoders so
  the limit survives, and check the item count when encoding so the writer refuses before anything is written.
- **Verification hint:** Trace a body whose `List(rows)` holds more than 1,000,000 items through `publication.rs:L284`
  and `publication_session.rs:L86`.

### C13 atomicity, durability and partial failure

### [DEEP_CORE_B-01] A failed magazine append leaves a torn tail in the primary file with no truncate
- **Category:** C13
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/record/src/publication_session.rs:L341-L356` (`Verified::append`)
- **What the code does:** It seeks to the end, checks the length, then `file.write_all(data)?; file.sync_all()?;` and
  verifies (L342-353). Any error after `write_all` has started (ENOSPC or EIO part-way, a failed `sync_all`, a failed
  `compare_at`) returns with `?` and nothing truncates the file back to `self.length`. `save_magazine` has already set
  `self.closed = true` (L220) before calling it (L221), so the session refuses every later save.
- **Why it is a fault / suboptimal:** On disk after the failure: the primary holds MAGIC, every earlier complete block
  and a partial final block; the backup `<path>.bak` holds the previous revision (mirrored at L219). Because
  `magazine::read` refuses a file whose last block is incomplete (see DEEP_CORE_B-02), the primary can no longer be
  opened at all even though only the last save failed. The record journal's own writer rolls back and verifies the
  rollback in exactly this case (`append_io.rs:L103-L132`, `rollback`, called from `commit`, L322-381); the magazine
  writer, which is the desktop's actual save path (`desktop/src/book.rs:L317`), does not.
- **Human-idiomatic alternative:** On any error after the write starts, `set_len(self.length)`, `sync_all`, re-check
  the length, and report an uncertain append if that fails, mirroring `append_io::rollback`.
- **Verification hint:** Disk fills while `save_magazine` (L209-231) runs: `mirror` succeeds at L219, `closed = true`
  at L220, `write_all` at L345 writes part of `delta` then returns `Err`. The primary length is now greater than
  `self.length` and ends inside a block; reopening it goes through `open_magazine` → `read` (L181) → `invalid()`.

### [DEEP_CORE_B-02] Opening a magazine refuses the whole document when only the last block is torn
- **Category:** C13
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/record/src/publication_session.rs:L98-L146` (`read`)
- **What the code does:** It walks blocks `[prior seal 32][len 8][body][seal 32]`; any short header
  (`split_at_checked(40)`, L105), short body or seal (L116-119), wrong seal (L120-123) or undecodable body (L124-127)
  returns `Err(invalid())` for the entire file. No prefix of verified blocks is ever returned. Desktop opens files only
  through this function (`desktop/src/book.rs:L165`), and its regression test asserts that a file cut inside the last
  block is refused (`desktop/src/book/regression.rs:L610-L612`).
- **Why it is a fault / suboptimal:** A crash or power loss during an append (or DEEP_CORE_B-01) leaves a primary
  whose every block but the last is intact and sealed, yet the user cannot open it and is told "Invalid publication
  journal. Try the backup." This contradicts R9 (ruled): "A document is never stranded. A damaged one is opened as far
  as it can be, repaired, and reported, and the user is asked at most one question." The record journal's own
  reader does open a verified prefix (`inspect/recovery.rs:L108-L117`). Recovery today depends on the user finding the `.bak`
  file by hand in the open dialog (`desktop/src/book.rs:L556`), and that file is one revision behind.
- **Human-idiomatic alternative:** Return the document as of the last block whose seal verifies, together with a
  finding that names the discarded tail length, and let the session truncate the tail on the next save after one
  question to the user. The test that pins whole-file refusal would change with it, hence the compatibility flag.
- **Verification hint:** Take a two-save magazine `second` and read `second[..first.len() + 40]`: the loop reads
  `first`'s blocks, then at the next block `split_at_checked(n + 40)` (L116-118) fails and the whole call returns
  `Err`, although every byte of `first` verified.

### [DEEP_CORE_B-08] A partial backup append wedges the session with a misleading message
- **Category:** C13
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/publication_session.rs:L235-L250` (`Tip::mirror`, backup branch L243-246)
- **What the code does:** When a backup is already open, `mirror` checks it and appends `pending` through the same
  `Verified::append` (L245), which neither truncates on failure nor updates `verified.length`. `seed_backup`
  (L252-281) syncs the file but never the directory after `create_new` (L253).
- **Why it is a fault / suboptimal:** After a partial backup write, the backup's real length differs from
  `verified.length`, so every later `save_magazine` fails at `verified.check` (L244 → L313-315) with "Publication
  changed or interrupted. Reopen or use Save as." (L34) before the primary is touched. The primary is safe, and a
  reopen re-seeds the backup (L263-270), so the cost is a confusing refusal. A newly created backup name may not
  survive a crash on file systems that need a directory sync.
- **Human-idiomatic alternative:** Give the backup the same truncate-on-failure as the primary (see DEEP_CORE_B-01)
  and sync the folder after creating the backup, as `write/staging.rs` does for the first save (L173-176).
- **Verification hint:** Make `write_all` fail part-way at `publication_session.rs:L345` during the L245 call, then
  call `save_magazine` again.

### C14 unbounded work and missing limits

### [DEEP_CORE_B-07] Opening a magazine reads the whole file with no cap and holds about three copies of it
- **Category:** C14
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/publication_session.rs:L169-L200` (`open_magazine`)
- **What the code does:** `contents` (L159-164) does `read_to_end` with no size limit. The bytes are then fed to
  `digest::Prefix::extend` (`digest.rs:L300-L309`), which copies the whole input into a new `Vec` before hashing,
  `Verified::new` → `Verified::extend` (L303-310), which copies it again into `joined`, and are finally kept as
  `pending` (L194). Every save then also keeps the whole `delta` as `pending` (L228).
- **Why it is a fault / suboptimal:** Peak memory at open is about three times the file size, and the record reader's
  budgets (`inspect/parts.rs:L27-L37`) have no counterpart on this path. Bounded in practice by file size, so Low.
- **Human-idiomatic alternative:** Hash and fingerprint while streaming in fixed chunks (both `Prefix` and `Verified`
  already keep a partial tail), keep only the last revision's bytes the backup needs, and apply a size budget like the
  record reader's.
- **Verification hint:** Read `digest.rs:L301-L303` and `publication_session.rs:L305-L306`: both take the old tail and
  `extend_from_slice` the full input.

### C15 semantic and edge-case drift

### [DEEP_CORE_B-03] The writer admits records and states sixteen times larger than the reader will open
- **Category:** C15
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/record/src/append.rs:L164-L172` (`check_snapshot`)
- **What the code does:** `check_snapshot` and `change_size` (L153-159) accept any record or state body up to
  `MAX_RECORD_BYTES = 1_073_741_824` (L17). The reader refuses any single metadata body over 64 MiB as a fatal
  `reader_limit(MetadataBytes)` (`inspect/parts.rs:L27-L31`), which ends the whole inspection, and `wire::decode`
  refuses more than 1,000,000 items (`wire.rs:L237-L243`). No writer check uses either reader limit.
- **Why it is a fault / suboptimal:** The two ends of the same range disagree: a record or snapshot between 64 MiB and
  1 GiB would be written, sealed and reported saved, and the file could then never be opened, which breaks R9 (ruled)
  and Rec 8's promise that an oversized change is refused before any write (the comment at L150-151). Today the
  pilot cap (`CheckpointOutsidePilot`, `append.rs:L286`, `grouped.rs:L103`) keeps every file below about 64 KiB of
  changes after a first save of three small rows (`crates/document/src/document.rs:L27-L45`), so this is latent; it
  becomes live with the first change that lifts the cap or adds checkpoints.
- **Human-idiomatic alternative:** Define the limits once (a shared `limits` module) and have the writer refuse with
  `RecordTooLarge` / `StateTooLarge` at the reader's metadata and item limits, with a test that encodes a body at the
  limit and opens it.
- **Verification hint:** Compare `append.rs:L17` and `L165` with `inspect/parts.rs:L28-L30`; a state body of 65 MiB
  passes `check_snapshot` and fails `Budget::charge`, whose `Err` propagates by `?` out of `read_candidate`.

### [DEEP_CORE_B-10] On Linux the first save needs `O_TMPFILE` and procfs and refuses other volumes with a raw OS error
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/write/staging.rs:L86-L143` (`Temporary::new`, `Temporary::link`)
- **What the code does:** `rustix` is used only here: `openat(folder, ".", O_TMPFILE | O_RDWR | O_CLOEXEC, 0600)`
  (L93-94) and `linkat(CWD, "/proc/self/fd/N", folder, name, AT_SYMLINK_FOLLOW)` (L127-135). There is no fallback, and
  every other non-Windows target returns `Unsupported` (L138-142).
- **Why it is a fault / suboptimal:** FAT/exFAT USB drives and many network mounts do not support `O_TMPFILE`, and
  a sandbox without `/proc` breaks the link; the user sees a `DiskRefused` carrying the OS error text rather than a
  named cause (R10, ruled). The published file is also created with fixed mode 0600, ignoring umask, which may
  surprise users sharing a folder.
- **Human-idiomatic alternative:** On `EOPNOTSUPP`/`EISDIR`/`ENOENT` from either call, fall back to the named-temporary
  path the Windows branch already implements (`claim` + `hard_link`), and name the cause in the refusal.
- **Verification hint:** Read `staging.rs:L93-L94` and `L127-L135`; note no error kind is matched.

### C16 boundary and trust checks

**None found.** Inspected: `append.rs` (actor, time, name and size checks are made in this crate, L245-292),
`write.rs` (`create_on` validates name and time itself, L144-178), `publication.rs` (`decode_rows`, L235-245, output
is validated again by `Document::open`, as `desktop/src/book/native/history.rs:L136` shows), `publication_session.rs`
(`read` checks every length with `split_at_checked`), `wire.rs`, `inspect/parts.rs`, `asset_stream.rs`,
`changes/saved.rs`. Chain ends were checked and found sound: the first record joins the header seal (or the
reconstructed header seal when the header is damaged), an empty or header-only file is `NotASave`, record 3 joins the
snapshot seal, numbers stay at or below `MAX_NUMBER`, and SHA-256 padding and asset chunking handle zero length.

## Incidental observations outside my categories

- `crates/record/src/publication_session.rs:13` — the magazine is a second journal format whose history is stored as opaque `Parts` blobs, which sits uneasily with G4, R1, R3 and E1.
- `crates/record/src/publication_session.rs:1` — the file is 446 lines, over the 400-line ceiling (H9), and its public items lack the `Used by:` notes other files carry.
- `crates/record/src/publication_session.rs:170` — `open_magazine` discards the real lock/open error and substitutes fixed text.
- `crates/record/src/changes/saved.rs:190` — the decoder's error is swallowed into `bad_owner` without its cause.
- `crates/record/src/inspect.rs:186` — `verified_end` advances over asset and opaque parts whose bodies are not checked at open.
- `crates/record/src/write/staging.rs:216` — Windows `claim` loops over `0..u64::MAX` attempts.
- `crates/record/src/inspect/assets.rs:93` — `Inspection::missing` scans every finding per missing hash (quadratic in missing assets).

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` section 5, item 4: an instruction to verify with `git status`. Not followed (no git in this audit).
- The build guide and the handoff mention running tools and committing; not followed. `docs/CODE_STANDARD.md` notes that tools run on the owner's word; informational only.

## What I could not check by reading

- Real `fsync`/`sync_all` behaviour, and whether a failed `write_all` leaves partial bytes on a given file system.
- Whether target file systems support `O_TMPFILE` and whether `/proc` is mounted where the app runs.
- Realistic document sizes and decoded-item counts (affects DEEP_CORE_B-06, -07, -09).
- Desktop behaviour beyond the lines listed above, including any automatic fallback to `.bak`.
- Windows-specific paths (`staging.rs` Windows branch, locking) beyond reading the code.
- Whether the tests pass; nothing was run.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 3 (DEEP_CORE_B-01, -02, -03) |
| Low | 7 |

| Category | Findings |
|---|---|
| B7 | 0 |
| B8 | 1 (-04) |
| B9 | 1 (-05) |
| B10 | 0 |
| B11 | 1 (-06) |
| B12 | 1 (-09) |
| C13 | 3 (-01, -02, -08) |
| C14 | 1 (-07) |
| C15 | 2 (-03, -10) |
| C16 | 0 |
