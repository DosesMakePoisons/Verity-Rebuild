Not fully answered: L73 (newer engine crash loss), L74 (newer engine snapshot size), L75 (older
system: no test that damages every generation and asserts the refusal). Detail at line 10.

# Lesson card N: bursts, crashes and snapshots

Date: 2026-12-05
Repository: C:\Users\John\Desktop\Projects\verity-design
Commit: a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9 (main line, read with git show HEAD:...)

Not fully answered (see "not found" lines below): L73, newer engine: no test or note on
what a crash loses; L74, newer engine: no snapshot size; L75, older system: no test that
damages every generation and asserts the no-generation refusal.

What I read:
- seer-cards/RECORD_LOOKBACKS.md (sections named in the brief)
- pubapp-harness/src/gesture_routes.rs (typing burst settle, cadence, idle policy)
- pubapp-harness/src/lib.rs (the burst-settle watchdog thread)
- pubapp-harness/src/core/edit.rs, core/mod.rs (explicit save, close)
- pubapp-harness/src/tests.rs (burst tests, doc comments and asserts only)
- pubapp-doc/src/persistence/mod.rs (PersistencePolicy, checkpoint, open, prefix flush)
- pubapp-doc/src/persistence/report.rs, layout.rs (generation fallback, audit), checkpoint.rs
- pubapp-doc/src/durable.rs (sync of written files and directories)
- PUBAPP_OPEN_FINDINGS.md rows P8-173, P8-702, P8-754, P8-763, P8-764
- verity-journal/src/lib.rs, journal.rs; verity-witness/src/lib.rs; verity-package/src/lib.rs
- verity-shell/src/lib.rs, native/mod.rs, native/model.rs, native/new_engine.rs, native/typing.rs
- verity-engine/src/action.rs, project.rs (text placement snapshot)
- pubapp-doc/tests/persistence.rs (test names, doc comments; crash matrix; reopen tests)
- verity-shell/tests/native_close_with_recovered_edits.rs (module note)
- docs/audit/probe/README-RUN.md, docs/audit/workers/REV-6.md (checkpoint byte sizes)

This card holds no old code.

Sources legend: [code] read from source or its doc comments; [test] read from a test name,
its doc comment or its asserts (not run); [note] read from a ledger row or other prose note.

Old crate purposes (newer engine):
- verity-journal: holds the project and a sealed record of every accepted edit and history
  move; an edit can only reach the project through it. [code]
- verity-witness: redundant, non-authoritative second copies (page journals, object journals,
  the "witness diary") used to catch drift and mutation between close and open. [code]
- verity-package: the newer engine's single save file: a manifest (page order, index of
  journal parts) plus the sealed edits grouped by docket and page; opening verifies, orders
  and replays them. Not a file a community shares. [code]

Old words used below, once each:
- "splice" (pubapp): one accepted text replacement sent by the page's text lane. [code]
- "burst" (pubapp): one open undo transaction that groups a run of splices. [code]
- "settle" (pubapp): close the burst's transaction and journal its records as one batch. [code]
- "gesture" (pubapp-doc): the records of an open transaction held in memory, not yet
  journalled. [code]
- "checkpoint" / "generation" (pubapp-doc): a whole-publication state file written beside the
  journal, plus its commit marker; each kept one is a generation. [code]
- "spill" (pubapp-doc): writing a gesture's buffered records early when it grows too big. [code]

## L72. How typing was saved, and what closed a run

Older system (pubapp-harness, pubapp-doc):
- Each accepted splice became one command record; the records of a run of splices shared
  one open transaction (the burst), so the run undid as one item. [code]
  Test: pubapp-harness tests a_typing_burst_flushes_prefixes_and_settles_as_one_undo_item. [test]
