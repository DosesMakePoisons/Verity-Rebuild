# Second check, part 03: SWEEP_2B, SWEEP_2C and DEEP_CORE_B (crates/record)

**Who asked and why (roster A9):** on 2026-12-18 the owner asked for a check that every criticism in the AI-written fault
audit is sound, with a recommended fix for each sound one, and no change to the code. This part covers 37 findings:
SWEEP_2B-01..17 and SWEEP_2C-01..10 (in SWEEP_2_DOCUMENT_RECORD_DOOR.md) and DEEP_CORE_B-01..10 (in DEEP_CORE_B.md).

**Model:** Opus 5.5 (`claude-opus-5-5`), as my system prompt names it. Method: reading only, plus read-only `git diff`,
`git log`, `git ls-files`, `wc` and `grep`. I compiled, ran and changed nothing. VERIFIED_FINDINGS.md and SUMMARY.md were
not opened.

**Files read:** BRIEF.md; the two audit reports (my sections); docs/CODE_STANDARD.md (in full); docs/BUILD_GUIDE.md
sections 8, 19, 20, 21; clippy.toml; Cargo.toml (lints, `publish`); crates/record/Cargo.toml; `git diff` of
crates/record (live edits to append.rs, append_io.rs, disk.rs, journal.rs, publication.rs, write.rs, staging.rs and two
test files); crates/record/src: publication_session.rs, append_io.rs, append.rs, append/grouped.rs,
append/grouped/encoding.rs, append/trial.rs, session.rs, journal.rs (160-276), inspect.rs (80-115, 224-232),
inspect/recovery.rs (180-223), inspect/state.rs (55-97), inspect/parts.rs (1-60), digest.rs (270-313), wire.rs (225-260),
publication.rs (1-80, 225-364), export.rs (1-95, 148-180), project/values.rs (40-125), types.rs (1-65, 203-239, 305-335),
grammar.rs (15-45), refusal.rs (18-36, 120-135), write.rs (100-180, 255-380), write/staging.rs (60-150),
append_wire.rs (1-90), append_types.rs (1-20, 125-155), disk.rs (8-20), lib.rs; crates/record/tests: cases.rs (1-12,
130-180, 361-400), foundation/mod.rs (1-80, 345-379), cases/{grouped.rs 240-305, title_append.rs 1-16, 45-80, 130-150,
refusals.rs 1-20, 175-235, storage_faults.rs 270-325, change_replay.rs 44-80, append_limits.rs 60-100, header_gap.rs,
record_spelling.rs (heads)}, roles.rs (95-135, 215-281), folios.rs (115-128), deep_cases/mod.rs (1-60),
native_file/{support.rs 60-91, diagnostic.rs}; crates/door/src/confirmation.rs (40-110); desktop/src/book.rs (150-200,
300-370, 600-660, 840-860); desktop/src/book/regression.rs (580-640); xtask/src/{hygiene.rs 1-80, gate.rs 340-380,
walk.rs}; maps/ITEMS.md (grep); docs/handoffs/RECORD_SLIMMING_PROPOSAL.md (1-12, 100-108, 165-175); the owner's
rulings memory file.

**Two facts that change several verdicts.**
1. `clippy.toml` exists at the repository root, tracked since af98824, with `too-many-arguments-threshold = 4`
   (clippy.toml:2). The audit's "no clippy.toml, default threshold 7" premise (SWEEP_2B-03, SWEEP_2C-09) is false.
2. The whole test tree is compiled into the library's test target (`autotests = false`, crates/record/Cargo.toml:2-3;
   `#[path = "../tests/cases.rs"] mod cases;`, src/lib.rs:52-54). So test files can and do call `pub(crate)` items such as
   `append::append_on` (SWEEP_2B-16).

**The context note on torn tails, checked.** desktop/src/book/regression.rs:610-612 asserts that a magazine cut at
`first.len()+1`, `first.len()+40` and `second.len()-1` is refused by `magazine::read`. Lines 601 and 609 assert that the
`.bak` holds the generation before the latest save. In the code, `save_magazine` runs `mirror` (backup appended and
synced) before the primary append (publication_session.rs:219-221). So whenever the primary is torn by a failed or
interrupted append, the `.bak` holds exactly the primary's last verified generation. Nothing that a prefix read could
recover is lost. What is missing is the automatic route: the user must pick the `.bak` in the open dialog (book.rs:575)
and then Save As (book.rs:643-646). Whether that satisfies R9 ("opened as far as it can be ... asked at most one
question", ruled) is a question for the owner. publication_session.rs is Record code (crates/record, the part that owns
"the save file"), so R9 plainly reaches it. The pinning test is in desktop/, which the guide never names.

## Table