- What closed a burst (settled it):
  - a count: BURST_SETTLE_EVERY = 24 accepted splices, set in
    pubapp-harness/src/gesture_routes.rs. On the 24th the lane settles on its own. [code]
  - a pause: the watchdog thread "burst-settle-watchdog" in pubapp-harness/src/lib.rs wakes
    every 1000 ms and settles a burst whose last splice is 2 s old or older (both set in that
    file). [code] Test: an_idle_burst_settles_by_the_watchdog_policy (ages the burst by hand;
    asks with 2 s). [test]
  - the page asking: a "settle" field on the text request settles at once. [code]
  - another door: the save, package, merge and edit routes, explicit save in core/edit.rs and
    the core's close all settle an open burst first. [code] Test:
    a_merge_settles_the_typing_burst_it_finds_open_and_leaves_the_typing_alone. [test]
  - a refused splice that opened the transaction closes it with nothing written. [code]
- A move to another place or a change of format as a closer: not found (looked in
  gesture_routes.rs text route and the settle call sites listed above).
- Spill bound for any gesture: max_gesture_records = 500 records (PersistencePolicy default,
  pubapp-doc/src/persistence/mod.rs); the comment says records, not bytes and not time, on
  purpose. [code]
- The web shell's close (verity-shell/src/lib.rs): IDLE_WAIT = 2500 ms asking the page every
  IDLE_ASK_EVERY = 100 ms whether the write lane is idle, then closes anyway; the comment says
  this is longer than the server's idle threshold for settling a typing burst. [code]

Newer engine (verity-shell native new engine, verity-journal):
- Each typing intent the window sends becomes one engine action (InsertText and kin) taken by
  the journal, so one record per accepted intent; keys arriving during a measure are taken in
  batches but each still becomes its own action and record. [code] (new_engine.rs TypingBatch)
- No burst, pause, count or grouping of typing records found (looked in new_engine.rs,
  typing.rs, verity-journal/src). The 8 ms in native/model.rs arm_typing is a display wake
  for a pending marker, not a save rule. [code]
- Limit: when the journal holds as many records as a record number can count, take refuses
  with TakeRefused::Full ("journal can hold no more records"); typing reports JournalFull. This
  is an error, not wrap or panic. [code] Records sit in blocks of RECORDS_PER_BLOCK = 1024. [code]

## L73. When records reached the disk, and what a crash could lose

Older system:
- Each journal commit is synced (sync_all) through the handle that wrote it before it is
  acknowledged; directories are synced after names are made. [code] (persistence/layout.rs,
  durable.rs)
- Typing: each transport acknowledgement of a splice makes the accepted prefix of the burst
  durable (flush_gesture_prefix) without closing the undo group; the route comment says the
  acknowledged prefix is already durable. [code] The test doc comment says cadence no longer
  defines a window of acknowledged text loss. [test]
- Other gestures (e.g. a drag) hold records in memory until close or the 500-record spill;
  the policy comment says a crash loses the gesture by decision (DC-43). [code]
- Fault, open: P8-702 (SHOULD FIX). A core dropped during a panic, or with its document lock
  poisoned, skipped the settle and lost acknowledged splices of an open burst. Reproducer:
  pubapp-harness/src/tests/core_open.rs
  an_acknowledged_splice_of_an_open_burst_survives_a_core_dropped_after_a_panic (ignored,
  expected to fail until repaired). [note]
- Fault, open: P8-754 (SHOULD FIX). A crash inside the journal append of a multi-record
  restore reopens as the first part of the restore, offered as a recovery. Caught by a staged
  probe, no crash hook test: none caught it in the suite. [note]
- Crash test (older system): pubapp-doc/tests/persistence.rs
  process_crash_matrix_never_recovers_corruption_or_a_false_saved_state, built only with the
  crash-probe feature, aborts a child process at named points inside checkpoint and journal
  writes (temp file open, temp synced, renamed) and asserts the reopen never recovers
  corruption or reports a false saved state. [test] A sibling creation-crash matrix in the same
  file notes that eight of thirteen creation crash points leave a package that refuses to
  open, accepted as honest. [test]
- Closing with recovered edits (older core in the native window): the module note of
  verity-shell/tests/native_close_with_recovered_edits.rs records the owner's ruling of
  2026-11-16 that the window may close while recovered edits await acknowledgement, losing
  nothing, and they are offered again at the next open; the same file tests that the window
  refuses, in its own sentence, to close an unsaved edit. [test]
- On reopening: if the replayed journal reaches past the commit marker, the document opens as
  RecoveryAvailable (acknowledged revision, recovered revision) and refuses edits and
  checkpoints until the author acknowledges the recovery; otherwise Clean. [code]
- Fault, open: P8-763 (SHOULD FIX). After a fallback to an older generation, edits already
  acknowledged are offered again as a recovery and every edit is refused until acknowledged.
  Tests: pubapp-harness/src/tests/core_open.rs
  a_fallback_open_names_the_commit_that_opened_and_the_commit_still_standing and
  verity-shell/tests/packaged.rs
  a_native_check_of_a_crash_image_with_a_damaged_newest_checkpoint_is_said_truly. [note]

Newer engine:
- Records live in memory in the journal; verity-package save writes the whole file beside the
  destination, syncs it, renames it atomically over the old one and syncs the folder; a
  failed candidate leaves the old file. [code]
- A save happens on the author's Save (or Retry) only; no interval or per-record write found
  (looked in new_engine.rs save path, verity-package/src/lib.rs). [code]
- native/mod.rs says of the --new-engine window that nothing is saved when the window
  closes. [code]
- Crash-loss bound by test or note for the newer engine: not found (looked in
  verity-package/src, verity-journal/src, verity-witness/src, new_engine.rs for crash, power
  loss, killed; and verity-shell/tests, verity-package, verity-journal for crash, unsaved,
  lost edits, since the last save: the hits there are about the older core or about replay
  refusing instead of panicking, verity-journal/tests/no_panic.rs).
  By the code above it is all edits since the last save; no test states it.

## L74. Whole-state records (snapshots)