| ID | Filed | Verdict | My severity | Ruling first? |
|---|---|---|---|---|
| SWEEP_2B-01 | Medium | sound | Low (differs) | no |
| SWEEP_2B-02 | Medium | sound | Medium | only for new wording |
| SWEEP_2B-03 | Low | partly sound | Low | yes, for `create_new` |
| SWEEP_2B-04 | Low | sound | Low | no |
| SWEEP_2B-05 | Low | sound | Low | no |
| SWEEP_2B-06 | Low | sound | Low | no |
| SWEEP_2B-07 | Low | sound | Low | no |
| SWEEP_2B-08 | Low | sound | Low | no |
| SWEEP_2B-09 | Low | sound | Low | no |
| SWEEP_2B-10 | Low | sound | Low | no |
| SWEEP_2B-11 | Low | partly sound | Low | no |
| SWEEP_2B-12 | Low | sound | Low | no |
| SWEEP_2B-13 | Low | sound (unreachable) | Low | no |
| SWEEP_2B-14 | Low | partly sound | Low | yes, for new wording |
| SWEEP_2B-15 | Low | sound | Low | no |
| SWEEP_2B-16 | Low | partly sound | Low | no |
| SWEEP_2B-17 | Low | partly sound | not a fault | already ruled (2026-12-12) |
| SWEEP_2C-01 | Low | sound | Low | no |
| SWEEP_2C-02 | Low | sound | Low | no |
| SWEEP_2C-03 | Low | sound | Low | no |
| SWEEP_2C-04 | Low | sound | Low | no |
| SWEEP_2C-05 | Low | sound | Low | no |
| SWEEP_2C-06 | Low | sound | Low | no (test-only fix) |
| SWEEP_2C-07 | Low | sound | Low | no |
| SWEEP_2C-08 | Low | sound | Low | no |
| SWEEP_2C-09 | Low | partly sound | Low | no |
| SWEEP_2C-10 | Low | partly sound | Low | no |
| DEEP_CORE_B-01 | Medium | partly sound | Medium | no |
| DEEP_CORE_B-02 | Medium | partly sound | Low (differs) | yes (R9 against the pinned test) |
| DEEP_CORE_B-03 | Medium | sound (latent) | Medium | yes (reader limits) |
| DEEP_CORE_B-04 | Low | sound | Low | no |
| DEEP_CORE_B-05 | Low | sound (latent) | Low | no |
| DEEP_CORE_B-06 | Low | sound | Low | no |
| DEEP_CORE_B-07 | Low | partly sound | Low | yes, if a size cap is added |
| DEEP_CORE_B-08 | Low | partly sound | Low | no |
| DEEP_CORE_B-09 | Low | partly sound | Low | no |
| DEEP_CORE_B-10 | Low | partly sound | Low | no |

## Per-finding sections

### SWEEP_2B-01 Used-by lists name `append_on` for callers it does not have
- **Verdict:** sound.
- **Evidence:** These all name `append::append_on`: append_io.rs:2 and :317 (`commit`), append.rs:31 (`split`), disk.rs:12
  and :17 (`Disk`, `Disk::lock`), append_types.rs:9, :13 and :133-149, refusal.rs:34 (`ChangedElsewhere`) and inspect.rs:228
  (`inspect_handle`). The body of `append_on` (append.rs:304-310) calls only `append_checked`. The real callers are:
  `commit` from `Locked::finish` (append.rs:373) and `RecordSession::commit_group` (session.rs:116); `split` from
  `locked` (append.rs:344), `EditBasis::inspect` (trial.rs:131), `RecordSession::open` (session.rs:31) and
  `append_io::rebuild` (append_io.rs:220); `Disk::lock` from `locked` (append.rs:341) and `RecordSession::open`
  (session.rs:28); `ChangedElsewhere` raised by `admit` (append.rs:214), session.rs:69 and :111, and `commit`
  (append_io.rs:349); `inspect_handle` from `locked` (:342), session.rs:29 and :105, and `rebuild` (:219). One more: the
  `open_locked` Used-by line (append_io.rs:36) lists only `Disk::lock`, but `open_magazine` and `seed_backup` also call it
  (publication_session.rs:170, :261).
- **Reach:** comment only.
- **Severity:** Low. No wrong behaviour; filed as Medium.
- **Fix:** Rewrite each line with the caller lists above. Keep every Used-by line, since the owner uses them as a study map.
  The map tool (H11) should then agree.
- **Duplicate of:** none; related to SWEEP_2B-16.

### SWEEP_2B-02 Magazine open replaces Record's typed refusal with "Close other editors"
- **Verdict:** sound.
- **Evidence:** `open_locked` returns `OpenElsewhere` only for a lock or sharing conflict and `RecordError::read` for any
  other open failure (append_io.rs:46-59). `open_magazine` discards both with `|_|` and says "Cannot claim magazine for
  writing. Close other editors or use Save as." (publication_session.rs:170-174). `seed_backup` does the same
  (publication_session.rs:261-262). `read` maps `open_document`'s refusal to `invalid()` (publication_session.rs:140-144).
  The desktop reaches `open_magazine` on every journal save (book.rs:622-627).
- **Reach:** live. A read-only file attribute gives "access denied", not a sharing violation, so the user is told to close
  other editors.
- **Severity:** Medium (wrong cause shown, R10 ruled; the save is still stopped, so the harm is bounded).
- **Fix:** In `open_magazine`, keep the current text only when `error.refusal.name == "open_elsewhere"`. Otherwise build
  the `io::Error` from the `RecordError`'s own sentence and system words. Do the same in `seed_backup`, and in `read` carry
  the `open_document` refusal name. Test: in crates/record/tests/cases, call `open_magazine` on a missing path and assert
  the message does not mention other editors and does name `file_not_read`. That fails today. Ruling first only if new
  user wording is wanted; reusing Record's existing sentences needs none.
- **Duplicate of:** DEEP_CORE_B's incidental note on publication_session.rs:170; partly overlaps DEEP_CORE_B-09 (`read`).

### SWEEP_2B-03 `too_many_arguments` allows on six-parameter functions
- **Verdict:** partly sound. The central claim, that the allows are dead because clippy's default threshold of 7 applies,
  fails: clippy.toml:2 sets the threshold to 4, so all three allows are live and needed. What remains true is that three
  functions break CODE_STANDARD section 5 ("more than four parameters become one struct"), and `create_new` unpacks into
  a struct that already exists.
- **Evidence:** `commit` at append_io.rs:318-329, `append_wire::change` at append_wire.rs:25-36 and `create_new` at
  write.rs:109-129. `create_new` builds `NewProject` (write.rs:121-127) and hands it to `create_on`.
- **Reach:** clarity only.
- **Severity:** Low.
- **Fix:** `change`: take `(actor, time)` as one tuple, as `append_wire::body` already does (append_wire.rs:75-78). That
  makes five parameters; also pass `(given, names)` together to reach four. `commit`: bundle `(body, writes)` into the
  existing `Judgment::Append` payload, or into a small struct. `create_new`: ruling first, because the reason text cites
  an approved public interface; taking `NewProject` would change it. No behaviour change, so the existing append and
  create tests must stay green.
- **Duplicate of:** shares the false threshold premise with SWEEP_2C-09.

### SWEEP_2B-04 `SessionAdmission` copies `Judgment` and replays the writes again
- **Verdict:** sound.
- **Evidence:** `SessionAdmission` (append.rs:383-391) repeats `Judgment`'s three arms (append.rs:174-181) and adds
  `next_document`. `admit_group_for_session` replays `writes` forward again (append.rs:404-407), although
  `grouped::plan` already produced `next` (grouped.rs:81-85), `encoding::verify` checks it by two more replays
  (encoding.rs:96-122), and `judge` then drops it (grouped.rs:118).
- **Reach:** live cost (one extra replay per session append); no wrong value.
- **Severity:** Low.
- **Fix:** Add `next: Document` to `Judgment::Append`, filled by `grouped::judge` from `Plan::next` and by the title
  `judge` from its `next` (append.rs:262). Make `Judgment` `pub(crate)`, delete `SessionAdmission`, and have
  `RecordSession::append_group` match `Judgment`. This is a refactor: the session test (session.rs:189-254) and the
  grouped cases must stay green.
- **Duplicate of:** none (DEEP_CORE_B-06 covers other repeated work).

### SWEEP_2B-05 `remaining` doubles as the switch that skips the opening checks
- **Verdict:** sound.
- **Evidence:** When `remaining.is_some()`, `judge` skips `find_unsupported_start` (grouped.rs:73-80), and so skips the
  `unsupported` and `word_needed` checks. The producers are `Progress::remaining` (journal.rs:174-183, only for a clean,
  contiguous, finding-free file), `RecordSession::open` (session.rs:32, through `initial_remaining`) and the session's
  decrement (session.rs:134-136). The comment at grouped.rs:72 states the coupling.
- **Reach:** latent. Safe today; a new caller that passes a budget would skip the checks silently.
- **Severity:** Low.
- **Fix:** Replace the `Option<u64>` with a small private type, for example `ProvedOpening(u64)`, made only by
  `Progress::remaining` and `initial_remaining`, and pass `Option<ProvedOpening>` to `admit` and `judge`. Test: the types
  enforce this at compile time. Keep the session and grouped tests green.
- **Duplicate of:** none; SWEEP_2B-15 is the test gap on the same gate.

### SWEEP_2B-06 Saved-number tables written twice for Slant, Alignment, Facing and ActorKind
- **Verdict:** sound.
- **Evidence:** The encoder is export.rs:19-28 and :78-83; the decoder is project/values.rs:56-68 and :87-92. `ActorKind`
  holds its numbers three times: `#[repr(u8)]` discriminants, `parse` and `number` (types.rs:12-58). `RecordKind` derives
  `parse` from `saved_number` (grammar.rs:22-40).
- **Reach:** latent. A one-sided edit would silently misread a value, though round-trip tests would likely catch it.
- **Severity:** Low.
- **Fix:** For each foreign enum, write one private `fn slant_number(Slant) -> i64` (and the same for alignment and
  facing) in one module, and derive the reader by `[..variants..].into_iter().find(|v| number(*v) == n)`. Drop
  `ActorKind`'s unused discriminants; the crate is `publish = false`. Test (X9, outward step): a literal table asserting
  each variant's saved number, which fails if a number is changed in one place only. The duplicate `ok` helper
  (grouped/tests.rs:29, grouped/recovery.rs:42) could move to one test-support module.
- **Duplicate of:** none.

### SWEEP_2B-07 `EditBasis` and `EditTrial` exported under two names
- **Verdict:** sound.
- **Evidence:** lib.rs:15-16 export both names. Door imports both `EditBasis` and `TitleBasis` and both `EditTrial` and
  `TitleTrial` in one line (door/src/trial.rs:7). Record's tests use `TitleBasis` (title_trial.rs:4, :13, :43, :49, :53,
  :82). The workspace sets `publish = false` (Cargo.toml:8), so this is not a published package interface.
- **Reach:** clarity only.
- **Severity:** Low.
- **Fix:** Delete line 15 of lib.rs and rename the uses in door/src/trial.rs and tests/cases/title_trial.rs to
  `EditBasis`/`EditTrial`. Refresh maps/ITEMS.md:740. The compiler is the test.
- **Duplicate of:** none.

### SWEEP_2B-08 Tests inside source files, with hand-made temporary paths
- **Verdict:** sound.
- **Evidence:** `#[test]` functions appear in 11 source files: grouped/tests.rs (8), staging.rs (6), append/tests.rs (5),
  normal/tests.rs (4), grouped/recovery.rs (3), publication.rs (2), and changes.rs, parts.rs, journal.rs,
  publication_session.rs and session.rs (1 each). CODE_STANDARD section 7 says tests do not live in source files. The tests
  at session.rs:192-199 and publication_session.rs:417-424 build paths from `temp_dir`, the process id and the clock, and
  clean up only on success (session.rs:251-252, publication_session.rs:444-445).
- **Reach:** test hygiene. Temporary files are left behind when an assertion fails.
- **Severity:** Low.
- **Fix:** Move each in-source test to tests/cases/ through the existing `#[path]` pattern (as append_io.rs:383-385
  already does) and use `cases::Folder`, which removes its folder. Do one module per change (CODE_STANDARD section 10).
  No behaviour change; the test count must stay the same.
- **Duplicate of:** none.