Older system (pubapp-doc checkpoints):
- A checkpoint is the whole publication written as one file ("the snapshot can be read
  without the log"), with schema gate and canonical-JSON re-hash, plus a commit marker
  holding its digest. [code] (persistence/checkpoint.rs)
- Taken: every checkpoint_every_commands = 100 commands, or after
  checkpoint_after_journal_bytes = 4,194,304 bytes of journal; on explicit save and on the
  core's close (settle then checkpoint); after batch kept/discarded paths. [code]
- Refused while a batch is pending, while a gesture is open (a mid-gesture checkpoint would
  break revision order), and before a recovery is decided: each an error. [code]
- Kept: retain_checkpoints = 3 generations; max_checkpoint_bytes = 67,108,864;
  max_journal_record_bytes = 8,388,608 (policy defaults; a zero is refused as an error). [code]
- Pruned journal segments are moved to archive/, not deleted (archive_journals = true). [code]
- Placement: beside the journal (checkpoints and journals/ directories in the package), bound
  to it by revision and the marker's digest. [code]
- Taken on a new version of the program: not found (looked in persistence/mod.rs checkpoint
  call sites).
- Measured size: P8-173 gives the on-disk tree for 4,000 typing commands on a fixed 40-block
  publication growing 238 kB to 1,467 kB, about 0.35 kB per command, and 171 kB flat with
  archive off; the row gives kB, not bytes, and no single checkpoint size. [note]
- Measured checkpoint sizes in bytes (older system):
  - 83,460 bytes: the checkpoint of the audit probe EX-01 seeded create, at revision 208
    with counters.commands 208, beside a 26-byte journal header (docs/audit/probe/README-RUN.md,
    headline figures quoted from P14.md). [note]
  - 222,992 bytes: the size of one checkpoint generation, measured as package bytes after a
    checkpoint minus after an undo, on the seven-hundred-paragraph document of the test
    the_bytes_an_undo_writes_at_seven_hundred_paragraphs (docs/audit/workers/REV-6.md, item
    1b). [note] git grep found no definition of that test at HEAD: not found in code.
- Fault, closed: P8-173 (SHOULD FIX): checkpoint cost grows with the journal archive. [note]
  Closed: not in the sweep's open rows; fixed and closed 2026-08-10 [note: ledger_sweep.py]
- Fault, open: P8-764 (SHOULD FIX): a package at the revision of a damaged generation refuses
  every checkpoint until an edit moves it on. Test: pubapp-harness/src/tests/core_open.rs
  a_package_at_a_damaged_generations_revision_checkpoints_again_after_an_edit. [note]

Newer engine:
- No periodic whole-state snapshot found: verity-package holds the manifest and the sealed
  edits, and opening replays them. [code]
- One partial snapshot: the owner's text-placement ruling at reopen is a journalled action
  whose input carries a verified historical frame snapshot as bytes (INPUT_TEXT_PLACEMENT), so
  it sits inside the journal's order and seals. [code] Size: not found.
- verity-witness copies (page diary, object journals) are second, non-authoritative copies
  beside the journal, checked against the replayed result. [code]

## L75. Opening: replay from the first record or from a snapshot

Older system:
- Opening walks generations newest first, takes the newest usable checkpoint, then replays the
  journal records after it. [code] (report.rs read_usable_checkpoint)
- A damaged, truncated or foreign checkpoint (byte bound, marker decode, path escape, checksum,
  decode, revision mismatch) falls back silently to an older generation and replays more of the
  journal; a domain-rule refusal also falls back but is reported loud as
  refused_generations (P8-337, ruled 2026-09-01: a checkpoint is untrusted input). [code]
- audit replays from the oldest checkpoint and compares the state hash with the newest
  checkpoint and the opened state; it reports and never repairs. [code] It does not detect a
  tail record naming an id the minter never issued (EX-16). [code]
- Test that close then reopen gives the same state hash:
  the_core_opens_with_no_socket_and_its_close_reopens_at_the_same_state_hash. [test]
- Faults where the two paths differed: P8-92 (a mirror's fallback generations replayed
  nothing and opened Clean at an older revision; named in mirror_sync's comment) [code];
  P8-37 (BLOCKING: a publication minting a template writes checkpoints it cannot read back,
  past retention it does not open) [note]; P8-763 above [note]. Status read from the rows as
  written, not from ledger_sweep.py.
- Snapshot plus journal gives the edited state: pubapp-doc/tests/persistence.rs
  checkpoint_plus_journal_reopens_with_the_identical_state_hash (two edits after a checkpoint,
  reopen asserts the same state hash and revision and 2 records replayed). It compares with
  the live state before close, not with a replay from the first record. [test]
- Missing snapshot: when the walk ends with no usable generation the open is refused, an
  error: the last generation's own refusal, or NoGenerationRemains ("no valid checkpoint
  generation remains", code MissingCommitMarker) when there was no candidate at all. [code]
  (persistence/journal.rs, refusal.rs)
- Tests near this (pubapp-doc/tests/persistence.rs, read by name and doc comment):
  a_path_that_is_no_package_is_refused_without_being_claimed (no commit marker: refused as
  MissingCommitMarker); an_acknowledgement_no_surviving_generation_can_reach_refuses_the_open
  (a fallback to an older generation that would open Clean while missing an acknowledged edit
  is refused; P8-41); a_marker_whose_checkpoint_is_absent_is_cleaned_not_retried (P8-46);
  an_orphan_no_longer_costs_a_valid_generation_its_fallback;
  an_edited_commit_marker_is_skipped_as_a_generation_not_read;
  a_checkpoint_refused_on_a_rule_is_told_apart_from_a_damaged_one. [test]
  A test that damages every generation of a real package and asserts NoGenerationRemains:
  not found (NoGenerationRemains appears in tests only in the every_refusal catalogues of
  tests/persistence.rs and tests/saved_bytes/refusals.rs).

Newer engine:
- Opening verifies and orders every record and replays from the first; no snapshot start.
  A replay stop is returned as an error (PackageError::Replay). [code]
- The witness page diary is compared with the reopened result; a difference is reported
  ("The saved page diary differs from the reopened result."). [code]
- A test proving snapshot-start and full replay agree: not applicable (no snapshot path).