### SWEEP_2B-09 Two files over 400 lines; `magazine` mounted from a differently named file
- **Verdict:** sound.
- **Evidence:** `wc -l` gives append.rs 418 and publication_session.rs 446. xtask/src/hygiene.rs:10 and :72-77 flag any
  `.rs` file over 400, and walk.rs scans the whole tree. By reading, the gate should report both, plus many desktop
  files and crates/text-seam/src/cursor.rs (609). Whether the gate fails today is unresolved: it needs a Quick gate run.
  session.rs:295-296 mounts `#[path = "publication_session.rs"] pub mod magazine;` after the tests.
- **Reach:** gate rule H9.
- **Severity:** Low.
- **Fix:** Move publication_session.rs to src/magazine.rs, declared in lib.rs as `pub mod magazine`. Split its `Verified`
  file checks (`Verified`, `compare_at`, `check_name`, `verify_region`, about 130 lines) into `magazine/verified.rs`.
  Move `initial_remaining`, `SessionAdmission` and `admit_group_for_session` (append.rs:379-415) out of append.rs, which
  SWEEP_2B-04's fix also does. Test: the H9 check passes.
- **Duplicate of:** DEEP_CORE_B's incidental note on publication_session.rs:1.

### SWEEP_2B-10 Publication files lack item comments and Used-by lines and use one-letter names
- **Verdict:** sound.
- **Evidence:** publication.rs:13-75 has helpers with no comment and the names `V`, `C`, `v`, `a`, `c`, `n`, `p`.
  `encode` and `decode` (publication.rs:259-277) have comments but no Used-by. publication_session.rs public items
  (`MAGIC`, `Parts`, `Tip`, `read`, `base`, `open_magazine`, `save_magazine`, :12-231) have no Used-by. Neither do session.rs's
  public items (:42-60). export.rs:152-172 uses `//` comments where item comments belong. This breaks H11 (ruled) and
  CODE_STANDARD sections 3 and 8.
- **Reach:** comment only.
- **Severity:** Low.
- **Fix:** Rename the single-letter bindings to whole words (`value`, `color`, `paragraph`...). Turn the `//` comments
  into `///` and add Used-by lines from the real call sites: desktop/src/book.rs:169, :329 and :624, and
  desktop/src/book/native.rs:162 and :165. The owner writes the wording.
- **Duplicate of:** none.

### SWEEP_2B-11 Assertions that cannot fail, and an error asserted without its name
- **Verdict:** partly sound. grouped/tests.rs:50 and :102 cannot fail: `start` is immutable and Document has no interior
  mutability (no Cell, RefCell, OnceLock or Mutex in crates/document/src). In `damage`, the refusal name is not asserted
  (session.rs:280, :282), and the byte-length comparison (:283-289) alone cannot catch a wrongful append. But the test is
  not blind to that case: `assert!(live.closed)` (:281) would fail, because an accepted append resets `closed`
  (session.rs:132).
- **Evidence:** as above.
- **Reach:** test gap (weak naming of the refusal).
- **Severity:** Low.
- **Fix:** Delete grouped/tests.rs:50 and :102. In `damage`, assert
  `err.refusal.name == "changed_elsewhere"` for both calls, and that the file bytes are unchanged (read them before the
  first call). The second assertion fails if a later change lets the damaged file append.
- **Duplicate of:** none.

### SWEEP_2B-12 The colour test proves only a round trip
- **Verdict:** sound.
- **Evidence:** `tagged_colors_retain_all_channels` (publication.rs:332-351) asserts only `read_color(&color(c)) ==
  Some(c)`. Swapping tags 2 and 3 in both `color` (:39-42) and `read_color` (:61-62) keeps it green. A grep found no
  tag-level colour check in crates/*/tests or desktop/src; `RgbSpace` appears there only in product code (native.rs,
  display.rs). X9 is proposed, not ruled.
- **Reach:** test gap on a saved field.
- **Severity:** Low.
- **Fix:** In the same test, add literal expectations, for example `assert_eq!(color(C::Rgb(RgbSpace::DisplayP3, [12,34,56])),
  Group(vec![Whole(3), List(vec![Whole(12),Whole(34),Whole(56)])]))`, with one row per tag 1-5. That fails under the swap.
- **Duplicate of:** none.

### SWEEP_2B-13 A Nothing or Inspect judgment under the lock comes back as "different effects"
- **Verdict:** sound as a description of the code; unreachable as far as I can trace.
- **Evidence:** `append_matching_group` returns `Some` only for an `Append` with equal writes (trial.rs:114-118). Door maps
  `None` to `DifferentEffects` (confirmation.rs:71-76). `admit` refuses a changed project or report (append.rs:211-215),
  and the judgment is a function of the pinned state, the edit and `remaining`, so a trial that returned `Ready` cannot be
  judged `Nothing` or `Inspect` under the lock.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** None needed now. If the function is touched, return `current.finish(&mut disk).map(Some)` for `Nothing` and
  `Inspect` too; they write nothing and carry their evidence. Keep `None` only for an `Append` with different writes.
- **Duplicate of:** none.

### SWEEP_2B-14 `.ok()?` on a String write; "record 0" for a missing head
- **Verdict:** partly sound. The `write!(..).ok()?` (inspect/recovery.rs:213) is a dead fallback: writing to a `String`
  cannot fail. The "record 0" case is unreachable: in the `Err` branch, `state` is the admitted state, whose `state_at` is
  `Some` (append.rs:211, append_wire.rs:68); in the `Ok` branch, an inspection without a document is refused
  (inspect.rs:89-93).
- **Evidence:** append_io.rs:301-302.
- **Reach:** latent and dead code.
- **Severity:** Low.
- **Fix:** At recovery.rs:213, use `warning.push_str(&format!(" Kind {kind}, {group:?} field {slot}."));`. No test can
  distinguish the change. For "record 0": none needed. New words for a missing head would need the owner (ruling first).
- **Duplicate of:** none.

### SWEEP_2B-15 The repeated-opening unit test varies four of six conditions
- **Verdict:** sound.
- **Evidence:** `repeated_group_requires_each_opening_fact` (journal.rs:239-276) varies `captured_len`, `verified_end`,
  `last_joined` and `first_unapplied`, but not `findings.is_empty()` or asset history (journal.rs:180-181). The live comment
  (journal.rs:239) now honestly lists only the four. A grep found no grouped-append case in record/tests, record/src or
  door/tests that uses a file with `asset_bytes_missing` or `field_not_supported` findings. Whether another test catches
  the deletion is unresolved: it needs a mutation run.
- **Reach:** test gap on the gate behind SWEEP_2B-05.
- **Severity:** Low.
- **Fix:** Add two rows to the same test: a `clean` report with one finding pushed, and a `Progress` whose `changes` holds
  an asset id, each expecting `None`. Each fails if its condition is deleted from `remaining`.
- **Duplicate of:** none.

### SWEEP_2B-16 `append_on` called a one-caller pass-through
- **Verdict:** partly sound. The comment is history-style ("Preserve the original seal-only entry point for existing
  callers", append.rs:302), against CODE_STANDARD section 8, and its Used-by line is incomplete. But it is not a
  one-caller pass-through. It is the `pub(crate)` seam that takes an injected `Disk`. Two fault tests compiled into the
  library test target call it: tests/cases/append_io.rs:236 (`append_on(&mut Cut, ..)`) and
  tests/cases/append_recovery.rs:78 (`append_on(&mut ForeignTail(..), ..)`). `append_checked` is private, so the tests
  cannot call it.
- **Evidence:** as above.
- **Reach:** comment only.
- **Severity:** Low.
- **Fix:** Keep the function. Reword its comment to what it does: "Append one title command through the given disk." Set
  Used-by to `append_title`, `tests/cases/append_io.rs`, `tests/cases/append_recovery.rs`.
- **Duplicate of:** related to SWEEP_2B-01.

### SWEEP_2B-17 `journal_full` never raised
- **Verdict:** partly sound. The facts are right: refusal.rs:23-25 says "This writer never raises it", and `next_number`
  failure returns `WORKING` (append_io.rs:331-333). But it is not drift. The owner ruled the deferral on 2026-12-12
  (docs/handoffs/RECORD_SLIMMING_PROPOSAL.md:170: "left unbuilt until a file can begin at a later snapshot ... Its fixed
  name and sentence stay"), and tests/cases/append_limits.rs:78 cites it. Files still begin at record 1, so exhaustion
  needs 2^53-1 appends.
- **Evidence:** as above.
- **Reach:** unreachable.
- **Severity:** not a fault.
- **Fix:** None; already ruled. The ruling's own condition ("a file can begin at a later snapshot") is the trigger to
  revisit.
- **Duplicate of:** none.

### SWEEP_2C-01 The form-one record body is rebuilt in eleven helpers
- **Verdict:** sound.
- **Evidence:** `grep "Bytes(project()"` finds 11 hand builds: cases.rs:120, chain.rs:25, change_replay.rs:25,
  grammar_edges.rs:266, journal_admission.rs:51, journal_read.rs:226, open_scan.rs:74, physical.rs:11,
  post_coverage.rs:29, refusals.rs:287 and snapshot_domain.rs:43. The audit's own reasoning holds: copies feed passing rows,
  so drift would turn tests red rather than hide a fault.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** One `Record` builder in tests/cases.rs with default slots and a `frame(previous)` method, modelled on
  journal_admission.rs's `Record`. Migrate one module per change. The test count and results must not change.
- **Duplicate of:** none.

### SWEEP_2C-02 Repeated vectors, fixtures and request blocks
- **Verdict:** sound.
- **Evidence:** The six SHA digests at cases.rs:144-167 and foundation/mod.rs:37-61 are identical. There are two
  "occupied folder" tests (cases/append_io.rs:88, deep_cases/mod.rs:52) and three start builders (cases.rs:35,
  native_file/expected.rs:26, deep_cases/mod.rs:37). Nine `TitleEdit { expected: crate::open_file(..)..state_at..}`
  blocks exist (grep).
- **Reach:** upkeep (X1, ruled).
- **Severity:** Low.
- **Fix:** Keep one SHA table, `foundation`'s, which cites Sea 4, and delete `published_sha_vectors`' six rows but keep its
  Atlas-roll row. Add `fn current_head(path) -> SealedRecord` to cases.rs. Keep one Folder self-test.
- **Duplicate of:** none.

### SWEEP_2C-03 Child-process entry points pass with no assertion in a normal run
- **Verdict:** sound.
- **Evidence:** `reopened_group_in_another_process` returns at once without `VERITY_GROUP_REOPEN` (grouped.rs:248-252).
  `process_entry` does the same without `VERITY_APPEND_TEST_MODE` (title_append.rs:68-72). The parents require "1 passed"
  (grouped.rs:296-299, title_append.rs:60-65).
- **Reach:** test count overstates proof by two.
- **Severity:** Low.
- **Fix:** Mark both `#[ignore = "child process entry"]` and add `--ignored` to the parents' argument lists
  (grouped.rs:289-292, title_append.rs:54). Check that cargo-nextest still runs the parents; the children run only through
  `current_exe`.
- **Duplicate of:** none.

### SWEEP_2C-04 A "nothing changed" assertion compares a value with its own copy
- **Verdict:** sound.
- **Evidence:** In foundation/mod.rs:353-367, `before` is immutable and never borrowed after :355, and Document has no
  interior mutability (crates/document/src has no Cell, RefCell, OnceLock, Mutex or atomic). So :366 cannot fail.
- **Reach:** test cannot fail (X6).
- **Severity:** Low.
- **Fix:** Delete :354-355 and :366, or, if the intent was "input untouched", clone `bad` before `diagnoses` and compare.
- **Duplicate of:** none.

### SWEEP_2C-05 One row of the "never certifies" table never reaches link or recovery
- **Verdict:** sound.
- **Evidence:** Row 2 (`write: FAULT, confirm: FAULT`, storage_faults.rs:285-289) takes the `before_link` branch and
  returns (:297-303). `publish` sends a write failure to `abandon` (write.rs:265-267), which appends the cleanup error to the
  words (write.rs:312-317). The row never checks those words. It does check that no report or recovery is given, which is
  loosely related to "never certifies".
- **Reach:** test naming and scope.
- **Severity:** Low.
- **Fix:** Move row 2 into its own test or a write-failure table, asserting `disk_refused`, unchanged bytes and that the
  cause words contain "cleanup:". The new assertion fails if `abandon` drops the cleanup error. The remaining one-row table
  then needs no early return.
- **Duplicate of:** none.

### SWEEP_2C-06 The refusal-spelling table does not check that every variant is listed
- **Verdict:** sound. The "Published (needs compatibility ruling)" label overstates it: the fix is test-only.
- **Evidence:** `row()` (refusals.rs:181-216) is exhaustive, but `fixed_names_and_sentences` (:221-232) walks only `ROWS`.
  A new variant mapped to `=> 34` with no row compiles and passes. Today 34 variants match 34 rows.
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:** After the loop, add `assert_eq!(ROWS.len(), row(RecordRefusal::ReaderLimit) + 1, "every variant has a row")`
  and keep `ReaderLimit` as the last number. Adding a variant then forces a row-number edit, which this check ties to
  `ROWS.len()`. A sturdier option is a crate-side `RecordRefusal::ALL`, which is additive to the API.
- **Duplicate of:** none.

### SWEEP_2C-07 Page-role and docket-policy refusals accept any error
- **Verdict:** sound.
- **Evidence:** `refused` asserts only `is_err()` (roles.rs:118, :131, :132). So do the seven malformed encodings
  (roles.rs:235) and policy version 99 (folios.rs:126).
- **Reach:** test gap (a fixture mistake would pass).
- **Severity:** Low.
- **Fix:** Assert the exact refusal per row: the `Refusal` variant for `apply`/`replay`, and for `open_document` the
  `InTheWay::Field { row: 3, .. }` or `MalformedField { row: 3 }` shape (folios: row 1). A planted fault that makes the
  fixture fail at another row then turns red.
- **Duplicate of:** none.

### SWEEP_2C-08 Some expected values come from the reader's own output
- **Verdict:** sound.
- **Evidence:** `read` derives the expected `coverage` from `view.unsupported` (change_replay.rs:69-74).
  `deep_cases::start` decodes atlas with `open_file` (deep_cases/mod.rs:37-49). X7 (ruled 2026-12-14) allows test-computed
  expectations only "apart from the part".
- **Reach:** test gap, limited by the byte-exact fixture checks.
- **Severity:** Low.
- **Fix:** Add an explicit `unsupported: Option<u64>` argument to `read` and derive `coverage` from it, then assert
  `view.unsupported` equal to it. Build `deep_cases::start` from `cases::start()` (literal values).
- **Duplicate of:** none.

### SWEEP_2C-09 Redundant or inert lint allows in test modules
- **Verdict:** partly sound. The repeated `expect_used`/`indexing_slicing` allows in header_gap.rs:3-6,
  record_spelling.rs:3-6, deep_cases/mod.rs:2-9 and foundation (expect_used, indexing) are redundant, because cases.rs:3-10
  already sets them for every child. The claim that the `too_many_arguments` allow on `check_reopen` (5 parameters,
  title_append.rs:135-145) is inert fails: clippy.toml:2 sets the threshold to 4. The `result_large_err` allow
  (title_append.rs:2-5) is likely inert: src returns `Result<_, RecordError>` everywhere without that allow. Not proved;
  that needs a clippy run.
- **Evidence:** as above.
- **Reach:** clarity only.
- **Severity:** Low.
- **Fix:** Delete the duplicated child allows. Keep `check_reopen`'s allow, or pass a struct. Remove `result_large_err`
  only after a clippy `--all-targets` run confirms nothing fires.
- **Duplicate of:** shares the threshold error with SWEEP_2B-03.

### SWEEP_2C-10 native_file defines its own `InTheWay`
- **Verdict:** partly sound. The shadowing name is a real hazard (support.rs:76-84 against `verity_record::InTheWay`), and
  `Other` collapses seven causes (diagnostic.rs:14-21). But the folder is described as "the independent cases"
  (support.rs:75), an adapter that is likely deliberate so the case writer works from the brief, not the builder's types.
  Removing it is an owner choice.
- **Evidence:** as above. A grep finds no assertion against `InTheWay::Other`.
- **Reach:** clarity only.
- **Severity:** Low.
- **Fix:** Rename the local enum (for example `Cause`) so it cannot be confused with Record's. Keep the adapter unless the
  owner rules that the independent suite should use Record's types.
- **Duplicate of:** none.

### DEEP_CORE_B-01 A failed magazine append leaves a torn tail with no truncate
- **Verdict:** partly sound. The missing rollback is real. The consequence is overstated: nothing is lost. `mirror` has
  already synced the `.bak` to the primary's last verified generation (publication_session.rs:219), and the in-memory
  document can still be saved with Save As.
- **Evidence:** `Verified::append` writes, syncs and compares with `?` and never truncates (publication_session.rs:341-356).
  `closed` stays `true` (:220). By contrast, the journal writer verifies and truncates its own tail (append_io.rs:103-132).
  The doc comment says "the caller must reopen" (:208), but reopening the torn primary is refused (`read`, :116-118).
  No test injects a failed magazine write in crates/ or desktop/.
- **Reach:** live (disk full, removed drive).
- **Severity:** Medium (reachable, bounded, recoverable through the `.bak`).
- **Fix:** Route `Verified::append`'s write, sync and truncate through `crate::disk::Disk` (as `append_io::commit` does).
  On any error after the write starts, run the same check-then-truncate as `append_io::rollback`, and keep `closed = true`
  only if that rollback fails. Test (tests/cases): a Disk that writes half the block and fails. Assert that the primary's
  bytes equal those before the save and that `magazine::read` succeeds. Both fail today.
- **Duplicate of:** same mechanism as DEEP_CORE_B-08 (backup side); one fix covers both.

### DEEP_CORE_B-02 A torn last block refuses the whole magazine
- **Verdict:** partly sound. `read` does refuse the whole file (publication_session.rs:104-139, every `?` returns
  `invalid()`), against R9's literal words. But the claim that the document is stranded fails: the `.bak` always equals the
  verified prefix of a torn primary (mirror before append, :219-221; pinned by desktop/src/book/regression.rs:601 and
  :609). The desktop dialog lists `.bak` files (book.rs:575), and saving one forces Save As (book.rs:643-646). The
  whole-file refusal is deliberate and pinned (regression.rs:610-612). "One revision behind" is behind only the failed
  save.
- **Evidence:** as above.
- **Reach:** live, but recoverable by hand.
- **Severity:** Low (filed Medium). The cost is the user's manual step.
- **Fix:** Ruling first: does the mirrored `.bak` satisfy R9 for this format? If not, the smallest change keeps the
  pinned test: have `read` return a typed refusal that separates "torn after N verified blocks" from damage, and let the
  desktop ask one question ("Open the backup?"). Reading a prefix directly would change regression.rs:610-612.
- **Duplicate of:** none.

### DEEP_CORE_B-03 The writer admits records far larger than the reader will open
- **Verdict:** sound, latent.
- **Evidence:** `change_size` and `check_snapshot` allow up to 1 GiB (append.rs:17, :153-172). The reader refuses any
  metadata body over 64 MiB (inspect/parts.rs:27-31) and more than 1,000,000 decoded items (wire.rs:236-246). Today the
  pilot cap stops appends first (append.rs:285-287; encoding.rs `prepare` returns `None`, which becomes
  `CheckpointOutsidePilot` at grouped.rs:100-104). A second path the audit missed: `create_on` has no size check at all
  (write.rs:142-178), so a first save with a title over 64 MiB would be written and then refused on open.
- **Reach:** latent until the cap is lifted (checkpoints).
- **Severity:** Medium (a shape that makes an unopenable save likely at the next change).
- **Fix:** Ruling first, since it touches reader limits: should the writer refuse at the reader's 64 MiB and item limits,
  or should the reader's limits be raised? Then put the shared constants in one module and check them in `change_size`,
  `check_snapshot` and `create_on`. Test: encode a body one byte over the metadata limit and assert
  `record_too_large`/`state_too_large` before any write. That fails today.
- **Duplicate of:** none.

### DEEP_CORE_B-04 The session updates its report by hand after a commit
- **Verdict:** sound.
- **Evidence:** session.rs:137-141 assigns five fields by hand. `checked.remaining` from the fresh inspection (:105) is
  never read. The next commit compares the whole report (:107). Today the five fields cover what changes for a clean file
  (`first_unapplied`, `findings` and `warning` stay as they were; Report at types.rs:203-225).
- **Reach:** latent (drift once Report gains a field that changes on append).
- **Severity:** Low.
- **Fix:** Extend the session test (session.rs:242-248) to assert `session.state().report == open_file(&path).report`
  after the five appends, and that the session budget equals `open_file(&path).remaining`. Then set `self.remaining` from
  the fresh `checked.remaining` (minus this append) rather than from the hand-kept counter. The extended test fails as soon
  as the mirrors drift.
- **Duplicate of:** none.

### DEEP_CORE_B-05 One `closed` flag reports every failure as "changed elsewhere"
- **Verdict:** sound, latent. One small inaccuracy: `commit` never returns a non-`Accepted` `Ok` (append_io.rs:375), so
  the `else { return Ok(result) }` at session.rs:129-131 is dead.
- **Evidence:** `closed = true` (session.rs:101) is reset only after `Accepted` (:132). A cleanly rolled-back `DiskRefused`
  (append_io.rs:365-366) leaves it set, and the next `append_group` returns `ChangedElsewhere` (:67-73). The only caller of
  `RecordSession<CheckedState>` is its own test. The desktop uses the magazine form, where the "Publication changed or
  interrupted" wording does fit.
- **Reach:** latent (public API, no product caller).
- **Severity:** Low.
- **Fix:** Store the closing refusal: `closed: Option<Box<FileRefusal>>`, returned unchanged by later calls. After a
  successful rollback (file verified unchanged), leave the session open. Test: this needs a `Disk` seam in
  `commit_group` (today it hard-codes `LocalDisk`, :99). Then inject a failing write and assert the second call reports
  `disk_refused`, not `changed_elsewhere`.
- **Duplicate of:** none.

### DEEP_CORE_B-06 Each grouped admission encodes and hashes a whole first save twice
- **Verdict:** sound.
- **Evidence:** `timed_size` calls `write::initial_evidence` (grouped.rs:108-111; write.rs:337-350), which builds and
  seals header, roll and snapshot. It runs for `next` (:112) and, when `remaining` is `Some`, for `state.document` (:115).
  The session also re-inspects the whole file per append (session.rs:102-105). Today this is bounded by the pilot cap.
- **Reach:** live cost, bounded.
- **Severity:** Low.
- **Fix:** Add a size-only `snapshot_size(project, actor, document) -> Option<u64>` that sums `wire::encoded_size` of the
  snapshot body without building or hashing the file. Use it in `timed_size`. Carry the previous snapshot size in
  `CheckedState` so :115 is not recomputed. Test: assert `snapshot_size == initial_evidence(..).1` for the Atlas document
  and for one after a grouped edit.
- **Duplicate of:** none.

### DEEP_CORE_B-07 Opening a magazine reads the whole file uncapped and copies it
- **Verdict:** partly sound. There is no cap (`read_to_end`, publication_session.rs:159-164), and
  `Prefix::extend`/`Verified::extend` each copy their whole input (digest.rs:300-303, publication_session.rs:305-306). But
  those copies are freed on return, so the peak is about two copies, not three held. Only `pending` (one copy) is kept.
  The desktop already holds the whole file from `Book::load` (book.rs:159).
- **Evidence:** as above.
- **Reach:** live cost, bounded by file size.
- **Severity:** Low.
- **Fix:** In both `extend`s, compress or fingerprint the full chunks straight from `bytes` and copy only the new tail.
  This is a small local change, and existing digest and rotation tests must stay green. A size budget is a new reader
  limit: ruling first.
- **Duplicate of:** none.

### DEEP_CORE_B-08 A partial backup append blocks later saves
- **Verdict:** partly sound. The mechanism is right: no truncate, the `length` is not updated, and every later save fails
  at `verified.check` (publication_session.rs:243-245, :313-315). Reopening re-seeds the backup (:263-265). The claim that
  the message misleads is weak: "Publication changed or interrupted. Reopen or use Save as." (:34) names interruption and
  the remedy that works. The missing folder sync after `create_new` (:253) is real.
- **Evidence:** as above.
- **Reach:** live (disk full while saving the backup); the primary is safe.
- **Severity:** Low.
- **Fix:** The DEEP_CORE_B-01 fix covers the backup branch too. Sync the folder after `create_new` in `seed_backup`
  (`File::open(parent)?.sync_all()` on Unix; Windows needs no folder handle sync). Test: the same half-write Disk during the
  backup append; assert that the next `save_magazine` succeeds.
- **Duplicate of:** DEEP_CORE_B-01 (same mechanism).

### DEEP_CORE_B-09 Publication decoders fold the reader's item limit into "invalid"
- **Verdict:** partly sound. The folding is real (publication.rs:248, :296; publication_session.rs:86-88, :124-127). But
  "written without complaint" does not hold for the product save. `patch` round-trips its own output through
  `wire::decode` and refuses before writing (:86-88), so the harm is the wrong cause ("Try the backup" for a sound file).
  The VPUB `encode` has no product save caller: `native::encode` is reached only through `serialize`, which only tests
  call.
- **Evidence:** as above.
- **Reach:** latent (no evidence of documents near 1,000,000 items).
- **Severity:** Low.
- **Fix:** In `patch` and `read`, match `Err(error)` from `wire::decode` and return an `io::Error` carrying `error`'s
  sentence ("This file exceeds the reading limits of this version."), keeping `invalid()` for `Ok(None)`. Test: a body
  of 1,000,001 `Whole(0)` items passed to `read` names the reader limit.
- **Duplicate of:** partly overlaps SWEEP_2B-02 (`read`'s message).

### DEEP_CORE_B-10 The Linux first save needs `O_TMPFILE` and procfs
- **Verdict:** partly sound. There is no fallback (staging.rs:86-99, :119-133), and vfat and NFS lack `O_TMPFILE`. Two
  claims fail. "Ignoring umask" is wrong: the requested 0600 is still narrowed by umask and cannot be widened, so the real
  point is that the file is never group-readable. And the refusal is `disk_refused` carrying the system words, which does
  name a cause in system terms.
- **Evidence:** as above.
- **Reach:** latent for the Windows desktop; live on Linux for those file systems.
- **Severity:** Low.
- **Fix:** On `EOPNOTSUPP`/`EISDIR` from `openat`, fall back to a named `O_EXCL` temporary plus `link` and `unlink`,
  mirroring the Windows `claim` path. Test: a `Disk` whose `stage` returns `Unsupported` first, asserting that the save
  still verifies.
- **Duplicate of:** none.

## New faults noticed in passing

### NEW-03-1 `create_on` writes a first save with no size limit
- **Verdict:** sound (reading).
- **Evidence:** write.rs:142-178 checks name and time only. A `ProjectStart` with a title over 64 MiB produces a snapshot
  that `Budget::charge` refuses on open (inspect/parts.rs:27-31).
- **Reach:** latent; not realistic input today.
- **Severity:** Low.
- **Fix:** Fold into DEEP_CORE_B-03's shared-limit fix (ruling first).
- **Duplicate of:** extends DEEP_CORE_B-03.

### NEW-03-2 The H9 length check should fail on many tracked files
- **Verdict:** unresolved: needs a Quick gate run.
- **Evidence:** hygiene.rs:10 and :72-77 flag any `.rs` over 400 lines across the whole walk (walk.rs:12-31). Tracked
  files over 400 include crates/text-seam/src/cursor.rs (609), crates/record/src/{append,publication_session}.rs and about
  15 desktop files (desktop/src/book/regression.rs has 3,371).
- **Reach:** gate.
- **Severity:** Low.
- **Fix:** First learn whether the gate is red or the check is bypassed. Then rule whether desktop/ is in H9's scope.
- **Duplicate of:** widens SWEEP_2B-09.
